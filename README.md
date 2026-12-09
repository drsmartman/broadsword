# Broadsword

**Open-source, Git-native unified data & AI studio** (Apache 2.0).

Broadsword is a lightweight control plane and Studio portal over an Iceberg lakehouse: declarative `project.yaml` / `context.yaml`, zero-copy data branches, governed MCP for AI agents, and a single-pane developer experience — without proprietary lock-in.

Product docs:

- [PRD](docs/project.md)
- [Implementation roadmap](docs/IMPLEMENTATION.md)
- [Milestone 1 verification](docs/VERIFICATION-M1.md)

## Status

**MVP complete (Milestones 0–1):** workspace schemas, CLI, Studio shell, embedded catalog, zero-copy branches, DuckDB SQL, Explorer + branch switcher.

## Prerequisites

- Rust (rustup) 1.80+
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

Open **http://localhost:8080** for Studio (Overview · Explorer · Config · Validation). Use the header branch switcher to change catalog branches.

### Branches & SQL

```bash
# From a workspace directory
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
