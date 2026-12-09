# Broadsword Implementation Plan

Apache-2.0 open-source **Git-native data & AI studio**: a control plane and Studio portal over an Iceberg lakehouse. Small teams get a cohesive workspace; data stays portable to any Iceberg client.

## Product framing

| Choice | Decision |
|--------|----------|
| What we ship | Control plane + Studio UI + CLI over open lakehouse standards |
| What we do not invent | A proprietary warehouse format |
| Language | **Rust** single binary (`broadsword`) for control plane + CLI |
| Catalog | Standards-compliant Iceberg REST Catalog (SQLite default, Postgres later) |
| Branching (MVP) | Catalog-level snapshot-pointer branches; `main` stays standard Iceberg |
| Studio | TypeScript + React + Vite + Tailwind from day one, beside every CLI capability |
| License | Apache 2.0 |

```
  CLI / Studio / MCP
           |
           v
  +-------------------------------+
  | Broadsword control plane      |
  |  project.yaml + context.yaml  |
  |  branch pointer store         |
  |  policy / guardrails          |
  |  DuckDB + Arrow Flight        |
  +---------------+---------------+
                  |
                  v
  Iceberg REST Catalog  -->  object store (local / MinIO / S3 / GCS / R2)
```

## Milestone map

### Milestone 0 — Workspace schemas, CLI, Studio shell (done)

**Outcome:** `broadsword init` / `validate` / `up` work; Studio opens at `http://localhost:8080` and shows workspace status and validation.

- `project.yaml` and `context.yaml` schemas + templates
- CLI: `init`, `validate`, `up` (local control plane + Studio)
- Studio shell: project overview, config viewer, validation panel
- `docker-compose.yml` (server + MinIO + Studio)
- OpenSpec change: `01-workspace-schemas-cli-studio`

### Milestone 1 — Iceberg REST Catalog + zero-copy branches (done — MVP)

**Outcome:** Create/list/switch/diff/merge catalog branches without copying Parquet files; DuckDB queries scoped to the active branch.

- Embedded SQLite catalog with Iceberg REST–compatible subset under `/catalog/v1`
- Zero-copy branch pointer metadata; conflict-aware merge
- Branch-scoped DuckDB SQL via `POST /api/v1/sql`
- CLI: `branch`, `diff`
- Studio: lakehouse explorer + branch switcher
- OpenSpec change: `02-iceberg-catalog-and-branching`
- Verification: `docs/VERIFICATION-M1.md`

### Milestone 2 — Governed MCP + agent guardrails (done)

**Outcome:** Agents connect via `/mcp`, read `context.yaml`, work on feature branches, cannot write `main`.

- MCP tools/resources over Streamable HTTP + stdio
- Deterministic guards: no agent writes to `main`, PII masking, scan/timeout limits
- Studio: MCP connection status + guardrail indicators

### Milestone 3 — SQL workbench + visual Data Diff (done)

**Outcome:** SQL workbench with schema shortcuts, plus snapshot diff and row added/removed deltas in Studio.

### Milestone 4 — Pipelines & Data CI (done locally)

SQL pipelines in `project.yaml` (`broadsword pipeline run` and a markdown report), plus snapshot expiry and table compaction. External dlt/dbt processes are not bundled.

### Milestone 5 — Scale & enterprise governance (done locally)

Scans above `routing.small_query_max_bytes` stay on DuckDB until an `external_engine` name is set, and then refuse to run until that engine is connected. `auth.mode: oidc` requires a configured bearer token mapped to a role. A live IdP is not called from this node.

### Milestone 6 — Unstructured + ecosystem bridges (done locally)

`broadsword ingest` loads a CSV, text, or PDF text layer into a branch table with a source path. `broadsword context export`, `import`, and `sync` write OpenMetadata, DataHub, and Unity documents. `broadsword pr-report` prints a data-PR comment. `dbt` and `dlt` pipeline runners shell out when those tools are installed. Autopilot expires snapshots on an interval. Queries over the local limit POST to `routing.external_engine_url`. `auth.hmac_secret_env` verifies HS256 role claims. Studio has a Monaco SQL editor, a streamed row endpoint, and a Marimo notebook page.

## Non-negotiables

- Zero JVM for MVP cold start
- `broadsword up` healthy in under 10 seconds on a laptop
- Data remains readable by Spark, Trino, PyIceberg, and other Iceberg clients
- Studio ships with every milestone that adds user-facing capability

## Working agreement

Document and implement in parallel: OpenSpec change artifacts define the slice; code lands in the same milestone. Prefer vertical slices (schema → CLI → API → Studio) over backend-only phases.
