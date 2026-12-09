# Tasks

## 1. Repo foundation

- [x] 1.1 Create Cargo workspace (`crates/broadsword-core`, `crates/broadsword-server`, `crates/broadsword`) and verify `cargo check` succeeds
- [x] 1.2 Add root `README.md`, `.gitignore`, `LICENSE` (Apache-2.0), and verify files exist at repo root
- [x] 1.3 Add `docker-compose.yml` with MinIO + broadsword service stubs and verify `docker compose config` validates

## 2. Workspace schemas & CLI

- [x] 2.1 Implement `project.yaml` / `context.yaml` Rust types + templates and verify unit tests cover valid and invalid fixtures
- [x] 2.2 Implement `broadsword init <name>` and verify it creates manifests + `.broadsword/` and refuses overwrite
- [x] 2.3 Implement `broadsword validate` and verify exit codes for valid vs invalid workspaces

## 3. Control plane API

- [x] 3.1 Implement Axum server with `/healthz`, `/api/v1/workspace`, `/api/v1/validate` and verify with `curl` against `broadsword up`
- [x] 3.2 Wire `broadsword up` to validate then serve, and verify invalid workspaces fail before bind

## 4. Studio shell

- [x] 4.1 Scaffold `studio/` (Vite React TS Tailwind) with Overview, Config, and Validation routes and verify `pnpm build` succeeds
- [x] 4.2 Connect Studio to `/api/v1/*` and verify Overview shows workspace name after `broadsword up`
- [x] 4.3 Serve Studio from the Rust server (static `studio/dist` or embed) and verify `http://localhost:8080/` loads the shell

## 5. Integration check

- [x] 5.1 Run end-to-end: `init` → `validate` → `up` → open Studio Overview/Config/Validation and verify each view matches API data
- [x] 5.2 Document first-run commands in `README.md` and verify the documented path works on a clean workspace directory

## Workflow follow-up

- Archive the change after Milestone 0 review is satisfied
- Propose `02-iceberg-rest-catalog-and-zero-copy-branching` next
