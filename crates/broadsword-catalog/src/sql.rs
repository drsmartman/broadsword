use std::cell::Cell;
use std::path::PathBuf;

use duckdb::Connection as DuckConnection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::catalog::Catalog;
use crate::error::{CatalogError, Result};
use crate::types::{ColumnSchema, TableIdent};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlRequest {
    pub sql: String,
    #[serde(default)]
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlResponse {
    pub branch: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub row_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub committed_tables: Option<Vec<String>>,
}

thread_local! {
    static STATEMENT_TIMEOUT_MS: Cell<Option<u64>> = const { Cell::new(None) };
}

pub(crate) fn with_statement_timeout<T>(timeout_ms: Option<u64>, f: impl FnOnce() -> T) -> T {
    STATEMENT_TIMEOUT_MS.with(|slot| {
        let previous = slot.get();
        slot.set(timeout_ms);
        let value = f();
        slot.set(previous);
        value
    })
}

impl Catalog {
    pub fn execute_sql(&self, sql: &str, branch: Option<&str>) -> Result<SqlResponse> {
        let branch = branch
            .map(str::to_string)
            .unwrap_or_else(|| self.current_branch().unwrap_or_else(|_| "main".into()));
        self.ensure_branch(&branch)?;

        let trimmed = sql.trim();
        if trimmed.is_empty() {
            return Err(CatalogError::Message("sql must not be empty".into()));
        }

        let upper = trimmed.to_uppercase();
        if upper.starts_with("CREATE TABLE") {
            return self.sql_create_table(trimmed, &branch);
        }
        if upper.starts_with("INSERT ") {
            return self.sql_insert(trimmed, &branch);
        }
        if upper.starts_with("SELECT") || upper.starts_with("WITH") || upper.starts_with("SHOW") {
            return self.sql_select(trimmed, &branch);
        }

        Err(CatalogError::Message(
            "supported SQL: SELECT/WITH, CREATE TABLE ... AS SELECT, INSERT INTO ... SELECT/VALUES"
                .into(),
        ))
    }

    fn open_duckdb_with_branch(&self, branch: &str) -> Result<DuckConnection> {
        let duck = DuckConnection::open_in_memory()?;
        if let Some(ms) = STATEMENT_TIMEOUT_MS.with(|slot| slot.get()) {
            let _ = duck.execute(&format!("SET statement_timeout='{ms}ms'"), []);
        }
        let tree = self.tree(branch)?;
        for ns in &tree.namespaces {
            duck.execute(
                &format!("CREATE SCHEMA IF NOT EXISTS \"{}\"", escape_ident(&ns.name)),
                [],
            )?;
            for table in &ns.tables {
                let fqn = format!(
                    "\"{}\".\"{}\"",
                    escape_ident(&table.namespace),
                    escape_ident(&table.name)
                );
                if table.files.is_empty() {
                    let cols = table
                        .schema
                        .iter()
                        .map(|c| format!("\"{}\" {}", escape_ident(&c.name), map_type(&c.data_type)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    duck.execute(&format!("CREATE TABLE {fqn} ({cols})"), [])?;
                } else {
                    let paths = table
                        .files
                        .iter()
                        .map(|f| format!("'{}'", f.replace('\'', "''")))
                        .collect::<Vec<_>>()
                        .join(", ");
                    duck.execute(
                        &format!(
                            "CREATE VIEW {fqn} AS SELECT * FROM read_parquet([{paths}], union_by_name = true)"
                        ),
                        [],
                    )?;
                }
            }
        }
        Ok(duck)
    }

    fn sql_select(&self, sql: &str, branch: &str) -> Result<SqlResponse> {
        let duck = self.open_duckdb_with_branch(branch)?;
        let mut stmt = duck.prepare(sql)?;
        let mut out_rows = Vec::new();
        {
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let col_count = row.as_ref().column_count();
                let mut values = Vec::with_capacity(col_count);
                for idx in 0..col_count {
                    values.push(duck_value_to_json(row, idx)?);
                }
                out_rows.push(values);
            }
        }
        let columns = stmt.column_names();
        let row_count = out_rows.len();
        Ok(SqlResponse {
            branch: branch.to_string(),
            columns,
            rows: out_rows,
            row_count,
            committed_tables: None,
        })
    }

    fn sql_create_table(&self, sql: &str, branch: &str) -> Result<SqlResponse> {
        // CREATE TABLE ns.name AS SELECT ...
        let (ident, select_sql) = parse_create_table_as(sql)?;
        if !self.list_namespaces()?.iter().any(|n| n == &ident.namespace) {
            self.create_namespace(&ident.namespace)?;
        }

        let duck = self.open_duckdb_with_branch(branch)?;
        let out_dir = self.table_data_dir(&ident);
        std::fs::create_dir_all(&out_dir)?;
        let file = out_dir.join(format!("{}.parquet", Uuid::new_v4()));
        let file_str = file.to_string_lossy().replace('\'', "''");
        duck.execute(
            &format!("COPY ({select_sql}) TO '{file_str}' (FORMAT PARQUET)"),
            [],
        )?;

        let schema = infer_schema_from_parquet(&duck, &file)?;
        let parent = self.get_branch_ref(branch, &ident)?;
        let exists = self
            .list_tables(&ident.namespace)?
            .iter()
            .any(|t| t == &ident.name);
        if !exists {
            // Register table metadata without an empty intermediate snapshot.
            {
                let conn = self
                    .lock()
                    .map_err(|_| CatalogError::Message("catalog lock poisoned".into()))?;
                conn.execute(
                    "INSERT INTO tables(namespace, name) VALUES (?1, ?2)",
                    rusqlite::params![ident.namespace, ident.name],
                )?;
            }
        }
        let snapshot = self.commit_snapshot(
            &ident,
            parent,
            schema.clone(),
            vec![file.to_string_lossy().to_string()],
        )?;
        self.set_branch_ref(branch, &ident, snapshot.id)?;

        Ok(SqlResponse {
            branch: branch.to_string(),
            columns: schema.iter().map(|c| c.name.clone()).collect(),
            rows: vec![],
            row_count: 0,
            committed_tables: Some(vec![ident.fqn()]),
        })
    }

    fn sql_insert(&self, sql: &str, branch: &str) -> Result<SqlResponse> {
        let ident = parse_insert_target(sql)?;
        let table = self.load_table(&ident, branch)?;
        let duck = self.open_duckdb_with_branch(branch)?;

        // Materialize current + insert into temp table, then rewrite parquet.
        let fqn = format!(
            "\"{}\".\"{}\"",
            escape_ident(&ident.namespace),
            escape_ident(&ident.name)
        );
        duck.execute(&format!("CREATE TABLE __bs_stage AS SELECT * FROM {fqn}"), [])?;
        // Rewrite INSERT target to __bs_stage
        let rewritten = replace_insert_target(sql, "__bs_stage")?;
        duck.execute(&rewritten, [])?;

        let out_dir = self.table_data_dir(&ident);
        std::fs::create_dir_all(&out_dir)?;
        let file = out_dir.join(format!("{}.parquet", Uuid::new_v4()));
        let file_str = file.to_string_lossy().replace('\'', "''");
        duck.execute(
            &format!("COPY (SELECT * FROM __bs_stage) TO '{file_str}' (FORMAT PARQUET)"),
            [],
        )?;

        let snapshot = self.commit_snapshot(
            &ident,
            table.snapshot_id,
            table.schema.clone(),
            vec![file.to_string_lossy().to_string()],
        )?;
        self.set_branch_ref(branch, &ident, snapshot.id)?;

        // Return count
        let count: i64 = duck.query_row("SELECT count(*) FROM __bs_stage", [], |r| r.get(0))?;
        Ok(SqlResponse {
            branch: branch.to_string(),
            columns: vec!["row_count".into()],
            rows: vec![vec![Value::from(count as u64)]],
            row_count: 1,
            committed_tables: Some(vec![ident.fqn()]),
        })
    }
}

fn escape_ident(value: &str) -> String {
    value.replace('"', "\"\"")
}

fn map_type(data_type: &str) -> &str {
    match data_type.to_uppercase().as_str() {
        "INT" | "INTEGER" | "BIGINT" | "LONG" => "BIGINT",
        "DOUBLE" | "FLOAT" | "REAL" => "DOUBLE",
        "BOOLEAN" | "BOOL" => "BOOLEAN",
        "DATE" => "DATE",
        "TIMESTAMP" => "TIMESTAMP",
        _ => "VARCHAR",
    }
}

fn duck_value_to_json(row: &duckdb::Row<'_>, idx: usize) -> duckdb::Result<Value> {
    use duckdb::types::ValueRef;
    Ok(match row.get_ref(idx)? {
        ValueRef::Null => Value::Null,
        ValueRef::Boolean(v) => Value::Bool(v),
        ValueRef::TinyInt(v) => Value::from(v),
        ValueRef::SmallInt(v) => Value::from(v),
        ValueRef::Int(v) => Value::from(v),
        ValueRef::BigInt(v) => Value::from(v),
        ValueRef::HugeInt(v) => Value::String(v.to_string()),
        ValueRef::UTinyInt(v) => Value::from(v),
        ValueRef::USmallInt(v) => Value::from(v),
        ValueRef::UInt(v) => Value::from(v),
        ValueRef::UBigInt(v) => Value::from(v),
        ValueRef::Float(v) => Value::from(v as f64),
        ValueRef::Double(v) => Value::from(v),
        ValueRef::Text(v) => Value::String(String::from_utf8_lossy(v).to_string()),
        ValueRef::Decimal(value) => Value::String(value.to_string()),
        other => Value::String(format!("{other:?}")),
    })
}

fn parse_create_table_as(sql: &str) -> Result<(TableIdent, String)> {
    let upper = sql.to_uppercase();
    let as_idx = upper
        .find(" AS ")
        .ok_or_else(|| CatalogError::Message("CREATE TABLE requires AS SELECT".into()))?;
    let head = sql[..as_idx].trim();
    let select_sql = sql[as_idx + 4..].trim().trim_end_matches(';').to_string();
    let parts: Vec<_> = head.split_whitespace().collect();
    // CREATE TABLE [IF NOT EXISTS] name
    let name_part = parts
        .iter()
        .skip_while(|p| {
            let u = p.to_uppercase();
            u == "CREATE" || u == "TABLE" || u == "IF" || u == "NOT" || u == "EXISTS"
        })
        .next()
        .ok_or_else(|| CatalogError::Message("missing table name in CREATE TABLE".into()))?;
    parse_fqn(name_part).map(|ident| (ident, select_sql))
}

fn parse_insert_target(sql: &str) -> Result<TableIdent> {
    let upper = sql.to_uppercase();
    let into_idx = upper
        .find("INTO ")
        .ok_or_else(|| CatalogError::Message("INSERT requires INTO".into()))?;
    let after = sql[into_idx + 5..].trim();
    let name = after
        .split_whitespace()
        .next()
        .ok_or_else(|| CatalogError::Message("missing INSERT target".into()))?;
    let name = name.trim_matches(|c| c == '(' || c == ')');
    parse_fqn(name)
}

fn replace_insert_target(sql: &str, new_target: &str) -> Result<String> {
    let upper = sql.to_uppercase();
    let into_idx = upper
        .find("INTO ")
        .ok_or_else(|| CatalogError::Message("INSERT requires INTO".into()))?;
    let after = &sql[into_idx + 5..];
    let name = after
        .split_whitespace()
        .next()
        .ok_or_else(|| CatalogError::Message("missing INSERT target".into()))?;
    let start = into_idx + 5 + (after.len() - after.trim_start().len());
    let end = start + name.len();
    let mut out = sql.to_string();
    out.replace_range(start..end, new_target);
    Ok(out)
}

fn parse_fqn(raw: &str) -> Result<TableIdent> {
    let cleaned = raw.trim().trim_matches('"');
    let (ns, name) = cleaned
        .split_once('.')
        .ok_or_else(|| CatalogError::Message(format!("expected namespace.table, got '{raw}'")))?;
    Ok(TableIdent::new(ns.trim_matches('"'), name.trim_matches('"')))
}

fn infer_schema_from_parquet(duck: &DuckConnection, file: &PathBuf) -> Result<Vec<ColumnSchema>> {
    let path = file.to_string_lossy().replace('\'', "''");
    let mut stmt = duck.prepare(&format!(
        "DESCRIBE SELECT * FROM read_parquet('{path}')"
    ))?;
    let rows = stmt.query_map([], |row| {
        Ok(ColumnSchema {
            name: row.get::<_, String>(0)?,
            data_type: row.get::<_, String>(1)?,
        })
    })?;
    let mut schema = Vec::new();
    for row in rows {
        schema.push(row?);
    }
    if schema.is_empty() {
        return Err(CatalogError::Message(
            "unable to infer schema from written parquet".into(),
        ));
    }
    Ok(schema)
}

