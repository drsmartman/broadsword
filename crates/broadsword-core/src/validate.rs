use serde::{Deserialize, Serialize};

use crate::context::{ContextManifest, CONTEXT_SCHEMA_VERSION};
use crate::project::{ProjectManifest, PROJECT_SCHEMA_VERSION};
use crate::workspace::Workspace;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValidationReport {
    pub ok: bool,
    pub project_ok: bool,
    pub context_ok: bool,
    pub issues: Vec<ValidationIssue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectManifest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<ContextManifest>,
}

impl ValidationReport {
    pub fn failure(issues: Vec<ValidationIssue>) -> Self {
        let project_ok = !issues.iter().any(|i| i.path.starts_with("project.yaml"));
        let context_ok = !issues.iter().any(|i| i.path.starts_with("context.yaml"));
        Self {
            ok: false,
            project_ok,
            context_ok,
            issues,
            project: None,
            context: None,
        }
    }
}

pub fn validate_workspace(workspace: &Workspace) -> ValidationReport {
    let mut issues = Vec::new();
    let mut project = None;
    let mut context = None;

    match workspace.read_project_yaml() {
        Ok(raw) => match serde_yaml::from_str::<ProjectManifest>(&raw) {
            Ok(manifest) => {
                if manifest.schema_version != PROJECT_SCHEMA_VERSION {
                    issues.push(ValidationIssue {
                        path: "project.yaml.schema_version".into(),
                        message: format!(
                            "unsupported schema_version {}; expected {}",
                            manifest.schema_version, PROJECT_SCHEMA_VERSION
                        ),
                    });
                }
                if manifest.name.trim().is_empty() {
                    issues.push(ValidationIssue {
                        path: "project.yaml.name".into(),
                        message: "name must not be empty".into(),
                    });
                }
                if manifest.storage.is_empty() {
                    issues.push(ValidationIssue {
                        path: "project.yaml.storage".into(),
                        message: "at least one storage backend is required".into(),
                    });
                }
                project = Some(manifest);
            }
            Err(err) => issues.push(ValidationIssue {
                path: "project.yaml".into(),
                message: format!("invalid YAML: {err}"),
            }),
        },
        Err(err) => issues.push(ValidationIssue {
            path: "project.yaml".into(),
            message: format!("cannot read file: {err}"),
        }),
    }

    match workspace.read_context_yaml() {
        Ok(raw) => match serde_yaml::from_str::<ContextManifest>(&raw) {
            Ok(manifest) => {
                if manifest.schema_version != CONTEXT_SCHEMA_VERSION {
                    issues.push(ValidationIssue {
                        path: "context.yaml.schema_version".into(),
                        message: format!(
                            "unsupported schema_version {}; expected {}",
                            manifest.schema_version, CONTEXT_SCHEMA_VERSION
                        ),
                    });
                }
                context = Some(manifest);
            }
            Err(err) => issues.push(ValidationIssue {
                path: "context.yaml".into(),
                message: format!("invalid YAML: {err}"),
            }),
        },
        Err(err) => issues.push(ValidationIssue {
            path: "context.yaml".into(),
            message: format!("cannot read file: {err}"),
        }),
    }

    let project_ok = !issues.iter().any(|i| i.path.starts_with("project.yaml"));
    let context_ok = !issues.iter().any(|i| i.path.starts_with("context.yaml"));
    let ok = issues.is_empty();

    ValidationReport {
        ok,
        project_ok,
        context_ok,
        issues,
        project: if project_ok { project } else { None },
        context: if context_ok { context } else { None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates;
    use crate::workspace::Workspace;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn validates_templates() {
        let dir = tempdir().unwrap();
        let root = dir.path().join("demo");
        templates::init_workspace(&root, "demo").unwrap();
        let ws = Workspace::open(&root).unwrap();
        let report = validate_workspace(&ws);
        assert!(report.ok, "{:?}", report.issues);
        assert_eq!(report.project.as_ref().unwrap().name, "demo");
    }

    #[test]
    fn rejects_missing_name() {
        let dir = tempdir().unwrap();
        let root = dir.path().join("bad");
        templates::init_workspace(&root, "bad").unwrap();
        fs::write(
            root.join("project.yaml"),
            "schema_version: 1\nname: \"\"\nstorage:\n  - kind: local\n    name: lake\n    path: ./data\n",
        )
        .unwrap();
        let ws = Workspace::open(&root).unwrap();
        let report = validate_workspace(&ws);
        assert!(!report.ok);
        assert!(!report.project_ok);
    }
}
