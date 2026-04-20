use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::models::{DependencyInfo, DependencyManager};

pub fn inspect(path: &Path) -> DependencyInfo {
    if path.join("Cargo.toml").exists() {
        return DependencyInfo {
            manager: DependencyManager::Cargo,
            file: Some("Cargo.toml".to_string()),
            package_count: count_cargo_dependencies(path),
            lockfile_present: path.join("Cargo.lock").exists(),
            outdated_supported: true,
        };
    }

    if path.join("package.json").exists() {
        return DependencyInfo {
            manager: DependencyManager::Npm,
            file: Some("package.json".to_string()),
            package_count: count_package_json_dependencies(path),
            lockfile_present: ["package-lock.json", "pnpm-lock.yaml", "yarn.lock", "bun.lockb"]
                .iter()
                .any(|file| path.join(file).exists()),
            outdated_supported: true,
        };
    }

    if path.join("pyproject.toml").exists() {
        return DependencyInfo {
            manager: DependencyManager::Poetry,
            file: Some("pyproject.toml".to_string()),
            package_count: count_pyproject_dependencies(path),
            lockfile_present: path.join("poetry.lock").exists() || path.join("uv.lock").exists(),
            outdated_supported: false,
        };
    }

    if path.join("requirements.txt").exists() {
        return DependencyInfo {
            manager: DependencyManager::Pip,
            file: Some("requirements.txt".to_string()),
            package_count: count_requirements(path),
            lockfile_present: false,
            outdated_supported: false,
        };
    }

    DependencyInfo::default()
}

fn count_package_json_dependencies(path: &Path) -> usize {
    fs::read_to_string(path.join("package.json"))
        .ok()
        .and_then(|data| serde_json::from_str::<Value>(&data).ok())
        .map(|value| {
            ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]
                .iter()
                .filter_map(|key| value.get(key).and_then(Value::as_object))
                .map(|deps| deps.len())
                .sum()
        })
        .unwrap_or(0)
}

fn count_requirements(path: &Path) -> usize {
    fs::read_to_string(path.join("requirements.txt"))
        .map(|data| {
            data.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .count()
        })
        .unwrap_or(0)
}

fn count_cargo_dependencies(path: &Path) -> usize {
    count_toml_dependency_like_lines(&path.join("Cargo.toml"), &["[dependencies]", "[dev-dependencies]", "[build-dependencies]"])
}

fn count_pyproject_dependencies(path: &Path) -> usize {
    count_toml_dependency_like_lines(
        &path.join("pyproject.toml"),
        &["[project.dependencies]", "[tool.poetry.dependencies]", "[tool.poetry.group.dev.dependencies]"],
    )
}

fn count_toml_dependency_like_lines(path: &Path, sections: &[&str]) -> usize {
    let Ok(data) = fs::read_to_string(path) else {
        return 0;
    };
    let mut in_section = false;
    let mut count = 0;

    for line in data.lines().map(str::trim) {
        if line.starts_with('[') {
            in_section = sections.iter().any(|section| line == *section);
            continue;
        }
        if in_section && !line.is_empty() && !line.starts_with('#') && line.contains('=') {
            count += 1;
        }
    }

    count
}
