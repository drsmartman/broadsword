use std::fs;
use std::path::Path;

use crate::error::{BroadswordError, Result};

pub const BRANCHES_FILE: &str = "branches.txt";

const HEADER: &str = "# Data branch names shared with Git.\n\
# The catalog copy stays on this machine. Studio and agents read this list.\n";

pub fn check_branch_name(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('/')
        && !name.ends_with('/')
        && !name.contains("//")
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'));
    if ok {
        Ok(())
    } else {
        Err(BroadswordError::Message(format!(
            "branch name '{name}' cannot be stored in branches.txt"
        )))
    }
}

pub fn read_branch_names(root: &Path) -> Result<Vec<String>> {
    let path = root.join(BRANCHES_FILE);
    if !path.exists() {
        return Ok(vec!["main".into()]);
    }
    let raw = fs::read_to_string(&path)?;
    Ok(normalize_names(parse_names(&raw)))
}

pub fn append_branch_name(root: &Path, name: &str) -> Result<bool> {
    check_branch_name(name)?;
    let mut names = read_branch_names(root)?;
    if names.iter().any(|existing| existing == name) {
        write_branch_list(root, &names)?;
        return Ok(false);
    }
    names.push(name.to_string());
    write_branch_list(root, &names)?;
    Ok(true)
}

pub fn remove_branch_name(root: &Path, name: &str) -> Result<()> {
    if name == "main" {
        return Err(BroadswordError::Message(
            "cannot remove main from branches.txt".into(),
        ));
    }
    let names = read_branch_names(root)?
        .into_iter()
        .filter(|existing| existing != name)
        .collect::<Vec<_>>();
    write_branch_list(root, &names)
}

pub fn write_branch_list(root: &Path, names: &[String]) -> Result<()> {
    let names = normalize_names(names.iter().cloned());
    fs::write(root.join(BRANCHES_FILE), render(&names))?;
    Ok(())
}

fn parse_names(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

fn normalize_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out = vec!["main".to_string()];
    for name in names {
        if name == "main" || out.iter().any(|existing| existing == &name) {
            continue;
        }
        out.push(name);
    }
    out
}

fn render(names: &[String]) -> String {
    let mut body = HEADER.to_string();
    for name in names {
        body.push_str(name);
        body.push('\n');
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn append_writes_main_and_the_new_name_once() {
        let dir = tempdir().unwrap();
        assert!(append_branch_name(dir.path(), "feat/mrr").unwrap());
        assert!(!append_branch_name(dir.path(), "feat/mrr").unwrap());
        let text = fs::read_to_string(dir.path().join(BRANCHES_FILE)).unwrap();
        assert!(text.contains("The catalog copy stays on this machine."));
        assert_eq!(
            read_branch_names(dir.path()).unwrap(),
            vec!["main".to_string(), "feat/mrr".to_string()]
        );
        assert_eq!(text.matches("feat/mrr").count(), 1);
    }

    #[test]
    fn missing_file_reads_as_main() {
        let dir = tempdir().unwrap();
        assert_eq!(read_branch_names(dir.path()).unwrap(), vec!["main".to_string()]);
    }

    #[test]
    fn rejects_names_that_are_not_a_clean_git_line() {
        let dir = tempdir().unwrap();
        assert!(check_branch_name("feat/mrr").is_ok());
        assert!(append_branch_name(dir.path(), "feat mrr").is_err());
        assert!(append_branch_name(dir.path(), "../main").is_err());
        assert!(!dir.path().join(BRANCHES_FILE).exists());
    }

    #[test]
    fn remove_drops_the_name_and_keeps_main() {
        let dir = tempdir().unwrap();
        append_branch_name(dir.path(), "feat/mrr").unwrap();
        remove_branch_name(dir.path(), "feat/mrr").unwrap();
        assert_eq!(read_branch_names(dir.path()).unwrap(), vec!["main".to_string()]);
        assert!(remove_branch_name(dir.path(), "main").is_err());
    }
}
