# Spec Delta

## Purpose

Extends Broadsword Studio so users can browse the lakehouse tree and switch catalog branches without leaving the portal.

## ADDED Requirements

### Requirement: Lakehouse explorer
Studio SHALL provide an Explorer view listing namespaces, tables, and per-table snapshot ids for the selected branch.

#### Scenario: Explorer shows tables
- **WHEN** the catalog contains namespace `analytics` with table `events` and the user opens Explorer
- **THEN** Studio shows `analytics` and `events` for the current branch

### Requirement: Global branch switcher
Studio SHALL show a branch selector in the top bar that lists catalog branches and updates subsequent catalog and SQL requests to use the selected branch.

#### Scenario: Switch branch in UI
- **WHEN** the user selects `feat/mrr` in the branch switcher
- **THEN** Explorer and API calls use branch `feat/mrr`
