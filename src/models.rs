use std::fmt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Planning,
    Active,
    Paused,
    Done,
    Archived,
}

impl ProjectStatus {
    pub fn cycle(self) -> Self {
        match self {
            Self::Planning => Self::Active,
            Self::Active => Self::Paused,
            Self::Paused => Self::Done,
            Self::Done => Self::Archived,
            Self::Archived => Self::Planning,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Planning => "?",
            Self::Active => ">",
            Self::Paused => "||",
            Self::Done => "OK",
            Self::Archived => "X",
        }
    }
}

impl fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Planning => "planning",
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Done => "done",
            Self::Archived => "archived",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn cycle(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Low,
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectKind {
    Node,
    React,
    Next,
    Rust,
    Python,
    Go,
    Cpp,
    Git,
    Unknown,
}

impl ProjectKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Node => "Node.js",
            Self::React => "React",
            Self::Next => "Next.js",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Go => "Go",
            Self::Cpp => "C/C++",
            Self::Git => "Git",
            Self::Unknown => "Unknown",
        }
    }

    pub fn search_key(self) -> &'static str {
        match self {
            Self::Node => "node javascript js package",
            Self::React => "react node javascript frontend",
            Self::Next => "next nextjs react node",
            Self::Rust => "rust cargo",
            Self::Python => "python py",
            Self::Go => "go golang",
            Self::Cpp => "cpp c++ cmake c",
            Self::Git => "git repo",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub path: PathBuf,
    pub status: ProjectStatus,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub todo: Vec<String>,
    pub doing: Vec<String>,
    pub done_tasks: Vec<String>,
    pub notes: String,
    pub starred: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ProjectMetadata {
    pub fn new(name: String, path: PathBuf) -> Self {
        let now = Utc::now();
        Self {
            name,
            path,
            status: ProjectStatus::Planning,
            priority: Priority::Medium,
            tags: Vec::new(),
            todo: Vec::new(),
            doing: Vec::new(),
            done_tasks: Vec::new(),
            notes: String::new(),
            starred: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevHubConfig {
    pub root_path: PathBuf,
    pub theme: String,
    #[serde(default)]
    pub last_focused_project: Option<PathBuf>,
    #[serde(default)]
    pub last_session: Option<String>,
}

impl DevHubConfig {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
            theme: "cyberpunk".to_string(),
            last_focused_project: None,
            last_session: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectStore {
    pub projects: Vec<ProjectMetadata>,
}

#[derive(Debug, Clone, Default)]
pub struct GitInfo {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub changed_files: usize,
    pub ahead: usize,
    pub behind: usize,
    pub last_commit_message: Option<String>,
    pub recent_commit_count: usize,
    pub days_since_last_commit: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct ProjectInfo {
    pub metadata: ProjectMetadata,
    pub kind: ProjectKind,
    pub git: GitInfo,
    pub dependencies: DependencyInfo,
    pub health: HealthScore,
    pub last_modified: Option<SystemTime>,
    pub recent_files: Vec<PathBuf>,
}

impl ProjectInfo {
    pub fn last_modified_label(&self) -> String {
        match self.last_modified {
            Some(time) => {
                let local: DateTime<Local> = DateTime::from(time);
                local.format("%b %d %H:%M").to_string()
            }
            None => "-".to_string(),
        }
    }

    pub fn is_stale(&self) -> bool {
        self.last_modified
            .and_then(|time| time.elapsed().ok())
            .is_some_and(|age| age.as_secs() > 30 * 24 * 60 * 60)
    }

    pub fn inactivity_days(&self) -> Option<u64> {
        self.last_modified
            .and_then(|time| time.elapsed().ok())
            .map(|age| age.as_secs() / 86_400)
    }

    pub fn inactivity_level(&self) -> Option<InactivityLevel> {
        let days = self.inactivity_days()?;
        match days {
            90.. => Some(InactivityLevel::Fossil),
            60..=89 => Some(InactivityLevel::Abandoned),
            30..=59 => Some(InactivityLevel::Stale),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthCategory {
    Excellent,
    Good,
    Warning,
    Critical,
}

impl fmt::Display for HealthCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Excellent => "Excellent",
            Self::Good => "Good",
            Self::Warning => "Warning",
            Self::Critical => "Critical",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthFactor {
    pub label: String,
    pub impact: i16,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthScore {
    pub score: u8,
    pub category: HealthCategory,
    pub factors: Vec<HealthFactor>,
}

impl Default for HealthScore {
    fn default() -> Self {
        Self {
            score: 0,
            category: HealthCategory::Critical,
            factors: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InactivityLevel {
    Stale,
    Abandoned,
    Fossil,
}

impl fmt::Display for InactivityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Stale => "stale",
            Self::Abandoned => "abandoned",
            Self::Fossil => "fossil",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DependencyManager {
    Cargo,
    Npm,
    Pip,
    Poetry,
    None,
}

impl fmt::Display for DependencyManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Cargo => "cargo",
            Self::Npm => "npm",
            Self::Pip => "pip",
            Self::Poetry => "poetry",
            Self::None => "-",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyInfo {
    pub manager: DependencyManager,
    pub file: Option<String>,
    pub package_count: usize,
    pub lockfile_present: bool,
    pub outdated_supported: bool,
}

impl Default for DependencyInfo {
    fn default() -> Self {
        Self {
            manager: DependencyManager::None,
            file: None,
            package_count: 0,
            lockfile_present: false,
            outdated_supported: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSession {
    pub name: String,
    pub selected_project: Option<PathBuf>,
    pub screen: String,
    pub filter: String,
    pub focused_project: Option<PathBuf>,
    pub timer_started_at: Option<DateTime<Utc>>,
    pub recent_commands: Vec<String>,
    pub saved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionStore {
    pub sessions: Vec<WorkspaceSession>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdeaStatus {
    Captured,
    Building,
    Converted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Idea {
    pub id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub tags: Vec<String>,
    pub notes: String,
    pub priority: Priority,
    pub status: IdeaStatus,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IdeaStore {
    pub ideas: Vec<Idea>,
}

#[derive(Debug, Clone)]
pub struct AnalyticsSummary {
    pub total_projects: usize,
    pub active_projects: usize,
    pub archived_projects: usize,
    pub tasks_completed: usize,
    pub tasks_pending: usize,
    pub most_used_type: String,
    pub touched_this_week: usize,
    pub average_health_score: u8,
    pub stale_project_count: usize,
    pub coding_streak_days: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Detail,
    Stats,
    Focus,
    Graveyard,
    GitDashboard,
    Ideas,
    Health,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePanel {
    Projects,
    Details,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
    AddTodo,
    EditNotes,
    AddTag,
    CommitMessage,
    CommandPalette,
    IdeaTitle,
    IdeaNotes,
    SessionName,
    ConfirmDelete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitAction {
    Status,
    Pull,
    AddAll,
    Commit,
    Push,
}

pub fn duration_label(duration: Duration) -> String {
    let secs = duration.as_secs();
    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}
