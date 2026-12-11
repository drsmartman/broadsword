use std::fs;
use std::path::Path;

use crate::error::{BroadswordError, Result};

pub fn init_workspace(root: &Path, name: &str) -> Result<()> {
    if root.exists() {
        let project = root.join("project.yaml");
        let context = root.join("context.yaml");
        if project.exists() || context.exists() {
            return Err(BroadswordError::Message(format!(
                "refusing to overwrite existing Broadsword workspace at {}",
                root.display()
            )));
        }
    } else {
        fs::create_dir_all(root)?;
    }

    fs::create_dir_all(root.join(".broadsword"))?;
    fs::create_dir_all(root.join("data"))?;
    fs::create_dir_all(root.join("notebooks"))?;
    fs::write(
        root.join("notebooks").join("overview.py"),
        "import marimo\n\napp = marimo.App()\n\n@app.cell\ndef _():\n    import marimo as mo\n    return mo.md(\"# Broadsword notebook\")\n\nif __name__ == \"__main__\":\n    app.run()\n",
    )?;

    fs::write(root.join("project.yaml"), project_template(name))?;
    fs::write(root.join("context.yaml"), context_template(name))?;
    crate::write_branch_list(root, &["main".into()])?;
    fs::write(
        root.join(".broadsword").join("README.md"),
        "# Broadsword local state\n\nThis directory holds local runtime metadata. Do not commit secrets here.\n",
    )?;

    Ok(())
}

pub fn project_template(name: &str) -> String {
    format!(
        r#"# Broadsword workspace manifest
schema_version: 1
name: {name}

storage:
  - kind: local
    name: lake
    path: ./data
  # Uncomment for docker-compose MinIO:
  # - kind: minio
  #   name: minio
  #   endpoint: http://127.0.0.1:9000
  #   bucket: broadsword
  #   region: us-east-1
  #   access_key_env: MINIO_ROOT_USER
  #   secret_key_env: MINIO_ROOT_PASSWORD

databases: []

compute:
  max_bytes_scanned: 53687091200
  query_timeout_secs: 60

roles:
  - name: agent
    can_write_main: false
    mask_pii: true
  - name: engineer
    can_write_main: true
    mask_pii: false

routing:
  small_query_max_bytes: 53687091200

auth:
  mode: local

pipelines:
  - name: count_events
    branch: main
    runner: sql
    steps:
      - name: count
        sql: SELECT count(*) AS event_count FROM analytics.example_events

autopilot:
  enabled: true
  interval_secs: 300

policies: []

catalog_sync:
  - kind: openmetadata
  - kind: datahub
  - kind: unity
"#
    )
}

pub fn context_template(name: &str) -> String {
    format!(
        r#"# Broadsword semantic / AI context
schema_version: 1

domains:
  - name: analytics
    description: Default domain for {name}

tables:
  - name: analytics.example_events
    description: Placeholder example table — replace with your first curated dataset
    columns:
      - name: event_id
        description: Unique event identifier
        pii: false
      - name: email
        description: User email (example PII tag)
        pii: true

relationships: []

metrics:
  - name: event_count
    formula: count(*)
    description: Total events

verified_queries:
  - name: count_events
    description: Smoke-test query once tables exist
    sql: |
      select count(*) as event_count
      from analytics.example_events
"#
    )
}
