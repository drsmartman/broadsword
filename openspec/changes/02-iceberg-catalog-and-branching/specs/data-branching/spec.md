# Spec Delta

## Purpose

Enables Git-like, zero-copy data branches by copying snapshot pointers per table without duplicating underlying data files, with conflict detection on merge to `main`.

## ADDED Requirements

### Requirement: Branch lifecycle
The system SHALL support creating, listing, switching, diffing, merging, and deleting catalog branches by cloning or updating per-table snapshot pointers.

#### Scenario: Create feature branch
- **WHEN** a user creates branch `feat/mrr` from `main`
- **THEN** the new branch references the same table snapshots as `main` without copying data files

#### Scenario: Delete non-main branch
- **WHEN** a user deletes branch `feat/mrr`
- **THEN** the branch no longer appears in the branch list and `main` remains unchanged

### Requirement: Zero-copy semantics
Creating a branch MUST NOT duplicate parquet or other data files; only metadata pointers are copied.

#### Scenario: Branch create leaves data untouched
- **WHEN** a branch is created from `main` for a table that has data files
- **THEN** both branches resolve to the same snapshot id and data file paths

### Requirement: Conflict-aware merge
Merging a branch into `main` SHALL fast-forward table refs when `main` has not moved, and SHALL fail with clear diagnostics when `main` advanced on an overlapping table.

#### Scenario: Clean merge
- **WHEN** `feat/mrr` advances a table and `main` still points at the pre-branch snapshot for that table
- **THEN** merge updates `main` to the feature branch snapshot for that table

#### Scenario: Conflicting merge
- **WHEN** both `main` and `feat/mrr` advanced the same table from a shared base
- **THEN** merge fails and reports the conflicting table name(s)

### Requirement: Branch CLI
The system SHALL provide `broadsword branch` subcommands for create, list, switch, merge, and delete, plus `broadsword diff` to compare a branch against `main` (or a specified base).

#### Scenario: CLI list and create
- **WHEN** a user runs `broadsword branch create feat/mrr` then `broadsword branch list`
- **THEN** the list includes both `main` and `feat/mrr`
