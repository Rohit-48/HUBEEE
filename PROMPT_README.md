# DevHub Prompt README

This file explains the product prompt, implementation scope, architecture, and usage model for the Rust terminal application **DevHub**.

## Product Summary

DevHub is a terminal-based workspace manager for developers. It is designed for people who keep many real code projects inside a root folder such as `~/Dev/`.

The app is not a Jira, Trello, or generic task board clone. It is filesystem-aware. It scans actual folders, detects project types, inspects git repositories, tracks metadata, surfaces stale projects, stores notes and tasks, and gives the user a fast terminal dashboard for daily development work.

The binary command is:

```sh
devhub
```

The app can also be run during development with:

```sh
cargo run -- --path ~/Dev
```

## Core Prompt Goal

The original goal was to build a production-quality Rust TUI application named **DevHub** with:

- Rust stable
- `ratatui` for terminal UI
- `crossterm` for terminal events
- `clap` for CLI commands
- `serde` and `serde_json` for persistence
- `walkdir` for filesystem scanning
- `git2` for git inspection
- `anyhow` and `color-eyre` style error handling
- `chrono` for dates and timestamps

The upgraded prompt expanded DevHub into a daily-driver developer dashboard with health scoring, focus mode, a graveyard for inactive projects, project generation, sessions, git timeline views, dependency inspection, an idea vault, and analytics.

## Project Detection

Every direct child folder inside the configured root path is treated as a project candidate.

DevHub detects project type using these files:

| File | Detected Type |
|---|---|
| `Cargo.toml` | Rust |
| `package.json` with `next` dependency | Next.js |
| `package.json` with `react` dependency | React |
| `package.json` | Node.js |
| `requirements.txt` | Python |
| `pyproject.toml` | Python / Poetry style |
| `go.mod` | Go |
| `CMakeLists.txt` | C/C++ |
| `.git` | Git repository |
| none matched | Unknown |

The scanner intentionally treats only direct children of the root as projects. It uses deeper walking only for metadata such as last modified time and recent files.

## Metadata Model

Project metadata is stored in:

```text
~/.config/devhub/projects.json
```

Each project stores:

- `name`
- `path`
- `status`: `planning`, `active`, `paused`, `done`, `archived`
- `priority`: `low`, `medium`, `high`
- `tags`
- `todo`
- `doing`
- `done_tasks`
- `notes`
- `starred`
- `created_at`
- `updated_at`

If a project folder exists but metadata is missing, DevHub creates metadata automatically during scan.

## Config And Data Files

DevHub follows Linux config/data conventions.

Config files:

```text
~/.config/devhub/settings.json
~/.config/devhub/projects.json
~/.config/devhub/sessions.json
~/.config/devhub/ideas.json
```

Data/report files:

```text
~/.local/share/devhub/
```

Example files are included under:

```text
examples/projects.json
examples/settings.json
examples/sessions.json
examples/ideas.json
```

## Module Architecture

The codebase is organized by responsibility:

| Module | Responsibility |
|---|---|
| `main.rs` | CLI parsing, command routing, terminal setup |
| `app.rs` | Main app state, keyboard handling, screen transitions, actions |
| `ui.rs` | Ratatui rendering and terminal visuals |
| `models.rs` | Shared enums, structs, serialized data models |
| `config.rs` | Config/data paths and settings persistence |
| `storage.rs` | Project metadata loading/saving |
| `scanner.rs` | Filesystem project discovery and project enrichment |
| `git.rs` | Git repository inspection and git command actions |
| `events.rs` | Crossterm event polling |
| `actions.rs` | Open editor and launch project actions |
| `health.rs` | Project health scoring engine |
| `dependencies.rs` | Dependency manifest detection and package counts |
| `analytics.rs` | Workspace statistics and summaries |
| `graveyard.rs` | Inactive project detection and report export |
| `templates.rs` | Built-in project generator templates |
| `sessions.rs` | Workspace session save/load/list/delete |
| `ideas.rs` | Idea vault persistence and actions |

## TUI Screens

### Dashboard

The main screen shows:

- App header
- Root path
- Current time
- Total project count
- Scrollable project list
- Selected project detail panel
- Footer with shortcuts and messages

The project list includes:

- Health score
- Status icon
- Star marker
- Project name
- Detected type
- Last modified time
- Stale indicator

The detail panel includes:

- Path
- Type
- Status
- Priority
- Tags
- Health score and category
- Dependency manager/package count/lockfile
- Git branch
- Changed files
- Last commit
- Ahead/behind
- Task counts
- Notes preview

### Detail View

Shows task columns and project context:

- Todo
- Doing
- Done
- Recent files
- Git info

### Focus Mode

Focus mode is entered with `F`.

It shows only the selected project:

- Project name
- Status
- Priority
- Health score
- Session timer
- Top three next tasks
- Notes preview

Escape exits focus mode.

The last focused project is persisted in settings.

### Graveyard

The graveyard screen is opened with `B`.

It lists inactive or archived projects:

- `30+` days: stale
- `60+` days: abandoned
- `90+` days: fossil

Actions:

- `A`: mark active again
- `x`: archive
- `D`: delete with confirmation
- `e`: export graveyard report
- `o`: open project

### Git Dashboard

The git dashboard is opened with `G`.

It shows all git repositories with:

- Project name
- Branch
- Changed files
- Recent commit count
- Days since last commit
- Last commit message

The git menu is opened with `g`.

### Health Screen

The health screen is opened with `H`.

It shows:

- Health score gauge
- Health category
- Score factors
- Positive and negative score impacts

Health categories:

| Score | Category |
|---|---|
| `80-100` | Excellent |
| `60-79` | Good |
| `40-59` | Warning |
| `0-39` | Critical |

### Idea Vault

The idea vault is opened with `I`.

It supports:

- Listing captured ideas
- Adding ideas
- Marking an idea as building
- Converting an idea into a static HTML project
- Deleting ideas

Ideas can also be captured from the CLI.

### Analytics

The analytics screen is opened with `S`.

It shows:

- Total projects
- Active projects
- Archived projects
- Pending tasks
- Completed tasks
- Most used project type
- Projects touched this week
- Average health score
- Stale project count
- Coding streak estimate

### Help

The help screen is opened with `?`.

It lists navigation, screen shortcuts, project actions, git actions, command palette options, and idea vault actions.

## Keyboard Reference

General navigation:

| Key | Action |
|---|---|
| `j` / Down | Move down |
| `k` / Up | Move up |
| `Enter` | Open detail view |
| `Esc` | Return to dashboard / exit focus |
| `q` | Quit |
| `Tab` | Switch visual panel focus |

Project actions:

| Key | Action |
|---|---|
| `/` | Search/filter |
| `:` | Command palette |
| `a` | Save/add metadata |
| `s` | Cycle status |
| `p` | Cycle priority |
| `t` | Add todo |
| `d` | Mark first doing/todo task done |
| `n` | Edit notes |
| `T` | Add tag |
| `f` | Star/unstar |
| `r` | Refresh scan |
| `o` | Open project in editor |
| `l` | Launch detected dev command |
| `x` | Archive project |

Screens:

| Key | Screen |
|---|---|
| `F` | Focus mode |
| `G` | Git dashboard |
| `B` | Graveyard |
| `I` | Idea vault |
| `S` | Analytics |
| `H` | Health details |
| `?` | Help |

Git menu:

| Key | Action |
|---|---|
| `g` | Open git menu |
| `s` | Git status |
| `p` | Git pull `--ff-only` |
| `a` | Git add all |
| `c` | Git commit prompt |
| `u` | Git push |

Idea vault:

| Key | Action |
|---|---|
| `N` | New idea |
| `b` | Mark building |
| `v` | Convert idea to project |
| `D` | Delete idea |

Graveyard:

| Key | Action |
|---|---|
| `A` | Restore active |
| `D` | Delete with confirmation |
| `e` | Export report |

## Search Examples

Search/filter supports normal terms and some natural phrases:

```text
rust
active
starred
backend
next
stale
archived
excellent
cargo
show only rust projects
show active only
show starred only
```

Search matches project name, type, status, priority, tags, health category, and dependency manager.

## CLI Commands

### Run Dashboard

```sh
devhub
devhub --path ~/Projects
```

### Create Project From Template

```sh
devhub --path ~/Dev new rust-cli mycli --commit
devhub --path ~/Dev new react-vite portfolio
devhub --path ~/Dev new nextjs saasapp
devhub --path ~/Dev new python-basic automation
devhub --path ~/Dev new node-api service-api
devhub --path ~/Dev new static-html landing-page
```

Supported templates:

- `rust-cli`
- `react-vite`
- `nextjs`
- `python-basic`
- `node-api`
- `static-html`

Template aliases are also accepted for common names such as `rust`, `react`, `next`, `python`, `node`, and `html`.

### Capture Idea

```sh
devhub idea "AI portfolio reviewer"
devhub idea "AI portfolio reviewer" --tags ai,portfolio --notes "Start with static MVP"
```

### Manage Sessions

```sh
devhub session save workday
devhub session load workday
devhub session list
devhub session delete workday
```

## Health Scoring

The health engine produces a score from `0` to `100`.

Inputs include:

- Last modified date
- README presence
- Git repository presence
- Recent commits
- Todo and doing task count
- Completed task count
- Notes presence
- Test folder presence
- Dependency manifest presence
- Archived status penalty
- Long inactivity penalty

The score is intentionally explainable. The health screen lists each factor and its positive or negative impact.

## Dependency Watcher

The dependency module detects:

- `Cargo.toml`
- `package.json`
- `requirements.txt`
- `pyproject.toml`

It reports:

- Dependency manager
- Manifest file
- Package count where simple parsing is possible
- Lockfile presence
- Whether real outdated checks are architecturally supported

Real network-based outdated checks are intentionally left as a future extension.

## Git Integration

Git inspection uses `git2` for local repository metadata:

- Current branch
- Changed file count
- Ahead/behind
- Last commit message
- Recent commit count
- Days since last commit

Git actions use the `git` executable:

- `git status --short --branch`
- `git pull --ff-only`
- `git add .`
- `git commit -m`
- `git push`

## Editor Opening

Pressing `o` opens the selected project:

1. `code` if available
2. `nvim` if available
3. Otherwise, DevHub prints the shell path to open manually

## Verification Commands

The app has been verified with:

```sh
cargo check
cargo build
cargo run -- --help
cargo run -- new --help
cargo run -- session --help
XDG_CONFIG_HOME=/tmp/devhub-check-config XDG_DATA_HOME=/tmp/devhub-check-data cargo run -- session list
XDG_CONFIG_HOME=/tmp/devhub-check-config XDG_DATA_HOME=/tmp/devhub-check-data cargo run -- idea "AI portfolio reviewer" --tags ai,portfolio --notes "Start with static MVP"
XDG_CONFIG_HOME=/tmp/devhub-check-config XDG_DATA_HOME=/tmp/devhub-check-data cargo run -- --path /tmp/devhub-template-root new python-basic smoke-py
```

`cargo fmt` and `cargo clippy` were not available in the current Rust toolchain during implementation.

## Future Roadmap

Good next improvements:

- Install `rustfmt` and `clippy`, then run formatting and linting
- Move slow git actions into a background worker
- Add custom templates from `~/.config/devhub/templates`
- Add configurable editor and per-project launch commands
- Add proper task movement between todo, doing, and done
- Add real outdated dependency checks
- Add trash integration instead of permanent graveyard deletes
- Add import/export subcommands
- Add theme persistence and theme toggling
- Add richer session restore for selected screen state and timers

