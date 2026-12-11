# Broadsword

**Open-source, Git-native unified data & AI studio** (Apache 2.0).

Broadsword is a lightweight control plane and Studio portal over an Iceberg lakehouse: declarative `project.yaml` / `context.yaml`, zero-copy data branches, governed MCP for AI agents, and a single-pane developer experience — without proprietary lock-in.

Product docs:

- [User guide](docs/USER-GUIDE.md)
- [PRD](docs/project.md)
- [Implementation roadmap](docs/IMPLEMENTATION.md)
- [Milestone 1 verification](docs/VERIFICATION-M1.md)

## Status

**Milestones 0–6 are implemented for a single node.** Milestones 0–1 are the workspace, catalog, branches, and Studio shell. Later milestones add governed MCP, a SQL workbench and row diff, SQL pipelines, local routing and role tokens, and file ingest plus context import/export. A live Trino cluster, remote OIDC issuer, and dlt/dbt binaries are not bundled.

## Prerequisites

- Rust (rustup) 1.85+
- Node.js 20+ and pnpm
- Optional: Docker for local MinIO

## Quick start

```bash
# Build Studio + CLI
cd studio && pnpm install && pnpm build && cd ..
cargo build -p broadsword

# Create and run a workspace
cargo run -p broadsword -- init my-lakehouse
cd my-lakehouse
cargo run -p broadsword -- validate
cargo run -p broadsword -- up --studio-dir ../studio/dist
```

Open **http://localhost:8080** for Studio. The first page introduces Broadsword. The header **Tour** walks the seeded `analytics.example_events` table (workspace, branch, SQL, diff, agent guardrails). **Guide** is the same path in writing, and [docs/USER-GUIDE.md](docs/USER-GUIDE.md) is that page for the repo. The header branch switcher reads `branches.txt`. The catalog copy stays on this machine.

`init` seeds `analytics.example_events` with two rows. The `agent` role cannot write `main`, and it masks columns tagged `pii: true`.

```bash
# Governed MCP on stdio (or POST JSON-RPC to http://127.0.0.1:8080/mcp)
broadsword mcp

# SQL pipeline from project.yaml, context sync, and maintenance
broadsword pipeline list
broadsword pipeline run count_events
broadsword pr-report feat/mrr
broadsword context sync
broadsword notebook
broadsword maintain expire
```

### Branches & SQL

```bash
# From a workspace directory. This also appends the name to branches.txt.
cargo run -p broadsword -- branch create feat/mrr
cargo run -p broadsword -- branch list
cargo run -p broadsword -- diff feat/mrr
cargo run -p broadsword -- branch merge feat/mrr --into main

# SQL against a branch (server must be up)
curl -s http://127.0.0.1:8080/api/v1/sql \
  -H 'Content-Type: application/json' \
  -H 'X-Broadsword-Branch: feat/mrr' \
  -d '{"sql":"SELECT * FROM analytics.example_events"}'
```

### Local MinIO (optional)

```bash
docker compose up -d
```

Then uncomment the MinIO storage block in `project.yaml` and set:

```bash
export MINIO_ROOT_USER=broadsword
export MINIO_ROOT_PASSWORD=broadsword-dev
```

## Development

```bash
# API/CLI only
cargo run -p broadsword -- --path ./my-lakehouse up

# Studio with Vite proxy (API on :8080)
cd studio && pnpm dev
```

## OpenSpec

Planning lives under `openspec/`. Changes:

- `01-workspace-schemas-cli-studio` (Milestone 0)
- `02-iceberg-catalog-and-branching` (Milestone 1 / MVP)

## License

Apache License 2.0 — see [LICENSE](LICENSE).
