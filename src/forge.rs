//! Discovery through the forge's own scan report.
//!
//! The scan itself is the forge's: `pipeline_ops.py:136` runs it, `pipeline_ops.py:252`
//! calls `forge/oldmods.py:1198 inventory`, and `pipeline_ops.py:265` saves the report.
//! The bridge reads that report and checks each row on disk. It does not scan by a
//! second rule of its own.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const FORGE_ROOT: &str = "C:/Users/ala/Documents/deadlock-model-forge";

#[derive(Serialize, Deserialize, Clone)]
pub struct RootRow {
    pub path: String,
    pub present: bool,
    pub code: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProjectRow {
    pub path: String,
    pub kind: String,
    pub addon: String,
    pub hero: String,
    /// The model files the forge scan counted in this package.
    pub models: usize,
    /// The bytes the scan measured under the package.
    pub bytes: u64,
    /// The cloth sections the scan found in this package's models.
    pub cloth: usize,
    pub code: String,
}

#[derive(Serialize, Deserialize)]
pub struct Discovery {
    pub source: String,
    pub generated: String,
    pub roots: Vec<RootRow>,
    pub projects: Vec<ProjectRow>,
    pub absent_roots: usize,
    pub absent_projects: usize,
}

fn report_path() -> PathBuf {
    if let Ok(path) = std::env::var("DMF_FORGE_REPORT") {
        return PathBuf::from(path);
    }
    Path::new(FORGE_ROOT).join("artifacts/receipts/old-mods.json")
}

impl Discovery {
    /// Read the forge report, or record `scan-report-absent` with the path searched.
    pub fn load() -> Self {
        let path = report_path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => {
                return Self {
                    source: path.display().to_string(),
                    generated: String::new(),
                    roots: Vec::new(),
                    projects: Vec::new(),
                    absent_roots: 0,
                    absent_projects: 0,
                }
            }
        };
        let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        let generated = value
            .get("generated")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_string();
        let mut roots = Vec::new();
        for root in value
            .get("roots")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default()
        {
            let path = root.as_str().unwrap_or("").to_string();
            let present = Path::new(&path).is_dir();
            roots.push(RootRow {
                path,
                present,
                code: if present {
                    "OK".into()
                } else {
                    "root-absent".into()
                },
            });
        }
        let mut projects = Vec::new();
        for row in value
            .get("mods")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default()
        {
            let path = row
                .get("path")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();
            if path.is_empty() {
                continue;
            }
            let present = Path::new(&path).exists();
            projects.push(ProjectRow {
                models: row
                    .get("models")
                    .and_then(|value| value.as_array())
                    .map(|models| models.len())
                    .unwrap_or(0),
                bytes: row
                    .get("bytes")
                    .and_then(|value| value.as_u64())
                    .unwrap_or(0),
                cloth: row
                    .get("cloth_sections")
                    .and_then(|value| value.as_array())
                    .map(|sections| sections.len())
                    .unwrap_or(0),
                kind: row
                    .get("kind")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string(),
                addon: row
                    .get("addon")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string(),
                hero: row
                    .get("hero")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string(),
                code: if present {
                    "OK".into()
                } else {
                    "mod-project-absent".into()
                },
                path,
            });
        }
        let absent_roots = roots.iter().filter(|row| !row.present).count();
        let absent_projects = projects.iter().filter(|row| row.code != "OK").count();
        Self {
            source: path.display().to_string(),
            generated,
            roots,
            projects,
            absent_roots,
            absent_projects,
        }
    }

    pub fn present_projects(&self) -> impl Iterator<Item = &ProjectRow> {
        self.projects.iter().filter(|row| row.code == "OK")
    }

    pub fn status(&self) -> String {
        if self.roots.is_empty() && self.projects.is_empty() {
            return format!("The forge scan report is missing at {}", self.source);
        }
        format!(
            "{} scan folders, {} missing, {} mods found",
            self.roots.len(),
            self.absent_roots,
            self.present_projects().count()
        )
    }

    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(
            path,
            serde_json::to_string_pretty(self).unwrap_or_default() + "\n",
        )
    }
}
