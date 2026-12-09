use serde::{Deserialize, Serialize};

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
}
