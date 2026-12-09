use crate::context::ContextManifest;
use crate::error::{BroadswordError, Result};
use crate::project::CatalogSync;

pub fn context_sync_document(context: &ContextManifest, kind: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": kind,
        "domains": context.domains,
        "tables": context.tables,
        "metrics": context.metrics,
        "verified_queries": context.verified_queries
    })
}

pub fn push_context_sync(
    target: &CatalogSync,
    context: &ContextManifest,
    http_post: impl Fn(&str, &str, &str) -> Result<String>,
) -> Result<String> {
    let body = context_sync_document(context, &target.kind).to_string();
    let Some(url_env) = &target.url_env else {
        return Ok(body);
    };
    let url = std::env::var(url_env).map_err(|_| {
        BroadswordError::Message(format!("catalog sync url env {url_env} is not set"))
    })?;
    let token = target
        .token_env
        .as_ref()
        .and_then(|name| std::env::var(name).ok())
        .unwrap_or_default();
    http_post(&url, &token, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_document_includes_tables() {
        let context = ContextManifest {
            schema_version: 1,
            domains: Vec::new(),
            tables: vec![crate::context::TableContext {
                name: "analytics.example_events".into(),
                description: String::new(),
                columns: Vec::new(),
            }],
            relationships: Vec::new(),
            metrics: Vec::new(),
            verified_queries: Vec::new(),
        };
        let doc = context_sync_document(&context, "openmetadata");
        assert_eq!(doc["kind"], "openmetadata");
        assert_eq!(doc["tables"][0]["name"], "analytics.example_events");
    }
}
