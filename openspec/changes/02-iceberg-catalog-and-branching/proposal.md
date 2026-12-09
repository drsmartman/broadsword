# Proposal

## Why

Milestone 0 gives workspace config and Studio shell, but Broadsword’s wedge is zero-copy data branching over an Iceberg-shaped catalog. Without a catalog, branches, and branch-scoped SQL, agents and humans cannot safely iterate on lakehouse data. This is **Milestone 1** in `docs/IMPLEMENTATION.md`.

## What Changes

- Add an embedded catalog (SQLite) with namespaces, tables, snapshots, and catalog-level branch pointer refs
- Expose an Iceberg REST Catalog–compatible subset under `/catalog/v1`
- Add Broadsword branch APIs and CLI: `create`, `list`, `switch`, `diff`, `merge`, `delete`
- Add branch-aware SQL execution via embedded DuckDB (active branch from session/header)
- Extend Studio with lakehouse explorer and a global branch switcher

**Out of scope:** MCP/guardrails (M2), Monaco workbench + visual row Diff UI polish beyond schema/ref diffs (M3), dlt/dbt, Trino routing, OIDC, unstructured refinery. Full Iceberg writer parity and every REST Catalog endpoint are deferred; M1 ships the subset needed for list/load/commit + Broadsword branching.

## Capabilities

### New Capabilities

- `iceberg-catalog`: Embedded catalog with namespaces/tables/snapshots and Iceberg REST–compatible access
- `data-branching`: Catalog-level zero-copy branches with conflict-aware merge
- `branch-sql`: Branch-scoped analytical SQL via DuckDB
- `studio-explorer`: Studio lakehouse explorer and branch switcher

### Modified Capabilities

- (none — Milestone 0 capabilities are not yet archived into main specs; branch CLI lands under `data-branching`)

## Impact

- New crate `crates/broadsword-catalog`
- Server routes under `/catalog/v1` and `/api/v1/branches`, `/api/v1/sql`, `/api/v1/catalog`
- Studio navigation: Explorer + branch control in the header
- SQLite DB under `.broadsword/catalog.db`; table data under workspace `data/`
