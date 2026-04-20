use std::path::Path;
use std::time::SystemTime;

use crate::models::{DependencyInfo, GitInfo, HealthCategory, HealthFactor, HealthScore, ProjectMetadata, ProjectStatus};

pub fn calculate(
    metadata: &ProjectMetadata,
    path: &Path,
    git: &GitInfo,
    dependencies: &DependencyInfo,
    last_modified: Option<SystemTime>,
) -> HealthScore {
    let mut score: i16 = 50;
    let mut factors = Vec::new();

    add(&mut score, &mut factors, "baseline", 50, "starting score");

    match inactivity_days(last_modified) {
        Some(0..=6) => add(&mut score, &mut factors, "recent activity", 15, "modified this week"),
        Some(7..=29) => add(&mut score, &mut factors, "recent activity", 8, "modified this month"),
        Some(30..=59) => add(&mut score, &mut factors, "stale activity", -10, "no file changes for 30+ days"),
        Some(60..=89) => add(&mut score, &mut factors, "abandoned activity", -20, "no file changes for 60+ days"),
        Some(90..) => add(&mut score, &mut factors, "fossil activity", -30, "no file changes for 90+ days"),
        None => add(&mut score, &mut factors, "unknown activity", -8, "last modified time unavailable"),
    }

    if path.join("README.md").exists() || path.join("readme.md").exists() {
        add(&mut score, &mut factors, "readme", 8, "README present");
    } else {
        add(&mut score, &mut factors, "readme", -6, "README missing");
    }

    if git.is_repo {
        add(&mut score, &mut factors, "git repository", 8, "git repo detected");
    } else {
        add(&mut score, &mut factors, "git repository", -10, "not a git repo");
    }

    match git.days_since_last_commit {
        Some(0..=14) => add(&mut score, &mut factors, "recent commits", 10, "commit activity in the last 2 weeks"),
        Some(15..=60) => add(&mut score, &mut factors, "recent commits", 4, "commit activity in the last 60 days"),
        Some(_) => add(&mut score, &mut factors, "recent commits", -8, "no recent commits"),
        None if git.is_repo => add(&mut score, &mut factors, "recent commits", -4, "commit history unavailable"),
        None => {}
    }

    let open_tasks = metadata.todo.len() + metadata.doing.len();
    match open_tasks {
        0 => add(&mut score, &mut factors, "open tasks", 4, "no open tasks"),
        1..=5 => add(&mut score, &mut factors, "open tasks", 2, "manageable task load"),
        6..=12 => add(&mut score, &mut factors, "open tasks", -5, "large task queue"),
        _ => add(&mut score, &mut factors, "open tasks", -10, "heavy task backlog"),
    }

    if metadata.done_tasks.len() >= open_tasks && !metadata.done_tasks.is_empty() {
        add(&mut score, &mut factors, "completed tasks", 6, "completed tasks balance open work");
    }

    if metadata.notes.trim().is_empty() {
        add(&mut score, &mut factors, "notes", -4, "notes missing");
    } else {
        add(&mut score, &mut factors, "notes", 5, "notes captured");
    }

    if path.join("tests").exists() || path.join("test").exists() || path.join("__tests__").exists() {
        add(&mut score, &mut factors, "tests", 8, "test folder present");
    } else {
        add(&mut score, &mut factors, "tests", -4, "test folder missing");
    }

    if dependencies.file.is_some() {
        add(&mut score, &mut factors, "dependencies", 5, "dependency manifest detected");
    }

    if metadata.status == ProjectStatus::Archived {
        add(&mut score, &mut factors, "archived", -35, "project is archived");
    }

    let clamped = score.clamp(0, 100) as u8;
    HealthScore {
        score: clamped,
        category: category(clamped),
        factors,
    }
}

fn add(score: &mut i16, factors: &mut Vec<HealthFactor>, label: &str, impact: i16, detail: &str) {
    if label != "baseline" {
        *score += impact;
    }
    factors.push(HealthFactor {
        label: label.to_string(),
        impact,
        detail: detail.to_string(),
    });
}

fn category(score: u8) -> HealthCategory {
    match score {
        80..=100 => HealthCategory::Excellent,
        60..=79 => HealthCategory::Good,
        40..=59 => HealthCategory::Warning,
        _ => HealthCategory::Critical,
    }
}

fn inactivity_days(last_modified: Option<SystemTime>) -> Option<u64> {
    last_modified
        .and_then(|time| time.elapsed().ok())
        .map(|age| age.as_secs() / 86_400)
}
