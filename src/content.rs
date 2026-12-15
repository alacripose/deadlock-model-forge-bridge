//! The four content views, measured, so every tile shows its own numbers and its own picture.
//!
//! `projects` is the family roster, `models` is the forge scan report's hero packages, `materials` counts the
//! `.vmat` files under each package's `materials` folder, `clips` counts the `.vnmclip` files under its `clips`
//! folder. Every count is a file count and a byte total measured on this disk. A folder that is not there keeps
//! its own code, so a thin view names an absence instead of drawing zero.
//!
//! The picture on a tile is an identicon: twenty-five cells from a BLAKE3 digest of the row's own label and
//! numbers. It is a picture of the row, not a photograph of a model, and the artifact carries the cells, so the
//! window cannot draw a picture the artifact does not hold.

use std::path::Path;

use crate::app::Tile;
use crate::forge::Discovery;

/// The artifact the porter writes at every start.
pub const PATH: &str = "reports/content.json";
const MIB: f64 = 1_048_576.0;
/// A view is capped so the file stays small; the count line says when the cap was reached.
const CAP: usize = 240;
const DEPTH: usize = 4;

#[derive(Clone)]
pub struct Number {
    pub name: String,
    pub value: String,
}

#[derive(Clone)]
pub struct Row {
    pub label: String,
    pub code: String,
    pub numbers: Vec<Number>,
    /// Twenty-five cells, 0..=255, from the row's own digest.
    pub cells: [u8; 25],
    /// The row's own numbers, unnormalised. The painter scales them against the view's largest.
    pub bars: Vec<f32>,
}

impl Row {
    pub fn summary(&self) -> String {
        self.numbers
            .iter()
            .map(|number| format!("{} {}", number.name, number.value))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn tile(&self) -> Tile {
        Tile {
            label: self.label.to_uppercase(),
            value: self.summary(),
            code: self.code.clone(),
            cells: self.cells,
            bars: self.bars.clone(),
        }
    }
}

pub struct View {
    pub name: &'static str,
    pub code: String,
    pub rows: Vec<Row>,
}

pub struct Content {
    pub source: String,
    pub digest: String,
    pub views: Vec<View>,
}

/// A directory count: how many files with `extension` sit under the first folder named `folder`.
fn count_under(root: &Path, folder: &str, extension: &str) -> Option<(usize, u64)> {
    let mut count = 0usize;
    let mut bytes = 0u64;
    let mut seen = 0usize;
    let mut stack = vec![(root.to_path_buf(), 0usize, false)];
    let mut touched = false;
    while let Some((dir, depth, inside)) = stack.pop() {
        if depth > DEPTH || seen > 40_000 || count > CAP * 8 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();
            if kind.is_dir() {
                let next = inside || name == folder;
                if next {
                    touched = true;
                }
                stack.push((entry.path(), depth + 1, next));
            } else if inside && name.to_lowercase().ends_with(extension) {
                count += 1;
                bytes += entry.metadata().map(|data| data.len()).unwrap_or(0);
            }
        }
    }
    if !touched {
        return None;
    }
    Some((count, bytes))
}

fn cells_for(text: &str) -> [u8; 25] {
    let digest = blake3::hash(text.as_bytes());
    let bytes = digest.as_bytes();
    let mut cells = [0u8; 25];
    for row in 0..5 {
        for column in 0..3 {
            let value = bytes[row * 3 + column];
            cells[row * 5 + column] = value;
            cells[row * 5 + 4 - column] = value;
        }
    }
    cells
}

fn mib(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / MIB)
}

fn rows_for_projects(discovery: &Discovery) -> Vec<Row> {
    discovery
        .projects
        .iter()
        .take(CAP)
        .map(|row| {
            let bars = vec![
                row.models as f32,
                row.bytes as f32 / MIB as f32,
                row.cloth as f32,
            ];
            let numbers = vec![
                Number {
                    name: "models".into(),
                    value: format!("{}", row.models),
                },
                Number {
                    name: "size".into(),
                    value: format!("{} MiB", mib(row.bytes)),
                },
                Number {
                    name: "cloth".into(),
                    value: format!("{}", row.cloth),
                },
            ];
            let label = if !row.addon.is_empty() {
                row.addon.clone()
            } else if !row.hero.is_empty() {
                row.hero.clone()
            } else {
                row.path.clone()
            };
            let text = format!(
                "project {} {} {} {}",
                row.addon, row.models, row.bytes, row.cloth
            );
            Row {
                label,
                code: row.code.clone(),
                numbers,
                cells: cells_for(&text),
                bars,
            }
        })
        .collect()
}

fn rows_for_models(discovery: &Discovery) -> Vec<Row> {
    discovery
        .present_projects()
        .filter(|row| !row.hero.is_empty())
        .take(CAP)
        .map(|row| {
            let bars = vec![
                row.models as f32,
                row.bytes as f32 / MIB as f32,
                row.cloth as f32,
            ];
            let numbers = vec![
                Number {
                    name: "models".into(),
                    value: format!("{}", row.models),
                },
                Number {
                    name: "size".into(),
                    value: format!("{} MiB", mib(row.bytes)),
                },
                Number {
                    name: "cloth".into(),
                    value: format!("{}", row.cloth),
                },
            ];
            let text = format!(
                "model {} {} {} {}",
                row.addon, row.models, row.bytes, row.cloth
            );
            Row {
                label: row.hero.clone(),
                code: row.code.clone(),
                numbers,
                cells: cells_for(&text),
                bars,
            }
        })
        .collect()
}

/// `.vmat` files under a package's `materials` folder, or `materials-folder-absent`.
fn rows_for_materials(discovery: &Discovery) -> Vec<Row> {
    discovery
        .present_projects()
        .take(CAP)
        .map(|row| {
            let root = Path::new(&row.path);
            let found = count_under(root, "materials", ".vmat");
            let (count, bytes, code) = match found {
                Some((count, bytes)) if count > 0 => (count, bytes, "OK".to_string()),
                Some((_, bytes)) => (0usize, bytes, "vmat-absent".to_string()),
                None => (0usize, 0u64, "materials-folder-absent".to_string()),
            };
            let bars = vec![count as f32, bytes as f32 / MIB as f32];
            let numbers = vec![
                Number {
                    name: "vmat".into(),
                    value: format!("{count}"),
                },
                Number {
                    name: "size".into(),
                    value: format!("{} MiB", mib(bytes)),
                },
            ];
            let text = format!("material {} {} {}", row.addon, count, bytes);
            Row {
                label: if row.addon.is_empty() {
                    row.path.clone()
                } else {
                    row.addon.clone()
                },
                code: if row.code == "OK" {
                    code
                } else {
                    row.code.clone()
                },
                numbers,
                cells: cells_for(&text),
                bars,
            }
        })
        .collect()
}

/// `.vnmclip` files under a package's `clips` folder, or `clips-folder-absent`.
fn rows_for_clips(discovery: &Discovery) -> Vec<Row> {
    discovery
        .present_projects()
        .take(CAP)
        .map(|row| {
            let root = Path::new(&row.path);
            let found = count_under(root, "clips", ".vnmclip");
            let (count, bytes, code) = match found {
                Some((count, bytes)) if count > 0 => (count, bytes, "OK".to_string()),
                Some((_, bytes)) => (0usize, bytes, "clip-file-absent".to_string()),
                None => (0usize, 0u64, "clips-folder-absent".to_string()),
            };
            let bars = vec![count as f32, bytes as f32 / MIB as f32];
            let numbers = vec![
                Number {
                    name: "clips".into(),
                    value: format!("{count}"),
                },
                Number {
                    name: "size".into(),
                    value: format!("{} MiB", mib(bytes)),
                },
            ];
            let text = format!("clip {} {} {}", row.addon, count, bytes);
            Row {
                label: if row.addon.is_empty() {
                    row.path.clone()
                } else {
                    row.addon.clone()
                },
                code: if row.code == "OK" {
                    code
                } else {
                    row.code.clone()
                },
                numbers,
                cells: cells_for(&text),
                bars,
            }
        })
        .collect()
}

fn code_of(name: &str, rows: &[Row]) -> String {
    if rows.is_empty() {
        return format!("{}-absent", name.to_lowercase());
    }
    let ok = rows.iter().filter(|row| row.code == "OK").count();
    format!("{ok}/{} OK", rows.len())
}

impl Content {
    pub fn measure(discovery: &Discovery) -> Self {
        let projects = rows_for_projects(discovery);
        let models = rows_for_models(discovery);
        let materials = rows_for_materials(discovery);
        let clips = rows_for_clips(discovery);
        let source = discovery.source.clone();
        let mut content = Self {
            source,
            digest: String::new(),
            views: vec![
                View {
                    name: "PROJECTS",
                    code: code_of("projects", &projects),
                    rows: projects,
                },
                View {
                    name: "MODELS",
                    code: code_of("models", &models),
                    rows: models,
                },
                View {
                    name: "MATERIALS",
                    code: code_of("materials", &materials),
                    rows: materials,
                },
                View {
                    name: "CLIPS",
                    code: code_of("clips", &clips),
                    rows: clips,
                },
            ],
        };
        // The digest is over the rows as written, so the file and the window carry one identity.
        let text = content.serialise();
        content.digest = format!("blake3:{}", blake3::hash(text.as_bytes()).to_hex());
        content
    }

    pub fn tiles(&self) -> Vec<Vec<Tile>> {
        self.views
            .iter()
            .map(|view| view.rows.iter().map(Row::tile).collect())
            .collect()
    }

    pub fn view_code(&self, index: usize) -> &str {
        self.views
            .get(index)
            .map(|view| view.code.as_str())
            .unwrap_or("view-absent")
    }

    pub fn rows(&self, index: usize) -> usize {
        self.views
            .get(index)
            .map(|view| view.rows.len())
            .unwrap_or(0)
    }

    /// The rows and their cells, so `reports/content.json` is the picture as well as the numbers.
    fn serialise(&self) -> String {
        let views: Vec<serde_json::Value> = self
            .views
            .iter()
            .map(|view| {
                let rows: Vec<serde_json::Value> = view
                    .rows
                    .iter()
                    .map(|row| {
                        serde_json::json!({
                            "label": row.label,
                            "code": row.code,
                            "numbers": row.numbers.iter().map(|number| serde_json::json!({
                                "name": number.name, "value": number.value
                            })).collect::<Vec<_>>(),
                            "cells": row.cells.to_vec(),
                            "bars": row.bars,
                        })
                    })
                    .collect();
                serde_json::json!({"name": view.name, "code": view.code, "rows": rows})
            })
            .collect();
        serde_json::to_string_pretty(&serde_json::json!({
            "schema": "bridge.content/1",
            "source": self.source,
            "views": views,
        }))
        .unwrap_or_default()
            + "\n"
    }

    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.serialise())
    }
}
