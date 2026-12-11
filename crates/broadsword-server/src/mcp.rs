use broadsword_catalog::{Catalog, QuerySession, TableIdent};
use broadsword_core::{ContextManifest, ProjectManifest};
use serde_json::{json, Value};

pub struct McpContext<'a> {
    pub catalog: &'a Catalog,
    pub context_yaml: &'a str,
    pub context: &'a ContextManifest,
    pub project: &'a ProjectManifest,
    pub session: &'a QuerySession,
    pub workspace_root: &'a std::path::Path,
}

pub fn handle_mcp(ctx: &McpContext<'_>, request: &Value) -> Value {
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    match method {
        "initialize" => ok(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": { "listChanged": false }, "resources": {} },
                "serverInfo": { "name": "broadsword", "version": "0.1.0" }
            }),
        ),
        "notifications/initialized" | "ping" => ok(id, json!({})),
        "tools/list" => ok(id, json!({ "tools": tool_defs() })),
        "tools/call" => match call_tool(ctx, request.get("params").unwrap_or(&Value::Null)) {
            Ok(result) => ok(id, result),
            Err(error) => err(id, -32000, &error),
        },
        "resources/list" => ok(
            id,
            json!({
                "resources": [
                    { "uri": "broadsword://context", "name": "context.yaml", "mimeType": "text/yaml" },
                    { "uri": "broadsword://project", "name": "project.yaml", "mimeType": "application/json" }
                ]
            }),
        ),
        "resources/read" => {
            let uri = request
                .pointer("/params/uri")
                .and_then(Value::as_str)
                .unwrap_or("");
            match uri {
                "broadsword://context" => ok(
                    id,
                    json!({
                        "contents": [{ "uri": uri, "mimeType": "text/yaml", "text": ctx.context_yaml }]
                    }),
                ),
                "broadsword://project" => ok(
                    id,
                    json!({
                        "contents": [{
                            "uri": uri,
                            "mimeType": "application/json",
                            "text": governance_public(ctx.project, ctx.context).to_string()
                        }]
                    }),
                ),
                _ => err(id, -32002, "unknown resource"),
            }
        }
        _ => err(id, -32601, "method not found"),
    }
}

pub fn governance_public(project: &ProjectManifest, context: &ContextManifest) -> Value {
    let agent = project.role("agent");
    json!({
        "mcp": {
            "http": "/mcp",
            "stdio": "broadsword mcp",
            "protocol": "2024-11-05"
        },
        "guards": {
            "agent_can_write_main": agent.map(|role| role.can_write_main).unwrap_or(false),
            "agent_masks_pii": agent.map(|role| role.mask_pii).unwrap_or(true),
            "pii_columns": context.pii_columns(),
            "timeout_secs": project.compute.query_timeout_secs,
            "max_bytes_scanned": project.compute.max_bytes_scanned
        },
        "routing": {
            "small_query_max_bytes": project.routing.small_query_max_bytes,
            "external_engine": project.routing.external_engine,
            "local_engine": "duckdb"
        },
        "auth": {
            "mode": project.auth.mode,
            "issuer": project.auth.issuer,
            "audience": project.auth.audience,
            "configured_tokens": project.auth.tokens.len(),
            "hmac": project.auth.hmac_secret_env.is_some()
        },
        "autopilot": {
            "enabled": project.autopilot.enabled,
            "interval_secs": project.autopilot.interval_secs
        },
        "policies": project.policies.len(),
        "catalog_sync": project.catalog_sync.iter().map(|item| item.kind.clone()).collect::<Vec<_>>(),
        "pipelines": project.pipelines.iter().map(|pipeline| json!({
            "name": pipeline.name,
            "branch": pipeline.branch,
            "steps": pipeline.steps.iter().map(|step| step.name.clone()).collect::<Vec<_>>()
        })).collect::<Vec<_>>()
    })
}

pub fn authorize(
    project: &ProjectManifest,
    bearer: Option<&str>,
    requested_role: &str,
) -> std::result::Result<String, String> {
    if project.auth.mode != "oidc" {
        return Ok(requested_role.to_string());
    }
    let token = bearer.ok_or_else(|| "oidc mode requires Authorization: Bearer".to_string())?;
    if let Some(env_name) = &project.auth.hmac_secret_env {
        let secret = std::env::var(env_name)
            .map_err(|_| format!("oidc hmac secret env {env_name} is not set"))?;
        let claims = broadsword_core::verify_hs256(token, &secret).map_err(|err| err.to_string())?;
        return claims
            .get("role")
            .cloned()
            .ok_or_else(|| "token is missing a role claim".to_string());
    }
    if project.auth.tokens.is_empty() {
        return Err(
            "oidc mode is configured without bearer tokens or an hmac secret, and this node does not call a remote issuer"
                .into(),
        );
    }
    project
        .auth
        .tokens
        .iter()
        .find(|entry| entry.token == token)
        .map(|entry| entry.role.clone())
        .ok_or_else(|| "bearer token is not recognized".into())
}

pub fn session_for_role(
    project: &ProjectManifest,
    context: &ContextManifest,
    role_name: &str,
) -> std::result::Result<QuerySession, String> {
    let role = project
        .role(role_name)
        .ok_or_else(|| format!("unknown role '{role_name}'"))?;
    let mut pii_columns = if role.mask_pii {
        context.pii_columns()
    } else {
        Vec::new()
    };
    let mut row_filters = Vec::new();
    for policy in &project.policies {
        if policy.role == role.name {
            row_filters.push((policy.table.clone(), policy.row_filter.clone()));
            pii_columns.extend(policy.mask_columns.clone());
        }
    }
    Ok(QuerySession {
        can_write_main: role.can_write_main,
        mask_pii: role.mask_pii || !pii_columns.is_empty(),
        pii_columns,
        max_bytes_scanned: project.compute.max_bytes_scanned,
        timeout_secs: project.compute.query_timeout_secs,
        small_query_max_bytes: project.routing.small_query_max_bytes,
        external_engine: project.routing.external_engine.clone(),
        external_engine_url: project.routing.external_engine_url.clone(),
        role_name: role.name.clone(),
        row_filters,
    })
}

fn call_tool(ctx: &McpContext<'_>, params: &Value) -> std::result::Result<Value, String> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or("tools/call requires name")?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let text = match name {
        "search_context" => {
            let query = args.get("query").and_then(Value::as_str).unwrap_or("");
            search_context(ctx, query)
        }
        "describe_table" => {
            let table = required_str(&args, "table")?;
            let ident = parse_table(table)?;
            let info = ctx
                .catalog
                .load_table(&ident, ctx.catalog.current_branch().unwrap_or_else(|_| "main".into()).as_str())
                .map_err(|err| err.to_string())?;
            serde_json::to_string_pretty(&info).unwrap_or_else(|_| "{}".into())
        }
        "sample_rows" => {
            let table = required_str(&args, "table")?;
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20).min(100);
            let ident = parse_table(table)?;
            let branch = args
                .get("branch")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| ctx.catalog.current_branch().unwrap_or_else(|_| "main".into()));
            let sql = format!(
                "SELECT * FROM {}.{} LIMIT {limit}",
                ident.namespace, ident.name
            );
            let response = ctx
                .catalog
                .execute_governed(&sql, Some(&branch), ctx.session)
                .map_err(|err| err.to_string())?;
            serde_json::to_string_pretty(&response).unwrap_or_else(|_| "{}".into())
        }
        "create_branch" => {
            let name = required_str(&args, "name")?;
            let from = args.get("from").and_then(Value::as_str).unwrap_or("main");
            broadsword_core::check_branch_name(name).map_err(|err| err.to_string())?;
            let info = ctx
                .catalog
                .create_branch(name, from)
                .map_err(|err| err.to_string())?;
            broadsword_core::append_branch_name(ctx.workspace_root, name)
                .map_err(|err| err.to_string())?;
            broadsword_core::remember_context_base(ctx.workspace_root, name)
                .map_err(|err| err.to_string())?;
            let mut value = serde_json::to_value(&info).unwrap_or_else(|_| json!({}));
            if let Value::Object(map) = &mut value {
                map.insert("recorded_in".into(), json!("branches.txt"));
            }
            serde_json::to_string(&value).unwrap_or_else(|_| "{}".into())
        }
        "switch_branch" => {
            let name = required_str(&args, "name")?;
            ctx.catalog
                .set_current_branch(name)
                .map_err(|err| err.to_string())?;
            format!("switched to {name}")
        }
        "query" => {
            let sql = required_str(&args, "sql")?;
            let branch = args.get("branch").and_then(Value::as_str);
            let response = ctx
                .catalog
                .execute_governed(sql, branch, ctx.session)
                .map_err(|err| err.to_string())?;
            serde_json::to_string_pretty(&response).unwrap_or_else(|_| "{}".into())
        }
        "diff_branch" => {
            let branch = required_str(&args, "branch")?;
            let base = args.get("base").and_then(Value::as_str).unwrap_or("main");
            let diff = ctx
                .catalog
                .diff_branch(branch, base)
                .map_err(|err| err.to_string())?;
            serde_json::to_string_pretty(&diff).unwrap_or_else(|_| "[]".into())
        }
        "pr_report" => {
            let branch = required_str(&args, "branch")?;
            let base = args.get("base").and_then(Value::as_str).unwrap_or("main");
            ctx.catalog
                .pr_report(branch, base)
                .map_err(|err| err.to_string())?
        }
        "run_pipeline" => {
            let name = required_str(&args, "name")?;
            run_pipeline(ctx, name)?
        }
        "ingest_file" => ingest_tool(ctx, &args)?,
        _ => return Err(format!("unknown tool {name}")),
    };
    Ok(json!({
        "content": [{ "type": "text", "text": text }],
        "isError": false
    }))
}

fn ingest_tool(ctx: &McpContext<'_>, args: &Value) -> std::result::Result<String, String> {
    let path = required_str(args, "path")?;
    let table = required_str(args, "table")?;
    let branch = args
        .get("branch")
        .and_then(Value::as_str)
        .unwrap_or("main");
    let requested = std::fs::canonicalize(path).map_err(|err| err.to_string())?;
    let root = ctx
        .workspace_root
        .canonicalize()
        .map_err(|err| err.to_string())?;
    if !requested.starts_with(&root) {
        return Err("ingest path must stay inside the workspace".into());
    }
    let ident = parse_table(table)?;
    let response = ctx
        .catalog
        .ingest_file(branch, &ident, &requested)
        .map_err(|err| err.to_string())?;
    let columns = response.columns.clone();
    let contracts = ctx
        .context
        .column_contracts(&[(ident.fqn(), columns.clone())]);
    Ok(serde_json::json!({
        "table": ident.fqn(),
        "branch": response.branch,
        "columns": columns,
        "column_contract": contracts
    })
    .to_string())
}

fn run_pipeline(ctx: &McpContext<'_>, name: &str) -> std::result::Result<String, String> {
    let pipeline = ctx
        .project
        .pipeline(name)
        .ok_or_else(|| format!("unknown pipeline '{name}'"))?;
    if let Some((program, args)) = broadsword_core::runner_command(&pipeline.runner) {
        let dir = pipeline
            .project_dir
            .as_deref()
            .map(std::path::Path::new)
            .unwrap_or_else(|| std::path::Path::new("."));
        let text = broadsword_core::run_tool(program, &args, dir).map_err(|err| err.to_string())?;
        return Ok(text);
    }
    let mut results = Vec::new();
    for step in &pipeline.steps {
        let response = ctx
            .catalog
            .execute_governed(&step.sql, Some(&pipeline.branch), ctx.session)
            .map_err(|err| format!("step {}: {err}", step.name))?;
        results.push(json!({
            "step": step.name,
            "row_count": response.row_count,
            "columns": response.columns
        }));
    }
    Ok(serde_json::to_string_pretty(&results).unwrap_or_else(|_| "[]".into()))
}

fn search_context(ctx: &McpContext<'_>, query: &str) -> String {
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    if needle.is_empty() || ctx.context_yaml.to_lowercase().contains(&needle) {
        hits.push("context.yaml".to_string());
    }
    for table in &ctx.context.tables {
        let blob = format!(
            "{} {} {}",
            table.name,
            table.description,
            table
                .columns
                .iter()
                .map(|column| format!("{} {}", column.name, column.description))
                .collect::<Vec<_>>()
                .join(" ")
        );
        if needle.is_empty() || blob.to_lowercase().contains(&needle) {
            hits.push(table.name.clone());
        }
    }
    for query_def in &ctx.context.verified_queries {
        if needle.is_empty()
            || query_def.name.to_lowercase().contains(&needle)
            || query_def.sql.to_lowercase().contains(&needle)
        {
            hits.push(format!("query:{}", query_def.name));
        }
    }
    hits.join("\n")
}

fn tool_defs() -> Value {
    json!([
        { "name": "search_context", "description": "Search context.yaml tables, columns, and verified SQL", "inputSchema": { "type": "object", "properties": { "query": { "type": "string" } } } },
        { "name": "describe_table", "description": "Load catalog schema and snapshot for namespace.table", "inputSchema": { "type": "object", "properties": { "table": { "type": "string" } }, "required": ["table"] } },
        { "name": "sample_rows", "description": "Sample rows on a branch with guardrails applied", "inputSchema": { "type": "object", "properties": { "table": { "type": "string" }, "branch": { "type": "string" }, "limit": { "type": "integer" } }, "required": ["table"] } },
        { "name": "create_branch", "description": "Create a zero-copy catalog branch and append its name to branches.txt", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "from": { "type": "string" } }, "required": ["name"] } },
        { "name": "switch_branch", "description": "Switch the catalog current branch", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" } }, "required": ["name"] } },
        { "name": "query", "description": "Run governed SQL on a branch", "inputSchema": { "type": "object", "properties": { "sql": { "type": "string" }, "branch": { "type": "string" } }, "required": ["sql"] } },
        { "name": "diff_branch", "description": "Snapshot diff of a branch against a base", "inputSchema": { "type": "object", "properties": { "branch": { "type": "string" }, "base": { "type": "string" } }, "required": ["branch"] } },
        { "name": "pr_report", "description": "Read-only markdown data PR report computed from the catalog", "inputSchema": { "type": "object", "properties": { "branch": { "type": "string" }, "base": { "type": "string" } }, "required": ["branch"] } },
        { "name": "run_pipeline", "description": "Run a named SQL pipeline from project.yaml", "inputSchema": { "type": "object", "properties": { "name": { "type": "string" } }, "required": ["name"] } },
        { "name": "ingest_file", "description": "Register a CSV or text file that already sits inside the workspace as a table", "inputSchema": { "type": "object", "properties": { "path": { "type": "string" }, "table": { "type": "string" }, "branch": { "type": "string" } }, "required": ["path", "table"] } }
    ])
}

fn required_str<'a>(args: &'a Value, key: &str) -> std::result::Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing {key}"))
}

fn parse_table(raw: &str) -> std::result::Result<TableIdent, String> {
    let (namespace, name) = raw
        .split_once('.')
        .ok_or_else(|| format!("expected namespace.table, got '{raw}'"))?;
    Ok(TableIdent::new(namespace, name))
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn err(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use broadsword_catalog::Catalog;
    use broadsword_core::{ContextManifest, ProjectManifest};

    #[test]
    fn tool_list_has_no_merge() {
        let text = tool_defs().to_string();
        assert!(!text.to_lowercase().contains("merge"));
        assert!(text.contains("pr_report"));
    }

    #[test]
    fn pr_report_tool_returns_the_catalog_markdown() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        catalog
            .execute_sql("CREATE TABLE analytics.events AS SELECT 1 AS id", Some("main"))
            .unwrap();
        catalog.create_branch("feat/x", "main").unwrap();
        let project: ProjectManifest = serde_yaml::from_str(&broadsword_core::project_template("demo")).unwrap();
        let context: ContextManifest = serde_yaml::from_str(&broadsword_core::context_template("demo")).unwrap();
        let session = session_for_role(&project, &context, "agent").unwrap();
        let ctx = McpContext {
            catalog: &catalog,
            context_yaml: "",
            context: &context,
            project: &project,
            session: &session,
            workspace_root: dir.path(),
        };
        let report = handle_mcp(
            &ctx,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "pr_report", "arguments": { "branch": "feat/x" } }
            }),
        );
        let text = report.pointer("/result/content/0/text").unwrap().as_str().unwrap();
        let cli = catalog.pr_report("feat/x", "main").unwrap();
        assert_eq!(text, cli);
        assert!(text.contains("# Data PR `feat/x`"));
    }

    #[test]
    fn create_branch_records_the_shared_name() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        let project: ProjectManifest = serde_yaml::from_str(&broadsword_core::project_template("demo")).unwrap();
        let context: ContextManifest = serde_yaml::from_str(&broadsword_core::context_template("demo")).unwrap();
        let session = session_for_role(&project, &context, "agent").unwrap();
        let ctx = McpContext {
            catalog: &catalog,
            context_yaml: "",
            context: &context,
            project: &project,
            session: &session,
            workspace_root: dir.path(),
        };
        let created = handle_mcp(
            &ctx,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "name": "create_branch",
                    "arguments": { "name": "feat/agent", "from": "main" }
                }
            }),
        );
        let text = created.pointer("/result/content/0/text").unwrap().as_str().unwrap();
        assert!(text.contains("branches.txt"));
        assert_eq!(
            broadsword_core::read_branch_names(dir.path()).unwrap(),
            vec!["main".to_string(), "feat/agent".to_string()]
        );
    }

    #[test]
    fn agent_query_tool_masks_pii_and_blocks_main_writes() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::open(dir.path().join("catalog.db"), dir.path().join("data")).unwrap();
        catalog.create_branch("feat/x", "main").unwrap();
        let project: ProjectManifest = serde_yaml::from_str(&broadsword_core::project_template("demo")).unwrap();
        let context: ContextManifest = serde_yaml::from_str(&broadsword_core::context_template("demo")).unwrap();
        let session = session_for_role(&project, &context, "agent").unwrap();
        let ctx = McpContext {
            catalog: &catalog,
            context_yaml: "email",
            context: &context,
            project: &project,
            session: &session,
            workspace_root: dir.path(),
        };
        let denied = handle_mcp(
            &ctx,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "name": "query",
                    "arguments": { "sql": "CREATE TABLE analytics.t AS SELECT 1 AS id", "branch": "main" }
                }
            }),
        );
        assert!(denied.pointer("/error/message").unwrap().as_str().unwrap().contains("cannot write"));

        handle_mcp(
            &ctx,
            &json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {
                    "name": "query",
                    "arguments": {
                        "sql": "CREATE TABLE analytics.events AS SELECT 1 AS event_id, 'a@x.com' AS email",
                        "branch": "feat/x"
                    }
                }
            }),
        );
        let sampled = handle_mcp(
            &ctx,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "sample_rows",
                    "arguments": { "table": "analytics.events", "branch": "feat/x" }
                }
            }),
        );
        let text = sampled.pointer("/result/content/0/text").unwrap().as_str().unwrap();
        assert!(text.contains("***"));
        assert!(!text.contains("a@x.com"));
    }
}
