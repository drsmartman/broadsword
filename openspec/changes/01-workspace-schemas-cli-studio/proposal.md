# Proposal

## Why

Broadsword cannot deliver its 5-minute magic moment until a developer can initialize a workspace, validate Git-tracked manifests, start a local control plane, and open Studio. This is **Milestone 0** in `docs/IMPLEMENTATION.md`: the first vertical slice that makes the product runnable.

## What Changes

- Add versioned schemas and templates for `project.yaml` and `context.yaml`
- Ship a Rust `broadsword` CLI with `init`, `validate`, and `up`
- Start a local HTTP control plane that serves workspace status, config, and validation results
- Ship a Studio portal shell (React + Vite + Tailwind) at `http://localhost:8080` showing overview, config, and validation
- Add `docker-compose.yml` for local MinIO + server + Studio packaging path
- Establish the Rust workspace + frontend monorepo layout for later milestones

**Out of scope for this change:** Iceberg REST Catalog, branching, DuckDB SQL execution, MCP, Data Diff, Marimo notebooks, dlt/dbt runners, SSO/OIDC.

## Capabilities

### New Capabilities

- `workspace-config`: Declarative `project.yaml` / `context.yaml` manifests, templates, and validation rules
- `cli-runtime`: `broadsword` CLI commands to init workspaces, validate manifests, and start the local runtime
- `studio-shell`: Studio web portal shell that accompanies Milestone 0 capabilities (overview, config viewer, validation)

### Modified Capabilities

- (none — greenfield)

## Impact

- New Rust crates under `crates/` (CLI + server + schema types)
- New Studio app under `studio/`
- New Compose/Docker assets at repo root
- Docs: `docs/IMPLEMENTATION.md` already describes this milestone; README documents the first-run path
