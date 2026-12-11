# Broadsword product roadmap

Status: proposal for review. External systems stay stubs until a later decision. This document does not start a build.

## 1. What Broadsword is

Broadsword is the platform that puts all of a team’s data in one place: catalog, SQL, pipelines, governance, and review. A person works in the Studio portal. An agent is a first-class user of the same platform, through MCP, with the same permissions and the same branch. Definitions live in Git (`project.yaml` and `context.yaml`). Tables stay in an open format (Iceberg) so the data is not locked inside the product.

It is opinionated and pluggable at the same time. Out of the box it ships compute (DuckDB), a catalog, branches, guards, the portal, and the agent tools, so a team can start without assembling a stack. Compute, transforms, and catalogs are plugs: Trino, Spark, or ClickHouse can take large scans; dbt or dlt can run a pipeline; OpenMetadata, DataHub, or Unity can receive context. Those plugs stay stubs until we connect them. The default path already runs.

Where hosted platforms keep the warehouse, the catalog, the jobs, and the agent’s permissions in their account, Broadsword keeps the reviewable history in the customer’s Git repo and lets the agent work on a branch a person merges. That is the lead: one platform, agent-first, with a portal, and a set of features those products do not put in the commit.

## 2. Who it is for

**Agent, first.** A coding agent connected at `http://localhost:8080/mcp` or through `broadsword mcp`. It reads `context.yaml`, creates a feature branch, and runs SQL and pipelines there. The platform blocks the `agent` role from writing `main` and masks columns tagged `pii: true`. The person sees the same work in Studio.

**Person.** The engineer who owns the tables. They register data, check it, query it, run pipelines, and merge a branch from the portal. They do not operate a separate warehouse, catalog, and job system.

## 3. Platform gap map

The table is the rest of the unified platform. Snowflake and Databricks already sell these as one account. Broadsword’s job is to cover them inside this one product, with the agent and the Git history included.

Status words: **real** (works on this node), **stub** (a hook is present, the external system is not connected), **absent** (no product behavior yet).

| Capability | What Snowflake and Databricks ship | What Broadsword has today | Table stakes or later |
| --- | --- | --- | --- |
| Registering data | Upload, connectors, and a UI to create a table from a file | **Real, narrow.** `broadsword ingest` loads a file already inside the workspace. Studio has no register control. Named buckets and databases are not read. | Table stakes for a Studio register action. Connecting buckets is later. |
| Schema validation | A load must match the table contract | **Real for the two YAML files. Absent for table contracts.** Nothing compares catalog columns with `context.yaml`. | Table stakes for the column comparison. |
| Catalog | Schemas, owners, tags, search, lineage | **Real** on one node: Explorer, SQLite, Iceberg REST subset. | In place. A shared Postgres catalog is later. |
| Search | Search tables, columns, and definitions | **Real for the agent, absent in Studio.** MCP `search_context` exists. Studio has no search box. | Table stakes for a Studio search on that same lookup. |
| Transformations | Scheduled jobs and a run history | **Real for SQL steps** in `project.yaml`. No schedule, no saved run history. dbt and dlt stay external. | SQL pipelines are in place. Schedule and history are table stakes. |
| Monitoring and alerting | Job success, failure, and alerts | **Absent.** A pipeline run shows text for that click only. | Table stakes for a last-run result. Paging is later. |
| Dashboards | Charts and saved dashboards | **Absent.** SQL shows a result table. | Later. Studio hands tables to a BI tool. |
| Pipeline picture | A job or lineage picture | **Absent.** The owner’s image belongs at the top of the Pipelines page, with the run list under it. Overview links there. | Table stakes for the placed image. A generated graph is later. |
| Lineage | Column and table lineage from jobs | **Absent.** `context.yaml` has relationships. No page reads them. | Table stakes for “this step reads these tables.” |
| Data quality tests | Pass or fail checks on a change | **Absent.** Diff shows snapshot status and row deltas, not a named check. | Table stakes. |
| Access audit | Who ran what, including denials | **Absent as a log.** The rules already run. They leave no list to open. | Table stakes for a local log. |
| Cost | Credits and per-query cost | **Absent.** Byte caps are circuit breakers, not a bill. | Later. |
| Scheduling | Jobs on a clock | **Absent for pipelines.** Autopilot only expires snapshots. | Table stakes for a schedule and a last-run time. |
| Environments | Separate accounts, plus clones | **Real as catalog branches.** A second deployed stack is later. Studio has no merge button. | Branches are in place. |

Git tracks `project.yaml` and `context.yaml`. Checking out a Git branch does not, by itself, select a catalog branch.

## 4. Wedge

These are the features that carry the platform past a hosted warehouse. Each one is agent-first and shows up in the portal. The reviewable record stays in Git.

### 1. The Git branch and the data branch share one name, recorded in the commit

Creating a catalog branch writes that name into `branches.txt` in the repo. Studio and the agent use that file. The Parquet files stay local. The name is what the pull request and the data copy share.

Shipped: `broadsword branch create`, the Explorer create form, and the `create_branch` tool append the name to `branches.txt`. The Studio switcher reads that list. A name with no local catalog copy shows as “name only.”

### 2. The agent can fill a branch, and only a person can merge it

Agent tools can create a branch, query it, run a pipeline, and diff it. The tool list has no merge and no delete. Writes to `main` from the `agent` role fail in the catalog. A person merges from the Diff page.

Ship first: a Merge button on the Diff page, after the row delta, and no merge tool in MCP.

### 3. A change to a definition is a reviewable diff next to the row delta

The Diff page lists what changed in `context.yaml` (tables, columns, PII flags, metrics, verified queries) beside the snapshot and row delta.

Shipped: creating a branch saves a copy of `context.yaml`. The Diff page lists changes against that copy beside the row delta.

### 4. The data-PR report is computed from the catalog and can be committed

`broadsword pr-report` already prints markdown. The Diff page and a read-only MCP tool return the same text. The agent’s own summary is not the record.

Shipped: the Diff page renders that markdown, and the read-only MCP tool `pr_report` returns the same text.

### 5. The permission file in the repo is the permission the agent gets

Roles, write rules, PII masking, and row filters are entries in `project.yaml`. Changing what the agent can see is a Git diff. Validation fails when a policy names a role that is not in the file.

Ship first: print each row-filter policy on the Governance page, and fail `broadsword validate` when the role name is unknown.

## 5. MCP and screens

Every Studio screen should have an agent tool, and every agent tool should have a screen. Merge stays a human action.

| Human screen | Agent tool | Status |
| --- | --- | --- |
| Overview | `workspace_status` | missing |
| Explorer table tree | `describe_table` | exists |
| Explorer, create branch | `create_branch` | exists |
| Header branch switcher | `switch_branch` | exists |
| SQL | `query` | exists |
| SQL, sample button | `sample_rows` | tool exists, screen missing |
| Explorer search | `search_context` | tool exists, screen missing |
| Diff, snapshot table | `diff_branch` | exists |
| Diff, row delta | `data_diff` | missing |
| Diff, context.yaml changes | read the saved branch snapshot | shipped on the page |
| Diff, data PR report | `pr_report` | read-only |
| Pipelines | `run_pipeline` | exists |
| Governance | read `broadsword://project` | exists |
| Config, context.yaml | read `broadsword://context` | exists |
| Config, raw project.yaml | read the raw project file, including pipeline SQL | missing |
| Validation | `validate_workspace` | missing |
| Notebook | `notebook_status` | missing |
| Explorer, register a file | `ingest_file` | missing |
| Diff, Merge button | none, on purpose | human only |

## 6. Portal design

A walk of Studio on a live workspace (`road-lake`) found the pages hard to read for someone who does not already know the product.

What is confusing today:

- Overview shows schema version numbers and a storage kind, and does not say what to do first.
- Explorer says “lakehouse,” shows snapshot ids, and does not open a table.
- SQL hides the result below the editor and does not say that agents see masked email while a person does not.
- Diff on `main` compares main with main. “Advanced” is not plain language. There is no line that merging is a human step.
- Pipelines show raw JSON and no picture.
- Governance lists DuckDB, OpenMetadata, and auth as if they were live connections.
- Notebook reads like an error when Marimo is not installed.
- Page titles do not match the nav labels.

Proposed nav, each in one sentence:

| Nav | Purpose |
| --- | --- |
| Overview | What this workspace is, whether it is healthy, and where to start. |
| Explorer | Browse tables, check columns against `context.yaml`, and register a file already in the workspace. |
| SQL | Ask questions of a table on the selected branch. |
| Pipelines | Run saved steps that turn tables into new tables. |
| Diff | See what a branch changed versus main, then merge it. People only. |
| Governance | What agents are allowed to do, and which connections are placeholders. |
| Config | Read the two files that define this workspace. |
| Notebook | Optional notebook. Not installed on this node. |

Validation becomes a line on Overview, not its own nav item.

**Pipeline image.** Top of the Pipelines page, above the run list, about 240px tall. Until the file exists, a dashed box says: “Pipeline picture goes here. Add `docs/pipeline.png` and refresh. Until then, the list below is the picture: each row is a saved set of SQL steps from `project.yaml`.” Overview links to that page with the title “How data moves through this workspace.”

**Five layout changes, in order, without a new visual system:**

1. One plain sentence under each page title, and titles that match the nav.
2. Explorer rows open to show columns, a private-data tag, and a link into SQL. Leave room for “Register a file” and a column-match badge.
3. A three-step “Start here” card on Overview: look at tables, run a query, run a pipeline. Plus the validation line and the pipeline link.
4. The pipeline image slot, and run output as a sentence with raw JSON behind a Details toggle.
5. Governance grouped into “What agents can do,” “Limits,” and “Connections (placeholders),” with a grey “Not connected” tag. Diff says “Only a person can merge. Agents cannot.”

## 7. Recommended next build

**Register a file from Explorer, and show whether its columns match `context.yaml`.**

On Explorer, for the current branch, a person enters `namespace.table` and a path already inside the workspace. Submit uses the existing ingest API. The new table appears in the tree. When `context.yaml` describes that table, the row lists declared columns missing from the file and file columns that are undeclared. Validation shows the same mismatches. Add the MCP tool `ingest_file` for that same action.

Out of this slice: browser upload, object storage, the pipeline image, lineage, schedules, alerts, dashboards, the search page, and the wedge steps in section 4.

## 8. What stays stubbed

- Trino, ClickHouse, and Spark. Forwarding happens only when `routing.external_engine_url` is set.
- A remote OIDC issuer. HS256 and static bearer tokens stay local.
- Bundled dbt, dlt, and Marimo. The commands shell out when the program is already installed.
- Live OpenMetadata, DataHub, and Unity Catalog. Sync writes JSON files.
- A gRPC Arrow Flight server. Streams stay newline-delimited JSON.
- OPA and Cedar. Row filters stay strings in `project.yaml`.
- Object storage and a Postgres catalog. Files stay on local disk. The catalog stays SQLite.
