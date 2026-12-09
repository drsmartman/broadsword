use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CatalogError, Result};
use crate::types::{
    BranchDiffEntry, BranchInfo, CatalogTree, ColumnSchema, NamespaceNode, Snapshot, TableIdent,
    TableInfo,
};

pub struct Catalog {
    conn: Mutex<Connection>,
    data_dir: PathBuf,
}

impl Catalog {
    pub fn open(db_path: impl AsRef<Path>, data_dir: impl AsRef<Path>) -> Result<Self> {
        if let Some(parent) = db_path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::create_dir_all(data_dir.as_ref())?;
        let conn = Connection::open(db_path.as_ref())?;
        let catalog = Self {
            conn: Mutex::new(conn),
            data_dir: data_dir.as_ref().to_path_buf(),
        };
        catalog.migrate()?;
        Ok(catalog)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| CatalogError::Message("catalog lock poisoned".into()))
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.lock()?;
        conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS namespaces (
              name TEXT PRIMARY KEY,
              properties_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE TABLE IF NOT EXISTS tables (
              namespace TEXT NOT NULL,
              name TEXT NOT NULL,
              PRIMARY KEY (namespace, name),
              FOREIGN KEY (namespace) REFERENCES namespaces(name) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS snapshots (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              namespace TEXT NOT NULL,
              table_name TEXT NOT NULL,
              parent_id INTEGER,
              schema_json TEXT NOT NULL,
              files_json TEXT NOT NULL,
              created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS branches (
              name TEXT PRIMARY KEY,
              parent TEXT,
              created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS branch_refs (
              branch TEXT NOT NULL,
              namespace TEXT NOT NULL,
              table_name TEXT NOT NULL,
              snapshot_id INTEGER NOT NULL,
              PRIMARY KEY (branch, namespace, table_name),
              FOREIGN KEY (branch) REFERENCES branches(name) ON DELETE CASCADE,
              FOREIGN KEY (snapshot_id) REFERENCES snapshots(id)
            );
            CREATE TABLE IF NOT EXISTS branch_base_refs (
              branch TEXT NOT NULL,
              namespace TEXT NOT NULL,
              table_name TEXT NOT NULL,
              snapshot_id INTEGER NOT NULL,
              PRIMARY KEY (branch, namespace, table_name),
              FOREIGN KEY (branch) REFERENCES branches(name) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS meta (
              key TEXT PRIMARY KEY,
              value TEXT NOT NULL
            );
            "#,
        )?;
        let main_exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM branches WHERE name = 'main'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !main_exists {
            let now = now_rfc3339();
            conn.execute(
                "INSERT INTO branches(name, parent, created_at) VALUES ('main', NULL, ?1)",
                params![now],
            )?;
            conn.execute(
                "INSERT OR REPLACE INTO meta(key, value) VALUES ('current_branch', 'main')",
                [],
            )?;
        }
        Ok(())
    }

    pub fn current_branch(&self) -> Result<String> {
        let conn = self.lock()?;
        let value = conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'current_branch'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_else(|| "main".into());
        Ok(value)
    }

    pub fn set_current_branch(&self, name: &str) -> Result<()> {
        self.ensure_branch(name)?;
        let conn = self.lock()?;
        conn.execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('current_branch', ?1)",
            params![name],
        )?;
        Ok(())
    }

    pub fn create_namespace(&self, name: &str) -> Result<()> {
        if name.trim().is_empty() || name.contains('.') {
            return Err(CatalogError::Message(
                "namespace must be non-empty and must not contain '.'".into(),
            ));
        }
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO namespaces(name, properties_json) VALUES (?1, '{}')",
            params![name],
        )
        .map_err(|err| match err {
            rusqlite::Error::SqliteFailure(e, _)
                if e.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                CatalogError::Conflict(format!("namespace '{name}' already exists"))
            }
            other => other.into(),
        })?;
        Ok(())
    }

    pub fn list_namespaces(&self) -> Result<Vec<String>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT name FROM namespaces ORDER BY name")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn create_table(
        &self,
        ident: &TableIdent,
        schema: Vec<ColumnSchema>,
        branch: Option<&str>,
    ) -> Result<TableInfo> {
        if schema.is_empty() {
            return Err(CatalogError::Message("table schema must not be empty".into()));
        }
        let branch = branch
            .map(str::to_string)
            .unwrap_or_else(|| self.current_branch().unwrap_or_else(|_| "main".into()));
        self.ensure_branch(&branch)?;

        {
            let conn = self.lock()?;
            let ns_exists: bool = conn.query_row(
                "SELECT COUNT(*) > 0 FROM namespaces WHERE name = ?1",
                params![ident.namespace],
                |r| r.get(0),
            )?;
            if !ns_exists {
                return Err(CatalogError::NotFound(format!(
                    "namespace '{}'",
                    ident.namespace
                )));
            }
            conn.execute(
                "INSERT INTO tables(namespace, name) VALUES (?1, ?2)",
                params![ident.namespace, ident.name],
            )
            .map_err(|err| match err {
                rusqlite::Error::SqliteFailure(e, _)
                    if e.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    CatalogError::Conflict(format!("table '{}' already exists", ident.fqn()))
                }
                other => other.into(),
            })?;
        }

        let snapshot = self.commit_snapshot(ident, None, schema, Vec::new())?;
        self.set_branch_ref(&branch, ident, snapshot.id)?;
        // Also set on main if creating on another branch? Only active branch.
        if branch != "main" {
            // base for future merges already handled at branch create; new tables get base at first set
            let conn = self.lock()?;
            conn.execute(
                "INSERT OR IGNORE INTO branch_base_refs(branch, namespace, table_name, snapshot_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![branch, ident.namespace, ident.name, snapshot.id],
            )?;
        }

        Ok(TableInfo {
            namespace: ident.namespace.clone(),
            name: ident.name.clone(),
            snapshot_id: Some(snapshot.id),
            schema: snapshot.schema,
            files: snapshot.files,
        })
    }

    pub fn load_table(&self, ident: &TableIdent, branch: &str) -> Result<TableInfo> {
        let snap_id = self
            .get_branch_ref(branch, ident)?
            .ok_or_else(|| CatalogError::NotFound(format!("table '{}' on branch '{branch}'", ident.fqn())))?;
        let snapshot = self.get_snapshot(snap_id)?;
        Ok(TableInfo {
            namespace: ident.namespace.clone(),
            name: ident.name.clone(),
            snapshot_id: Some(snapshot.id),
            schema: snapshot.schema,
            files: snapshot.files,
        })
    }

    pub fn list_tables(&self, namespace: &str) -> Result<Vec<String>> {
        let conn = self.lock()?;
        let mut stmt =
            conn.prepare("SELECT name FROM tables WHERE namespace = ?1 ORDER BY name")?;
        let rows = stmt.query_map(params![namespace], |r| r.get(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn tree(&self, branch: &str) -> Result<CatalogTree> {
        self.ensure_branch(branch)?;
        let namespaces = self.list_namespaces()?;
        let mut nodes = Vec::new();
        for ns in namespaces {
            let names = self.list_tables(&ns)?;
            let mut tables = Vec::new();
            for name in names {
                let ident = TableIdent::new(&ns, &name);
                if let Ok(info) = self.load_table(&ident, branch) {
                    tables.push(info);
                }
            }
            nodes.push(NamespaceNode {
                name: ns,
                tables,
            });
        }
        Ok(CatalogTree {
            branch: branch.to_string(),
            namespaces: nodes,
        })
    }

    pub fn commit_snapshot(
        &self,
        ident: &TableIdent,
        parent_id: Option<i64>,
        schema: Vec<ColumnSchema>,
        files: Vec<String>,
    ) -> Result<Snapshot> {
        let conn = self.lock()?;
        let now = now_rfc3339();
        let schema_json = serde_json::to_string(&schema)?;
        let files_json = serde_json::to_string(&files)?;
        conn.execute(
            "INSERT INTO snapshots(namespace, table_name, parent_id, schema_json, files_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                ident.namespace,
                ident.name,
                parent_id,
                schema_json,
                files_json,
                now
            ],
        )?;
        let id = conn.last_insert_rowid();
        Ok(Snapshot {
            id,
            namespace: ident.namespace.clone(),
            table_name: ident.name.clone(),
            parent_id,
            schema,
            files,
            created_at: now,
        })
    }

    pub fn get_snapshot(&self, id: i64) -> Result<Snapshot> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id, namespace, table_name, parent_id, schema_json, files_json, created_at
             FROM snapshots WHERE id = ?1",
            params![id],
            |r| {
                let schema_json: String = r.get(4)?;
                let files_json: String = r.get(5)?;
                Ok(Snapshot {
                    id: r.get(0)?,
                    namespace: r.get(1)?,
                    table_name: r.get(2)?,
                    parent_id: r.get(3)?,
                    schema: serde_json::from_str(&schema_json).unwrap_or_default(),
                    files: serde_json::from_str(&files_json).unwrap_or_default(),
                    created_at: r.get(6)?,
                })
            },
        )
        .map_err(|_| CatalogError::NotFound(format!("snapshot {id}")))
    }

    pub fn set_branch_ref(&self, branch: &str, ident: &TableIdent, snapshot_id: i64) -> Result<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO branch_refs(branch, namespace, table_name, snapshot_id)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(branch, namespace, table_name) DO UPDATE SET snapshot_id = excluded.snapshot_id",
            params![branch, ident.namespace, ident.name, snapshot_id],
        )?;
        Ok(())
    }

    pub fn get_branch_ref(&self, branch: &str, ident: &TableIdent) -> Result<Option<i64>> {
        let conn = self.lock()?;
        let id = conn
            .query_row(
                "SELECT snapshot_id FROM branch_refs
                 WHERE branch = ?1 AND namespace = ?2 AND table_name = ?3",
                params![branch, ident.namespace, ident.name],
                |r| r.get(0),
            )
            .optional()?;
        Ok(id)
    }

    pub fn ensure_branch(&self, name: &str) -> Result<()> {
        let conn = self.lock()?;
        let exists: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM branches WHERE name = ?1",
            params![name],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(CatalogError::NotFound(format!("branch '{name}'")));
        }
        Ok(())
    }

    pub fn list_branches(&self) -> Result<Vec<BranchInfo>> {
        let current = self.current_branch()?;
        let conn = self.lock()?;
        let mut stmt =
            conn.prepare("SELECT name, parent, created_at FROM branches ORDER BY name")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (name, parent, created_at) = row?;
            out.push(BranchInfo {
                is_current: name == current,
                name,
                parent,
                created_at,
            });
        }
        Ok(out)
    }

    pub fn create_branch(&self, name: &str, from: &str) -> Result<BranchInfo> {
        if name == "main" {
            return Err(CatalogError::Message("cannot recreate main".into()));
        }
        if name.trim().is_empty() {
            return Err(CatalogError::Message("branch name required".into()));
        }
        self.ensure_branch(from)?;
        let now = now_rfc3339();
        {
            let conn = self.lock()?;
            conn.execute(
                "INSERT INTO branches(name, parent, created_at) VALUES (?1, ?2, ?3)",
                params![name, from, now],
            )
            .map_err(|err| match err {
                rusqlite::Error::SqliteFailure(e, _)
                    if e.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    CatalogError::Conflict(format!("branch '{name}' already exists"))
                }
                other => other.into(),
            })?;

            conn.execute(
                "INSERT INTO branch_refs(branch, namespace, table_name, snapshot_id)
                 SELECT ?1, namespace, table_name, snapshot_id FROM branch_refs WHERE branch = ?2",
                params![name, from],
            )?;
            conn.execute(
                "INSERT INTO branch_base_refs(branch, namespace, table_name, snapshot_id)
                 SELECT ?1, namespace, table_name, snapshot_id FROM branch_refs WHERE branch = ?2",
                params![name, from],
            )?;
        }
        Ok(BranchInfo {
            name: name.to_string(),
            parent: Some(from.to_string()),
            created_at: now,
            is_current: false,
        })
    }

    pub fn delete_branch(&self, name: &str) -> Result<()> {
        if name == "main" {
            return Err(CatalogError::Message("cannot delete main".into()));
        }
        self.ensure_branch(name)?;
        if self.current_branch()? == name {
            self.set_current_branch("main")?;
        }
        let conn = self.lock()?;
        conn.execute("DELETE FROM branch_base_refs WHERE branch = ?1", params![name])?;
        conn.execute("DELETE FROM branch_refs WHERE branch = ?1", params![name])?;
        conn.execute("DELETE FROM branches WHERE name = ?1", params![name])?;
        Ok(())
    }

    pub fn diff_branch(&self, branch: &str, base: &str) -> Result<Vec<BranchDiffEntry>> {
        self.ensure_branch(branch)?;
        self.ensure_branch(base)?;
        let conn = self.lock()?;
        let mut tables = std::collections::BTreeSet::new();
        {
            let mut stmt = conn.prepare(
                "SELECT namespace, table_name FROM branch_refs WHERE branch IN (?1, ?2)
                 UNION SELECT namespace, table_name FROM branch_base_refs WHERE branch = ?1",
            )?;
            let rows = stmt.query_map(params![branch, base], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for row in rows {
                tables.insert(row?);
            }
        }

        let mut out = Vec::new();
        for (namespace, table) in tables {
            let branch_snap: Option<i64> = conn
                .query_row(
                    "SELECT snapshot_id FROM branch_refs WHERE branch=?1 AND namespace=?2 AND table_name=?3",
                    params![branch, namespace, table],
                    |r| r.get(0),
                )
                .optional()?;
            let main_snap: Option<i64> = conn
                .query_row(
                    "SELECT snapshot_id FROM branch_refs WHERE branch=?1 AND namespace=?2 AND table_name=?3",
                    params![base, namespace, table],
                    |r| r.get(0),
                )
                .optional()?;
            let base_snap: Option<i64> = conn
                .query_row(
                    "SELECT snapshot_id FROM branch_base_refs WHERE branch=?1 AND namespace=?2 AND table_name=?3",
                    params![branch, namespace, table],
                    |r| r.get(0),
                )
                .optional()?;

            // Merge into `base` only cares about tables the branch changed.
            // Tables that exist only on base/main are not conflicts.
            let status = if branch_snap == main_snap {
                "unchanged"
            } else if branch_snap.is_none() {
                "base_only"
            } else if main_snap == base_snap {
                "advanced"
            } else if base_snap.is_some()
                && main_snap != base_snap
                && branch_snap != base_snap
                && branch_snap != main_snap
            {
                "conflict"
            } else if main_snap.is_none() {
                "advanced"
            } else {
                "diverged"
            };

            out.push(BranchDiffEntry {
                namespace,
                table,
                base_snapshot: base_snap,
                branch_snapshot: branch_snap,
                main_snapshot: main_snap,
                status: status.into(),
            });
        }
        Ok(out)
    }

    pub fn merge_branch(&self, source: &str, target: &str) -> Result<Vec<String>> {
        if source == target {
            return Err(CatalogError::Message("cannot merge a branch into itself".into()));
        }
        self.ensure_branch(source)?;
        self.ensure_branch(target)?;

        let diff = self.diff_branch(source, target)?;
        let conflicts: Vec<_> = diff
            .iter()
            .filter(|d| d.status == "conflict")
            .map(|d| format!("{}.{}", d.namespace, d.table))
            .collect();
        if !conflicts.is_empty() {
            return Err(CatalogError::Conflict(format!(
                "merge blocked; conflicting tables: {}",
                conflicts.join(", ")
            )));
        }

        let mut updated = Vec::new();
        for entry in diff {
            if entry.status != "advanced" {
                continue;
            }
            if let Some(snap) = entry.branch_snapshot {
                let ident = TableIdent::new(&entry.namespace, &entry.table);
                self.set_branch_ref(target, &ident, snap)?;
                // Ensure table registry row exists on target catalog
                let conn = self.lock()?;
                conn.execute(
                    "INSERT OR IGNORE INTO tables(namespace, name) VALUES (?1, ?2)",
                    params![ident.namespace, ident.name],
                )?;
                drop(conn);
                updated.push(ident.fqn());
            }
        }
        Ok(updated)
    }

    pub fn table_data_dir(&self, ident: &TableIdent) -> PathBuf {
        self.data_dir.join(&ident.namespace).join(&ident.name)
    }
}

fn now_rfc3339() -> String {
    // Stable without chrono dependency: UNIX seconds string is fine for ordering.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn test_catalog() -> (tempfile::TempDir, Catalog) {
        let dir = tempdir().unwrap();
        let cat = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        (dir, cat)
    }

    #[test]
    fn branch_is_zero_copy() {
        let (_dir, cat) = test_catalog();
        cat.create_namespace("analytics").unwrap();
        let ident = TableIdent::new("analytics", "events");
        let schema = vec![ColumnSchema {
            name: "id".into(),
            data_type: "BIGINT".into(),
        }];
        cat.create_table(&ident, schema, Some("main")).unwrap();
        let before = cat.load_table(&ident, "main").unwrap();
        cat.create_branch("feat/x", "main").unwrap();
        let on_feat = cat.load_table(&ident, "feat/x").unwrap();
        assert_eq!(before.snapshot_id, on_feat.snapshot_id);
        assert_eq!(before.files, on_feat.files);
    }

    #[test]
    fn merge_conflict_detected() {
        let (_dir, cat) = test_catalog();
        cat.create_namespace("analytics").unwrap();
        let ident = TableIdent::new("analytics", "events");
        let schema = vec![ColumnSchema {
            name: "id".into(),
            data_type: "BIGINT".into(),
        }];
        let t = cat.create_table(&ident, schema.clone(), Some("main")).unwrap();
        cat.create_branch("feat/x", "main").unwrap();

        let s1 = cat
            .commit_snapshot(&ident, t.snapshot_id, schema.clone(), vec!["a.parquet".into()])
            .unwrap();
        cat.set_branch_ref("main", &ident, s1.id).unwrap();

        let s2 = cat
            .commit_snapshot(&ident, t.snapshot_id, schema, vec!["b.parquet".into()])
            .unwrap();
        cat.set_branch_ref("feat/x", &ident, s2.id).unwrap();

        let err = cat.merge_branch("feat/x", "main").unwrap_err();
        assert!(matches!(err, CatalogError::Conflict(_)));
    }

    #[test]
    fn sql_select_and_branch_local_write() {
        let (_dir, cat) = test_catalog();
        cat.create_namespace("analytics").unwrap();
        cat.create_branch("feat/x", "main").unwrap();
        let created = cat
            .execute_sql(
                "CREATE TABLE analytics.events AS SELECT 1 AS event_id, 'a@x.com' AS email",
                Some("feat/x"),
            )
            .unwrap();
        assert_eq!(created.committed_tables.as_ref().unwrap()[0], "analytics.events");

        let rows = cat
            .execute_sql(
                "SELECT event_id, email FROM analytics.events",
                Some("feat/x"),
            )
            .unwrap();
        assert_eq!(rows.row_count, 1);
        assert_eq!(rows.columns, vec!["event_id", "email"]);

        // main should not see the table yet
        let main_tree = cat.tree("main").unwrap();
        let main_has = main_tree
            .namespaces
            .iter()
            .flat_map(|n| n.tables.iter())
            .any(|t| t.name == "events");
        assert!(!main_has);

        cat.merge_branch("feat/x", "main").unwrap();
        let after = cat
            .execute_sql("SELECT count(*) AS c FROM analytics.events", Some("main"))
            .unwrap();
        assert_eq!(after.row_count, 1);
    }
}
