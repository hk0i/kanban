mod tasks;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tiny_http::{Header, Response, Server};

const PAGE: &str = include_str!("index.html");
const USAGE: &str = "usage: kanban serve [--dir <tasks dir>] [--port <port>]";

/// Optional `kanban.toml` in the directory where `kanban serve` runs.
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
    let mut board: Board = std::fs::read_to_string("kanban.toml")
        .map(|t| toml::from_str(&t).unwrap_or_else(|e| exit(&format!("kanban.toml: {e}"))))
        .unwrap_or_default();

    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("serve") {
        exit(USAGE);
    }
    while let Some(flag) = args.next() {
        let value = args.next().unwrap_or_else(|| exit(USAGE));
        match flag.as_str() {
            "--dir" => board.tasks_dir = value.into(),
            "--port" => board.port = value.parse().unwrap_or_else(|_| exit(USAGE)),
            _ => exit(USAGE),
        }
    }

    let addr = format!("127.0.0.1:{}", board.port);
    let server = Server::http(&addr).unwrap_or_else(|e| exit(&format!("{addr}: {e}")));
    println!("kanban: http://{addr}  ({})", board.tasks_dir.display());

    for request in server.incoming_requests() {
        let (body, kind) = match request.url() {
            "/api/tasks" => {
                let (tasks, errors) = tasks::load(&board.tasks_dir);
                let json = serde_json::json!({ "board": &board, "tasks": tasks, "errors": errors });
                (json.to_string(), "application/json")
            }
            _ => (PAGE.to_string(), "text/html; charset=utf-8"),
        };
        let header = Header::from_bytes("Content-Type", kind).expect("static header");
        let _ = request.respond(Response::from_string(body).with_header(header));
    }
}

fn exit(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}
