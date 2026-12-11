//! The family roster, one row per declared project, for the content grid.
//!
//! The roster is `civilian-restore/docs/family-projects.json`, written by the family audit at commit `d02fda8`.
//! The grid shows every row it holds — 56 projects — and never a hand-picked subset: a row whose root is not on
//! this disk keeps its own code (`root-absent`), and a Debian row keeps `debian-carrier` rather than being
//! dropped. The file is read, not re-derived, so the window cannot disagree with the audit.

use std::path::Path;

use crate::app::Tile;

/// The roster, on this machine. `DMF_ROSTER` overrides it, so a test can point at a small file.
pub const ROSTER: &str = "F:/Documents/civilian-restore/docs/family-projects.json";

/// The place names the audit writes, expanded the way `scope/projects.json` expands them.
const PLACES: [(&str, &str); 4] = [
    ("<drive-F>", "F:"),
    ("<legacy-home>", "D:/Users/alacrity"),
    ("<home>", "C:/Users/ala"),
    ("<debian>", ""),
];

#[derive(Clone)]
pub struct Row {
    pub name: String,
    pub root: String,
    pub revision: String,
    pub probes: usize,
    pub agents: bool,
    pub code: String,
}

pub struct Roster {
    pub source: String,
    pub digest: String,
    pub rows: Vec<Row>,
}

fn expand(root: &str) -> String {
    let mut text = root.to_string();
    for (place, real) in PLACES {
        text = text.replace(place, real);
    }
    text
}

impl Roster {
    /// Read the roster. An absent or unreadable file leaves `rows` empty and says so through `source`, which the
    /// grid prints as `roster-absent <path>` rather than showing an empty grid that could be read as zero projects.
    pub fn load() -> Self {
        let source = std::env::var("DMF_ROSTER").unwrap_or_else(|_| ROSTER.to_string());
        let bytes = std::fs::read(&source).unwrap_or_default();
        let digest = if bytes.is_empty() {
            String::new()
        } else {
            format!("blake3:{}", blake3::hash(&bytes).to_hex())
        };
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let mut rows = Vec::new();
        for row in value
            .get("projects")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default()
        {
            let name = row
                .get("name")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();
            if name.is_empty() {
                continue;
            }
            let root = expand(
                row.get("root")
                    .and_then(|value| value.as_str())
                    .unwrap_or(""),
            );
            let head = row
                .get("git")
                .and_then(|git| git.get("head"))
                .and_then(|value| value.as_str())
                .unwrap_or("");
            let dirty = row
                .get("git")
                .and_then(|git| git.get("dirty"))
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let revision = if head.is_empty() {
                "none".to_string()
            } else {
                let short: String = head.chars().take(8).collect();
                if dirty {
                    format!("{short}+")
                } else {
                    short
                }
            };
            let probes = row
                .get("probes")
                .and_then(|probes| probes.get("count"))
                .and_then(|value| value.as_u64())
                .unwrap_or(0) as usize;
            let agents = row
                .get("conventions")
                .and_then(|conventions| conventions.get("agents"))
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let code = if root.starts_with('/') {
                // A Debian root is reached over the family carrier, not as a local path, so it is not measured
                // here. Naming it beats hiding it.
                "debian-carrier".to_string()
            } else if root.is_empty() {
                "root-absent".to_string()
            } else if Path::new(&root).is_dir() {
                "OK".to_string()
            } else {
                "root-absent".to_string()
            };
            rows.push(Row {
                name,
                root,
                revision,
                probes,
                agents,
                code,
            });
        }
        rows.sort_by_key(|row| row.name.to_lowercase());
        Self {
            source,
            digest,
            rows,
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn absent(&self) -> usize {
        self.rows.iter().filter(|row| row.code != "OK").count()
    }

    pub fn status(&self) -> String {
        if self.rows.is_empty() {
            return format!("roster-absent {}", self.source);
        }
        format!(
            "roster {} rows, {} not on this disk",
            self.rows.len(),
            self.absent()
        )
    }

    /// One tile per row. The value is the two facts a porter needs first: the revision and the probe count.
    pub fn tiles(&self) -> Vec<Tile> {
        self.rows
            .iter()
            .map(|row| Tile {
                label: row.name.clone(),
                value: format!("{} probes {}", row.revision, row.probes),
                code: row.code.clone(),
            })
            .collect()
    }

    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        let rows: Vec<serde_json::Value> = self
            .rows
            .iter()
            .map(|row| {
                serde_json::json!({
                    "name": row.name,
                    "root": row.root,
                    "revision": row.revision,
                    "probes": row.probes,
                    "agents": row.agents,
                    "code": row.code,
                })
            })
            .collect();
        let report = serde_json::json!({
            "schema": "bridge.roster/1",
            "source": self.source,
            "source_digest": self.digest,
            "rows": self.rows.len(),
            "absent": self.absent(),
            "projects": rows,
        });
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(
            path,
            serde_json::to_string_pretty(&report).unwrap_or_default() + "\n",
        )
    }
}
