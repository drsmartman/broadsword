use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use crate::catalog::Catalog;
use crate::error::{CatalogError, Result};
use crate::types::TableIdent;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RowDiff {
    pub namespace: String,
    pub table: String,
    pub added_count: usize,
    pub removed_count: usize,
    pub added: Vec<Vec<Value>>,
    pub removed: Vec<Vec<Value>>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ExpireReport {
    pub snapshots_removed: usize,
    pub files_removed: usize,
}

const DIFF_CAP: usize = 50;

impl Catalog {
    pub fn data_diff(&self, branch: &str, base: &str, ident: &TableIdent) -> Result<RowDiff> {
        let sql = format!(
            "SELECT * FROM {}.{}",
            ident.namespace.replace('"', ""),
            ident.name.replace('"', "")
        );
        let branch_rows = self
            .execute_sql(&sql, Some(branch))
            .map(|response| response.rows)
            .unwrap_or_default();
        let base_rows = self
            .execute_sql(&sql, Some(base))
            .map(|response| response.rows)
            .unwrap_or_default();

        let mut base_counts: HashMap<String, usize> = HashMap::new();
        for row in &base_rows {
            *base_counts.entry(row_key(row)).or_default() += 1;
        }
        let mut branch_counts: HashMap<String, usize> = HashMap::new();
        for row in &branch_rows {
            *branch_counts.entry(row_key(row)).or_default() += 1;
        }

        let mut added = Vec::new();
        let mut removed = Vec::new();
        for row in &branch_rows {
            let key = row_key(row);
            let left = branch_counts.get_mut(&key);
            let right = base_counts.get_mut(&key);
            match (left, right) {
                (Some(b), Some(a)) if *a > 0 => {
                    *a -= 1;
                    *b -= 1;
                }
                (Some(b), _) if *b > 0 => {
                    *b -= 1;
                    added.push(row.clone());
                }
                _ => {}
            }
        }
        for row in &base_rows {
            let key = row_key(row);
            if let Some(count) = base_counts.get_mut(&key) {
                if *count > 0 {
                    *count -= 1;
                    removed.push(row.clone());
                }
            }
        }

        let added_count = added.len();
        let removed_count = removed.len();
        let truncated = added_count > DIFF_CAP || removed_count > DIFF_CAP;
        added.truncate(DIFF_CAP);
        removed.truncate(DIFF_CAP);
        Ok(RowDiff {
            namespace: ident.namespace.clone(),
            table: ident.name.clone(),
            added_count,
            removed_count,
            added,
            removed,
            truncated,
        })
    }

    pub fn expire_snapshots(&self) -> Result<ExpireReport> {
        let conn = self.lock()?;
        let mut referenced = HashSet::new();
        for table in ["branch_refs", "branch_base_refs"] {
            let mut stmt = conn.prepare(&format!("SELECT snapshot_id FROM {table}"))?;
            let ids = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            for id in ids {
                referenced.insert(id?);
            }
        }
        let mut stmt = conn.prepare("SELECT id, files_json FROM snapshots")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut snapshots_removed = 0usize;
        let mut keep_files = HashSet::new();
        let mut drop_ids = Vec::new();
        for row in rows {
            let (id, files_json) = row?;
            let files: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
            if referenced.contains(&id) {
                keep_files.extend(files);
            } else {
                drop_ids.push(id);
            }
        }
        for id in drop_ids {
            conn.execute("DELETE FROM snapshots WHERE id = ?1", [id])?;
            snapshots_removed += 1;
        }
        drop(stmt);
        drop(conn);

        let mut files_removed = 0usize;
        if self.data_dir().exists() {
            for entry in walk_files(self.data_dir()) {
                if keep_files.contains(&entry) {
                    continue;
                }
                if std::fs::remove_file(&entry).is_ok() {
                    files_removed += 1;
                }
            }
        }
        Ok(ExpireReport {
            snapshots_removed,
            files_removed,
        })
    }

    pub fn autopilot_tick(&self) -> Result<ExpireReport> {
        let report = self.expire_snapshots()?;
        let tree = self.tree("main").unwrap_or(crate::types::CatalogTree {
            branch: "main".into(),
            namespaces: Vec::new(),
        });
        for namespace in tree.namespaces {
            for table in namespace.tables {
                if table.files.len() > 1 {
                    let ident = TableIdent::new(namespace.name.clone(), table.name);
                    let _ = self.compact_table(&ident, "main");
                }
            }
        }
        Ok(report)
    }

    pub fn pr_report(&self, branch: &str, base: &str) -> Result<String> {
        let snapshot = self.diff_branch(branch, base)?;
        let mut out = format!("# Data PR `{branch}` against `{base}`\n\n");
        if snapshot.is_empty() {
            out.push_str("No table changes.\n");
            return Ok(out);
        }
        out.push_str("| Table | Status | Branch snapshot | Base snapshot |\n");
        out.push_str("| --- | --- | --- | --- |\n");
        for entry in &snapshot {
            out.push_str(&format!(
                "| {}.{} | {} | {} | {} |\n",
                entry.namespace,
                entry.table,
                entry.status,
                entry.branch_snapshot.map(|id| id.to_string()).unwrap_or_else(|| "—".into()),
                entry.base_snapshot.map(|id| id.to_string()).unwrap_or_else(|| "—".into())
            ));
            if entry.status != "unchanged" {
                if let Ok(rows) = self.data_diff(
                    branch,
                    base,
                    &TableIdent::new(&entry.namespace, &entry.table),
                ) {
                    out.push_str(&format!(
                        "\n`{}.{}` row delta: +{} / -{}\n\n",
                        rows.namespace, rows.table, rows.added_count, rows.removed_count
                    ));
                }
            }
        }
        Ok(out)
    }

    pub fn compact_table(&self, ident: &TableIdent, branch: &str) -> Result<usize> {
        let table = self.load_table(ident, branch)?;
        if table.files.len() <= 1 {
            return Ok(table.files.len());
        }
        let sql = format!(
            "CREATE TABLE {}.{} AS SELECT * FROM {}.{}",
            ident.namespace, ident.name, ident.namespace, ident.name
        );
        self.execute_sql(&sql, Some(branch))?;
        Ok(1)
    }

    pub fn ingest_file(
        &self,
        branch: &str,
        ident: &TableIdent,
        path: &std::path::Path,
    ) -> Result<crate::sql::SqlResponse> {
        if !path.is_file() {
            return Err(CatalogError::NotFound(path.display().to_string()));
        }
        let escaped = path.to_string_lossy().replace('\'', "''");
        let ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_lowercase();
        let sql = if ext == "csv" {
            format!(
                "CREATE TABLE {}.{} AS SELECT * FROM read_csv_auto('{escaped}')",
                ident.namespace, ident.name
            )
        } else {
            let bytes = std::fs::read(path)?;
            if bytes.len() > 1_048_576 {
                return Err(CatalogError::Message(
                    "text ingest is limited to 1 MiB".into(),
                ));
            }
            let extracted = if ext == "pdf" {
                extract_pdf_text(&bytes)
            } else {
                String::from_utf8_lossy(&bytes).to_string()
            };
            let body = extracted.replace('\'', "''");
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("document")
                .replace('\'', "''");
            format!(
                "CREATE TABLE {}.{} AS SELECT '{name}' AS source_path, '{ext}' AS extractor, '{body}' AS body",
                ident.namespace, ident.name
            )
        };
        self.execute_sql(&sql, Some(branch))
    }
}

pub fn extract_pdf_text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '(' {
            let mut j = i + 1;
            let mut literal = String::new();
            while j < chars.len() && chars[j] != ')' {
                literal.push(chars[j]);
                j += 1;
            }
            if j < chars.len() && literal.chars().any(|ch| ch.is_ascii_alphanumeric()) {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&literal);
            }
            i = j;
        }
        i += 1;
    }
    if out.is_empty() {
        let printable: String = text
            .chars()
            .map(|ch| if ch.is_ascii_graphic() || ch == ' ' { ch } else { ' ' })
            .collect();
        return printable.split_whitespace().take(80).collect::<Vec<_>>().join(" ");
    }
    out
}

fn row_key(row: &[Value]) -> String {
    serde_json::to_string(row).unwrap_or_default()
}

fn walk_files(root: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                out.push(path.to_string_lossy().to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_diff_sees_a_branch_local_insert() {
        let dir = tempfile::tempdir().unwrap();
        let cat = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        cat.execute_sql(
            "CREATE TABLE analytics.events AS SELECT 1 AS id, 'a' AS email",
            Some("main"),
        )
        .unwrap();
        cat.create_branch("feat/x", "main").unwrap();
        cat.execute_sql(
            "INSERT INTO analytics.events VALUES (2, 'b')",
            Some("feat/x"),
        )
        .unwrap();
        let diff = cat
            .data_diff("feat/x", "main", &TableIdent::new("analytics", "events"))
            .unwrap();
        assert_eq!(diff.added_count, 1);
        assert_eq!(diff.removed_count, 0);
        assert_eq!(diff.added[0][0], serde_json::json!(2));
    }

    #[test]
    fn pdf_text_and_pr_report() {
        let text = extract_pdf_text(b"BT (Hello from PDF) Tj ET");
        assert!(text.contains("Hello from PDF"));
        let dir = tempfile::tempdir().unwrap();
        let cat = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        cat.execute_sql(
            "CREATE TABLE analytics.events AS SELECT 1 AS id",
            Some("main"),
        )
        .unwrap();
        cat.create_branch("feat/x", "main").unwrap();
        let report = cat.pr_report("feat/x", "main").unwrap();
        assert!(report.contains("feat/x"));
        assert!(report.contains("analytics.events"));
    }
}
