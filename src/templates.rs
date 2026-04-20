use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Context, Result};
use git2::Repository;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateKind {
    RustCli,
    ReactVite,
    Nextjs,
    PythonBasic,
    NodeApi,
    StaticHtml,
}

impl TemplateKind {
    pub fn parse(raw: &str) -> Result<Self> {
        match raw {
            "rust" | "rust-cli" => Ok(Self::RustCli),
            "react" | "react-vite" => Ok(Self::ReactVite),
            "next" | "nextjs" => Ok(Self::Nextjs),
            "python" | "python-basic" => Ok(Self::PythonBasic),
            "node" | "node-api" => Ok(Self::NodeApi),
            "html" | "static" | "static-html" => Ok(Self::StaticHtml),
            _ => Err(anyhow!("unknown template '{raw}'")),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RustCli => "rust-cli",
            Self::ReactVite => "react-vite",
            Self::Nextjs => "nextjs",
            Self::PythonBasic => "python-basic",
            Self::NodeApi => "node-api",
            Self::StaticHtml => "static-html",
        }
    }
}

pub fn create(root: &Path, template: TemplateKind, name: &str, first_commit: bool) -> Result<()> {
    let project_dir = root.join(name);
    if project_dir.exists() {
        return Err(anyhow!("{} already exists", project_dir.display()));
    }
    fs::create_dir_all(&project_dir).with_context(|| format!("failed to create {}", project_dir.display()))?;

    match template {
        TemplateKind::RustCli => rust_cli(&project_dir, name)?,
        TemplateKind::ReactVite => react_vite(&project_dir, name)?,
        TemplateKind::Nextjs => nextjs(&project_dir, name)?,
        TemplateKind::PythonBasic => python_basic(&project_dir, name)?,
        TemplateKind::NodeApi => node_api(&project_dir, name)?,
        TemplateKind::StaticHtml => static_html(&project_dir, name)?,
    }

    init_git(&project_dir, first_commit)?;
    Ok(())
}

fn rust_cli(path: &Path, name: &str) -> Result<()> {
    fs::create_dir_all(path.join("src"))?;
    write(path.join("Cargo.toml").as_path(), &format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nanyhow = \"1\"\nclap = {{ version = \"4\", features = [\"derive\"] }}\n", sanitize_package_name(name)))?;
    write(path.join("src/main.rs").as_path(), "use clap::Parser;\n\n#[derive(Parser)]\nstruct Cli {}\n\nfn main() {\n    let _cli = Cli::parse();\n    println!(\"hello from rust-cli\");\n}\n")?;
    common(path, name, "/target\n")?;
    Ok(())
}

fn react_vite(path: &Path, name: &str) -> Result<()> {
    fs::create_dir_all(path.join("src"))?;
    write(path.join("package.json").as_path(), &format!("{{\n  \"name\": \"{}\",\n  \"version\": \"0.1.0\",\n  \"private\": true,\n  \"scripts\": {{ \"dev\": \"vite\", \"build\": \"vite build\" }},\n  \"dependencies\": {{ \"@vitejs/plugin-react\": \"latest\", \"vite\": \"latest\", \"react\": \"latest\", \"react-dom\": \"latest\" }},\n  \"devDependencies\": {{}}\n}}\n", sanitize_package_name(name)))?;
    write(path.join("index.html").as_path(), "<div id=\"root\"></div><script type=\"module\" src=\"/src/main.jsx\"></script>\n")?;
    write(path.join("src/main.jsx").as_path(), "import React from 'react';\nimport { createRoot } from 'react-dom/client';\nimport './style.css';\n\nfunction App() {\n  return <main><h1>React Vite App</h1></main>;\n}\n\ncreateRoot(document.getElementById('root')).render(<App />);\n")?;
    write(path.join("src/style.css").as_path(), "body { margin: 0; font-family: system-ui, sans-serif; }\nmain { padding: 3rem; }\n")?;
    common(path, name, "node_modules\ndist\n.env\n")?;
    Ok(())
}

fn nextjs(path: &Path, name: &str) -> Result<()> {
    fs::create_dir_all(path.join("app"))?;
    write(path.join("package.json").as_path(), &format!("{{\n  \"name\": \"{}\",\n  \"version\": \"0.1.0\",\n  \"private\": true,\n  \"scripts\": {{ \"dev\": \"next dev\", \"build\": \"next build\", \"start\": \"next start\" }},\n  \"dependencies\": {{ \"next\": \"latest\", \"react\": \"latest\", \"react-dom\": \"latest\" }},\n  \"devDependencies\": {{}}\n}}\n", sanitize_package_name(name)))?;
    write(path.join("app/page.jsx").as_path(), "export default function Page() {\n  return <main><h1>Next.js App</h1></main>;\n}\n")?;
    write(path.join("app/layout.jsx").as_path(), "export const metadata = { title: 'Next.js App' };\n\nexport default function RootLayout({ children }) {\n  return <html lang=\"en\"><body>{children}</body></html>;\n}\n")?;
    common(path, name, "node_modules\n.next\nout\n.env\n")?;
    Ok(())
}

fn python_basic(path: &Path, name: &str) -> Result<()> {
    write(path.join("main.py").as_path(), "def main():\n    print('hello from python-basic')\n\nif __name__ == '__main__':\n    main()\n")?;
    write(path.join("requirements.txt").as_path(), "")?;
    common(path, name, ".venv\n__pycache__\n*.pyc\n")?;
    Ok(())
}

fn node_api(path: &Path, name: &str) -> Result<()> {
    fs::create_dir_all(path.join("src"))?;
    write(path.join("package.json").as_path(), &format!("{{\n  \"name\": \"{}\",\n  \"version\": \"0.1.0\",\n  \"type\": \"module\",\n  \"scripts\": {{ \"dev\": \"node --watch src/server.js\", \"start\": \"node src/server.js\" }},\n  \"dependencies\": {{ \"express\": \"latest\" }},\n  \"devDependencies\": {{}}\n}}\n", sanitize_package_name(name)))?;
    write(path.join("src/server.js").as_path(), "import express from 'express';\n\nconst app = express();\napp.get('/health', (_req, res) => res.json({ ok: true }));\napp.listen(3000, () => console.log('API listening on :3000'));\n")?;
    common(path, name, "node_modules\n.env\ndist\n")?;
    Ok(())
}

fn static_html(path: &Path, name: &str) -> Result<()> {
    write(path.join("index.html").as_path(), "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Static Site</title><link rel=\"stylesheet\" href=\"style.css\"></head><body><main><h1>Static Site</h1></main></body></html>\n")?;
    write(path.join("style.css").as_path(), "body { margin: 0; font-family: system-ui, sans-serif; }\nmain { padding: 3rem; }\n")?;
    common(path, name, ".DS_Store\n")?;
    Ok(())
}

fn common(path: &Path, name: &str, gitignore: &str) -> Result<()> {
    write(path.join("README.md").as_path(), &format!("# {name}\n\nCreated with DevHub.\n"))?;
    write(path.join(".gitignore").as_path(), gitignore)
}

fn init_git(path: &Path, first_commit: bool) -> Result<()> {
    Repository::init(path).with_context(|| format!("failed to initialize git repository in {}", path.display()))?;
    if first_commit {
        let _ = Command::new("git").args(["add", "."]).current_dir(path).output();
        let _ = Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(path)
            .output();
    }
    Ok(())
}

fn write(path: &Path, contents: &str) -> Result<()> {
    fs::write(path, contents).with_context(|| format!("failed to write {}", path.display()))
}

fn sanitize_package_name(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' { ch } else { '-' })
        .collect()
}
