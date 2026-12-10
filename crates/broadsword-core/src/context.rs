use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;

pub const CONTEXT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextManifest {
    pub schema_version: u32,
    #[serde(default)]
    pub domains: Vec<Domain>,
    #[serde(default)]
    pub tables: Vec<TableContext>,
    #[serde(default)]
    pub relationships: Vec<EntityRelationship>,
    #[serde(default)]
    pub metrics: Vec<Metric>,
    #[serde(default)]
    pub verified_queries: Vec<VerifiedQuery>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Domain {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TableContext {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub columns: Vec<ColumnContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColumnContext {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub pii: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityRelationship {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub join_keys: Vec<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metric {
    pub name: String,
    pub formula: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColumnContract {
    pub table: String,
    pub missing_declared: Vec<String>,
    pub undeclared: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VerifiedQuery {
    pub name: String,
    pub sql: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextChange {
    pub kind: String,
    pub subject: String,
    pub name: String,
    pub detail: String,
}

impl ContextManifest {
    pub fn pii_columns(&self) -> Vec<String> {
        let mut names = Vec::new();
        for table in &self.tables {
            for column in &table.columns {
                if column.pii {
                    names.push(column.name.clone());
                }
            }
        }
        names
    }

    /// Compare catalog columns with the columns declared for that table in context.yaml.
    /// Tables that are not in the catalog are skipped. Tables with no context entry are skipped.
    pub fn column_contracts(&self, actual: &[(String, Vec<String>)]) -> Vec<ColumnContract> {
        let mut out = Vec::new();
        for (table_name, columns) in actual {
            let Some(declared) = self
                .tables
                .iter()
                .find(|table| table.name.eq_ignore_ascii_case(table_name))
            else {
                continue;
            };
            let declared_names: Vec<String> = declared
                .columns
                .iter()
                .map(|column| column.name.to_lowercase())
                .collect();
            let actual_names: Vec<String> = columns.iter().map(|name| name.to_lowercase()).collect();
            let missing_declared: Vec<String> = declared
                .columns
                .iter()
                .filter(|column| !actual_names.iter().any(|name| name == &column.name.to_lowercase()))
                .map(|column| column.name.clone())
                .collect();
            let undeclared: Vec<String> = columns
                .iter()
                .filter(|name| !declared_names.iter().any(|declared| declared == &name.to_lowercase()))
                .cloned()
                .collect();
            out.push(ColumnContract {
                table: declared.name.clone(),
                missing_declared,
                undeclared,
            });
        }
        out
    }

    pub fn merge_from(&mut self, incoming: &ContextManifest) {
        for domain in &incoming.domains {
            if !self.domains.iter().any(|d| d.name == domain.name) {
                self.domains.push(domain.clone());
            }
        }
        for table in &incoming.tables {
            if let Some(existing) = self.tables.iter_mut().find(|t| t.name == table.name) {
                *existing = table.clone();
            } else {
                self.tables.push(table.clone());
            }
        }
        for metric in &incoming.metrics {
            if !self.metrics.iter().any(|m| m.name == metric.name) {
                self.metrics.push(metric.clone());
            }
        }
        for query in &incoming.verified_queries {
            if !self.verified_queries.iter().any(|q| q.name == query.name) {
                self.verified_queries.push(query.clone());
            }
        }
    }
}

pub fn context_changes(base_yaml: &str, head_yaml: &str) -> Result<Vec<ContextChange>> {
    Ok(diff_context(&parse_context(base_yaml)?, &parse_context(head_yaml)?))
}

pub fn remember_context_base(root: &Path, branch: &str) -> Result<()> {
    let yaml = fs::read_to_string(root.join("context.yaml")).unwrap_or_default();
    let mut bases = read_bases(root)?;
    bases.insert(branch.to_string(), serde_json::Value::String(yaml));
    write_bases(root, &bases)
}

pub fn load_context_base(root: &Path, branch: &str) -> Result<Option<String>> {
    let bases = read_bases(root)?;
    Ok(bases
        .get(branch)
        .and_then(serde_json::Value::as_str)
        .map(str::to_string))
}

pub fn forget_context_base(root: &Path, branch: &str) -> Result<()> {
    let mut bases = read_bases(root)?;
    if bases.remove(branch).is_none() {
        return Ok(());
    }
    write_bases(root, &bases)
}

fn parse_context(yaml: &str) -> Result<ContextManifest> {
    if yaml.trim().is_empty() {
        return Ok(empty_context());
    }
    Ok(serde_yaml::from_str(yaml)?)
}

fn empty_context() -> ContextManifest {
    ContextManifest {
        schema_version: CONTEXT_SCHEMA_VERSION,
        domains: Vec::new(),
        tables: Vec::new(),
        relationships: Vec::new(),
        metrics: Vec::new(),
        verified_queries: Vec::new(),
    }
}

fn diff_context(base: &ContextManifest, head: &ContextManifest) -> Vec<ContextChange> {
    let mut changes = Vec::new();
    for table in &head.tables {
        match base.tables.iter().find(|item| item.name == table.name) {
            None => {
                changes.push(change("added", "table", &table.name, &table.description));
                for column in &table.columns {
                    changes.push(change(
                        "added",
                        "column",
                        &format!("{}.{}", table.name, column.name),
                        if column.pii { "pii" } else { "" },
                    ));
                }
            }
            Some(previous) => {
                if previous.description != table.description {
                    changes.push(change("changed", "table", &table.name, &table.description));
                }
                for column in &table.columns {
                    match previous.columns.iter().find(|item| item.name == column.name) {
                        None => changes.push(change(
                            "added",
                            "column",
                            &format!("{}.{}", table.name, column.name),
                            if column.pii { "pii" } else { "" },
                        )),
                        Some(old) => {
                            if old.pii != column.pii {
                                changes.push(change(
                                    "changed",
                                    "pii",
                                    &format!("{}.{}", table.name, column.name),
                                    &format!("{} → {}", flag(old.pii), flag(column.pii)),
                                ));
                            }
                            if old.description != column.description {
                                changes.push(change(
                                    "changed",
                                    "column",
                                    &format!("{}.{}", table.name, column.name),
                                    &column.description,
                                ));
                            }
                        }
                    }
                }
                for column in &previous.columns {
                    if !table.columns.iter().any(|item| item.name == column.name) {
                        changes.push(change(
                            "removed",
                            "column",
                            &format!("{}.{}", table.name, column.name),
                            "",
                        ));
                    }
                }
            }
        }
    }
    for table in &base.tables {
        if !head.tables.iter().any(|item| item.name == table.name) {
            changes.push(change("removed", "table", &table.name, ""));
        }
    }
    for metric in &head.metrics {
        match base.metrics.iter().find(|item| item.name == metric.name) {
            None => changes.push(change("added", "metric", &metric.name, &metric.formula)),
            Some(previous) if previous.formula != metric.formula => {
                changes.push(change("changed", "metric", &metric.name, &metric.formula));
            }
            _ => {}
        }
    }
    for metric in &base.metrics {
        if !head.metrics.iter().any(|item| item.name == metric.name) {
            changes.push(change("removed", "metric", &metric.name, ""));
        }
    }
    for query in &head.verified_queries {
        match base.verified_queries.iter().find(|item| item.name == query.name) {
            None => changes.push(change("added", "verified query", &query.name, &query.description)),
            Some(previous) if previous.sql != query.sql => {
                changes.push(change("changed", "verified query", &query.name, "sql changed"));
            }
            _ => {}
        }
    }
    for query in &base.verified_queries {
        if !head.verified_queries.iter().any(|item| item.name == query.name) {
            changes.push(change("removed", "verified query", &query.name, ""));
        }
    }
    changes
}

fn change(kind: &str, subject: &str, name: &str, detail: &str) -> ContextChange {
    ContextChange {
        kind: kind.into(),
        subject: subject.into(),
        name: name.into(),
        detail: detail.into(),
    }
}

fn flag(pii: bool) -> &'static str {
    if pii { "true" } else { "false" }
}

fn bases_path(root: &Path) -> std::path::PathBuf {
    root.join(".broadsword").join("context-bases.json")
}

fn read_bases(root: &Path) -> Result<serde_json::Map<String, serde_json::Value>> {
    let path = bases_path(root);
    if !path.exists() {
        return Ok(serde_json::Map::new());
    }
    let raw = fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(serde_json::Map::new());
    }
    let value: serde_json::Value = serde_json::from_str(&raw)?;
    Ok(value.as_object().cloned().unwrap_or_default())
}

fn write_bases(root: &Path, bases: &serde_json::Map<String, serde_json::Value>) -> Result<()> {
    fs::create_dir_all(root.join(".broadsword"))?;
    fs::write(bases_path(root), serde_json::to_string_pretty(bases)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_contract_lists_missing_and_undeclared() {
        let context = ContextManifest {
            schema_version: 1,
            domains: Vec::new(),
            tables: vec![TableContext {
                name: "analytics.events".into(),
                description: String::new(),
                columns: vec![
                    ColumnContext {
                        name: "id".into(),
                        description: String::new(),
                        pii: false,
                    },
                    ColumnContext {
                        name: "email".into(),
                        description: String::new(),
                        pii: true,
                    },
                ],
            }],
            relationships: Vec::new(),
            metrics: Vec::new(),
            verified_queries: Vec::new(),
        };
        let report = context.column_contracts(&[("analytics.events".into(), vec!["id".into(), "note".into()])]);
        assert_eq!(report[0].missing_declared, vec!["email"]);
        assert_eq!(report[0].undeclared, vec!["note"]);
    }

    #[test]
    fn definition_diff_lists_tables_columns_pii_metrics_and_queries() {
        let base = r#"
schema_version: 1
tables:
  - name: analytics.events
    columns:
      - name: id
      - name: email
        pii: true
metrics:
  - name: event_count
    formula: count(*)
verified_queries:
  - name: count_events
    sql: select count(*) from analytics.events
"#;
        let head = r#"
schema_version: 1
tables:
  - name: analytics.events
    columns:
      - name: id
      - name: email
        pii: false
      - name: note
  - name: analytics.revenue
    columns:
      - name: amount
metrics:
  - name: event_count
    formula: count(distinct id)
verified_queries:
  - name: count_events
    sql: select count(*) as n from analytics.events
"#;
        let changes = context_changes(base, head).unwrap();
        let lines: Vec<String> = changes
            .iter()
            .map(|change| format!("{} {} {}", change.kind, change.subject, change.name))
            .collect();
        assert!(lines.contains(&"changed pii analytics.events.email".into()));
        assert!(lines.iter().any(|line| line == "added column analytics.events.note"));
        assert!(lines.contains(&"added table analytics.revenue".into()));
        assert!(lines.contains(&"changed metric event_count".into()));
        assert!(lines.contains(&"changed verified query count_events".into()));
        assert_eq!(
            changes.iter().find(|change| change.subject == "pii").unwrap().detail,
            "true → false"
        );
    }

    #[test]
    fn branch_create_remembers_the_context_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("context.yaml"), "schema_version: 1\n").unwrap();
        remember_context_base(dir.path(), "feat/mrr").unwrap();
        std::fs::write(dir.path().join("context.yaml"), "schema_version: 1\ntables: []\n").unwrap();
        let saved = load_context_base(dir.path(), "feat/mrr").unwrap().unwrap();
        assert_eq!(saved, "schema_version: 1\n");
        forget_context_base(dir.path(), "feat/mrr").unwrap();
        assert!(load_context_base(dir.path(), "feat/mrr").unwrap().is_none());
    }
}
