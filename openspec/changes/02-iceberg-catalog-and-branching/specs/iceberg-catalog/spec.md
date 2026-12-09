# Spec Delta

## Purpose

Provides an embedded lakehouse catalog so Broadsword can store namespaces, tables, and snapshot metadata locally and expose an Iceberg REST–compatible surface for engines and Studio.

## ADDED Requirements

### Requirement: Persistent catalog store
The system SHALL persist namespaces, tables, and snapshots in a SQLite database under the workspace `.broadsword/` directory and initialize an empty catalog with a `main` branch on first start.

#### Scenario: Catalog initializes on up
- **WHEN** `broadsword up` starts a valid workspace for the first time
- **THEN** a catalog database exists under `.broadsword/` and the catalog reports branch `main`

### Requirement: Namespace and table management
The system SHALL allow creating and listing namespaces and tables, and loading table metadata for the active branch’s snapshot pointer.

#### Scenario: Create namespace and table
- **WHEN** a client creates namespace `analytics` and table `analytics.events` with a schema
- **THEN** listing namespaces includes `analytics` and loading `analytics.events` returns the table schema

### Requirement: Iceberg REST compatible subset
The system SHALL expose Iceberg REST Catalog endpoints under `/catalog/v1` for config, namespace list/create, and table list/create/load sufficient for Broadsword Studio and CLI workflows.

#### Scenario: List namespaces via REST
- **WHEN** a client calls `GET /catalog/v1/namespaces`
- **THEN** the response includes the catalog’s namespaces in Iceberg REST–compatible JSON shape
