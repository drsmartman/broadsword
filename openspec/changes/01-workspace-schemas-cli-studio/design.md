# Design

## Context

Greenfield repo with PRD (`docs/project.md`) and roadmap (`docs/IMPLEMENTATION.md`). OpenSpec is initialized; no application crates or Studio app exist yet. See `proposal.md` for motivation and milestone scope.

## Goals / Non-Goals

**Goals:**

- Establish a Rust workspace that produces one `broadsword` binary (CLI + embedded HTTP server)
- Define serde models + JSON Schema (or equivalent) for `project.yaml` / `context.yaml`
- Serve Studio static assets from the same process in production mode; Vite proxy in dev
- Keep cold start under 10s with no JVM

**Non-Goals:**

- Iceberg catalog, DuckDB, MCP, auth (later milestones)
- Multi-tenant SaaS control plane
- Perfect JSON Schema coverage of every Phase 3 field on day one (versioned, extend later)

## Decisions

### 1. Rust cargo workspace layout

- `crates/broadsword` — CLI binary (`clap`) that embeds/calls the server
- `crates/broadsword-core` — schema types, load/validate, workspace paths
- `crates/broadsword-server` — Axum HTTP API + static Studio serving

**Alternatives:** separate CLI and server binaries (more packaging friction for `broadsword up`); Go (also fine per PRD; Rust chosen for single-binary + future Arrow/Flight ecosystem fit).

### 2. Manifest models

- Version field `schema_version: 1` on both YAML files
- Strongly typed Rust structs with `serde` + `serde_yaml`
- Validation returns structured errors `{ path, message }` for CLI and Studio

**Studio surface:** Config view fetches `GET /api/v1/workspace`; Validation view fetches `GET /api/v1/validate`.

### 3. Local runtime HTTP API (Milestone 0)

| Method | Path | Purpose |
|--------|------|---------|
| GET | `/healthz` | Liveness |
| GET | `/api/v1/workspace` | Name, versions, storage kinds, raw YAML (or parsed) |
| GET | `/api/v1/validate` | Pass/fail + errors |
| GET | `/*` | Studio SPA assets |

Default bind: `0.0.0.0:8080`.

### 4. Studio shell

- `studio/` Vite + React + TypeScript + Tailwind
- Layout: top bar (product + workspace name), sidebar (Overview, Config, Validation)
- Milestone 0 uses fetch against relative `/api/v1/*`
- Production build copied/embedded under `crates/broadsword-server` static dir (or served from `studio/dist` path resolved at runtime)

**Alternatives:** separate Studio-only docker service always (Compose can still do that later); for laptop path, one process is simpler.

### 5. Docker Compose

- Services: `broadsword` (binary or build), `minio` for S3-compatible local storage
- Studio served by Broadsword; MinIO console optional for developers

## Risks / Trade-offs

- [Embedding SPA in Rust binary] → Mitigation: start with filesystem `studio/dist` path; embed later if packaging needs it
- [Schema will evolve] → Mitigation: explicit `schema_version`; reject unknown major versions early
- [Rust not preinstalled on all contributor machines] → Mitigation: document rustup; provide Compose path
- [10s cold start with Vite-less serve] → Mitigation: prebuild Studio for release; avoid heavy deps at process start

## Migration Plan

N/A for greenfield. Forward path: Milestone 1 adds catalog routes under `/v1/...` Iceberg REST without breaking `/api/v1/workspace`.

## Open Questions

- Exact MinIO credentials defaults for templates (can use well-known local defaults in `project.yaml` template)
- Whether to vendor JSON Schema files under `schemas/` for external linting in CI (nice-to-have this milestone)
