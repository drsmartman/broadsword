use serde::{Deserialize, Serialize};

pub const PROJECT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectManifest {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub storage: Vec<StorageBackend>,
    #[serde(default)]
    pub databases: Vec<FederatedDatabase>,
    #[serde(default)]
    pub compute: ComputeLimits,
    #[serde(default)]
    pub roles: Vec<RolePolicy>,
    #[serde(default)]
    pub routing: RoutingPolicy,
    #[serde(default)]
    pub auth: AuthPolicy,
    #[serde(default)]
    pub pipelines: Vec<Pipeline>,
    #[serde(default)]
    pub autopilot: Autopilot,
    #[serde(default)]
    pub policies: Vec<TablePolicy>,
    #[serde(default)]
    pub catalog_sync: Vec<CatalogSync>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StorageBackend {
    Local {
        name: String,
        path: String,
    },
    Minio {
        name: String,
        endpoint: String,
        bucket: String,
        #[serde(default = "default_region")]
        region: String,
        #[serde(default)]
        access_key_env: Option<String>,
        #[serde(default)]
        secret_key_env: Option<String>,
    },
    S3 {
        name: String,
        bucket: String,
        #[serde(default = "default_region")]
        region: String,
        #[serde(default)]
        endpoint: Option<String>,
    },
    Gcs {
        name: String,
        bucket: String,
    },
    R2 {
        name: String,
        account_id: String,
        bucket: String,
    },
}

fn default_region() -> String {
    "us-east-1".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FederatedDatabase {
    Postgres {
        name: String,
        connection_uri_env: String,
    },
    Mysql {
        name: String,
        connection_uri_env: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComputeLimits {
    #[serde(default = "default_max_bytes_scanned")]
    pub max_bytes_scanned: u64,
    #[serde(default = "default_query_timeout_secs")]
    pub query_timeout_secs: u64,
}

impl Default for ComputeLimits {
    fn default() -> Self {
        Self {
            max_bytes_scanned: default_max_bytes_scanned(),
            query_timeout_secs: default_query_timeout_secs(),
        }
    }
}

fn default_max_bytes_scanned() -> u64 {
    50 * 1024 * 1024 * 1024
}

fn default_query_timeout_secs() -> u64 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RoutingPolicy {
    /// Queries at or under this size run on embedded DuckDB.
    #[serde(default = "default_max_bytes_scanned")]
    pub small_query_max_bytes: u64,
    /// Name of an external engine (for example `trino`) for scans above the small-query limit.
    #[serde(default)]
    pub external_engine: Option<String>,
    /// HTTP endpoint that accepts `{"sql","branch"}` and returns columns and rows.
    #[serde(default)]
    pub external_engine_url: Option<String>,
}

impl Default for RoutingPolicy {
    fn default() -> Self {
        Self {
            small_query_max_bytes: default_max_bytes_scanned(),
            external_engine: None,
            external_engine_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthPolicy {
    /// `local` trusts `X-Broadsword-Role`. `oidc` requires a configured bearer token.
    #[serde(default = "default_auth_mode")]
    pub mode: String,
    #[serde(default)]
    pub issuer: Option<String>,
    #[serde(default)]
    pub audience: Option<String>,
    #[serde(default)]
    pub tokens: Vec<AuthToken>,
    /// Env var holding the HS256 secret used to verify OIDC access tokens.
    #[serde(default)]
    pub hmac_secret_env: Option<String>,
}

fn default_auth_mode() -> String {
    "local".into()
}

impl Default for AuthPolicy {
    fn default() -> Self {
        Self {
            mode: default_auth_mode(),
            issuer: None,
            audience: None,
            tokens: Vec::new(),
            hmac_secret_env: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthToken {
    pub token: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pipeline {
    pub name: String,
    #[serde(default = "default_pipeline_branch")]
    pub branch: String,
    /// `sql`, `dbt`, or `dlt`.
    #[serde(default = "default_sql_runner")]
    pub runner: String,
    #[serde(default)]
    pub project_dir: Option<String>,
    #[serde(default)]
    pub steps: Vec<PipelineStep>,
}

fn default_sql_runner() -> String {
    "sql".into()
}

fn default_pipeline_branch() -> String {
    "main".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PipelineStep {
    pub name: String,
    #[serde(default)]
    pub sql: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Autopilot {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_autopilot_interval")]
    pub interval_secs: u64,
}

fn default_autopilot_interval() -> u64 {
    300
}

impl Default for Autopilot {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_secs: default_autopilot_interval(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TablePolicy {
    pub role: String,
    pub table: String,
    pub row_filter: String,
    #[serde(default)]
    pub mask_columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogSync {
    pub kind: String,
    #[serde(default)]
    pub url_env: Option<String>,
    #[serde(default)]
    pub token_env: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RolePolicy {
    pub name: String,
    #[serde(default)]
    pub can_write_main: bool,
    #[serde(default)]
    pub mask_pii: bool,
}

impl ProjectManifest {
    pub fn storage_kinds(&self) -> Vec<&'static str> {
        self.storage
            .iter()
            .map(|s| match s {
                StorageBackend::Local { .. } => "local",
                StorageBackend::Minio { .. } => "minio",
                StorageBackend::S3 { .. } => "s3",
                StorageBackend::Gcs { .. } => "gcs",
                StorageBackend::R2 { .. } => "r2",
            })
            .collect()
    }

    pub fn role(&self, name: &str) -> Option<&RolePolicy> {
        self.roles.iter().find(|role| role.name == name)
    }

    pub fn pipeline(&self, name: &str) -> Option<&Pipeline> {
        self.pipelines.iter().find(|pipeline| pipeline.name == name)
    }
}
