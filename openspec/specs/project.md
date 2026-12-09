# Product Requirements Document (PRD): Broadsword
**The Open-Source, Git-Native Unified Data & AI Studio**

* **Project Name:** Broadsword (`broadsword`)
* **License:** Apache 2.0
* **Version:** 1.0 (MVP & Multi-Phase Roadmap)
* **Target Workflow:** Spec-Driven Development (OpenSpec + Claude Code)

---

## 1. Executive Summary & Intent
Modern data and AI teams face a broken binary choice:
1. **The Hyperscaler Convenience Tax:** Platforms like AWS SageMaker Unified Studio, Snowflake, and Databricks deliver a cohesive workspace, unified governance, and native AI context—but at the cost of proprietary lock-in, opaque compute markups, and rigid cloud boundaries.
2. **Open-Source Glue Fatigue:** Assembling best-of-breed open-source tools (Apache Iceberg, DuckDB, `dlt`, dbt, Dagster, OpenMetadata) eliminates lock-in, but forces small teams to maintain six disconnected UIs, fragmented IAM permissions, and brittle YAML glue.

**The Intent of Broadsword:**
Broadsword is a lightweight, open-source developer portal and control plane that cuts through open-source glue fatigue—unifying storage, SQL warehousing, pipelines, data branching, and governed AI context into **one fast, single-pane-of-glass studio**. Designed to run anywhere from `broadsword up` (or `docker compose up`) on a laptop to a multi-node cloud deployment, Broadsword gives small-to-midsize engineering teams and AI agents a Snowflake/SageMaker-grade developer experience with zero vendor lock-in.

---

## 2. Core Thesis & Technical Wedge
AI coding and data agents (Claude Code, Devin, Cursor) are rapidly becoming primary builders and consumers of enterprise data. Yet existing open-source data stacks lack three critical primitives required for safe, high-velocity human + AI engineering:
1. **Zero-Copy Data Sandboxes:** Agents cannot safely modify or test pipelines without risking production data or copying terabytes of object storage.
2. **Portable, Git-Versioned Context:** Cloud vendors are racing to trap business definitions, ontologies, and tribal knowledge inside proprietary "Context Graphs." Context must live in Git alongside code.
3. **Deterministic Agent Guardrails:** Teams need hard policy enforcement (read-only production branches, automatic PII masking, byte-scan circuit breakers) that probabilistic LLMs cannot bypass.

**Our Architectural Wedge (Single-Node-First, Scale-Out-Ready):**
Instead of starting with heavy JVM/Kubernetes clusters (Spark, Trino, Airflow), Broadsword starts **single-node-first** using **DuckDB + Apache Iceberg + Python (`dlt` / `dbt` / `Marimo`)**. Because all metadata and tables strictly adhere to the **Iceberg REST Catalog** standard, teams start in under 60 seconds on a single machine and can seamlessly attach distributed engines (Trino, Spark, ClickHouse) later without migrating a single byte of data.

---

## 3. Target Personas & User Journeys
* **Primary Persona — The Founding / Full-Stack Data Engineer:** At a 10–250 person company; wants one unified workspace to ingest data, run SQL/dbt transforms, manage permissions, and expose clean tables to BI and AI agents without hiring a dedicated platform team.
* **Secondary Persona — The Autonomous AI Agent (via MCP):** Connects to Broadsword’s Model Context Protocol (MCP) server to inspect governed context (`context.yaml`), spin up an isolated data branch, test transformations, verify data quality assertions, and open a Data PR.

### The 5-Minute "Magic Moment" User Journey
1. Developer runs `broadsword init my-lakehouse && cd my-lakehouse && broadsword up` (or `docker compose up`).
2. Developer opens `http://localhost:8080` and connects local Parquet files, a Postgres database, or an S3/MinIO bucket via `project.yaml`.
3. Developer (or AI agent) creates a branch: `broadsword branch create feat/mrr-fix`—instantly creating a zero-copy Iceberg catalog fork in milliseconds.
4. Developer connects Claude Code or Cursor to `http://localhost:8080/mcp`. The agent reads `context.yaml`, writes a SQL/dbt transformation on `feat/mrr-fix`, and runs data assertions.
5. Broadsword’s UI displays a **Visual Data Diff** comparing `feat/mrr-fix` against `main` (highlighting exact row deltas, schema changes, and passing quality checks) before merging to production.

---

## 4. Functional Requirements — Phase 1 MVP (Months 1–3)

### FR-1: Declarative Workspace Configuration (`project.yaml` & `context.yaml`)
* **FR-1.1 (`project.yaml`):** Single Git-tracked manifest defining workspace name, object storage backends (local filesystem, MinIO, AWS S3, GCS, Cloudflare R2), external federated databases (PostgreSQL, MySQL), compute limits, and role policies.
* **FR-1.2 (`context.yaml`):** Git-tracked semantic and AI context manifest defining business domains, table/column descriptions, entity join relationships, metric formulas, PII column tags, and verified example SQL queries.

### FR-2: Embedded Iceberg REST Catalog & Zero-Copy Branching
* **FR-2.1 (Standard Compliance):** Expose a compliant **Apache Iceberg REST Catalog** API backed by SQLite (default local/single-node) or PostgreSQL (production).
* **FR-2.2 (Instant Copy-on-Write Branching):** Support Git-like branch lifecycle operations (`create`, `list`, `switch`, `diff`, `merge`, `delete`) by tracking Iceberg table snapshot pointers per branch without duplicating underlying Parquet data files.
* **FR-2.3 (Conflict Detection):** Prevent destructive fast-forward merges if `main` has advanced with conflicting snapshots on modified tables; surface clear conflict diagnostics.

### FR-3: Unified Execution Engine (DuckDB + Arrow Flight)
* **FR-3.1 (Branch-Aware SQL Execution):** Execute analytical SQL queries via embedded **DuckDB** scoped automatically to the active workspace branch (`USE BRANCH <name>` or session header).
* **FR-3.2 (Cross-Source Federation):** Support live federated joins between Iceberg lakehouse tables and connected external Postgres/MySQL databases.
* **FR-3.3 (Zero-Copy Data Transfer):** Stream query results to the browser UI and Python notebooks using **Apache Arrow / Arrow Flight** for sub-second rendering of large result sets.

### FR-4: Governed Model Context Protocol (MCP) Server
* **FR-4.1 (MCP Tools & Resources):** Expose `/mcp` endpoint providing agents with tools to:
  * Search and read `context.yaml` definitions, lineage, and verified SQL snippets.
  * Inspect schemas and sample rows on allowed branches.
  * Create/switch development branches and execute scoped SQL queries.
  * Run Data Diffs between a feature branch and `main`.
* **FR-4.2 (Deterministic Guardrails):** Enforce non-overridable rules at the proxy/catalog layer:
  * Block all `WRITE` / `DDL` / `DROP` statements against `main` (production) from agent sessions.
  * Dynamically mask or redact columns tagged `pii: true` in `context.yaml` based on session role.
  * Enforce configurable query timeout and maximum byte-scan circuit breakers.

### FR-5: Broadsword Studio Web UI
* **FR-5.1 (Lakehouse & Schema Explorer):** Tree view of namespaces, Iceberg tables, external sources, snapshot history, and `context.yaml` metadata.
* **FR-5.2 (Branch Switcher & Visual Data Diff):** Global branch selector in the top bar; dedicated Diff view displaying schema drift, row count deltas (`+added / -removed / ~modified`), and summary metric comparisons between any branch and `main`.
* **FR-5.3 (SQL Workbench):** Monaco-based SQL editor with schema/context autocomplete, query execution history, and high-speed Arrow data grid.
* **FR-5.4 (Embedded Reactive Notebooks):** Integrated **Marimo** notebook workspace pre-authenticated against the active branch’s Iceberg catalog and DuckDB engine.

### FR-6: CLI (`broadsword`) & Local Runtime
* **FR-6.1 (CLI Commands):** Provide `broadsword init`, `broadsword up`, `broadsword branch`, `broadsword diff`, `broadsword validate` (lints `project.yaml` and `context.yaml`), and `broadsword mcp`.
* **FR-6.2 (Single-Command Startup):** Ship an official `docker-compose.yml` (bundling Broadsword server, MinIO for local S3 emulation, and UI) alongside a native single-binary release.

---

## 5. Future Roadmap (Phases 2–4)

### Phase 2: Pipeline Automation & Data CI/CD (Months 4–6)
* **Native `dlt` & `dbt Core` / `SQLMesh` Runners:** Trigger and monitor ingestion and SQL transformation pipelines directly inside Broadsword with unified DAG lineage visualization.
* **GitHub Actions / GitLab CI "Data PR" Bot:** Automatically spin up an ephemeral Broadsword branch on every Git Pull Request, run transformations + data quality assertions, and post a formatted Data Diff impact report into the PR comments.
* **Lakehouse Autopilot:** Lightweight background daemon (DuckDB/DataFusion) performing automated Iceberg small-file compaction, snapshot expiration, and orphan file cleanup during idle windows.

### Phase 3: Multi-Engine Scale & Enterprise Governance (Months 7–12)
* **Intelligent Query Routing Proxy:** Inspect incoming SQL queries and automatically route fast/small queries (`< 50GB`) to embedded DuckDB while transparently federating massive scans to external **Trino**, **ClickHouse**, or **Spark** clusters.
* **Policy-as-Code Engine (OPA / Cedar):** Fine-grained row-level security (RLS) and dynamic column masking defined in `project.yaml` and enforced uniformly across SQL, notebooks, BI tools, and MCP.
* **Multi-Project Domains & OIDC/SSO:** Keycloak/OIDC integration with `Domain -> Project` isolation.

### Phase 4: Unstructured Refinery & Ecosystem Bridges (Year 2+)
* **Unstructured-to-Iceberg Refinery:** Declarative pipelines converting PDFs, transcripts, and documents into schema-enforced Iceberg tables using open-weight OCR/vision models with full source lineage.
* **Bidirectional Context Compilers:** Sync `context.yaml` with external catalogs (OpenMetadata, DataHub, Unity Catalog, AWS Context) to guarantee zero vendor lock-in.

---

## 6. Technical Architecture & Conventions (For OpenSpec / Claude Code)
* **Backend Control Plane & Catalog:** **Go** (or **Rust**) for single-binary distribution, fast HTTP/Arrow Flight handling, and low memory overhead; **SQLite** (default) / **PostgreSQL** (production) for catalog state and branch pointer metadata.
* **Data & Compute Worker:** Embedded **DuckDB** (with `iceberg`, `httpfs`, and `postgres` extensions) + Python runtime for `dlt`, `dbt`, and `Marimo` integration.
* **Frontend Studio:** **TypeScript + React + Vite + Tailwind CSS**, **Monaco Editor**, and **Apache Arrow JS / Perspective** for data grids.
* **API & Protocol Standards:**
  * Apache Iceberg REST Catalog OpenAPI specification
  * Model Context Protocol (MCP) over Streamable HTTP / SSE and `stdio`
  * Apache Arrow Flight SQL

---

## 7. Non-Functional Requirements & Guardrails
* **Zero JVM Requirement:** MVP must run without Java/Spark/Hadoop dependencies.
* **Cold-Start Performance:** `broadsword up` must reach healthy readiness in `< 10 seconds` on a standard developer laptop.
* **Strict Backward Compatibility:** All data written by Broadsword must remain readable by standard external Iceberg clients (Spark, Trino, PyIceberg, Snowflake external tables).
