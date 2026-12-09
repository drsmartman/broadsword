# Spec Delta

## Purpose

Defines Git-tracked workspace manifests (`project.yaml` and `context.yaml`) so humans and agents share one validated source of truth for storage, sources, policies, and semantic context.

## ADDED Requirements

### Requirement: Project manifest schema
The system SHALL accept a `project.yaml` that declares workspace name, storage backends, optional federated databases, compute limits, and role policies, and SHALL reject unknown required fields with actionable errors.

#### Scenario: Valid project manifest
- **WHEN** a workspace contains a well-formed `project.yaml` matching the supported schema version
- **THEN** validation succeeds and reports the workspace name and configured storage backend kinds

#### Scenario: Invalid project manifest
- **WHEN** `project.yaml` is missing a required field or uses an unsupported schema version
- **THEN** validation fails with a path-aware error message identifying the problem

### Requirement: Context manifest schema
The system SHALL accept a `context.yaml` that declares domains, table and column descriptions, entity relationships, metric formulas, PII tags, and verified example SQL queries.

#### Scenario: Valid context with PII tags
- **WHEN** `context.yaml` marks a column with `pii: true`
- **THEN** validation succeeds and the tagged column is retained in the parsed context model

#### Scenario: Malformed context manifest
- **WHEN** `context.yaml` contains invalid YAML or an unsupported schema version
- **THEN** validation fails with a clear error identifying the file and issue

### Requirement: Init templates
The system SHALL generate starter `project.yaml` and `context.yaml` files from templates when a workspace is initialized.

#### Scenario: Fresh workspace templates
- **WHEN** a user initializes a new workspace
- **THEN** both manifests exist on disk with schema version set and placeholder values suitable for local filesystem or MinIO storage
