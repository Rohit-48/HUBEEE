mod actions;
mod analytics;
mod app;
mod config;
mod dependencies;
mod events;
mod git;
mod graveyard;
mod health;
mod ideas;
mod models;
mod scanner;
mod sessions;
mod storage;
mod templates;
mod ui;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

pub use app::App;

#[derive(Debug, Parser)]
#[command(name = "devhub", version, about = "Terminal workspace manager for developers")]
struct Cli {
    /// Root directory containing project folders.
    #[arg(long = "path", short = 'p', value_name = "PATH")]
    path: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Create a project from a built-in template.
    New {
        /// Template: rust-cli, react-vite, nextjs, python-basic, node-api, static-html.
        template: String,
        /// Project folder name.
        name: String,
        /// Create an initial git commit after generation.
        #[arg(long)]
        commit: bool,
    },
    /// Capture an idea in the DevHub idea vault.
    Idea {
        title: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long, default_value = "")]
        notes: String,
        #[arg(long, default_value = "medium")]
        priority: String,
    },
    /// Manage saved workspace sessions.
    Session {
        #[command(subcommand)]
        command: SessionCommand,
    },
}

#[derive(Debug, Subcommand)]
enum SessionCommand {
    Save { name: String },
    Load { name: String },
    List,
    Delete { name: String },
}

fn main() -> Result<()> {
    color_eyre::install().map_err(|error| anyhow::anyhow!(error.to_string()))?;
    let cli = Cli::parse();
    let mut config = config::load_config().context("failed to load DevHub config")?;
    let root_path = cli
        .path
        .map(expand_tilde)
        .unwrap_or_else(|| expand_tilde(config.root_path.clone()));
    config.root_path = root_path.clone();
    config::save_config(&config).context("failed to save DevHub config")?;

    if let Some(command) = cli.command {
        return handle_command(command, root_path, config);
    }

    let mut app = App::new(root_path).context("failed to initialize DevHub")?;
    app.persist_root_path().context("failed to persist root path")?;

    let mut terminal = setup_terminal()?;
    let result = run(&mut terminal, &mut app);
    restore_terminal(&mut terminal)?;
    result.context("DevHub crashed")?;
    Ok(())
}

fn handle_command(command: Commands, root_path: PathBuf, mut config: models::DevHubConfig) -> Result<()> {
    match command {
        Commands::New { template, name, commit } => {
            let template = templates::TemplateKind::parse(&template)?;
            templates::create(&root_path, template, &name, commit)?;
            println!("Created {} project '{}' in {}", template.label(), name, root_path.join(&name).display());
        }
        Commands::Idea {
            title,
            tags,
            notes,
            priority,
        } => {
            let priority = parse_priority(&priority)?;
            let idea = ideas::add(title, tags, notes, priority)?;
            println!("Captured idea: {} ({})", idea.title, idea.id);
        }
        Commands::Session { command } => match command {
            SessionCommand::Save { name } => {
                let session = sessions::snapshot(
                    name.clone(),
                    None,
                    models::Screen::Dashboard,
                    String::new(),
                    config.last_focused_project.clone(),
                    None,
                    Vec::new(),
                );
                sessions::upsert(session)?;
                config.last_session = Some(name.clone());
                config::save_config(&config)?;
                println!("Saved session '{name}'");
            }
            SessionCommand::Load { name } => {
                let session = sessions::get(&name)?.with_context(|| format!("session '{name}' not found"))?;
                let mut app = App::new(root_path).context("failed to initialize DevHub")?;
                app.restore_session(session);
                app.persist_root_path().context("failed to persist root path")?;
                let mut terminal = setup_terminal()?;
                let result = run(&mut terminal, &mut app);
                restore_terminal(&mut terminal)?;
                result.context("DevHub crashed")?;
            }
            SessionCommand::List => {
                for session in sessions::list()? {
                    println!("{}\t{}\t{}", session.name, session.screen, session.saved_at);
                }
            }
            SessionCommand::Delete { name } => {
                if sessions::delete(&name)? {
                    println!("Deleted session '{name}'");
                } else {
                    println!("Session '{name}' was not found");
                }
            }
        },
    }
    Ok(())
}

fn parse_priority(raw: &str) -> Result<models::Priority> {
    match raw {
        "low" => Ok(models::Priority::Low),
        "medium" => Ok(models::Priority::Medium),
        "high" => Ok(models::Priority::High),
        _ => anyhow::bail!("priority must be low, medium, or high"),
    }
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, app))?;
        match events::next_event(Duration::from_millis(250))? {
            events::AppEvent::Key(key) => app.handle_key(key)?,
            events::AppEvent::Tick => {}
        }
    }
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    Ok(())
}

fn expand_tilde(path: PathBuf) -> PathBuf {
    let Some(raw) = path.to_str() else {
        return path;
    };
    if raw == "~" {
        return std::env::var_os("HOME").map(PathBuf::from).unwrap_or(path);
    }
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    path
}
