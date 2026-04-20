use std::collections::{HashMap, HashSet};
use std::time::SystemTime;

use crate::models::{AnalyticsSummary, ProjectInfo, ProjectStatus};

pub fn summarize(projects: &[ProjectInfo]) -> AnalyticsSummary {
    let total_projects = projects.len();
    let active_projects = projects
        .iter()
        .filter(|project| project.metadata.status == ProjectStatus::Active)
        .count();
    let archived_projects = projects
        .iter()
        .filter(|project| project.metadata.status == ProjectStatus::Archived)
        .count();
    let tasks_completed = projects.iter().map(|project| project.metadata.done_tasks.len()).sum();
    let tasks_pending = projects
        .iter()
        .map(|project| project.metadata.todo.len() + project.metadata.doing.len())
        .sum();
    let most_used_type = most_used_type(projects);
    let touched_this_week = projects
        .iter()
        .filter(|project| was_touched_within(project.last_modified, 7))
        .count();
    let average_health_score = if projects.is_empty() {
        0
    } else {
        (projects.iter().map(|project| project.health.score as usize).sum::<usize>() / projects.len()) as u8
    };
    let stale_project_count = projects.iter().filter(|project| project.inactivity_level().is_some()).count();
    let coding_streak_days = coding_streak_estimate(projects);

    AnalyticsSummary {
        total_projects,
        active_projects,
        archived_projects,
        tasks_completed,
        tasks_pending,
        most_used_type,
        touched_this_week,
        average_health_score,
        stale_project_count,
        coding_streak_days,
    }
}

fn most_used_type(projects: &[ProjectInfo]) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for project in projects {
        *counts.entry(project.kind.label()).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(kind, _)| kind.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn was_touched_within(time: Option<SystemTime>, days: u64) -> bool {
    time.and_then(|value| value.elapsed().ok())
        .is_some_and(|age| age.as_secs() <= days * 86_400)
}

fn coding_streak_estimate(projects: &[ProjectInfo]) -> usize {
    let mut touched_days = HashSet::new();
    for project in projects {
        let Some(age) = project.last_modified.and_then(|value| value.elapsed().ok()) else {
            continue;
        };
        touched_days.insert(age.as_secs() / 86_400);
    }

    let mut streak = 0;
    while touched_days.contains(&(streak as u64)) {
        streak += 1;
    }
    streak
}
