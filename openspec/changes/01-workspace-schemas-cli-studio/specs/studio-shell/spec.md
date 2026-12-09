# Spec Delta

## Purpose

Delivers the Broadsword Studio portal shell so every Milestone 0 capability has a visual surface: workspace overview, config inspection, and validation status beside the CLI.

## ADDED Requirements

### Requirement: Studio loads with runtime
The system SHALL serve a Studio web application from the local runtime so opening the configured base URL shows the Broadsword Studio shell without a separate static host for the default path.

#### Scenario: Open Studio after up
- **WHEN** the local runtime is healthy and the user opens `http://localhost:8080/`
- **THEN** the Studio shell renders with the Broadsword product name and workspace identity from `project.yaml`

### Requirement: Workspace overview panel
Studio SHALL display workspace name, schema versions, configured storage backend kinds, and runtime health status.

#### Scenario: Overview reflects project
- **WHEN** Studio loads for a valid workspace
- **THEN** the overview panel shows the workspace name and at least one configured storage backend kind

### Requirement: Config and validation views
Studio SHALL provide views to inspect `project.yaml` and `context.yaml` contents returned by the control plane and to display the latest validation result.

#### Scenario: Validation view shows pass
- **WHEN** manifests are valid and the user opens the Validation view
- **THEN** Studio shows a successful validation status for both manifests

#### Scenario: Validation view shows failures
- **WHEN** the control plane reports validation errors
- **THEN** Studio lists those errors in the Validation view
