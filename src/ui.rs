use chrono::{Local, Utc};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::analytics;
use crate::models::{duration_label, ActivePanel, HealthCategory, IdeaStatus, InputMode, Priority, ProjectInfo, ProjectStatus, Screen};
use crate::App;

const CYAN: Color = Color::Rgb(0, 229, 255);
const PINK: Color = Color::Rgb(255, 43, 214);
const GREEN: Color = Color::Rgb(57, 255, 136);
const ORANGE: Color = Color::Rgb(255, 176, 64);
const MUTED: Color = Color::Rgb(112, 122, 138);
const PANEL: Color = Color::Rgb(20, 24, 36);

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    match app.screen {
        Screen::Dashboard => draw_dashboard(frame, app),
        Screen::Detail => draw_detail(frame, app),
        Screen::Stats => draw_stats(frame, app),
        Screen::Focus => draw_focus(frame, app),
        Screen::Graveyard => draw_graveyard(frame, app),
        Screen::GitDashboard => draw_git_dashboard(frame, app),
        Screen::Ideas => draw_ideas(frame, app),
        Screen::Health => draw_health(frame, app),
        Screen::Help => draw_help(frame, app),
    }

    if app.input_mode != InputMode::Normal {
        draw_input(frame, app);
    }

    if app.git_menu {
        draw_git_menu(frame);
    }
}

fn draw_dashboard(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);

    draw_header(frame, app, chunks[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(chunks[1]);

    draw_project_list(frame, app, body[0]);
    draw_project_summary(frame, app, body[1]);
    draw_footer(frame, app, chunks[2]);
}

fn draw_header(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let now = Local::now().format("%H:%M:%S").to_string();
    let title = vec![
        Span::styled(" DEVHUB ", Style::default().fg(Color::Black).bg(CYAN).add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled(app.root_path.display().to_string(), Style::default().fg(Color::White)),
        Span::raw("  "),
        Span::styled(format!("{} projects", app.projects.len()), Style::default().fg(GREEN)),
        Span::raw("  "),
        Span::styled(now, Style::default().fg(PINK)),
    ];

    let header = Paragraph::new(Line::from(title))
        .alignment(Alignment::Center)
        .block(base_block("Workspace"));
    frame.render_widget(header, area);
}

fn draw_project_list(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let items = app
        .current_indices()
        .iter()
        .filter_map(|index| app.projects.get(*index))
        .map(project_list_item)
        .collect::<Vec<_>>();

    let title = if app.search.is_empty() {
        "Projects".to_string()
    } else {
        format!("Projects / {}", app.search)
    };

    let border_style = if app.active_panel == ActivePanel::Projects {
        Style::default().fg(CYAN)
    } else {
        Style::default().fg(MUTED)
    };

    let list = List::new(items)
        .block(base_block(&title).border_style(border_style))
        .highlight_style(Style::default().fg(Color::Black).bg(CYAN).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");

    let mut state = ListState::default();
    if !app.current_indices().is_empty() {
        state.select(Some(app.selected));
    }
    frame.render_stateful_widget(list, area, &mut state);
}

fn project_list_item(project: &ProjectInfo) -> ListItem<'static> {
    let star = if project.metadata.starred { "*" } else { " " };
    let stale = if project.is_stale() { " stale" } else { "" };
    let line = Line::from(vec![
        Span::styled(format!("{:>3} ", project.health.score), health_style(project.health.category)),
        Span::styled(format!("[{}] ", project.metadata.status.icon()), status_style(project.metadata.status)),
        Span::styled(format!("{star} "), Style::default().fg(ORANGE)),
        Span::styled(fit(&project.metadata.name, 20), Style::default().fg(Color::White)),
        Span::raw(" "),
        Span::styled(format!("{:<8}", project.kind.label()), Style::default().fg(CYAN)),
        Span::raw(" "),
        Span::styled(project.last_modified_label(), Style::default().fg(MUTED)),
        Span::styled(stale, Style::default().fg(PINK)),
    ]);
    ListItem::new(line)
}

fn draw_project_summary(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let border_style = if app.active_panel == ActivePanel::Details {
        Style::default().fg(CYAN)
    } else {
        Style::default().fg(MUTED)
    };

    let Some(project) = app.selected_project() else {
        let empty = Paragraph::new("No projects found. Add folders under the root path, then press r.")
            .alignment(Alignment::Center)
            .block(base_block("Details").border_style(border_style));
        frame.render_widget(empty, area);
        return;
    };

    let git_branch = project.git.branch.as_deref().unwrap_or("-");
    let notes = if project.metadata.notes.trim().is_empty() {
        "No notes yet"
    } else {
        project.metadata.notes.trim()
    };
    let rows = vec![
        row("Path", project.metadata.path.display().to_string(), Color::White),
        row("Type", project.kind.label().to_string(), CYAN),
        row("Status", project.metadata.status.to_string(), status_color(project.metadata.status)),
        row("Priority", project.metadata.priority.to_string(), priority_color(project.metadata.priority)),
        row("Tags", tags_label(project), ORANGE),
        row("Health", format!("{} {}", project.health.score, project.health.category), health_color(project.health.category)),
        row("Deps", format!("{}  packages {}  lock {}", project.dependencies.manager, project.dependencies.package_count, yes_no(project.dependencies.lockfile_present)), CYAN),
        row("Git branch", git_branch.to_string(), GREEN),
        row("Changed files", project.git.changed_files.to_string(), changed_color(project.git.changed_files)),
        row("Last commit", project.git.last_commit_message.clone().unwrap_or_else(|| "-".to_string()), MUTED),
        row("Ahead / behind", format!("{} / {}", project.git.ahead, project.git.behind), PINK),
        row("Tasks", format!("todo {}  doing {}  done {}", project.metadata.todo.len(), project.metadata.doing.len(), project.metadata.done_tasks.len()), Color::White),
        row("Last modified", project.last_modified_label(), MUTED),
    ];

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(15), Constraint::Min(4)])
        .split(area);

    let table = Table::new(rows, [Constraint::Length(16), Constraint::Min(16)])
        .block(base_block(&project.metadata.name).border_style(border_style))
        .column_spacing(2);
    frame.render_widget(table, layout[0]);

    let notes = Paragraph::new(notes.to_string())
        .wrap(Wrap { trim: true })
        .block(base_block("Notes Preview"));
    frame.render_widget(notes, layout[1]);
}

fn draw_footer(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let mode = match app.input_mode {
        InputMode::Normal => "NORMAL",
        InputMode::Search => "SEARCH",
        InputMode::AddTodo => "TODO",
        InputMode::EditNotes => "NOTES",
        InputMode::AddTag => "TAG",
        InputMode::CommitMessage => "COMMIT",
        InputMode::CommandPalette => "COMMAND",
        InputMode::IdeaTitle => "IDEA",
        InputMode::IdeaNotes => "IDEA NOTES",
        InputMode::SessionName => "SESSION",
        InputMode::ConfirmDelete => "CONFIRM",
    };
    let line = Line::from(vec![
        Span::styled(format!(" {mode} "), Style::default().fg(Color::Black).bg(PINK).add_modifier(Modifier::BOLD)),
        Span::raw("  j/k move  Enter detail  / search  : commands  F focus  G git  B graveyard  I ideas  H health  ? help  q quit"),
    ]);
    let footer = Paragraph::new(vec![
        line,
        Line::from(vec![Span::styled(&app.message, Style::default().fg(MUTED))]),
    ])
    .block(base_block("Shortcuts"));
    frame.render_widget(footer, area);
}

fn draw_detail(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)])
        .split(root);

    draw_header(frame, app, chunks[0]);
    let Some(project) = app.selected_project() else {
        frame.render_widget(Paragraph::new("No project selected").block(base_block("Detail")), chunks[1]);
        draw_footer(frame, app, chunks[2]);
        return;
    };

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(33), Constraint::Percentage(33)])
        .split(chunks[1]);

    draw_task_column(frame, "Todo", &project.metadata.todo, columns[0], CYAN);
    draw_task_column(frame, "Doing", &project.metadata.doing, columns[1], ORANGE);
    draw_done_and_context(frame, project, columns[2]);
    draw_footer(frame, app, chunks[2]);
}

fn draw_task_column(frame: &mut Frame<'_>, title: &str, tasks: &[String], area: Rect, color: Color) {
    let items = if tasks.is_empty() {
        vec![ListItem::new(Line::from(Span::styled("No tasks", Style::default().fg(MUTED))))]
    } else {
        tasks
            .iter()
            .map(|task| ListItem::new(Line::from(vec![Span::styled("- ", Style::default().fg(color)), Span::raw(task.clone())])))
            .collect()
    };
    frame.render_widget(List::new(items).block(base_block(title).border_style(Style::default().fg(color))), area);
}

fn draw_done_and_context(frame: &mut Frame<'_>, project: &ProjectInfo, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(33), Constraint::Percentage(33)])
        .split(area);
    draw_task_column(frame, "Done", &project.metadata.done_tasks, chunks[0], GREEN);

    let files = if project.recent_files.is_empty() {
        "No recent files found".to_string()
    } else {
        project
            .recent_files
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    };
    frame.render_widget(
        Paragraph::new(files)
            .wrap(Wrap { trim: true })
            .block(base_block("Recent Files").border_style(Style::default().fg(CYAN))),
        chunks[1],
    );

    let git = format!(
        "repo: {}\nbranch: {}\nchanged: {}\nahead: {}\nbehind: {}",
        if project.git.is_repo { "yes" } else { "no" },
        project.git.branch.as_deref().unwrap_or("-"),
        project.git.changed_files,
        project.git.ahead,
        project.git.behind
    );
    frame.render_widget(
        Paragraph::new(git).block(base_block("Git").border_style(Style::default().fg(PINK))),
        chunks[2],
    );
}

fn draw_stats(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);

    let total = app.projects.len().max(1) as f64;
    let active = app
        .projects
        .iter()
        .filter(|project| project.metadata.status == ProjectStatus::Active)
        .count();
    let stale = app.projects.iter().filter(|project| project.is_stale()).count();
    let starred = app.projects.iter().filter(|project| project.metadata.starred).count();
    let summary = analytics::summarize(&app.projects);

    let stats = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(3), Constraint::Length(3), Constraint::Min(3)])
        .split(chunks[1]);
    draw_gauge(frame, "Active Projects", active as f64 / total, active, stats[0], GREEN);
    draw_gauge(frame, "Starred Projects", starred as f64 / total, starred, stats[1], ORANGE);
    draw_gauge(frame, "Stale 30+ Days", stale as f64 / total, stale, stats[2], PINK);

    let hint = Paragraph::new(format!(
        "total: {}\nactive: {}\narchived: {}\npending tasks: {}\ncompleted tasks: {}\nmost used type: {}\ntouched this week: {}\naverage health: {}\nstale projects: {}\ncoding streak estimate: {} days",
        summary.total_projects,
        summary.active_projects,
        summary.archived_projects,
        summary.tasks_pending,
        summary.tasks_completed,
        summary.most_used_type,
        summary.touched_this_week,
        summary.average_health_score,
        summary.stale_project_count,
        summary.coding_streak_days
    ))
        .wrap(Wrap { trim: true })
        .block(base_block("Analytics"));
    frame.render_widget(hint, stats[3]);
    draw_footer(frame, app, chunks[2]);
}

fn draw_gauge(frame: &mut Frame<'_>, title: &str, ratio: f64, value: usize, area: Rect, color: Color) {
    let gauge = Gauge::default()
        .block(base_block(title))
        .gauge_style(Style::default().fg(color).bg(PANEL).add_modifier(Modifier::BOLD))
        .ratio(ratio)
        .label(format!("{value}"));
    frame.render_widget(gauge, area);
}

fn draw_focus(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);

    let Some(project) = app.selected_project() else {
        frame.render_widget(
            Paragraph::new("Select a project and press F to start focus mode.").block(base_block("Focus Mode")),
            chunks[1],
        );
        draw_footer(frame, app, chunks[2]);
        return;
    };

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(chunks[1]);
    let session = app.focus_started_at.map(session_label).unwrap_or_else(|| "00:00:00".to_string());
    let next_tasks = project
        .metadata
        .todo
        .iter()
        .take(3)
        .map(|task| format!("- {task}"))
        .collect::<Vec<_>>()
        .join("\n");
    let focus = format!(
        "{}\nstatus: {}\npriority: {}\nhealth: {} {}\nsession: {}\n\nNext tasks\n{}",
        project.metadata.name,
        project.metadata.status,
        project.metadata.priority,
        project.health.score,
        project.health.category,
        session,
        if next_tasks.is_empty() { "No next tasks".to_string() } else { next_tasks }
    );
    frame.render_widget(
        Paragraph::new(focus)
            .wrap(Wrap { trim: true })
            .block(base_block("Focus").border_style(Style::default().fg(GREEN))),
        body[0],
    );

    let notes = if project.metadata.notes.trim().is_empty() {
        "No notes yet"
    } else {
        project.metadata.notes.trim()
    };
    frame.render_widget(
        Paragraph::new(notes.to_string())
            .wrap(Wrap { trim: true })
            .block(base_block("Notes Preview").border_style(Style::default().fg(CYAN))),
        body[1],
    );
    draw_footer(frame, app, chunks[2]);
}

fn draw_graveyard(frame: &mut Frame<'_>, app: &App) {
    draw_list_screen(
        frame,
        app,
        "Dead Project Graveyard",
        "A active  x archive  D delete  e export  o open  Esc dashboard",
        |project| {
            let level = project
                .inactivity_level()
                .map(|level| level.to_string())
                .unwrap_or_else(|| "archived".to_string());
            let days = project
                .inactivity_days()
                .map(|days| days.to_string())
                .unwrap_or_else(|| "?".to_string());
            Line::from(vec![
                Span::styled(fit(&project.metadata.name, 22), Style::default().fg(Color::White)),
                Span::styled(format!("{:<10}", level), Style::default().fg(PINK)),
                Span::styled(format!("{days:>4}d "), Style::default().fg(ORANGE)),
                Span::styled(project.last_modified_label(), Style::default().fg(MUTED)),
            ])
        },
    );
}

fn draw_git_dashboard(frame: &mut Frame<'_>, app: &App) {
    draw_list_screen(
        frame,
        app,
        "Git Timeline Dashboard",
        "g menu  o open  r refresh  Esc dashboard",
        |project| {
            Line::from(vec![
                Span::styled(fit(&project.metadata.name, 20), Style::default().fg(Color::White)),
                Span::styled(format!("{:<14}", project.git.branch.as_deref().unwrap_or("-")), Style::default().fg(CYAN)),
                Span::styled(format!("chg {:<3}", project.git.changed_files), changed_color(project.git.changed_files)),
                Span::styled(format!("commits30 {:<3}", project.git.recent_commit_count), Style::default().fg(GREEN)),
                Span::styled(
                    format!("last {}d ", project.git.days_since_last_commit.map(|d| d.to_string()).unwrap_or_else(|| "?".to_string())),
                    Style::default().fg(ORANGE),
                ),
                Span::styled(project.git.last_commit_message.clone().unwrap_or_default(), Style::default().fg(MUTED)),
            ])
        },
    );
}

fn draw_health(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);
    let Some(project) = app.selected_project() else {
        frame.render_widget(Paragraph::new("No project selected").block(base_block("Health")), chunks[1]);
        draw_footer(frame, app, chunks[2]);
        return;
    };
    let body = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(8)])
        .split(chunks[1]);
    let ratio = project.health.score as f64 / 100.0;
    frame.render_widget(
        Gauge::default()
            .block(base_block(&format!("{} Health: {}", project.metadata.name, project.health.category)))
            .gauge_style(Style::default().fg(health_color(project.health.category)).bg(PANEL).add_modifier(Modifier::BOLD))
            .ratio(ratio)
            .label(format!("{}", project.health.score)),
        body[0],
    );
    let factors = project
        .health
        .factors
        .iter()
        .map(|factor| {
            let sign = if factor.impact >= 0 { "+" } else { "" };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{sign}{} ", factor.impact), Style::default().fg(if factor.impact >= 0 { GREEN } else { PINK })),
                Span::styled(format!("{}: ", factor.label), Style::default().fg(CYAN)),
                Span::raw(factor.detail.clone()),
            ]))
        })
        .collect::<Vec<_>>();
    frame.render_widget(List::new(factors).block(base_block("Score Factors")), body[1]);
    draw_footer(frame, app, chunks[2]);
}

fn draw_ideas(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);
    let items = if app.ideas.is_empty() {
        vec![ListItem::new(Line::from(Span::styled("No ideas captured. Press N to add one.", Style::default().fg(MUTED))))]
    } else {
        app.ideas
            .iter()
            .map(|idea| {
                let status = match idea.status {
                    IdeaStatus::Captured => "captured",
                    IdeaStatus::Building => "building",
                    IdeaStatus::Converted => "converted",
                };
                ListItem::new(Line::from(vec![
                    Span::styled(fit(&idea.title, 36), Style::default().fg(Color::White)),
                    Span::styled(format!("{:<10}", status), Style::default().fg(CYAN)),
                    Span::styled(format!("{:<7}", idea.priority), priority_color(idea.priority)),
                    Span::styled(idea.created_at.format("%b %d").to_string(), Style::default().fg(MUTED)),
                ]))
            })
            .collect()
    };
    let mut state = ListState::default();
    if !app.ideas.is_empty() {
        state.select(Some(app.idea_selected));
    }
    frame.render_stateful_widget(
        List::new(items)
            .block(base_block("Idea Vault").border_style(Style::default().fg(PINK)))
            .highlight_style(Style::default().fg(Color::Black).bg(PINK).add_modifier(Modifier::BOLD))
            .highlight_symbol(">> "),
        chunks[1],
        &mut state,
    );
    draw_footer(frame, app, chunks[2]);
}

fn draw_help(frame: &mut Frame<'_>, app: &App) {
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);
    let help = "Navigation: j/k or arrows move, Enter detail, Esc dashboard, q quit\n\nScreens: F focus, G git dashboard, B graveyard, I ideas, S analytics, H health, ? help\n\nProject actions: f star, s status, p priority, t todo, d done, n notes, T tag, o open, l launch, r refresh, x archive\n\nGit menu: g then s status, p pull, a add all, c commit, u push\n\nCommand palette: : then focus, git, graveyard, ideas, stats, health, refresh, save <name>\n\nIdea vault: N new idea, b mark building, v convert to static-html project, D delete";
    frame.render_widget(
        Paragraph::new(help)
            .wrap(Wrap { trim: true })
            .block(base_block("Help").border_style(Style::default().fg(CYAN))),
        chunks[1],
    );
    draw_footer(frame, app, chunks[2]);
}

fn draw_list_screen<F>(frame: &mut Frame<'_>, app: &App, title: &str, help: &str, render: F)
where
    F: Fn(&ProjectInfo) -> Line<'static>,
{
    let root = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8), Constraint::Length(3)])
        .split(root);
    draw_header(frame, app, chunks[0]);
    let items = app
        .current_indices()
        .iter()
        .filter_map(|index| app.projects.get(*index))
        .map(|project| ListItem::new(render(project)))
        .collect::<Vec<_>>();
    let items = if items.is_empty() {
        vec![ListItem::new(Line::from(Span::styled("Nothing to show here.", Style::default().fg(MUTED))))]
    } else {
        items
    };
    let mut state = ListState::default();
    if !app.current_indices().is_empty() {
        state.select(Some(app.selected));
    }
    frame.render_stateful_widget(
        List::new(items)
            .block(base_block(title).border_style(Style::default().fg(CYAN)))
            .highlight_style(Style::default().fg(Color::Black).bg(CYAN).add_modifier(Modifier::BOLD))
            .highlight_symbol(">> "),
        chunks[1],
        &mut state,
    );
    let footer = Paragraph::new(vec![
        Line::from(help),
        Line::from(vec![Span::styled(&app.message, Style::default().fg(MUTED))]),
    ])
    .block(base_block("Shortcuts"));
    frame.render_widget(footer, chunks[2]);
}

fn draw_input(frame: &mut Frame<'_>, app: &App) {
    let title = match app.input_mode {
        InputMode::Search => "Search projects",
        InputMode::AddTodo => "Add todo",
        InputMode::EditNotes => "Edit notes",
        InputMode::AddTag => "Add tag",
        InputMode::CommitMessage => "Git commit message",
        InputMode::CommandPalette => "Command palette",
        InputMode::IdeaTitle => "Idea title",
        InputMode::IdeaNotes => "Idea notes",
        InputMode::SessionName => "Session name",
        InputMode::ConfirmDelete => "Type DELETE to confirm",
        InputMode::Normal => "",
    };
    let area = centered_rect(70, 20, frame.area());
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(app.input.as_str())
            .block(base_block(title).border_style(Style::default().fg(PINK)))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_git_menu(frame: &mut Frame<'_>) {
    let area = centered_rect(46, 32, frame.area());
    frame.render_widget(Clear, area);
    let content = vec![
        Line::from("s  git status"),
        Line::from("p  git pull --ff-only"),
        Line::from("a  git add ."),
        Line::from("c  git commit"),
        Line::from("u  git push"),
        Line::from("Esc close"),
    ];
    frame.render_widget(
        Paragraph::new(content)
            .block(base_block("Git Actions").border_style(Style::default().fg(GREEN)))
            .alignment(Alignment::Left),
        area,
    );
}

fn row(label: &str, value: String, color: Color) -> Row<'static> {
    Row::new(vec![
        Span::styled(label.to_string(), Style::default().fg(MUTED)),
        Span::styled(value, Style::default().fg(color)),
    ])
}

fn tags_label(project: &ProjectInfo) -> String {
    if project.metadata.tags.is_empty() {
        "-".to_string()
    } else {
        project.metadata.tags.join(", ")
    }
}

fn base_block(title: &str) -> Block<'_> {
    Block::default()
        .title(Span::styled(title.to_string(), Style::default().fg(CYAN).add_modifier(Modifier::BOLD)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(MUTED))
        .style(Style::default().bg(Color::Reset))
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

fn status_style(status: ProjectStatus) -> Style {
    Style::default().fg(status_color(status)).add_modifier(Modifier::BOLD)
}

fn status_color(status: ProjectStatus) -> Color {
    match status {
        ProjectStatus::Planning => CYAN,
        ProjectStatus::Active => GREEN,
        ProjectStatus::Paused => ORANGE,
        ProjectStatus::Done => Color::Rgb(155, 255, 180),
        ProjectStatus::Archived => MUTED,
    }
}

fn health_style(category: HealthCategory) -> Style {
    Style::default().fg(health_color(category)).add_modifier(Modifier::BOLD)
}

fn health_color(category: HealthCategory) -> Color {
    match category {
        HealthCategory::Excellent => GREEN,
        HealthCategory::Good => CYAN,
        HealthCategory::Warning => ORANGE,
        HealthCategory::Critical => PINK,
    }
}

fn priority_color(priority: Priority) -> Color {
    match priority {
        Priority::Low => MUTED,
        Priority::Medium => CYAN,
        Priority::High => PINK,
    }
}

fn changed_color(changed: usize) -> Color {
    if changed == 0 {
        GREEN
    } else {
        ORANGE
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

fn session_label(started: chrono::DateTime<Utc>) -> String {
    let elapsed = Utc::now().signed_duration_since(started);
    duration_label(elapsed.to_std().unwrap_or_default())
}

fn fit(value: &str, max_chars: usize) -> String {
    let mut output = value.chars().take(max_chars).collect::<String>();
    if value.chars().count() > max_chars {
        output.push('~');
    }
    format!("{output:<width$}", width = max_chars + 1)
}
