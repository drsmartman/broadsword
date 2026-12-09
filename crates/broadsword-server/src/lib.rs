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
use broadsword_core::{validate_workspace, Workspace};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;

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
        .route("/api/v1/branches/{name}/merge", post(merge_branch))
        .route("/api/v1/catalog/tree", get(catalog_tree))
        .route("/api/v1/sql", post(run_sql))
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
    Json(validate_workspace(&state.workspace))
}

async fn list_branches(State(state): State<AppState>) -> Result<Json<Vec<BranchInfo>>, Response> {
    state.catalog.list_branches().map(Json).map_err(map_err)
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
    state.catalog.set_current_branch(&body.name).map_err(map_err)?;
    Ok(Json(serde_json::json!({ "branch": body.name })))
}

async fn create_branch(
    State(state): State<AppState>,
    Json(body): Json<CreateBranchRequest>,
) -> Result<Json<BranchInfo>, Response> {
    state
        .catalog
        .create_branch(&body.name, &body.from)
        .map(Json)
        .map_err(map_err)
}

async fn delete_branch(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> Result<StatusCode, Response> {
    state.catalog.delete_branch(&name).map_err(map_err)?;
    Ok(StatusCode::NO_CONTENT)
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
    AxumPath(name): AxumPath<String>,
    Json(body): Json<MergeBranchRequest>,
) -> impl IntoResponse {
    match state.catalog.merge_branch(&name, &body.into) {
        Ok(updated) => Json(serde_json::json!({ "updated_tables": updated })).into_response(),
        Err(err) => map_err(err),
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
    let catalog = state.catalog.clone();
    let sql = body.sql.clone();
    tokio::task::spawn_blocking(move || catalog.execute_sql(&sql, Some(&branch)))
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
