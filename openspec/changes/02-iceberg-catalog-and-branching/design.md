# Design

## Context

Milestone 0 ships CLI/Studio/config only. See `proposal.md` for motivation. Catalog and DuckDB are net-new crates/routes.

## Goals / Non-Goals

**Goals:**

- SQLite-backed catalog with zero-copy branch refs
- Iceberg REST subset for config/namespaces/tables
- DuckDB SQL scoped to branch snapshot file lists
- Studio explorer + branch switcher

**Non-Goals:**

- Full Iceberg REST Catalog + multi-table atomic transaction parity
- JVM engines, Spark writers, Arrow Flight (Flight deferred; JSON rows for M1)
- MCP (Milestone 2)

## Decisions

### 1. Broadsword catalog crate (not embed Lakekeeper yet)

Implement `broadsword-catalog` with rusqlite. Tables store schema + snapshot chain; branches store `(branch, table) -> snapshot_id`. Data files are parquet paths under `data/`.

**Why not Lakekeeper now:** Lakekeeper is a full service (Postgres, auth) without catalog-level Git branching. Wrapping adds ops weight before Broadsword’s branch model exists. Revisit embedding/federating later; keep Iceberg REST shapes so a swap is possible.

### 2. Snapshots as parquet manifests

A snapshot is `{ snapshot_id, schema_json, files: [path...] }`. Branch create copies refs only. Writes produce a new parquet file (or replace set) and a new snapshot id on the active branch only.

### 3. DuckDB execution

`POST /api/v1/sql` opens an in-process DuckDB connection, registers each table on the active branch as `namespace.table` via `read_parquet` / empty relation, runs SQL, and for CTAS/INSERT-like helpers commits snapshots through catalog APIs.

M1 write helper: `CREATE OR REPLACE TABLE ns.t AS ...` Broadsword intercepts or provides `PUT /api/v1/catalog/tables` + SQL SELECT materialization. Practical path: support `SELECT` freely; support writes via dedicated `POST /api/v1/catalog/tables/{ns}/{table}/commit` that accepts query results written to parquet, plus a convenience SQL path for `INSERT INTO`/`CREATE TABLE AS` detected by parser heuristics or explicit `mode`.

Simpler M1 write API: `POST /api/v1/sql` with `commit: true` runs SELECT-only for reads; for writes use catalog `append_rows` / `replace_from_query` functions invoked when SQL starts with INSERT/CREATE.

### 4. Iceberg REST mount

`/catalog/v1/config`, `/catalog/v1/namespaces`, `/catalog/v1/namespaces/{ns}/tables`, load table. Responses mimic Iceberg REST field names where practical (`namespaces`, `metadata-location`, etc.).

### 5. Studio

Header branch `<select>`; Explorer page fetches `/api/v1/catalog/tree?branch=`. Persist selected branch in `localStorage`.

## Risks / Trade-offs

- [Partial Iceberg compatibility] → Document subset; keep metadata portable parquet
- [DuckDB native compile time] → Use `duckdb` crate bundled; CI cache
- [SQL write surface incomplete] → Ship CTAS/replace helper + tests; expand in M3 workbench

## Migration Plan

On `up`, open/create `.broadsword/catalog.db`. Existing M0 workspaces gain an empty catalog automatically.

## Open Questions

- None blocking: Arrow Flight deferred to M3 grid work
