use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Task {
    #[serde(deserialize_with = "scalar")]
    pub id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub status: String,
    pub track: String,
    pub assignee: String,
    pub branch: String,
    #[serde(deserialize_with = "scalars")]
    pub depends_on: Vec<String>,
    pub tags: Vec<String>,
    /// Set from the file name, not the frontmatter.
    #[serde(skip_deserializing)]
    pub file: String,
}

/// Accepts `id: 0007` as well as `id: "0007"`; YAML reads the bare form as a number.
fn scalar<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(text(serde_yaml::Value::deserialize(d)?))
}

fn scalars<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(Vec::<serde_yaml::Value>::deserialize(d)?.into_iter().map(text).collect())
}

fn text(v: serde_yaml::Value) -> String {
    match v {
        serde_yaml::Value::String(s) => s,
        serde_yaml::Value::Number(n) => n.to_string(),
        other => serde_yaml::to_string(&other).unwrap_or_default().trim().to_string(),
    }
}

/// Reads every `*.md` with YAML frontmatter; files without it are skipped, bad ones reported.
pub fn load(dir: &Path) -> (Vec<Task>, Vec<String>) {
    let mut tasks = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (tasks, vec![format!("cannot read {}", dir.display())]);
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        match parse(&text) {
            Some(Ok(mut task)) => {
                task.file = name;
                tasks.push(task);
            }
            Some(Err(e)) => errors.push(format!("{name}: {e}")),
            None => {}
        }
    }
    tasks.sort_by(|a, b| a.id.cmp(&b.id));
    (tasks, errors)
}

fn parse(text: &str) -> Option<Result<Task, serde_yaml::Error>> {
    let rest = text.strip_prefix("---")?;
    let end = rest.find("\n---")?;
    Some(serde_yaml::from_str(&rest[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frontmatter_and_ignores_body() {
        let text = "---\nid: 0007\ntitle: Ledger\ntype: feature\nstatus: doing\ndepends_on: [2]\n---\n## Goal\n";
        let task = parse(text).unwrap().unwrap();
        assert_eq!(task.id, "0007");
        assert_eq!(task.title, "Ledger");
        assert_eq!(task.kind, "feature");
        assert_eq!(task.depends_on, vec!["2"]);
        assert!(parse("no frontmatter").is_none());
    }
}
