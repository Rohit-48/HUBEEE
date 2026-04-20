use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::actions;
use crate::config;
use crate::git;
use crate::ideas;
use crate::models::{
    ActivePanel, DevHubConfig, GitAction, Idea, InputMode, Priority, ProjectInfo, ProjectMetadata, ProjectStatus, Screen,
    WorkspaceSession,
};
use crate::scanner;
use crate::sessions;
use crate::storage::MetadataStore;
use crate::templates::{self, TemplateKind};

pub struct App {
    pub root_path: PathBuf,
    pub projects: Vec<ProjectInfo>,
    pub filtered: Vec<usize>,
    pub selected: usize,
    pub screen: Screen,
    pub active_panel: ActivePanel,
    pub input_mode: InputMode,
    pub input: String,
    pub search: String,
    pub message: String,
    pub git_menu: bool,
    pub ideas: Vec<Idea>,
    pub idea_selected: usize,
    pub focused_project: Option<PathBuf>,
    pub focus_started_at: Option<DateTime<Utc>>,
    pub recent_commands: Vec<String>,
    pub pending_idea_title: Option<String>,
    pub confirm_delete_path: Option<PathBuf>,
    pub should_quit: bool,
    store: MetadataStore,
}

impl App {
    pub fn new(root_path: PathBuf) -> Result<Self> {
        let mut store = MetadataStore::load()?;
        let projects = scanner::scan(&root_path, &mut store)?;
        let config = config::load_config()?;
        let ideas = ideas::load_store()?.ideas;
        store.save()?;
        let mut app = Self {
            root_path,
            projects,
            filtered: Vec::new(),
            selected: 0,
            screen: Screen::Dashboard,
            active_panel: ActivePanel::Projects,
            input_mode: InputMode::Normal,
            input: String::new(),
            search: String::new(),
            message: String::from("Ready"),
            git_menu: false,
            ideas,
            idea_selected: 0,
            focused_project: config.last_focused_project,
            focus_started_at: None,
            recent_commands: Vec::new(),
            pending_idea_title: None,
            confirm_delete_path: None,
            should_quit: false,
            store,
        };
        app.apply_filter();
        Ok(app)
    }

    pub fn persist_root_path(&self) -> Result<()> {
        let mut config = config::load_config().unwrap_or_else(|_| DevHubConfig::new(self.root_path.clone()));
        config.root_path = self.root_path.clone();
        config::save_config(&config)
    }

    pub fn restore_session(&mut self, session: WorkspaceSession) {
        self.search = session.filter;
        self.focused_project = session.focused_project;
        self.focus_started_at = session.timer_started_at;
        self.recent_commands = session.recent_commands;
        self.screen = parse_screen(&session.screen);
        self.apply_filter();
        if let Some(path) = session.selected_project {
            self.select_path(&path);
        }
        self.message = format!("Loaded session '{}'", session.name);
    }

    pub fn current_indices(&self) -> Vec<usize> {
        match self.screen {
            Screen::Graveyard => self
                .projects
                .iter()
                .enumerate()
                .filter(|(_, project)| project.inactivity_level().is_some() || project.metadata.status == ProjectStatus::Archived)
                .map(|(index, _)| index)
                .collect(),
            Screen::GitDashboard => self
                .projects
                .iter()
                .enumerate()
                .filter(|(_, project)| project.git.is_repo)
                .map(|(index, _)| index)
                .collect(),
            Screen::Focus => self
                .focused_project
                .as_ref()
                .and_then(|path| self.projects.iter().position(|project| &project.metadata.path == path))
                .map(|index| vec![index])
                .unwrap_or_default(),
            _ => self.filtered.clone(),
        }
    }

    pub fn selected_project(&self) -> Option<&ProjectInfo> {
        self.current_indices()
            .get(self.selected)
            .and_then(|index| self.projects.get(*index))
    }

    pub fn selected_project_mut(&mut self) -> Option<&mut ProjectInfo> {
        let index = *self.current_indices().get(self.selected)?;
        self.projects.get_mut(index)
    }

    pub fn selected_idea(&self) -> Option<&Idea> {
        self.ideas.get(self.idea_selected)
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return Ok(());
        }

        if self.git_menu {
            return self.handle_git_menu_key(key);
        }

        match self.input_mode {
            InputMode::Normal => self.handle_normal_key(key),
            _ => self.handle_input_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.previous(),
            KeyCode::Enter => self.screen = Screen::Detail,
            KeyCode::Esc => self.exit_modal_or_screen(),
            KeyCode::Tab => self.toggle_panel(),
            KeyCode::Char('/') => self.begin_input(InputMode::Search),
            KeyCode::Char(':') => self.begin_input(InputMode::CommandPalette),
            KeyCode::Char('a') => self.ensure_selected_metadata()?,
            KeyCode::Char('s') => self.update_selected(|metadata| metadata.status = metadata.status.cycle())?,
            KeyCode::Char('p') => self.update_selected(|metadata| metadata.priority = metadata.priority.cycle())?,
            KeyCode::Char('t') => self.begin_input(InputMode::AddTodo),
            KeyCode::Char('d') => self.mark_task_done()?,
            KeyCode::Char('n') => self.begin_notes(),
            KeyCode::Char('f') => self.update_selected(|metadata| metadata.starred = !metadata.starred)?,
            KeyCode::Char('r') => self.refresh()?,
            KeyCode::Char('o') => self.open_selected()?,
            KeyCode::Char('g') => self.git_menu = true,
            KeyCode::Char('G') => self.open_screen(Screen::GitDashboard),
            KeyCode::Char('x') => self.update_selected(|metadata| metadata.status = ProjectStatus::Archived)?,
            KeyCode::Char('S') => self.open_screen(Screen::Stats),
            KeyCode::Char('B') => self.open_screen(Screen::Graveyard),
            KeyCode::Char('F') => self.enter_focus_mode()?,
            KeyCode::Char('H') => self.open_screen(Screen::Health),
            KeyCode::Char('?') => self.open_screen(Screen::Help),
            KeyCode::Char('I') => self.open_screen(Screen::Ideas),
            KeyCode::Char('l') => self.launch_dev_server()?,
            KeyCode::Char('T') => self.begin_input(InputMode::AddTag),
            KeyCode::Char('W') => self.begin_input(InputMode::SessionName),
            KeyCode::Char('N') if self.screen == Screen::Ideas => self.begin_input(InputMode::IdeaTitle),
            KeyCode::Char('b') if self.screen == Screen::Ideas => self.mark_selected_idea_building()?,
            KeyCode::Char('v') if self.screen == Screen::Ideas => self.convert_selected_idea()?,
            KeyCode::Char('D') if self.screen == Screen::Ideas => self.delete_selected_idea()?,
            KeyCode::Char('A') if self.screen == Screen::Graveyard => {
                self.update_selected(|metadata| metadata.status = ProjectStatus::Active)?
            }
            KeyCode::Char('D') if self.screen == Screen::Graveyard => self.begin_delete_confirmation(),
            KeyCode::Char('e') if self.screen == Screen::Graveyard => self.export_graveyard()?,
            _ => {}
        }
        Ok(())
    }

    fn handle_input_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => self.cancel_input(),
            KeyCode::Enter => self.submit_input()?,
            KeyCode::Backspace => {
                self.input.pop();
                if self.input_mode == InputMode::Search {
                    self.search = self.input.clone();
                    self.apply_filter();
                }
            }
            KeyCode::Char(ch) => {
                self.input.push(ch);
                if self.input_mode == InputMode::Search {
                    self.search = self.input.clone();
                    self.apply_filter();
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_git_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        let action = match key.code {
            KeyCode::Esc | KeyCode::Char('g') => {
                self.git_menu = false;
                return Ok(());
            }
            KeyCode::Char('s') => Some(GitAction::Status),
            KeyCode::Char('p') => Some(GitAction::Pull),
            KeyCode::Char('a') => Some(GitAction::AddAll),
            KeyCode::Char('c') => Some(GitAction::Commit),
            KeyCode::Char('u') => Some(GitAction::Push),
            _ => None,
        };

        if let Some(action) = action {
            self.git_menu = false;
            self.run_git_action(action)?;
        }
        Ok(())
    }

    fn begin_input(&mut self, mode: InputMode) {
        self.input_mode = mode;
        self.input.clear();
        if mode == InputMode::Search {
            self.input = self.search.clone();
        }
    }

    fn begin_notes(&mut self) {
        self.input_mode = InputMode::EditNotes;
        self.input = self
            .selected_project()
            .map(|project| project.metadata.notes.clone())
            .unwrap_or_default();
    }

    fn cancel_input(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input.clear();
        self.pending_idea_title = None;
        self.confirm_delete_path = None;
        self.message = "Input cancelled".to_string();
    }

    fn submit_input(&mut self) -> Result<()> {
        let value = self.input.trim().to_string();
        match self.input_mode {
            InputMode::Search => {
                self.search = value;
                self.apply_filter();
                self.message = if self.search.is_empty() {
                    "Filter cleared".to_string()
                } else {
                    format!("Filtering by '{}'", self.search)
                };
            }
            InputMode::AddTodo => {
                if !value.is_empty() {
                    self.update_selected(|metadata| metadata.todo.push(value.clone()))?;
                }
            }
            InputMode::EditNotes => {
                let notes = self.input.clone();
                self.update_selected(|metadata| metadata.notes = notes)?;
            }
            InputMode::AddTag => {
                if !value.is_empty() {
                    self.update_selected(|metadata| {
                        if !metadata.tags.iter().any(|tag| tag == &value) {
                            metadata.tags.push(value.clone());
                        }
                    })?;
                }
            }
            InputMode::CommitMessage => {
                if !value.is_empty() {
                    let path = self.selected_path().context("no selected project")?;
                    self.message = git::commit(&path, &value).unwrap_or_else(|error| error.to_string());
                    self.recent_commands.push("git commit".to_string());
                    self.refresh()?;
                }
            }
            InputMode::CommandPalette => self.run_command_palette(value)?,
            InputMode::IdeaTitle => {
                if !value.is_empty() {
                    self.pending_idea_title = Some(value);
                    self.begin_input(InputMode::IdeaNotes);
                    return Ok(());
                }
            }
            InputMode::IdeaNotes => {
                if let Some(title) = self.pending_idea_title.take() {
                    let idea = ideas::add(title, Vec::new(), self.input.clone(), Priority::Medium)?;
                    self.ideas.push(idea);
                    self.message = "Idea captured".to_string();
                }
            }
            InputMode::SessionName => {
                if !value.is_empty() {
                    self.save_session(value)?;
                }
            }
            InputMode::ConfirmDelete => {
                if value == "DELETE" {
                    self.delete_confirmed()?;
                } else {
                    self.message = "Delete cancelled".to_string();
                    self.confirm_delete_path = None;
                }
            }
            InputMode::Normal => {}
        }
        self.input_mode = InputMode::Normal;
        self.input.clear();
        Ok(())
    }

    fn update_selected<F>(&mut self, update: F) -> Result<()>
    where
        F: FnOnce(&mut ProjectMetadata),
    {
        let Some(index) = self.current_indices().get(self.selected).copied() else {
            self.message = "No project selected".to_string();
            return Ok(());
        };

        let metadata = {
            let project = &mut self.projects[index];
            update(&mut project.metadata);
            project.metadata.touch();
            project.metadata.clone()
        };

        let name = metadata.name.clone();
        self.store.upsert(metadata);
        self.store.save()?;
        self.refresh()?;
        self.message = format!("Updated {name}");
        Ok(())
    }

    fn ensure_selected_metadata(&mut self) -> Result<()> {
        let Some(project) = self.selected_project().cloned() else {
            self.message = "No project selected".to_string();
            return Ok(());
        };
        self.store.upsert(project.metadata.clone());
        self.store.save()?;
        self.message = format!("Metadata saved for {}", project.metadata.name);
        Ok(())
    }

    fn mark_task_done(&mut self) -> Result<()> {
        self.update_selected(|metadata| {
            let task = if !metadata.doing.is_empty() {
                Some(metadata.doing.remove(0))
            } else if !metadata.todo.is_empty() {
                Some(metadata.todo.remove(0))
            } else {
                None
            };
            if let Some(task) = task {
                metadata.done_tasks.push(task);
            }
        })
    }

    fn open_selected(&mut self) -> Result<()> {
        let path = self.selected_path().context("no selected project")?;
        self.message = actions::open_project(&path).unwrap_or_else(|error| error.to_string());
        self.recent_commands.push("open editor".to_string());
        Ok(())
    }

    fn launch_dev_server(&mut self) -> Result<()> {
        let path = self.selected_path().context("no selected project")?;
        self.message = actions::launch_dev_server(&path).unwrap_or_else(|error| error.to_string());
        self.recent_commands.push("launch dev server".to_string());
        Ok(())
    }

    fn run_git_action(&mut self, action: GitAction) -> Result<()> {
        let path = self.selected_path().context("no selected project")?;
        let result = match action {
            GitAction::Status => git::status_text(&path),
            GitAction::Pull => git::pull(&path),
            GitAction::AddAll => git::add_all(&path),
            GitAction::Commit => {
                self.begin_input(InputMode::CommitMessage);
                return Ok(());
            }
            GitAction::Push => git::push(&path),
        };
        self.recent_commands.push(format!("git {action:?}"));
        let message = result.unwrap_or_else(|error| error.to_string());
        self.refresh()?;
        self.message = message;
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.projects = scanner::scan(&self.root_path, &mut self.store)?;
        self.store.save()?;
        self.ideas = ideas::load_store()?.ideas;
        self.apply_filter();
        self.selected = self.selected.min(self.current_indices().len().saturating_sub(1));
        self.message = format!("Scanned {} projects", self.projects.len());
        Ok(())
    }

    pub fn apply_filter(&mut self) {
        let query = self.search.trim().to_lowercase();
        self.filtered = self
            .projects
            .iter()
            .enumerate()
            .filter(|(_, project)| matches_query(project, &query))
            .map(|(index, _)| index)
            .collect();
        if self.selected >= self.filtered.len() {
            self.selected = self.filtered.len().saturating_sub(1);
        }
    }

    pub fn next(&mut self) {
        if self.screen == Screen::Ideas {
            if !self.ideas.is_empty() {
                self.idea_selected = (self.idea_selected + 1).min(self.ideas.len() - 1);
            }
            return;
        }
        let len = self.current_indices().len();
        if len > 0 {
            self.selected = (self.selected + 1).min(len - 1);
        }
    }

    pub fn previous(&mut self) {
        if self.screen == Screen::Ideas {
            self.idea_selected = self.idea_selected.saturating_sub(1);
            return;
        }
        self.selected = self.selected.saturating_sub(1);
    }

    fn open_screen(&mut self, screen: Screen) {
        self.screen = screen;
        self.selected = self.selected.min(self.current_indices().len().saturating_sub(1));
    }

    fn exit_modal_or_screen(&mut self) {
        if self.screen == Screen::Focus {
            self.screen = Screen::Dashboard;
            self.focus_started_at = None;
            self.message = "Exited focus mode".to_string();
        } else {
            self.screen = Screen::Dashboard;
        }
        self.selected = self.selected.min(self.current_indices().len().saturating_sub(1));
    }

    fn enter_focus_mode(&mut self) -> Result<()> {
        let Some(path) = self.selected_path() else {
            self.message = "No project selected".to_string();
            return Ok(());
        };
        self.focused_project = Some(path.clone());
        self.focus_started_at = Some(Utc::now());
        self.screen = Screen::Focus;
        let mut config = config::load_config().unwrap_or_else(|_| DevHubConfig::new(self.root_path.clone()));
        config.root_path = self.root_path.clone();
        config.last_focused_project = Some(path);
        config::save_config(&config)?;
        self.selected = 0;
        self.message = "Focus mode started".to_string();
        Ok(())
    }

    fn begin_delete_confirmation(&mut self) {
        self.confirm_delete_path = self.selected_path();
        if self.confirm_delete_path.is_some() {
            self.begin_input(InputMode::ConfirmDelete);
            self.message = "Type DELETE to remove the project folder".to_string();
        }
    }

    fn delete_confirmed(&mut self) -> Result<()> {
        let Some(path) = self.confirm_delete_path.take() else {
            return Ok(());
        };
        fs::remove_dir_all(&path).with_context(|| format!("failed to delete {}", path.display()))?;
        self.refresh()?;
        self.message = format!("Deleted {}", path.display());
        Ok(())
    }

    fn export_graveyard(&mut self) -> Result<()> {
        let path = config::data_dir().join("graveyard-report.md");
        config::ensure_data_dir()?;
        crate::graveyard::export_report(&path, &self.projects)?;
        self.message = format!("Exported {}", path.display());
        Ok(())
    }

    fn save_session(&mut self, name: String) -> Result<()> {
        let session = sessions::snapshot(
            name.clone(),
            self.selected_path(),
            self.screen,
            self.search.clone(),
            self.focused_project.clone(),
            self.focus_started_at,
            self.recent_commands.clone(),
        );
        sessions::upsert(session)?;
        let mut config = config::load_config().unwrap_or_else(|_| DevHubConfig::new(self.root_path.clone()));
        config.last_session = Some(name.clone());
        config::save_config(&config)?;
        self.message = format!("Saved session '{name}'");
        Ok(())
    }

    fn run_command_palette(&mut self, command: String) -> Result<()> {
        let mut parts = command.split_whitespace();
        match parts.next().unwrap_or_default() {
            "focus" => self.enter_focus_mode()?,
            "git" => self.open_screen(Screen::GitDashboard),
            "graveyard" | "dead" => self.open_screen(Screen::Graveyard),
            "ideas" => self.open_screen(Screen::Ideas),
            "stats" | "analytics" => self.open_screen(Screen::Stats),
            "health" => self.open_screen(Screen::Health),
            "help" => self.open_screen(Screen::Help),
            "refresh" => self.refresh()?,
            "save" => {
                let name = parts.next().unwrap_or("default").to_string();
                self.save_session(name)?;
            }
            "" => {}
            other => self.message = format!("Unknown command: {other}"),
        }
        if !command.is_empty() {
            self.recent_commands.push(command);
        }
        Ok(())
    }

    fn mark_selected_idea_building(&mut self) -> Result<()> {
        let Some(idea) = self.selected_idea() else {
            return Ok(());
        };
        ideas::mark_building(&idea.id)?;
        self.ideas = ideas::load_store()?.ideas;
        self.message = "Idea marked building".to_string();
        Ok(())
    }

    fn delete_selected_idea(&mut self) -> Result<()> {
        let Some(idea) = self.selected_idea() else {
            return Ok(());
        };
        ideas::delete(&idea.id)?;
        self.ideas = ideas::load_store()?.ideas;
        self.idea_selected = self.idea_selected.min(self.ideas.len().saturating_sub(1));
        self.message = "Idea deleted".to_string();
        Ok(())
    }

    fn convert_selected_idea(&mut self) -> Result<()> {
        let Some(idea) = self.selected_idea().cloned() else {
            return Ok(());
        };
        let name = slugify(&idea.title);
        templates::create(&self.root_path, TemplateKind::StaticHtml, &name, true)?;
        ideas::mark_building(&idea.id)?;
        self.refresh()?;
        self.message = format!("Converted idea to project '{name}'");
        Ok(())
    }

    fn select_path(&mut self, path: &PathBuf) {
        let indices = self.current_indices();
        if let Some(position) = indices
            .iter()
            .position(|index| self.projects.get(*index).is_some_and(|project| &project.metadata.path == path))
        {
            self.selected = position;
        }
    }

    fn toggle_panel(&mut self) {
        self.active_panel = match self.active_panel {
            ActivePanel::Projects => ActivePanel::Details,
            ActivePanel::Details => ActivePanel::Projects,
        };
    }

    fn selected_path(&self) -> Option<PathBuf> {
        self.selected_project().map(|project| project.metadata.path.clone())
    }
}

fn parse_screen(screen: &str) -> Screen {
    match screen {
        "Detail" => Screen::Detail,
        "Stats" => Screen::Stats,
        "Focus" => Screen::Focus,
        "Graveyard" => Screen::Graveyard,
        "GitDashboard" => Screen::GitDashboard,
        "Ideas" => Screen::Ideas,
        "Health" => Screen::Health,
        "Help" => Screen::Help,
        _ => Screen::Dashboard,
    }
}

fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn matches_query(project: &ProjectInfo, query: &str) -> bool {
    let terms = normalize_query(query);
    if terms.is_empty() {
        return project.metadata.status != ProjectStatus::Archived;
    }

    let searchable = format!(
        "{} {} {} {} {} {} {} {}",
        project.metadata.name,
        project.metadata.status,
        project.metadata.priority,
        project.kind.label(),
        project.kind.search_key(),
        project.metadata.tags.join(" "),
        project.health.category,
        project.dependencies.manager
    )
    .to_lowercase();

    match terms.join(" ").as_str() {
        "starred" | "favorite" | "favorites" => project.metadata.starred,
        "active" => project.metadata.status == ProjectStatus::Active,
        "archived" => project.metadata.status == ProjectStatus::Archived,
        "stale" | "dead" => project.is_stale(),
        _ => terms.iter().all(|term| searchable.contains(term)),
    }
}

fn normalize_query(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split_whitespace()
        .filter(|term| !matches!(*term, "show" | "only" | "projects" | "project" | "repos" | "repo"))
        .map(ToOwned::to_owned)
        .collect()
}
