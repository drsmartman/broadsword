use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{BroadswordError, Result};

#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let root = path.as_ref().canonicalize().map_err(|err| {
            BroadswordError::Message(format!(
                "cannot open workspace at {}: {err}",
                path.as_ref().display()
            ))
        })?;
        Ok(Self { root })
    }

    pub fn try_open(path: impl AsRef<Path>) -> Result<Self> {
        let candidate = path.as_ref();
        if !candidate.join("project.yaml").exists() {
            return Err(BroadswordError::Message(format!(
                "no project.yaml in {}",
                candidate.display()
            )));
        }
        let root = candidate.canonicalize().map_err(|err| {
            BroadswordError::Message(format!(
                "cannot resolve workspace at {}: {err}",
                candidate.display()
            ))
        })?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn project_path(&self) -> PathBuf {
        self.root.join("project.yaml")
    }

    pub fn context_path(&self) -> PathBuf {
        self.root.join("context.yaml")
    }

    pub fn state_dir(&self) -> PathBuf {
        self.root.join(".broadsword")
    }

    pub fn read_project_yaml(&self) -> Result<String> {
        Ok(fs::read_to_string(self.project_path())?)
    }

    pub fn read_context_yaml(&self) -> Result<String> {
        Ok(fs::read_to_string(self.context_path())?)
    }
}
