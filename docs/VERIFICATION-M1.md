# Milestone 1 verification report

Date: 2026-12-09  
Tracker: BRO-1  
OpenSpec: `02-iceberg-catalog-and-branching`

## What was verified

| Check | Result |
|-------|--------|
| `cargo test -p broadsword-catalog` (zero-copy branch, merge conflict, SQL branch-local write) | Pass (3/3) |
| `broadsword init` + catalog seed (`analytics.example_events`) | Pass |
| `broadsword branch create/list/switch/merge` + `broadsword diff` | Pass |
| `GET /healthz`, `/api/v1/catalog/tree`, `/catalog/v1/namespaces` | Pass |
| `POST /api/v1/sql` CTAS + SELECT on feature branch | Pass |
| Merge feature → `main`; SELECT on `main` sees rows | Pass |
| Studio static shell `GET /` → 200 | Pass |

## Commands used

```bash
cargo test -p broadsword-catalog
cargo build -p broadsword
cd studio && pnpm build && cd ..

broadsword init lake
cd lake
broadsword branch create feat/mrr
broadsword up --studio-dir ../studio/dist --bind 127.0.0.1:8088

# SQL on feature branch, then:
broadsword --path . diff feat/mrr
broadsword --path . branch merge feat/mrr --into main
```

## Gaps vs Milestone 1 intent

- Iceberg REST is a **subset** (config, namespaces, tables list/create/load) — not full REST Catalog / multi-table transactions
- Data files are parquet manifests managed by Broadsword; not a full Iceberg metadata writer
- Arrow Flight streaming deferred (JSON rows for SQL API)
- Federated Postgres/MySQL joins not implemented yet
- Compose still documents MinIO; Broadsword service image packaging is stubbed

MVP = Milestone 0 + Milestone 1. Milestones 2+ (MCP, workbench polish, pipelines, etc.) remain future work.
