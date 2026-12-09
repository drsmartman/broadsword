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

    /// Merge incoming context by table name. Incoming tables replace same-named ones.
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
