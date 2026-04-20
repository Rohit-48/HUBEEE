use std::fs;

use anyhow::{Context, Result};
use chrono::Utc;

use crate::config::{ensure_config_dir, ideas_path};
use crate::models::{Idea, IdeaStatus, IdeaStore, Priority};

pub fn load_store() -> Result<IdeaStore> {
    let path = ideas_path();
    if !path.exists() {
        return Ok(IdeaStore::default());
    }
    let data = fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))
}

pub fn save_store(store: &IdeaStore) -> Result<()> {
    ensure_config_dir()?;
    let data = serde_json::to_string_pretty(store).context("failed to serialize ideas")?;
    fs::write(ideas_path(), data).context("failed to write ideas")
}

pub fn add(title: String, tags: Vec<String>, notes: String, priority: Priority) -> Result<Idea> {
    let mut store = load_store()?;
    let idea = Idea {
        id: format!("idea-{}", Utc::now().timestamp_millis()),
        title,
        created_at: Utc::now(),
        tags,
        notes,
        priority,
        status: IdeaStatus::Captured,
    };
    store.ideas.push(idea.clone());
    save_store(&store)?;
    Ok(idea)
}

pub fn delete(id: &str) -> Result<bool> {
    let mut store = load_store()?;
    let before = store.ideas.len();
    store.ideas.retain(|idea| idea.id != id);
    save_store(&store)?;
    Ok(store.ideas.len() != before)
}

pub fn mark_building(id: &str) -> Result<()> {
    let mut store = load_store()?;
    for idea in &mut store.ideas {
        if idea.id == id {
            idea.status = IdeaStatus::Building;
        }
    }
    save_store(&store)
}
