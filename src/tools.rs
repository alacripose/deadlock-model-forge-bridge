//! The forge's own tool resolution, ported in its order.
//!
//! This is `forge/paths.py` read as written, not a PATH lookup: the saved setting, then PATH, then the addon's tool
//! roots, then the Steam libraries, then the bounded walk of `Downloads` and `Desktop` at depth 3. A tool is only
//! "absent" when every rule here has run and returned nothing, and the artifact lists every path that was checked.
//! Checked 2026-12-11: `where` alone says the CLI is missing while the forge's own resolver finds it in Downloads,
//! which is why the order matters.

use std::path::{Path, PathBuf};

pub const S2V_CLI_NAMES: [&str; 2] = ["Source2Viewer-CLI.exe", "Source2Viewer-CLI"];
pub const BLENDER_NAMES: [&str; 2] = ["blender.exe", "blender"];

pub struct Resolved {
    pub path: Option<PathBuf>,
    pub rule: String,
    pub checked: Vec<String>,
}

impl Resolved {
    fn miss(rule: &str, checked: Vec<String>) -> Self {
        Self {
            path: None,
            rule: format!("{rule}: returned nothing"),
            checked,
        }
    }

    pub fn display(&self) -> Option<String> {
        self.path.as_ref().map(|path| path.display().to_string())
    }
}

/// The bridge repository's own project root, where `reports/` and `artifacts/` live.
pub fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Blender's user home for the family addon, shared by the addon controls, the headless steps and the probe.
pub fn blender_home() -> PathBuf {
    if let Some(configured) = std::env::var_os("BRIDGE_BLENDER_HOME") {
        return PathBuf::from(configured);
    }
    let inside = PathBuf::from("tools/blender-home");
    if inside.is_dir() {
        return inside;
    }
    let shared = PathBuf::from("F:/Documents/deadlock-model-forge-bridge/tools/blender-home");
    if shared.is_dir() {
        return shared;
    }
    inside
}

pub fn digest(path: &Path) -> String {
    std::fs::read(path)
        .map(|bytes| format!("blake3:{}", blake3::hash(&bytes).to_hex()))
        .unwrap_or_else(|_| String::new())
}

/// A program on PATH, the way `shutil.which` finds it.
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for folder in std::env::split_paths(&path) {
        let candidate = folder.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn file_in(folder: &Path, names: &[&str], checked: &mut Vec<String>) -> Option<PathBuf> {
    for name in names {
        let candidate = folder.join(name);
        checked.push(candidate.display().to_string());
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// The bounded walk `_find_named` does: depth 3, the same five folders pruned.
fn walk(base: &Path, names: &[&str], depth: usize, checked: &mut Vec<String>) -> Option<PathBuf> {
    if !base.is_dir() {
        return None;
    }
    let mut queue = vec![(base.to_path_buf(), 0usize)];
    while let Some((folder, level)) = queue.first().cloned() {
        queue.remove(0);
        if let Some(found) = file_in(&folder, names, checked) {
            return Some(found);
        }
        if level + 1 > depth {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut folders: Vec<PathBuf> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_lowercase();
            if [
                ".git",
                "node_modules",
                "__pycache__",
                "$recycle.bin",
                "system volume information",
            ]
            .contains(&name.as_str())
            {
                continue;
            }
            folders.push(path);
        }
        folders.sort();
        for path in folders {
            queue.push((path, level + 1));
        }
    }
    None
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from)
}

/// Steam's own libraries: the standard folders on each drive, which is what `steam_libraries` reads.
fn steam_libraries() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for variable in ["PROGRAMFILES(X86)", "PROGRAMFILES"] {
        if let Some(base) = std::env::var_os(variable) {
            roots.push(Path::new(&base).join("Steam"));
        }
    }
    for letter in "CDEFGHIJ".chars() {
        for place in [
            "Program Files (x86)/Steam",
            "Program Files/Steam",
            "Steam",
            "Games/Steam",
            "SteamLibrary",
        ] {
            roots.push(PathBuf::from(format!("{letter}:/")).join(place));
        }
    }
    roots.retain(|path| path.is_dir());
    roots.dedup();
    roots
}

pub fn s2v() -> Resolved {
    let mut checked = Vec::new();
    if let Some(configured) = std::env::var_os("S2V_CLI") {
        let path = PathBuf::from(configured);
        checked.push(path.display().to_string());
        if path.is_dir() {
            if let Some(found) = file_in(&path, &S2V_CLI_NAMES, &mut checked) {
                return Resolved {
                    path: Some(found),
                    rule: "saved S2V_CLI (folder)".into(),
                    checked,
                };
            }
        } else if path.is_file() {
            if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                if S2V_CLI_NAMES
                    .iter()
                    .any(|wanted| wanted.eq_ignore_ascii_case(name))
                {
                    return Resolved {
                        path: Some(path),
                        rule: "saved S2V_CLI (file)".into(),
                        checked,
                    };
                }
            }
            if let Some(parent) = path.parent() {
                if let Some(found) = file_in(parent, &S2V_CLI_NAMES, &mut checked) {
                    return Resolved {
                        path: Some(found),
                        rule: "saved S2V_CLI (CLI beside the pick)".into(),
                        checked,
                    };
                }
            }
        }
        return Resolved::miss("saved S2V_CLI", checked);
    }
    for name in S2V_CLI_NAMES {
        if let Some(found) = which(name) {
            checked.push(found.display().to_string());
            return Resolved {
                path: Some(found),
                rule: "shutil.which".into(),
                checked,
            };
        }
        checked.push(format!("PATH/{name}"));
    }
    // The addon's tool roots: the forge checkout and its own tools folders.
    let forge = PathBuf::from("C:/Users/ala/Documents/deadlock-model-forge");
    for root in [forge.clone()] {
        for folder in [
            root.clone(),
            root.join("tools"),
            root.join("tools").join("s2v"),
        ] {
            if let Some(found) = file_in(&folder, &S2V_CLI_NAMES, &mut checked) {
                return Resolved {
                    path: Some(found),
                    rule: "tool root".into(),
                    checked,
                };
            }
        }
    }
    for library in steam_libraries() {
        for folder in ["Source2Viewer", "Source2ViewerCLI", "source2viewer"] {
            let base = library.join("steamapps").join("common").join(folder);
            checked.push(base.display().to_string());
            if let Some(found) = file_in(&base, &S2V_CLI_NAMES, &mut checked) {
                return Resolved {
                    path: Some(found),
                    rule: "Steam library".into(),
                    checked,
                };
            }
        }
    }
    if let Some(user) = home() {
        for name in ["Downloads", "Desktop"] {
            let base = user.join(name);
            if !base.is_dir() {
                continue;
            }
            if let Some(found) = walk(&base, &S2V_CLI_NAMES, 3, &mut checked) {
                return Resolved {
                    path: Some(found),
                    rule: format!("{name} walk, depth 3"),
                    checked,
                };
            }
        }
    }
    Resolved::miss("find_s2v", checked)
}

pub fn blender() -> Resolved {
    let mut checked = Vec::new();
    if let Some(configured) = std::env::var_os("BLENDER") {
        let path = PathBuf::from(configured);
        checked.push(path.display().to_string());
        if path.is_file() {
            return Resolved {
                path: Some(path),
                rule: "saved BLENDER".into(),
                checked,
            };
        }
        if let Some(found) = file_in(&path, &BLENDER_NAMES, &mut checked) {
            return Resolved {
                path: Some(found),
                rule: "saved BLENDER (folder)".into(),
                checked,
            };
        }
        return Resolved::miss("saved BLENDER", checked);
    }
    for name in BLENDER_NAMES {
        if let Some(found) = which(name) {
            checked.push(found.display().to_string());
            return Resolved {
                path: Some(found),
                rule: "shutil.which".into(),
                checked,
            };
        }
        checked.push(format!("PATH/{name}"));
    }
    for library in steam_libraries() {
        let base = library.join("steamapps").join("common").join("Blender");
        for candidate in [
            base.join("blender.exe"),
            base.join("5.4").join("blender.exe"),
        ] {
            checked.push(candidate.display().to_string());
            if candidate.is_file() {
                return Resolved {
                    path: Some(candidate),
                    rule: "Steam library Blender".into(),
                    checked,
                };
            }
        }
    }
    for variable in ["PROGRAMFILES", "PROGRAMFILES(X86)"] {
        let Some(base) = std::env::var_os(variable) else {
            continue;
        };
        let folder = Path::new(&base).join("Blender Foundation").join("Blender");
        checked.push(folder.display().to_string());
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut found: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path().join("blender.exe"))
            .filter(|candidate| candidate.is_file())
            .collect();
        found.sort();
        if let Some(candidate) = found.pop() {
            return Resolved {
                path: Some(candidate),
                rule: "Program Files Blender Foundation".into(),
                checked,
            };
        }
    }
    Resolved::miss("find_blender", checked)
}

/// The CSDK: `_csdk_candidate` accepts a tree that holds `game/bin/win64/resourcecompiler.exe`. The search is the
/// environment variable, then one level inside `Downloads` and `Desktop`.
pub fn csdk() -> (Resolved, Option<PathBuf>) {
    let mut checked = Vec::new();
    let accept = |root: &Path| -> Option<PathBuf> {
        let compiler = root
            .join("game")
            .join("bin")
            .join("win64")
            .join("resourcecompiler.exe");
        if compiler.is_file() {
            Some(root.to_path_buf())
        } else {
            None
        }
    };
    if let Some(configured) = std::env::var_os("CSDK13_ROOT") {
        let path = PathBuf::from(configured);
        checked.push(path.display().to_string());
        if let Some(root) = accept(&path) {
            return (
                Resolved {
                    path: Some(root),
                    rule: "saved CSDK13_ROOT".into(),
                    checked,
                },
                None,
            );
        }
        return (Resolved::miss("saved CSDK13_ROOT", checked), None);
    }
    if let Some(user) = home() {
        for name in ["Downloads", "Desktop"] {
            let base = user.join(name);
            if !base.is_dir() {
                continue;
            }
            let mut candidates: Vec<PathBuf> = vec![base.clone()];
            if let Ok(entries) = std::fs::read_dir(&base) {
                let mut folders: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir())
                    .collect();
                folders.sort();
                candidates.extend(folders);
            }
            for candidate in candidates {
                checked.push(candidate.display().to_string());
                if let Some(root) = accept(&candidate) {
                    return (
                        Resolved {
                            path: Some(root),
                            rule: format!("{name} one level"),
                            checked,
                        },
                        None,
                    );
                }
            }
        }
    }
    (Resolved::miss("find_csdk", checked), None)
}

/// `read_build`: the client version and date from the tree's own `steam.inf`.
pub fn read_build(root: &Path) -> (String, String) {
    let info = root.join("game").join("citadel").join("steam.inf");
    let Ok(text) = std::fs::read_to_string(&info) else {
        return (String::new(), String::new());
    };
    let mut build = String::new();
    let mut date = String::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "ClientVersion" => build = value.trim().to_string(),
                "VersionDate" => date = value.trim().to_string(),
                _ => {}
            }
        }
    }
    (build, date)
}

/// The first line a program prints, for a version or a usage banner.
pub fn first_line(program: &Path, flag: &str) -> String {
    let output = std::process::Command::new(program).arg(flag).output();
    match output {
        Ok(output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            let line = text.lines().next().unwrap_or("").trim().to_string();
            if line.is_empty() {
                String::from_utf8_lossy(&output.stderr)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            } else {
                line
            }
        }
        Err(error) => format!("run-failed: {error}"),
    }
}
