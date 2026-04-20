use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::models::{ProjectInfo, ProjectStatus};

pub fn inactive_projects(projects: &[ProjectInfo]) -> Vec<&ProjectInfo> {
    projects
        .iter()
        .filter(|project| project.inactivity_level().is_some() || project.metadata.status == ProjectStatus::Archived)
        .collect()
}

pub fn export_report(path: &Path, projects: &[ProjectInfo]) -> Result<()> {
    let mut lines = vec!["# DevHub Graveyard Report".to_string(), String::new()];
    for project in inactive_projects(projects) {
        let days = project
            .inactivity_days()
            .map(|days| days.to_string())
            .unwrap_or_else(|| "?".to_string());
        let level = project
            .inactivity_level()
            .map(|level| level.to_string())
            .unwrap_or_else(|| "archived".to_string());
        lines.push(format!(
            "- {} | {} | {} days inactive | {}",
            project.metadata.name,
            level,
            days,
            project.metadata.path.display()
        ));
    }
    fs::write(path, lines.join("\n")).with_context(|| format!("failed to write {}", path.display()))
}
