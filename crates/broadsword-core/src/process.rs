use std::path::Path;
use std::process::Command;

use crate::error::{BroadswordError, Result};

pub fn runner_command(runner: &str) -> Option<(&'static str, Vec<&'static str>)> {
    match runner {
        "dbt" => Some(("dbt", vec!["build"])),
        "dlt" => Some(("python", vec!["-m", "dlt"])),
        _ => None,
    }
}

pub fn run_tool(program: &str, args: &[&str], dir: &Path) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|err| BroadswordError::Message(format!("failed to start {program}: {err}")))?;
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    if !output.stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    if !output.status.success() {
        return Err(BroadswordError::Message(format!(
            "{program} exited {}: {text}",
            output.status
        )));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runners_map_to_commands() {
        assert_eq!(runner_command("dbt").unwrap().0, "dbt");
        assert_eq!(runner_command("dlt").unwrap().1, vec!["-m", "dlt"]);
        assert!(runner_command("sql").is_none());
    }

    #[test]
    fn echo_runner_returns_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let text = run_tool("echo", &["broadsword"], dir.path()).unwrap();
        assert!(text.contains("broadsword"));
    }
}
