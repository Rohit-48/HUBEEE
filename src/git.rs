use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use git2::{BranchType, Repository, Sort, StatusOptions};

use crate::models::GitInfo;

pub fn inspect(path: &Path) -> GitInfo {
    match Repository::open(path) {
        Ok(repo) => build_info(&repo),
        Err(_) => GitInfo::default(),
    }
}

fn build_info(repo: &Repository) -> GitInfo {
    let mut info = GitInfo {
        is_repo: true,
        ..GitInfo::default()
    };

    info.branch = repo
        .head()
        .ok()
        .and_then(|head| head.shorthand().map(ToOwned::to_owned));

    let mut options = StatusOptions::new();
    options
        .include_untracked(true)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);
    info.changed_files = repo.statuses(Some(&mut options)).map(|s| s.len()).unwrap_or(0);

    if let Some(branch) = info.branch.as_deref() {
        if let Ok(local) = repo.find_branch(branch, BranchType::Local) {
            if let Ok(upstream) = local.upstream() {
                if let (Ok(local_oid), Ok(upstream_oid)) = (
                    local.get().target().ok_or(git2::Error::from_str("missing local target")),
                    upstream.get().target().ok_or(git2::Error::from_str("missing upstream target")),
                ) {
                    if let Ok((ahead, behind)) = repo.graph_ahead_behind(local_oid, upstream_oid) {
                        info.ahead = ahead;
                        info.behind = behind;
                    }
                }
            }
        }
    }

    if let Ok(head) = repo.head() {
        if let Some(oid) = head.target() {
            if let Ok(commit) = repo.find_commit(oid) {
                info.last_commit_message = commit.summary().map(ToOwned::to_owned);
                let commit_time = commit.time().seconds();
                let now = Utc::now().timestamp();
                if now >= commit_time {
                    info.days_since_last_commit = Some((now - commit_time) / 86_400);
                }
            }
        }
    }

    let mut walk_count = 0;
    if let Ok(mut revwalk) = repo.revwalk() {
        let since = Utc::now().timestamp() - 30 * 86_400;
        let _ = revwalk.set_sorting(Sort::TIME);
        if revwalk.push_head().is_ok() {
            for oid in revwalk.filter_map(Result::ok).take(200) {
                let Ok(commit) = repo.find_commit(oid) else {
                    continue;
                };
                if commit.time().seconds() >= since {
                    walk_count += 1;
                } else {
                    break;
                }
            }
        }
    }
    info.recent_commit_count = walk_count;

    info
}

pub fn status_text(path: &Path) -> Result<String> {
    run_git(path, &["status", "--short", "--branch"])
}

pub fn pull(path: &Path) -> Result<String> {
    run_git(path, &["pull", "--ff-only"])
}

pub fn add_all(path: &Path) -> Result<String> {
    run_git(path, &["add", "."])
}

pub fn commit(path: &Path, message: &str) -> Result<String> {
    if message.trim().is_empty() {
        return Err(anyhow!("commit message cannot be empty"));
    }
    run_git(path, &["commit", "-m", message])
}

pub fn push(path: &Path) -> Result<String> {
    run_git(path, &["push"])
}

fn run_git(path: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(path)
        .output()
        .with_context(|| format!("failed to run git {}", args.join(" ")))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = if stdout.trim().is_empty() {
        stderr.trim().to_string()
    } else if stderr.trim().is_empty() {
        stdout.trim().to_string()
    } else {
        format!("{}\n{}", stdout.trim(), stderr.trim())
    };

    if output.status.success() {
        Ok(text)
    } else {
        Err(anyhow!(text))
    }
}
