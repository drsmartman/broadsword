# Broadsword user guide

Broadsword is a studio over an Iceberg lakehouse. You keep business context in Git, change data on a branch, and let agents in through rules they cannot skip.

`broadsword init` seeds `analytics.example_events` with two rows. `email` is tagged `pii: true` in `context.yaml`. This guide follows that table. Studio opens on a product home. Open the workspace, then use **Tour** in the header, or open **Guide**, to walk the same path on screen.

## Open the workspace

From the repo:

```bash
cargo run -p broadsword -- init my-lakehouse
cd my-lakehouse
cargo run -p broadsword -- up --studio-dir ../studio/dist
```

Open http://localhost:8080.

If the control plane is not running, Studio opens a sample workspace with the same table, a `feat/mrr` branch, and the same guardrails, so you can still click through.

## 1. See the workspace

Overview is the workspace `init` created. The name, storage, and schema versions come from `project.yaml` and `context.yaml`.

`project.yaml` says where the data lives and who may write production. `context.yaml` holds the business meaning: domains, column notes, metrics, and PII tags. On the seed table, `email` is tagged `pii: true`.

## 2. Branch before you change data

A branch is a named set of Iceberg snapshot pointers. Creating one leaves the table files where they are. `main` is the production branch. The name is written to `branches.txt`.

In Explorer, type a name such as `feat/mrr` and create it from the current branch. Then choose that branch in the header. Every SQL query, diff, and notebook follows the header selection.

```bash
broadsword branch create feat/mrr
broadsword branch list
```

## 3. Query the branch you are on

The SQL workbench runs against the branch in the header. The editor starts on the seed table.

```sql
SELECT * FROM analytics.example_events
```

You should see two rows. A write on a feature branch stays off `main` until you merge.

## 4. Read the diff before you merge

Diff compares the header branch with `main`. It lists tables whose snapshot moved, then the rows added or removed.

On `main` the page asks you to switch to a feature branch. In the sample workspace, `feat/mrr` already has `analytics.mrr` ahead of `main`, so the row delta is visible as soon as you switch.

```bash
broadsword diff feat/mrr
broadsword branch merge feat/mrr --into main
```

## 5. These rules hold for agents

Governance is the door for agents.

- An agent session cannot write `main`.
- Columns tagged `pii: true` are masked for the agent role. On the seed data, that column is `email`.
- Queries stop at the timeout and byte-scan limits from `project.yaml`.

Connect Cursor or Claude with:

```bash
broadsword mcp
```

or at `http://127.0.0.1:8080/mcp`. The engineer role can write `main` and can see PII.

## The rest of Studio

Pipelines, Notebook, Config, and Validation sit beside this path. Config shows the two YAML files. Validation lints them. Replay the on-screen tour from the **Tour** button in the header.
