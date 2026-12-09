use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use broadsword_catalog::{
    BranchInfo, Catalog, CatalogError, CatalogTree, ColumnSchema, SqlRequest, SqlResponse,
    TableIdent, TableInfo,
};
use broadsword_core::{
    append_branch_name, check_branch_name, context_changes, forget_context_base, load_context_base,
    read_branch_names, remember_context_base, remove_branch_name, validate_workspace, ContextChange,
    ContextManifest, ProjectManifest, Workspace,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;

mod mcp;

pub use mcp::{authorize, governance_public, handle_mcp, session_for_role, McpContext};

#[derive(Clone)]
pub struct AppState {
    pub workspace: Workspace,
    pub catalog: Arc<Catalog>,
    pub started_at: Instant,
    pub studio_dir: PathBuf,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    uptime_ms: u128,
}

#[derive(Serialize)]
struct WorkspaceResponse {
    name: String,
    root: String,
    project_schema_version: Option<u32>,
    context_schema_version: Option<u32>,
    storage_kinds: Vec<String>,
    project_yaml: String,
    context_yaml: String,
    healthy: bool,
    current_branch: String,
}

#[derive(Deserialize)]
struct BranchQuery {
    branch: Option<String>,
}

#[derive(Deserialize)]
struct CreateBranchRequest {
    name: String,
    #[serde(default = "default_from_branch")]
    from: String,
}

fn default_from_branch() -> String {
    "main".into()
}

#[derive(Deserialize)]
struct MergeBranchRequest {
    #[serde(default = "default_from_branch")]
    into: String,
}

#[derive(Deserialize)]
struct CreateNamespaceRequest {
    namespace: Vec<String>,
    #[serde(default)]
    properties: serde_json::Value,
}

#[derive(Deserialize)]
struct CreateTableRequest {
    name: String,
    schema: Vec<ColumnSchema>,
    #[serde(default)]
    branch: Option<String>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

pub async fn serve(workspace: Workspace, bind: SocketAddr, studio_dir: PathBuf) -> anyhow::Result<()> {
    let db_path = workspace.state_dir().join("catalog.db");
    let data_dir = workspace.root().join("data");
    let catalog = Catalog::open(&db_path, &data_dir)?;
    seed_demo_if_empty(&catalog)?;

    let state = AppState {
        workspace,
        catalog: Arc::new(catalog),
        started_at: Instant::now(),
        studio_dir: studio_dir.clone(),
    };
    spawn_autopilot(&state);

    let api = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/v1/workspace", get(workspace_handler))
        .route("/api/v1/validate", get(validate_handler))
        .route("/api/v1/branches", get(list_branches).post(create_branch))
        .route("/api/v1/branches/current", get(get_current_branch).post(switch_branch))
        .route(
            "/api/v1/branches/{name}",
            axum::routing::delete(delete_branch),
        )
        .route("/api/v1/branches/{name}/diff", get(diff_branch))
        .route("/api/v1/branches/{name}/context-diff", get(context_diff_handler))
        .route("/api/v1/branches/{name}/pr-report", get(pr_report_handler))
        .route("/api/v1/branches/{name}/merge", post(merge_branch))
        .route("/api/v1/catalog/tree", get(catalog_tree))
        .route("/api/v1/sql", post(run_sql))
        .route("/api/v1/sql/stream", post(sql_stream))
        .route("/api/v1/notebook", get(notebook_status))
        .route("/mcp", post(mcp_http))
        .route("/api/v1/governance", get(governance_handler))
        .route("/api/v1/branches/{name}/data-diff", get(data_diff_handler))
        .route("/api/v1/pipelines/{name}/run", post(run_pipeline_handler))
        .route("/api/v1/ingest", post(ingest_handler))
        .route("/api/v1/schema-check", get(schema_check_handler))
        .route("/api/v1/maintenance/expire", post(expire_handler))
        .route("/api/v1/maintenance/compact", post(compact_handler))
        .route("/catalog/v1/config", get(iceberg_config))
        .route(
            "/catalog/v1/namespaces",
            get(iceberg_list_namespaces).post(iceberg_create_namespace),
        )
        .route(
            "/catalog/v1/namespaces/{namespace}",
            get(iceberg_load_namespace),
        )
        .route(
            "/catalog/v1/namespaces/{namespace}/tables",
            get(iceberg_list_tables).post(iceberg_create_table),
        )
        .route(
            "/catalog/v1/namespaces/{namespace}/tables/{table}",
            get(iceberg_load_table),
        )
        .with_state(state.clone());

    let mut app = api.layer(CorsLayer::permissive());

    if studio_dir.join("index.html").exists() {
        let index = studio_dir.join("index.html");
        let assets = ServeDir::new(studio_dir.join("assets"));
        app = app
            .nest_service("/assets", assets)
            .fallback_service(ServeFile::new(index));
        info!("serving Studio from {}", studio_dir.display());
    } else {
        app = app.fallback(get(studio_placeholder));
        info!(
            "Studio build not found at {} — serving placeholder",
            studio_dir.display()
        );
    }

    info!("Broadsword listening on http://{bind}");
    let listener = tokio::net::TcpListener::bind(bind).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn seed_demo_if_empty(catalog: &Catalog) -> anyhow::Result<()> {
    if catalog.list_namespaces()?.is_empty() {
        catalog.create_namespace("analytics")?;
        catalog.create_table(
            &TableIdent::new("analytics", "example_events"),
            vec![
                ColumnSchema {
                    name: "event_id".into(),
                    data_type: "BIGINT".into(),
                },
                ColumnSchema {
                    name: "email".into(),
                    data_type: "VARCHAR".into(),
                },
            ],
            Some("main"),
        )?;
        let _ = catalog.execute_sql(
            "INSERT INTO analytics.example_events VALUES (1, 'ada@example.com'), (2, 'grace@example.com')",
            Some("main"),
        );
    }
    Ok(())
}

fn map_err(err: CatalogError) -> Response {
    let status = match &err {
        CatalogError::NotFound(_) => StatusCode::NOT_FOUND,
        CatalogError::Conflict(_) => StatusCode::CONFLICT,
        _ => StatusCode::BAD_REQUEST,
    };
    (status, Json(ErrorBody { error: err.to_string() })).into_response()
}

fn branch_from(headers: &HeaderMap, query: Option<&str>, body: Option<&str>) -> String {
    headers
        .get("x-broadsword-branch")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| query.map(str::to_string))
        .or_else(|| body.map(str::to_string))
        .unwrap_or_else(|| "main".into())
}

async fn healthz(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        uptime_ms: state.started_at.elapsed().as_millis(),
    })
}

async fn workspace_handler(State(state): State<AppState>) -> impl IntoResponse {
    let report = validate_workspace(&state.workspace);
    let project_yaml = state.workspace.read_project_yaml().unwrap_or_default();
    let context_yaml = state.workspace.read_context_yaml().unwrap_or_default();
    let current_branch = state.catalog.current_branch().unwrap_or_else(|_| "main".into());

    let (name, project_schema_version, storage_kinds) = if let Some(project) = &report.project {
        (
            project.name.clone(),
            Some(project.schema_version),
            project
                .storage_kinds()
                .into_iter()
                .map(str::to_string)
                .collect(),
        )
    } else {
        (
            state
                .workspace
                .root()
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".into()),
            None,
            Vec::new(),
        )
    };

    Json(WorkspaceResponse {
        name,
        root: state.workspace.root().display().to_string(),
        project_schema_version,
        context_schema_version: report.context.as_ref().map(|c| c.schema_version),
        storage_kinds,
        project_yaml,
        context_yaml,
        healthy: report.ok,
        current_branch,
    })
}

async fn validate_handler(State(state): State<AppState>) -> impl IntoResponse {
    let mut report = validate_workspace(&state.workspace);
    if let Some(context) = &report.context {
        let branch = state.catalog.current_branch().unwrap_or_else(|_| "main".into());
        if let Ok(tree) = state.catalog.tree(&branch) {
            let actual = table_columns(&tree);
            for contract in context.column_contracts(&actual) {
                if contract.missing_declared.is_empty() && contract.undeclared.is_empty() {
                    continue;
                }
                report.issues.push(broadsword_core::ValidationIssue {
                    path: format!("catalog.{}", contract.table),
                    message: format!(
                        "missing declared columns: {}; undeclared columns: {}",
                        join_or_none(&contract.missing_declared),
                        join_or_none(&contract.undeclared)
                    ),
                });
                report.ok = false;
            }
        }
    }
    Json(report)
}

async fn schema_check_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<BranchQuery>,
) -> Result<Json<Vec<broadsword_core::ColumnContract>>, Response> {
    let report = validate_workspace(&state.workspace);
    let context = report
        .context
        .ok_or_else(|| bad_request("context.yaml is invalid"))?;
    let branch = branch_from(&headers, query.branch.as_deref(), None);
    let tree = state.catalog.tree(&branch).map_err(map_err)?;
    Ok(Json(context.column_contracts(&table_columns(&tree))))
}

fn table_columns(tree: &CatalogTree) -> Vec<(String, Vec<String>)> {
    tree.namespaces
        .iter()
        .flat_map(|namespace| {
            namespace.tables.iter().map(|table| {
                (
                    format!("{}.{}", table.namespace, table.name),
                    table.schema.iter().map(|column| column.name.clone()).collect(),
                )
            })
        })
        .collect()
}

fn join_or_none(names: &[String]) -> String {
    if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    }
}

async fn list_branches(State(state): State<AppState>) -> Result<Json<Vec<ListedBranch>>, Response> {
    let catalog = state.catalog.list_branches().map_err(map_err)?;
    let recorded =
        read_branch_names(state.workspace.root()).map_err(|err| bad_request(err.to_string()))?;
    Ok(Json(combine_branches(&catalog, &recorded)))
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct ListedBranch {
    name: String,
    parent: Option<String>,
    created_at: String,
    is_current: bool,
    recorded: bool,
    local: bool,
}

fn combine_branches(catalog: &[BranchInfo], recorded: &[String]) -> Vec<ListedBranch> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for name in recorded {
        if !seen.insert(name.clone()) {
            continue;
        }
        if let Some(info) = catalog.iter().find(|branch| &branch.name == name) {
            out.push(ListedBranch {
                name: info.name.clone(),
                parent: info.parent.clone(),
                created_at: info.created_at.clone(),
                is_current: info.is_current,
                recorded: true,
                local: true,
            });
        } else {
            out.push(ListedBranch {
                name: name.clone(),
                parent: None,
                created_at: String::new(),
                is_current: false,
                recorded: true,
                local: false,
            });
        }
    }
    for info in catalog {
        if seen.insert(info.name.clone()) {
            out.push(ListedBranch {
                name: info.name.clone(),
                parent: info.parent.clone(),
                created_at: info.created_at.clone(),
                is_current: info.is_current,
                recorded: false,
                local: true,
            });
        }
    }
    out
}

async fn get_current_branch(State(state): State<AppState>) -> Result<Json<serde_json::Value>, Response> {
    state
        .catalog
        .current_branch()
        .map(|b| Json(serde_json::json!({ "branch": b })))
        .map_err(map_err)
}

#[derive(Deserialize)]
struct SwitchBranchRequest {
    name: String,
}

async fn switch_branch(
    State(state): State<AppState>,
    Json(body): Json<SwitchBranchRequest>,
) -> Result<Json<serde_json::Value>, Response> {
    if state.catalog.ensure_branch(&body.name).is_err() {
        let recorded = read_branch_names(state.workspace.root()).unwrap_or_default();
        if recorded.iter().any(|name| name == &body.name) {
            return Err(bad_request(format!(
                "branch '{}' is listed in branches.txt and has no local catalog copy",
                body.name
            )));
        }
    }
    state.catalog.set_current_branch(&body.name).map_err(map_err)?;
    Ok(Json(serde_json::json!({ "branch": body.name })))
}

async fn create_branch(
    State(state): State<AppState>,
    Json(body): Json<CreateBranchRequest>,
) -> Result<Json<BranchInfo>, Response> {
    check_branch_name(&body.name).map_err(|err| bad_request(err.to_string()))?;
    let info = state
        .catalog
        .create_branch(&body.name, &body.from)
        .map_err(map_err)?;
    append_branch_name(state.workspace.root(), &body.name)
        .map_err(|err| bad_request(err.to_string()))?;
    remember_context_base(state.workspace.root(), &body.name)
        .map_err(|err| bad_request(err.to_string()))?;
    Ok(Json(info))
}

async fn delete_branch(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> Result<StatusCode, Response> {
    state.catalog.delete_branch(&name).map_err(map_err)?;
    remove_branch_name(state.workspace.root(), &name).map_err(|err| bad_request(err.to_string()))?;
    forget_context_base(state.workspace.root(), &name).map_err(|err| bad_request(err.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
struct ContextDiffBody {
    branch: String,
    recorded: bool,
    changes: Vec<ContextChange>,
}

async fn context_diff_handler(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> Result<Json<ContextDiffBody>, Response> {
    let Some(base_yaml) = load_context_base(state.workspace.root(), &name)
        .map_err(|err| bad_request(err.to_string()))?
    else {
        return Ok(Json(ContextDiffBody {
            branch: name,
            recorded: false,
            changes: Vec::new(),
        }));
    };
    let head = state
        .workspace
        .read_context_yaml()
        .map_err(|err| bad_request(err.to_string()))?;
    let changes = context_changes(&base_yaml, &head).map_err(|err| bad_request(err.to_string()))?;
    Ok(Json(ContextDiffBody {
        branch: name,
        recorded: true,
        changes,
    }))
}

#[derive(Serialize)]
struct PrReportBody {
    markdown: String,
}

#[derive(Deserialize)]
struct ReportQuery {
    #[serde(default = "default_from_branch")]
    base: String,
}

async fn pr_report_handler(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
    Query(query): Query<ReportQuery>,
) -> Result<Json<PrReportBody>, Response> {
    let markdown = state
        .catalog
        .pr_report(&name, &query.base)
        .map_err(map_err)?;
    Ok(Json(PrReportBody { markdown }))
}

async fn diff_branch(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
    Query(q): Query<BranchQuery>,
) -> impl IntoResponse {
    let base = q.branch.unwrap_or_else(|| "main".into());
    match state.catalog.diff_branch(&name, &base) {
        Ok(diff) => Json(diff).into_response(),
        Err(err) => map_err(err),
    }
}

async fn merge_branch(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath(name): AxumPath<String>,
    Json(body): Json<MergeBranchRequest>,
) -> Result<Json<serde_json::Value>, Response> {
    let role_name = role_from(&headers, "engineer");
    if let Ok((project, _, _)) = load_manifests(&state.workspace) {
        let blocked = role_name == "agent"
            || project
                .role(&role_name)
                .map(|role| !role.can_write_main)
                .unwrap_or(false);
        if blocked {
            return Err(bad_request(
                "only a person can merge. Agents cannot.",
            ));
        }
    }
    match state.catalog.merge_branch(&name, &body.into) {
        Ok(updated) => Ok(Json(serde_json::json!({ "updated_tables": updated }))),
        Err(err) => Err(map_err(err)),
    }
}

async fn catalog_tree(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<BranchQuery>,
) -> Result<Json<CatalogTree>, Response> {
    let branch = branch_from(&headers, q.branch.as_deref(), None);
    let branch = if q.branch.is_none() && headers.get("x-broadsword-branch").is_none() {
        state.catalog.current_branch().unwrap_or(branch)
    } else {
        branch
    };
    state.catalog.tree(&branch).map(Json).map_err(map_err)
}

async fn run_sql(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SqlRequest>,
) -> Result<Json<SqlResponse>, Response> {
    let branch = branch_from(&headers, None, body.branch.as_deref());
    let (project, context, _) = load_manifests(&state.workspace)?;
    let role = role_from(&headers, "engineer");
    let role = mcp::authorize(&project, bearer_token(&headers), &role).map_err(bad_request)?;
    let session = mcp::session_for_role(&project, &context, &role).map_err(bad_request)?;
    let catalog = state.catalog.clone();
    let sql = body.sql.clone();
    tokio::task::spawn_blocking(move || catalog.execute_governed(&sql, Some(&branch), &session))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody {
                    error: e.to_string(),
                }),
            )
                .into_response()
        })?
        .map(Json)
        .map_err(map_err)
}

async fn mcp_http(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, Response> {
    let (project, context, context_yaml) = load_manifests(&state.workspace)?;
    let requested = role_from(&headers, "agent");
    let role = mcp::authorize(&project, bearer_token(&headers), &requested).map_err(bad_request)?;
    let session = mcp::session_for_role(&project, &context, &role).map_err(bad_request)?;
    let response = mcp::handle_mcp(
        &mcp::McpContext {
            catalog: &state.catalog,
            context_yaml: &context_yaml,
            context: &context,
            project: &project,
            session: &session,
            workspace_root: state.workspace.root(),
        },
        &body,
    );
    Ok(Json(response))
}

async fn governance_handler(State(state): State<AppState>) -> Result<Json<serde_json::Value>, Response> {
    let (project, context, _) = load_manifests(&state.workspace)?;
    Ok(Json(mcp::governance_public(&project, &context)))
}

#[derive(Deserialize)]
struct DataDiffQuery {
    table: String,
    #[serde(default = "default_from_branch")]
    base: String,
}

async fn data_diff_handler(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
    Query(query): Query<DataDiffQuery>,
) -> Result<Json<broadsword_catalog::RowDiff>, Response> {
    let ident = parse_table_ident(&query.table).map_err(bad_request)?;
    state
        .catalog
        .data_diff(&name, &query.base, &ident)
        .map(Json)
        .map_err(map_err)
}

async fn run_pipeline_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath(name): AxumPath<String>,
) -> Result<Json<serde_json::Value>, Response> {
    let (project, context, context_yaml) = load_manifests(&state.workspace)?;
    let role = role_from(&headers, "engineer");
    let role = mcp::authorize(&project, bearer_token(&headers), &role).map_err(bad_request)?;
    let session = mcp::session_for_role(&project, &context, &role).map_err(bad_request)?;
    let response = mcp::handle_mcp(
        &mcp::McpContext {
            catalog: &state.catalog,
            context_yaml: &context_yaml,
            context: &context,
            project: &project,
            session: &session,
            workspace_root: state.workspace.root(),
        },
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "run_pipeline", "arguments": { "name": name } }
        }),
    );
    if let Some(message) = response.pointer("/error/message").and_then(|v| v.as_str()) {
        return Err(bad_request(message));
    }
    Ok(Json(response))
}

#[derive(Deserialize)]
struct IngestRequest {
    path: String,
    table: String,
    #[serde(default = "default_from_branch")]
    branch: String,
}

async fn ingest_handler(
    State(state): State<AppState>,
    Json(body): Json<IngestRequest>,
) -> Result<Json<SqlResponse>, Response> {
    let ident = parse_table_ident(&body.table).map_err(bad_request)?;
    let requested = std::fs::canonicalize(&body.path).map_err(|err| bad_request(err.to_string()))?;
    let root = state
        .workspace
        .root()
        .canonicalize()
        .map_err(|err| bad_request(err.to_string()))?;
    if !requested.starts_with(&root) {
        return Err(bad_request("ingest path must stay inside the workspace"));
    }
    state
        .catalog
        .ingest_file(&body.branch, &ident, &requested)
        .map(Json)
        .map_err(map_err)
}

async fn expire_handler(State(state): State<AppState>) -> Result<Json<broadsword_catalog::ExpireReport>, Response> {
    state.catalog.expire_snapshots().map(Json).map_err(map_err)
}

#[derive(Deserialize)]
struct CompactRequest {
    table: String,
    #[serde(default = "default_from_branch")]
    branch: String,
}

async fn compact_handler(
    State(state): State<AppState>,
    Json(body): Json<CompactRequest>,
) -> Result<Json<serde_json::Value>, Response> {
    let ident = parse_table_ident(&body.table).map_err(bad_request)?;
    let files = state
        .catalog
        .compact_table(&ident, &body.branch)
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "files": files })))
}

fn spawn_autopilot(state: &AppState) {
    let report = validate_workspace(&state.workspace);
    let Some(project) = report.project else {
        return;
    };
    if !project.autopilot.enabled {
        return;
    }
    let catalog = state.catalog.clone();
    let secs = project.autopilot.interval_secs.max(30);
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(secs));
        loop {
            ticker.tick().await;
            let catalog = catalog.clone();
            let _ = tokio::task::spawn_blocking(move || catalog.autopilot_tick()).await;
        }
    });
}

async fn sql_stream(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SqlRequest>,
) -> Result<Response, Response> {
    let Json(response) = run_sql(State(state), headers, Json(body)).await?;
    let mut lines = String::new();
    for row in &response.rows {
        lines.push_str(&serde_json::to_string(row).unwrap_or_else(|_| "[]".into()));
        lines.push('\n');
    }
    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/x-ndjson",
        )],
        lines,
    )
        .into_response())
}

async fn notebook_status() -> Json<serde_json::Value> {
    let installed = std::process::Command::new("marimo")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    Json(serde_json::json!({
        "installed": installed,
        "notebook": "notebooks/overview.py",
        "start": "broadsword notebook"
    }))
}

fn load_manifests(
    workspace: &Workspace,
) -> Result<(ProjectManifest, ContextManifest, String), Response> {
    let report = validate_workspace(workspace);
    if !report.ok {
        return Err(bad_request("workspace validation failed"));
    }
    let context_yaml = workspace
        .read_context_yaml()
        .map_err(|err| bad_request(err.to_string()))?;
    Ok((
        report.project.ok_or_else(|| bad_request("project.yaml missing"))?,
        report.context.ok_or_else(|| bad_request("context.yaml missing"))?,
        context_yaml,
    ))
}

fn role_from(headers: &HeaderMap, default_role: &str) -> String {
    headers
        .get("x-broadsword-role")
        .and_then(|value| value.to_str().ok())
        .unwrap_or(default_role)
        .to_string()
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
}

fn parse_table_ident(raw: &str) -> std::result::Result<TableIdent, String> {
    let (namespace, name) = raw
        .split_once('.')
        .ok_or_else(|| format!("expected namespace.table, got '{raw}'"))?;
    Ok(TableIdent::new(namespace, name))
}

fn bad_request(message: impl Into<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(ErrorBody {
            error: message.into(),
        }),
    )
        .into_response()
}

async fn iceberg_config() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "defaults": {
            "prefix": "",
            "warehouse": "broadsword"
        },
        "overrides": {}
    }))
}

async fn iceberg_list_namespaces(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, Response> {
    let namespaces = state.catalog.list_namespaces().map_err(map_err)?;
    let namespaces: Vec<Vec<String>> = namespaces.into_iter().map(|n| vec![n]).collect();
    Ok(Json(serde_json::json!({ "namespaces": namespaces })))
}

async fn iceberg_create_namespace(
    State(state): State<AppState>,
    Json(body): Json<CreateNamespaceRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), Response> {
    let name = body
        .namespace
        .first()
        .cloned()
        .ok_or_else(|| map_err(CatalogError::Message("namespace required".into())))?;
    state.catalog.create_namespace(&name).map_err(map_err)?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "namespace": body.namespace,
            "properties": body.properties
        })),
    ))
}

async fn iceberg_load_namespace(
    State(state): State<AppState>,
    AxumPath(namespace): AxumPath<String>,
) -> Result<Json<serde_json::Value>, Response> {
    let namespaces = state.catalog.list_namespaces().map_err(map_err)?;
    if !namespaces.iter().any(|n| n == &namespace) {
        return Err(map_err(CatalogError::NotFound(format!(
            "namespace '{namespace}'"
        ))));
    }
    Ok(Json(serde_json::json!({
        "namespace": [namespace],
        "properties": {}
    })))
}

async fn iceberg_list_tables(
    State(state): State<AppState>,
    AxumPath(namespace): AxumPath<String>,
) -> Result<Json<serde_json::Value>, Response> {
    let tables = state.catalog.list_tables(&namespace).map_err(map_err)?;
    let identifiers: Vec<_> = tables
        .into_iter()
        .map(|name| serde_json::json!({ "namespace": [namespace.clone()], "name": name }))
        .collect();
    Ok(Json(serde_json::json!({ "identifiers": identifiers })))
}

async fn iceberg_create_table(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath(namespace): AxumPath<String>,
    Json(body): Json<CreateTableRequest>,
) -> Result<Json<TableInfo>, Response> {
    let branch = branch_from(&headers, None, body.branch.as_deref());
    let ident = TableIdent::new(namespace, body.name);
    state
        .catalog
        .create_table(&ident, body.schema, Some(&branch))
        .map(Json)
        .map_err(map_err)
}

async fn iceberg_load_table(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<BranchQuery>,
    AxumPath((namespace, table)): AxumPath<(String, String)>,
) -> Result<Json<serde_json::Value>, Response> {
    let branch = branch_from(&headers, q.branch.as_deref(), None);
    let info = state
        .catalog
        .load_table(&TableIdent::new(namespace, table), &branch)
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({
        "metadata-location": format!("broadsword://{}/{}/{}", branch, info.namespace, info.name),
        "metadata": {
            "table-uuid": format!("{}-{}", info.namespace, info.name),
            "location": format!("file://{}/{}/{}", state.catalog.data_dir().display(), info.namespace, info.name),
            "schemas": [{
                "schema-id": 0,
                "fields": info.schema.iter().enumerate().map(|(i, c)| serde_json::json!({
                    "id": i + 1,
                    "name": c.name,
                    "type": c.data_type.to_lowercase(),
                    "required": false
                })).collect::<Vec<_>>()
            }],
            "current-schema-id": 0,
            "snapshots": info.snapshot_id.map(|id| vec![serde_json::json!({
                "snapshot-id": id,
                "files": info.files
            })]).unwrap_or_default()
        }
    })))
}

async fn studio_placeholder() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8" /><title>Broadsword Studio</title></head>
<body><h1>Broadsword Studio</h1><p>Build studio with <code>cd studio && pnpm build</code>.</p></body></html>"#,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_names_lead_the_switcher_list() {
        let catalog = vec![
            BranchInfo {
                name: "main".into(),
                parent: None,
                created_at: "t".into(),
                is_current: true,
            },
            BranchInfo {
                name: "feat/local".into(),
                parent: Some("main".into()),
                created_at: "t".into(),
                is_current: false,
            },
        ];
        let listed = combine_branches(&catalog, &["main".into(), "feat/remote".into()]);
        assert_eq!(listed[0].name, "main");
        assert!(listed[0].recorded && listed[0].local);
        assert_eq!(listed[1].name, "feat/remote");
        assert!(listed[1].recorded && !listed[1].local);
        assert_eq!(listed[2].name, "feat/local");
        assert!(!listed[2].recorded && listed[2].local);
    }
}

pub fn resolve_studio_dir(explicit: Option<&Path>, workspace_root: &Path) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    let candidates = [
        workspace_root.join("studio/dist"),
        workspace_root.join("../studio/dist"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../studio/dist"),
    ];
    for candidate in candidates {
        if candidate.join("index.html").exists() {
            return candidate;
        }
    }
    workspace_root.join("studio/dist")
}
