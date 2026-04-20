# DevHub

![DevHub](image.png)

DevHub is a terminal-based workspace manager for developers. It scans a real project root such as `~/Dev`, detects project types from files on disk, persists project metadata, shows git state, scores project health, and provides a keyboard-driven dashboard.

## Features

- Root directory management with `devhub --path ~/Projects`
- Persistent config and project metadata in `~/.config/devhub`
- Direct-child project scanning for Rust, Node.js, React, Next.js, Python, Go, C/C++, Git, and unknown projects
- Ratatui dashboard with project list, detail panel, status badges, git branch, changed-file counts, task counts, notes, and recent files
- Live search by name, type, status, `starred`, tag, `stale`, and `archived`
- Detail screen with todo, doing, done, recent files, and git info
- Git actions menu for status, pull, add all, and commit prompt
- Open selected project in VS Code, fallback to `nvim`, then shell path output
- Basic project stats screen and stale-project detection for folders not touched in 30+ days
- Project health score with factor inspection
- Focus mode with session clock and top tasks
- Dead project graveyard with archive, restore, delete confirmation, and report export
- Git timeline dashboard across all repositories
- Dependency watcher for Cargo, npm, pip, and pyproject projects
- Idea vault with CLI capture and TUI conversion into projects
- Project generator templates for Rust, React Vite, Next.js, Python, Node API, and static HTML
- Workspace sessions with save/load/list/delete commands

## Setup

Install Rust stable, then build the binary:

```sh
cargo build --release
```

The executable will be available at:

```sh
./target/release/devhub
```

Install it into your Cargo bin directory if desired:

```sh
cargo install --path .
```

## Run

Use the default project root:

```sh
devhub
```

Use a custom root and persist it as the last-used path:

```sh
devhub --path ~/Projects
```

Create projects from templates:

```sh
devhub --path ~/Dev new rust-cli mycli --commit
devhub new react-vite portfolio
devhub new nextjs saasapp
devhub new python-basic automation
devhub new node-api service-api
devhub new static-html landing-page
```

Capture ideas:

```sh
devhub idea "AI portfolio reviewer" --tags ai,portfolio --notes "Start with static MVP"
```

Manage sessions:

```sh
devhub session save workday
devhub session load workday
devhub session list
devhub session delete workday
```

Every direct child folder under the root is treated as a project candidate. Missing metadata is created automatically in:

```text
~/.config/devhub/projects.json
```

App settings are stored in:

```text
~/.config/devhub/settings.json
```

Sessions and ideas are stored in:

```text
~/.config/devhub/sessions.json
~/.config/devhub/ideas.json
```

Reports and future cache data use:

```text
~/.local/share/devhub/
```

## Keyboard

- `j/k` or arrows: move selection
- `Enter`: open detail screen
- `Esc`: return to dashboard or close a modal
- `/`: live search
- `Tab`: switch visual focus between project list and detail panel
- `a`: create/save metadata for selected project
- `s`: cycle status
- `p`: cycle priority
- `t`: add todo
- `d`: mark first doing task done, or first todo task done
- `n`: edit notes
- `T`: add tag
- `f`: star or unstar
- `r`: refresh scan
- `o`: open project in editor
- `g`: git actions menu
- `l`: launch a known dev command when detected
- `S`: project stats screen
- `F`: focus mode for selected project
- `G`: git timeline dashboard
- `B`: dead project graveyard
- `I`: idea vault
- `H`: health score details
- `?`: help modal
- `:`: command palette
- `W`: save TUI session
- In idea vault, `N` adds an idea, `b` marks building, `v` converts to a static HTML project, `D` deletes
- In graveyard, `A` restores active, `D` asks for delete confirmation, `e` exports a report
- `x`: archive project
- `q`: quit

## Search Examples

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
```

Multi-word searches require every word to match project name, type, status, priority, or tags.

## Metadata Example

See:

- [examples/projects.json](examples/projects.json)
- [examples/settings.json](examples/settings.json)
- [examples/sessions.json](examples/sessions.json)
- [examples/ideas.json](examples/ideas.json)

DevHub writes the same structures to `~/.config/devhub/`.

## Future Improvements

- Full task editing with reordering and moving between todo and doing
- Configurable editor and custom launch commands per project
- Background worker for very large workspaces and long git operations
- Real outdated dependency checks behind the dependency watcher interface
- Custom user templates loaded from `~/.config/devhub/templates`
- Theme toggle persisted in settings
- Safer trash integration for graveyard deletes
