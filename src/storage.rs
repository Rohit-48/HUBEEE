use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::{ensure_config_dir, projects_path};
use crate::models::{ProjectMetadata, ProjectStore};

#[derive(Debug, Clone)]
pub struct MetadataStore {
    projects: HashMap<String, ProjectMetadata>,
}

impl MetadataStore {
    pub fn load() -> Result<Self> {
        let path = projects_path();
        if !path.exists() {
            return Ok(Self {
                projects: HashMap::new(),
            });
        }

        let data = fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
        let store: ProjectStore =
            serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))?;
        let projects = store
            .projects
            .into_iter()
            .map(|project| (path_key(&project.path), project))
            .collect();

        Ok(Self { projects })
    }

    pub fn save(&self) -> Result<()> {
        ensure_config_dir()?;
        let mut projects: Vec<_> = self.projects.values().cloned().collect();
        projects.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let data = serde_json::to_string_pretty(&ProjectStore { projects })
            .context("failed to serialize project metadata")?;
        fs::write(projects_path(), data).context("failed to write project metadata")
    }

    pub fn get_or_create(&mut self, path: &Path, name: String) -> ProjectMetadata {
        let key = path_key(path);
        self.projects
            .entry(key)
            .or_insert_with(|| ProjectMetadata::new(name, path.to_path_buf()))
            .clone()
    }

    pub fn upsert(&mut self, metadata: ProjectMetadata) {
        self.projects.insert(path_key(&metadata.path), metadata);
    }

    pub fn retain_paths(&mut self, live_paths: &HashSet<PathBuf>) {
        let live_keys: HashSet<String> = live_paths.iter().map(|path| path_key(path)).collect();
        for project in self.projects.values_mut() {
            if !live_keys.contains(&path_key(&project.path)) && project.status.to_string() != "archived" {
                project.touch();
            }
        }
    }
}

pub fn path_key(path: &Path) -> String {
    path.to_string_lossy().to_string()
}
