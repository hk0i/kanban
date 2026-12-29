mod tasks;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tiny_http::{Header, Response, Server};

const PAGE: &str = include_str!("index.html");
const USAGE: &str = "usage: kanban serve [--dir <project dir>] [--port <port>]";

/// Optional `kanban.toml` in the project dir.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Board {
    title: String,
    tasks_dir: PathBuf,
    port: u16,
    statuses: Vec<String>,
    types: Vec<String>,
    group_by: String,
}

impl Default for Board {
    fn default() -> Self {
        let names = |s: &str| s.split(' ').map(String::from).collect();
        Self {
            title: std::env::current_dir()
                .ok()
                .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "Kanban".into()),
            tasks_dir: "plans/tasks".into(),
            port: 7878,
            statuses: names("todo doing review blocked done"),
            types: names("feature enhancement bug task spike docs chore"),
            group_by: "track".into(),
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("serve") {
        exit(USAGE);
    }
    let mut project = PathBuf::from(".");
    let mut port = None;
    while let Some(flag) = args.next() {
        let value = args.next().unwrap_or_else(|| exit(USAGE));
        match flag.as_str() {
            "--dir" => project = value.into(),
            "--port" => port = Some(value.parse().unwrap_or_else(|_| exit(USAGE))),
            _ => exit(USAGE),
        }
    }

    let mut board: Board = std::fs::read_to_string(project.join("kanban.toml"))
        .map(|t| toml::from_str(&t).unwrap_or_else(|e| exit(&format!("kanban.toml: {e}"))))
        .unwrap_or_default();
    board.tasks_dir = resolve(&project, &board.tasks_dir);
    if let Some(port) = port {
        board.port = port;
    }
    if !board.tasks_dir.is_dir() {
        exit(&format!("kanban: tasks dir not found: {}", board.tasks_dir.display()));
    }

    let addr = format!("127.0.0.1:{}", board.port);
    let server = Server::http(&addr).unwrap_or_else(|e| exit(&format!("{addr}: {e}")));
    println!("kanban: http://{addr}  ({})", board.tasks_dir.display());

    for request in server.incoming_requests() {
        let (body, kind) = match request.url() {
            "/api/tasks" => {
                let (mut tasks, mut errors) = tasks::load(&board.tasks_dir);
                for (dir, branch) in worktrees(&project, &board.tasks_dir) {
                    if dir.is_dir() {
                        let (extra, errs) = tasks::load(&dir);
                        tasks::merge(&mut tasks, extra, &branch);
                        errors.extend(errs);
                    }
                }
                let json = serde_json::json!({ "board": &board, "tasks": tasks, "errors": errors });
                (json.to_string(), "application/json")
            }
            _ => (PAGE.to_string(), "text/html; charset=utf-8"),
        };
        let header = Header::from_bytes("Content-Type", kind).expect("static header");
        let _ = request.respond(Response::from_string(body).with_header(header));
    }
}

/// Joins a relative `tasks_dir` onto the project root; absolute paths pass through.
fn resolve(project: &Path, tasks_dir: &Path) -> PathBuf {
    project.join(tasks_dir)
}

/// Tasks dirs of linked git worktrees, with their branch; none if git is unavailable.
fn worktrees(project: &Path, tasks_dir: &Path) -> Vec<(PathBuf, String)> {
    let Ok(out) = std::process::Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(project)
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut entries = text.split("\n\n").filter_map(|block| {
        let path = block.lines().find_map(|l| l.strip_prefix("worktree "))?;
        let branch = block.lines().find_map(|l| l.strip_prefix("branch refs/heads/")).unwrap_or("detached");
        Some((PathBuf::from(path), branch.to_string()))
    });
    let Some((root, _)) = entries.next() else { return Vec::new() };
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let Ok(rel) = canon(tasks_dir).strip_prefix(canon(&root)).map(Path::to_path_buf) else {
        return Vec::new();
    };
    entries.map(|(path, branch)| (path.join(&rel), branch)).collect()
}

fn exit(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_tasks_dir_against_project() {
        assert_eq!(resolve(Path::new("/p"), Path::new("plans/tasks")), Path::new("/p/plans/tasks"));
        assert_eq!(resolve(Path::new("/p"), Path::new("/abs/tasks")), Path::new("/abs/tasks"));
    }
}
