//! Real Hero Retarget Workbench controls extracted from the addon through the door.
#![allow(dead_code)]

use serde::Deserialize;

static MANIFEST: &str = include_str!("addon_ui.json");

#[derive(Clone, Deserialize)]
pub struct AddonControl {
    pub operator: String,
    pub text: String,
    pub line: usize,
}

#[derive(Clone, Deserialize)]
pub struct AddonPanel {
    pub idname: String,
    pub label: String,
    pub source: String,
    pub line: usize,
    pub parent: Option<String>,
    pub controls: Vec<AddonControl>,
}

#[derive(Deserialize)]
struct AddonFile {
    file: String,
    path: String,
    digest: String,
    lines: usize,
}

#[derive(Deserialize)]
struct Manifest {
    addon: String,
    addon_root: String,
    files: Vec<AddonFile>,
    panels: Vec<AddonPanel>,
    panel_count: usize,
    control_count: usize,
}

pub struct AddonUi {
    pub addon: String,
    pub root: String,
    pub files: Vec<(String, String, String, usize)>,
    pub panels: Vec<AddonPanel>,
    pub panel_count: usize,
    pub control_count: usize,
}

pub fn load() -> AddonUi {
    let manifest: Manifest = serde_json::from_str(MANIFEST).unwrap_or(Manifest {
        addon: "hero_retarget_workbench".to_string(),
        addon_root: String::new(),
        files: Vec::new(),
        panels: Vec::new(),
        panel_count: 0,
        control_count: 0,
    });
    AddonUi {
        addon: manifest.addon,
        root: manifest.addon_root,
        files: manifest
            .files
            .into_iter()
            .map(|f| (f.file, f.path, f.digest, f.lines))
            .collect(),
        panels: manifest.panels,
        panel_count: manifest.panel_count,
        control_count: manifest.control_count,
    }
}

pub fn digest_line(file: &str) -> Option<String> {
    let ui = load();
    ui.files
        .into_iter()
        .find(|row| row.0 == file)
        .map(|row| row.2)
}
