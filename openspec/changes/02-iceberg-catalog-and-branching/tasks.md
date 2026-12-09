# Tasks

## 1. Catalog core

- [x] 1.1 Create `crates/broadsword-catalog` with SQLite schema (namespaces, tables, snapshots, branches, branch_refs) and verify unit tests for init + main branch
- [x] 1.2 Implement namespace/table create, list, load, and snapshot commit helpers; verify with unit tests
- [x] 1.3 Implement branch create/list/diff/merge/delete with conflict detection; verify zero-copy refs and conflict failure tests

## 2. Server APIs

- [x] 2.1 Wire catalog into `broadsword up` (open DB under `.broadsword/catalog.db`) and expose `/api/v1/branches` + `/api/v1/catalog/tree`; verify with curl
- [x] 2.2 Expose Iceberg REST subset under `/catalog/v1` (config, namespaces, tables); verify list/create/load
- [x] 2.3 Add `POST /api/v1/sql` with DuckDB branch scoping and write-commit path; verify select + branch-local write

## 3. CLI

- [x] 3.1 Add `broadsword branch` (create/list/switch/merge/delete) and `broadsword diff`; verify against a running workspace catalog

## 4. Studio

- [x] 4.1 Add branch switcher to the Studio header and Explorer page; verify `pnpm build` and UI shows namespaces/tables for selected branch

## 5. Integration

- [x] 5.1 End-to-end: init → up → create namespace/table → branch → write on feature → diff → merge; verify main updated and Studio explorer reflects state
- [x] 5.2 Update `docs/IMPLEMENTATION.md` / README for Milestone 1 commands and verify documented curls work

## Workflow follow-up

- Archive `01-workspace-schemas-cli-studio` when ready
- Propose Milestone 2 (governed MCP) next
