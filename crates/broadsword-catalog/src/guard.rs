use std::collections::HashSet;

use serde_json::Value;

use crate::catalog::Catalog;
use crate::error::{CatalogError, Result};
use crate::sql::{with_statement_timeout, SqlResponse};

#[derive(Debug, Clone)]
pub struct QuerySession {
    pub can_write_main: bool,
    pub mask_pii: bool,
    pub pii_columns: Vec<String>,
    pub max_bytes_scanned: u64,
    pub timeout_secs: u64,
    pub small_query_max_bytes: u64,
    pub external_engine: Option<String>,
}

impl QuerySession {
    pub fn engineer() -> Self {
        Self {
            can_write_main: true,
            mask_pii: false,
            pii_columns: Vec::new(),
            max_bytes_scanned: 50 * 1024 * 1024 * 1024,
            timeout_secs: 60,
            small_query_max_bytes: 50 * 1024 * 1024 * 1024,
            external_engine: None,
        }
    }
}

pub fn is_write_sql(sql: &str) -> bool {
    let trimmed = sql.trim().trim_start_matches(';').trim();
    let head = trimmed
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_start_matches('(')
        .to_uppercase();
    matches!(
        head.as_str(),
        "INSERT"
            | "UPDATE"
            | "DELETE"
            | "CREATE"
            | "DROP"
            | "ALTER"
            | "COPY"
            | "MERGE"
            | "TRUNCATE"
            | "REPLACE"
    )
}

impl Catalog {
    pub fn execute_governed(
        &self,
        sql: &str,
        branch: Option<&str>,
        session: &QuerySession,
    ) -> Result<SqlResponse> {
        let branch_name = match branch {
            Some(name) => name.to_string(),
            None => self.current_branch().unwrap_or_else(|_| "main".into()),
        };
        self.ensure_branch(&branch_name)?;

        if is_write_sql(sql) && branch_name == "main" && !session.can_write_main {
            return Err(CatalogError::Message(
                "role cannot write, alter, or drop tables on main".into(),
            ));
        }

        let bytes = self.referenced_bytes(sql, &branch_name)?;
        if bytes > session.max_bytes_scanned {
            return Err(CatalogError::Message(format!(
                "query would scan {bytes} bytes, over the limit of {}",
                session.max_bytes_scanned
            )));
        }
        if bytes > session.small_query_max_bytes {
            return match &session.external_engine {
                Some(engine) => Err(CatalogError::Message(format!(
                    "query of {bytes} bytes is routed to external engine '{engine}', which is not connected on this node"
                ))),
                None => Err(CatalogError::Message(format!(
                    "query of {bytes} bytes exceeds the local DuckDB route limit and no external engine is configured"
                ))),
            };
        }

        let timeout_ms = if session.timeout_secs == 0 {
            None
        } else {
            Some(session.timeout_secs.saturating_mul(1000))
        };
        let mut response =
            with_statement_timeout(timeout_ms, || self.execute_sql(sql, Some(&branch_name)))?;
        if session.mask_pii && !is_write_sql(sql) {
            mask_pii(&mut response, &session.pii_columns);
        }
        Ok(response)
    }

    fn referenced_bytes(&self, sql: &str, branch: &str) -> Result<u64> {
        let tree = self.tree(branch)?;
        let haystack = sql.to_lowercase();
        let mut total = 0u64;
        for namespace in &tree.namespaces {
            for table in &namespace.tables {
                let fqn = format!("{}.{}", namespace.name, table.name).to_lowercase();
                if !haystack.contains(&fqn) && !haystack.contains(&table.name.to_lowercase()) {
                    continue;
                }
                for file in &table.files {
                    total += std::fs::metadata(file).map(|meta| meta.len()).unwrap_or(0);
                }
            }
        }
        Ok(total)
    }
}

fn mask_pii(response: &mut SqlResponse, columns: &[String]) {
    let pii: HashSet<String> = columns.iter().map(|name| name.to_lowercase()).collect();
    let masked: Vec<bool> = response
        .columns
        .iter()
        .map(|column| pii.contains(&column.to_lowercase()))
        .collect();
    for row in &mut response.rows {
        for (index, cell) in row.iter_mut().enumerate() {
            if masked.get(index).copied().unwrap_or(false) && !cell.is_null() {
                *cell = Value::String("***".into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TableIdent;

    fn catalog() -> (tempfile::TempDir, Catalog) {
        let dir = tempfile::tempdir().unwrap();
        let cat = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        (dir, cat)
    }

    #[test]
    fn agent_cannot_write_main() {
        let (_dir, cat) = catalog();
        let session = QuerySession {
            can_write_main: false,
            mask_pii: true,
            pii_columns: vec!["email".into()],
            ..QuerySession::engineer()
        };
        let err = cat
            .execute_governed(
                "CREATE TABLE analytics.events AS SELECT 1 AS id, 'a@x.com' AS email",
                Some("main"),
                &session,
            )
            .unwrap_err();
        assert!(err.to_string().contains("cannot write"));
    }

    #[test]
    fn agent_can_write_feature_and_pii_is_masked() {
        let (_dir, cat) = catalog();
        cat.create_branch("feat/x", "main").unwrap();
        let session = QuerySession {
            can_write_main: false,
            mask_pii: true,
            pii_columns: vec!["email".into()],
            ..QuerySession::engineer()
        };
        cat.execute_governed(
            "CREATE TABLE analytics.events AS SELECT 1 AS id, 'a@x.com' AS email",
            Some("feat/x"),
            &session,
        )
        .unwrap();
        let rows = cat
            .execute_governed(
                "SELECT id, email FROM analytics.events",
                Some("feat/x"),
                &session,
            )
            .unwrap();
        assert_eq!(rows.rows[0][1], Value::String("***".into()));
    }

    #[test]
    fn write_classifier_treats_select_as_read() {
        assert!(!is_write_sql("SELECT * FROM analytics.events"));
        assert!(is_write_sql("  insert into analytics.events values (1)"));
        assert!(is_write_sql("CREATE TABLE analytics.t AS SELECT 1"));
    }

    #[test]
    fn tiny_route_limit_rejects_a_real_file() {
        let (_dir, cat) = catalog();
        cat.create_branch("feat/x", "main").unwrap();
        cat.execute_sql(
            "CREATE TABLE analytics.events AS SELECT 1 AS id",
            Some("feat/x"),
        )
        .unwrap();
        let ident = TableIdent::new("analytics", "events");
        let table = cat.load_table(&ident, "feat/x").unwrap();
        assert!(!table.files.is_empty());
        let session = QuerySession {
            small_query_max_bytes: 0,
            external_engine: Some("trino".into()),
            ..QuerySession::engineer()
        };
        let err = cat
            .execute_governed("SELECT * FROM analytics.events", Some("feat/x"), &session)
            .unwrap_err();
        assert!(err.to_string().contains("trino"));
    }
}
