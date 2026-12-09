# Spec Delta

## Purpose

Provides the `broadsword` CLI so developers can create a workspace, validate manifests, and start the local control plane that powers Studio without assembling glue themselves.

## ADDED Requirements

### Requirement: Initialize workspace
The system SHALL provide `broadsword init <name>` that creates a workspace directory containing starter manifests and a local data directory layout.

#### Scenario: Init creates workspace
- **WHEN** a user runs `broadsword init my-lakehouse` in an empty parent directory
- **THEN** the directory `my-lakehouse` is created with `project.yaml`, `context.yaml`, and a `.broadsword/` state directory

#### Scenario: Init refuses non-empty target
- **WHEN** a user runs `broadsword init` against a directory that already contains conflicting Broadsword files
- **THEN** the command exits non-zero without overwriting existing manifests

### Requirement: Validate manifests
The system SHALL provide `broadsword validate` that loads and validates `project.yaml` and `context.yaml` from the current workspace and prints a pass/fail summary.

#### Scenario: Validate succeeds
- **WHEN** the user runs `broadsword validate` in a workspace with valid manifests
- **THEN** the command exits zero and reports that both files passed validation

#### Scenario: Validate fails
- **WHEN** the user runs `broadsword validate` with an invalid `project.yaml`
- **THEN** the command exits non-zero and prints the validation errors

### Requirement: Start local runtime
The system SHALL provide `broadsword up` that starts the local control plane, serves Studio, and exposes a health endpoint that becomes ready in under 10 seconds on a typical developer laptop.

#### Scenario: Up reaches healthy
- **WHEN** the user runs `broadsword up` in a valid workspace
- **THEN** `GET /healthz` returns success and Studio is reachable on the configured HTTP port (default 8080)

#### Scenario: Up refuses invalid workspace
- **WHEN** the user runs `broadsword up` with invalid manifests
- **THEN** the process exits non-zero before binding the server and reports validation errors
