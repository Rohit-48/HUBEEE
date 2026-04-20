use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Utc;

use crate::config::{ensure_config_dir, sessions_path};
use crate::models::{Screen, SessionStore, WorkspaceSession};

pub fn load_store() -> Result<SessionStore> {
    let path = sessions_path();
    if !path.exists() {
        return Ok(SessionStore::default());
    }
    let data = fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))
}

pub fn save_store(store: &SessionStore) -> Result<()> {
    ensure_config_dir()?;
    let data = serde_json::to_string_pretty(store).context("failed to serialize sessions")?;
    fs::write(sessions_path(), data).context("failed to write sessions")
}

pub fn upsert(session: WorkspaceSession) -> Result<()> {
    let mut store = load_store()?;
    store.sessions.retain(|saved| saved.name != session.name);
    store.sessions.push(session);
    store.sessions.sort_by(|a, b| a.name.cmp(&b.name));
    save_store(&store)
}

pub fn delete(name: &str) -> Result<bool> {
    let mut store = load_store()?;
    let before = store.sessions.len();
    store.sessions.retain(|session| session.name != name);
    save_store(&store)?;
    Ok(store.sessions.len() != before)
}

pub fn get(name: &str) -> Result<Option<WorkspaceSession>> {
    Ok(load_store()?.sessions.into_iter().find(|session| session.name == name))
}

pub fn list() -> Result<Vec<WorkspaceSession>> {
    Ok(load_store()?.sessions)
}

pub fn snapshot(
    name: String,
    selected_project: Option<PathBuf>,
    screen: Screen,
    filter: String,
    focused_project: Option<PathBuf>,
    timer_started_at: Option<chrono::DateTime<Utc>>,
    recent_commands: Vec<String>,
) -> WorkspaceSession {
    WorkspaceSession {
        name,
        selected_project,
        screen: format!("{screen:?}"),
        filter,
        focused_project,
        timer_started_at,
        recent_commands,
        saved_at: Utc::now(),
    }
}
