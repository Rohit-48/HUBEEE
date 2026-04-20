use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Context, Result};
use serde_json::Value;
use walkdir::{DirEntry, WalkDir};

use crate::{dependencies, git, health};
use crate::models::{ProjectInfo, ProjectKind};
use crate::storage::MetadataStore;

pub fn scan(root: &Path, store: &mut MetadataStore) -> Result<Vec<ProjectInfo>> {
    if !root.exists() {
        fs::create_dir_all(root).with_context(|| format!("failed to create root {}", root.display()))?;
    }

    let mut projects = Vec::new();
    let mut live_paths = HashSet::new();

    let entries = fs::read_dir(root).with_context(|| format!("failed to read root {}", root.display()))?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() || is_hidden(&path) {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();
        let metadata = store.get_or_create(&path, name);
        live_paths.insert(path.clone());
        let kind = detect_kind(&path);
        let git = git::inspect(&path);
        let dependencies = dependencies::inspect(&path);
        let last_modified = latest_modified(&path);
        let health = health::calculate(&metadata, &path, &git, &dependencies, last_modified);
        let recent_files = recent_files(&path, 8);

        projects.push(ProjectInfo {
            metadata,
            kind,
            git,
            dependencies,
            health,
            last_modified,
            recent_files,
        });
    }

    store.retain_paths(&live_paths);
    projects.sort_by(|a, b| {
        b.metadata
            .starred
            .cmp(&a.metadata.starred)
            .then_with(|| a.metadata.name.to_lowercase().cmp(&b.metadata.name.to_lowercase()))
    });
    Ok(projects)
}

fn detect_kind(path: &Path) -> ProjectKind {
    if path.join("Cargo.toml").exists() {
        return ProjectKind::Rust;
    }
    if path.join("go.mod").exists() {
        return ProjectKind::Go;
    }
    if path.join("requirements.txt").exists() || path.join("pyproject.toml").exists() {
        return ProjectKind::Python;
    }
    if path.join("CMakeLists.txt").exists() {
        return ProjectKind::Cpp;
    }
    if path.join("package.json").exists() {
        return detect_node_kind(path);
    }
    if path.join(".git").exists() {
        return ProjectKind::Git;
    }
    ProjectKind::Unknown
}

fn detect_node_kind(path: &Path) -> ProjectKind {
    let package_json = path.join("package.json");
    let Ok(data) = fs::read_to_string(package_json) else {
        return ProjectKind::Node;
    };
    let Ok(value) = serde_json::from_str::<Value>(&data) else {
        return ProjectKind::Node;
    };

    let has_dep = |name: &str| -> bool {
        value
            .get("dependencies")
            .and_then(Value::as_object)
            .is_some_and(|deps| deps.contains_key(name))
            || value
                .get("devDependencies")
                .and_then(Value::as_object)
                .is_some_and(|deps| deps.contains_key(name))
    };

    if has_dep("next") {
        ProjectKind::Next
    } else if has_dep("react") {
        ProjectKind::React
    } else {
        ProjectKind::Node
    }
}

fn latest_modified(path: &Path) -> Option<SystemTime> {
    let mut latest = fs::metadata(path).and_then(|m| m.modified()).ok();
    for entry in WalkDir::new(path)
        .max_depth(3)
        .into_iter()
        .filter_entry(|entry| !is_ignored(entry))
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let modified = entry.metadata().ok().and_then(|m| m.modified().ok());
        latest = match (latest, modified) {
            (Some(current), Some(candidate)) if candidate > current => Some(candidate),
            (None, Some(candidate)) => Some(candidate),
            (current, _) => current,
        };
    }
    latest
}

fn recent_files(path: &Path, limit: usize) -> Vec<PathBuf> {
    let mut files = WalkDir::new(path)
        .max_depth(4)
        .into_iter()
        .filter_entry(|entry| !is_ignored(entry))
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let modified = entry.metadata().ok().and_then(|m| m.modified().ok())?;
            Some((entry.path().to_path_buf(), modified))
        })
        .collect::<Vec<_>>();

    files.sort_by(|a, b| b.1.cmp(&a.1));
    files
        .into_iter()
        .take(limit)
        .map(|(file, _)| file.strip_prefix(path).unwrap_or(&file).to_path_buf())
        .collect()
}

fn is_ignored(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    matches!(
        name.as_ref(),
        ".git" | "target" | "node_modules" | ".next" | "dist" | "build" | ".venv" | "__pycache__"
    )
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.'))
}
