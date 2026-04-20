use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{anyhow, Context, Result};

pub fn open_project(path: &Path) -> Result<String> {
    if command_exists("code") {
        spawn_detached("code", &[path.to_string_lossy().as_ref()])?;
        return Ok("opened in VS Code".to_string());
    }

    if command_exists("nvim") {
        let status = Command::new("nvim")
            .arg(path)
            .status()
            .context("failed to open nvim")?;
        if status.success() {
            return Ok("returned from nvim".to_string());
        }
        return Err(anyhow!("nvim exited with status {status}"));
    }

    Ok(format!("open manually: cd {}", path.display()))
}

pub fn launch_dev_server(path: &Path) -> Result<String> {
    let command = if path.join("package.json").exists() {
        Some(("npm", vec!["run", "dev"]))
    } else if path.join("Cargo.toml").exists() {
        Some(("cargo", vec!["run"]))
    } else if path.join("go.mod").exists() {
        Some(("go", vec!["run", "."]))
    } else {
        None
    };

    let Some((program, args)) = command else {
        return Err(anyhow!("no known dev server command for this project"));
    };

    if !command_exists(program) {
        return Err(anyhow!("{program} is not available in PATH"));
    }

    Command::new(program)
        .args(args)
        .current_dir(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("failed to launch {program}"))?;

    Ok(format!("launched {program} in {}", path.display()))
}

pub fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {command} >/dev/null 2>&1"))
        .status()
        .is_ok_and(|status| status.success())
}

fn spawn_detached(program: &str, args: &[&str]) -> Result<()> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("failed to open {program}"))?;
    Ok(())
}
