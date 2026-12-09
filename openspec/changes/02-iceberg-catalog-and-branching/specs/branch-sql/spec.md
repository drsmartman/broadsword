# Spec Delta

## Purpose

Executes analytical SQL against the active catalog branch using embedded DuckDB so humans and agents can query and mutate lakehouse tables without leaving Broadsword.

## ADDED Requirements

### Requirement: Branch-scoped query execution
The system SHALL execute SQL against tables as resolved by the active branch’s snapshot pointers, selectable via API header `X-Broadsword-Branch` or an explicit request field (default `main`).

#### Scenario: Query on feature branch
- **WHEN** a client runs `SELECT count(*) FROM analytics.events` with branch `feat/mrr`
- **THEN** results reflect only the snapshot referenced by `feat/mrr` for that table

### Requirement: SQL API
The system SHALL expose `POST /api/v1/sql` accepting a SQL statement and optional branch, returning columns, rows, and the branch used.

#### Scenario: Successful select
- **WHEN** a valid SELECT is posted for an existing table on `main`
- **THEN** the response includes column names and row data

### Requirement: Branch-local writes
Write statements that create or replace table data SHALL commit a new snapshot and advance only the active branch’s pointer for affected tables.

#### Scenario: Insert advances branch only
- **WHEN** rows are inserted on `feat/mrr` into a registered table
- **THEN** `feat/mrr` points at a new snapshot and `main` continues to point at the previous snapshot
