//! The steps that need no Blender run, each measured against this machine and each writing one artifact.
//!
//! A step either measures something or keeps a refusal code that names the one thing it is missing. Nothing here
//! draws a value it did not read: every number in an artifact comes from a file, a folder or a program lookup on
//! this disk, and the code says which.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::forge;

pub const MODS: &str = "F:/mods";

pub struct StepResult {
    pub number: u8,
    pub name: String,
    pub code: String,
    pub artifact: String,
}

fn digest(bytes: &[u8]) -> String {
    format!("blake3:{}", blake3::hash(bytes).to_hex())
}

/// A program on this machine, by its full path, through Windows' own lookup.
fn where_is(program: &str) -> Option<String> {
    let output = Command::new("where").arg(program).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

fn walk(dir: &Path, depth: usize, extensions: &[&str], found: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, depth - 1, extensions, found);
        } else if let Some(extension) = path.extension().and_then(|value| value.to_str()) {
            if extensions.iter().any(|wanted| wanted.eq_ignore_ascii_case(extension)) {
                found.push(path);
            }
        }
    }
}

fn write_artifact(number: u8, name: &str, facts: serde_json::Value) -> Result<String, String> {
    let slug = name.to_lowercase().replace(' ', "-");
    let path = format!("reports/steps/{number:02}-{slug}.json");
    let text = serde_json::to_string_pretty(&facts).unwrap_or_default() + "\n";
    if let Some(parent) = Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("artifact-dir-failed: {error}"))?;
    }
    std::fs::write(&path, text).map_err(|error| format!("artifact-write-failed: {error}"))?;
    Ok(path)
}

/// Step 1: the forge's own scan, and every root it names measured against this disk.
fn discover() -> Result<(String, serde_json::Value), String> {
    let discovery = forge::Discovery::load();
    let receipt = Path::new(forge::FORGE_ROOT).join("artifacts/receipts/old-mods.json");
    let bytes = std::fs::read(&receipt).unwrap_or_default();
    if bytes.is_empty() {
        return Ok((
            "scan-report-absent".to_string(),
            serde_json::json!({
                "missing": "the forge's scan receipt",
                "expected": receipt.display().to_string(),
                "function": "forge/oldmods.py:1198 inventory, called from blender/hero_retarget_workbench/pipeline_ops.py:252",
            }),
        ));
    }
    let present: Vec<&str> = discovery
        .roots
        .iter()
        .filter(|row| row.present)
        .map(|row| row.path.as_str())
        .collect();
    let facts = serde_json::json!({
        "receipt": receipt.display().to_string(),
        "receipt_digest": digest(&bytes),
        "generated": discovery.generated,
        "function": "forge/oldmods.py:1198 inventory, called from blender/hero_retarget_workbench/pipeline_ops.py:252",
        "roots": discovery.roots.len(),
        "roots_present": present.len(),
        "roots_absent": discovery.absent_roots,
        "projects": discovery.projects.len(),
        "projects_present": discovery.projects.len() - discovery.absent_projects,
        "projects_absent": discovery.absent_projects,
        "root_paths_present": present,
    });
    Ok(("OK".to_string(), facts))
}

/// The tool path check: the Source 2 Viewer CLI, which the extraction commands need.
fn tool_path() -> (String, serde_json::Value) {
    match where_is("Source2Viewer-CLI.exe") {
        Some(path) => (
            "OK".to_string(),
            serde_json::json!({
                "function": "forge/paths.py:299 find_s2v",
                "path": path,
                "found_by": "where Source2Viewer-CLI.exe",
            }),
        ),
        None => (
            "s2v-cli-absent".to_string(),
            serde_json::json!({
                "missing": "Source2Viewer-CLI.exe on PATH",
                "function": "forge/paths.py:299 find_s2v",
                "searched": "where Source2Viewer-CLI.exe",
            }),
        ),
    }
}

/// The roster read: the live hero table comes out of the game's own VPK.
fn roster() -> (String, serde_json::Value) {
    let candidates = [
        "C:/Program Files (x86)/Steam/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "C:/Program Files/Steam/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "F:/SteamLibrary/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "D:/SteamLibrary/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
    ];
    for candidate in candidates {
        if Path::new(candidate).is_file() {
            return (
                "OK".to_string(),
                serde_json::json!({
                    "function": "forge/live.py:508 list_heroes",
                    "vpk": candidate,
                    "read": false,
                    "next": "list_heroes reads scripts/heroes.vdata_c out of this VPK through the s2v CLI",
                }),
            );
        }
    }
    (
        "game-install-absent".to_string(),
        serde_json::json!({
            "missing": "a Deadlock install: none of the four Steam roots holds game/citadel/pak01_dir.vpk",
            "function": "forge/live.py:508 list_heroes",
            "searched": candidates,
        }),
    )
}

/// The mod source select: the addon folders this machine actually holds, measured.
fn select() -> (String, serde_json::Value) {
    let Ok(entries) = std::fs::read_dir(MODS) else {
        return (
            "mod-root-absent".to_string(),
            serde_json::json!({ "missing": MODS, "function": "forge/oldmods.py:1198 inventory" }),
        );
    };
    let mut rows: Vec<serde_json::Value> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let mut sources = Vec::new();
        walk(&path, 4, &["vmdl", "vmat", "vmdl_c"], &mut sources);
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_string();
        rows.push(serde_json::json!({
            "name": name,
            "root": path.display().to_string(),
            "source_files": sources.len(),
            "first": sources.first().map(|item| item.display().to_string()),
        }));
    }
    rows.sort_by(|a, b| {
        b["source_files"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["source_files"].as_u64().unwrap_or(0))
    });
    let chosen = rows.first().cloned();
    match &chosen {
        Some(row) if row["source_files"].as_u64().unwrap_or(0) > 0 => (
            "OK".to_string(),
            serde_json::json!({
                "function": "forge/oldmods.py:1198 inventory",
                "root": MODS,
                "candidates": rows,
                "chosen": row["name"],
            }),
        ),
        _ => (
            "mod-source-absent".to_string(),
            serde_json::json!({
                "missing": "a mod folder under F:/mods with a .vmdl or .vmat source",
                "function": "forge/oldmods.py:1198 inventory",
                "root": MODS,
                "candidates": rows,
            }),
        ),
    }
}

/// The stage dry-run: where the compile stage would put its content, and what it needs to do it.
fn stage() -> (String, serde_json::Value) {
    let compiler = where_is("resourcecompiler.exe");
    let blender = where_is("blender.exe");
    let source = Path::new(MODS).join("mina_dagger");
    let stage_root = Path::new(MODS).join("mina_dagger/content/citadel_addons");
    match compiler {
        Some(path) => (
            "OK".to_string(),
            serde_json::json!({
                "function": "forge/compile.py:164 compile_stage",
                "compiler": path,
                "blender": blender,
                "source": source.display().to_string(),
                "stage_root": stage_root.display().to_string(),
                "dry_run": true,
            }),
        ),
        None => (
            "resourcecompiler-absent".to_string(),
            serde_json::json!({
                "missing": "resourcecompiler.exe on PATH, which the CSDK provides",
                "function": "forge/compile.py:164 compile_stage",
                "blender": blender,
                "source": source.display().to_string(),
                "stage_root": stage_root.display().to_string(),
                "dry_run": true,
            }),
        ),
    }
}

/// Run the five and write one artifact each.
pub fn run() -> Result<Vec<StepResult>, String> {
    let mut results = Vec::new();
    let (code, facts) = discover()?;
    let artifact = write_artifact(
        1,
        "DISCOVER",
        serde_json::json!({
            "schema": "bridge.step/1",
            "step": 1,
            "name": "DISCOVER",
            "code": code,
            "facts": facts,
        }),
    )?;
    results.push(StepResult { number: 1, name: "DISCOVER".into(), code, artifact });

    let (code, facts) = tool_path();
    let artifact = write_artifact(1, "TOOL PATH", serde_json::json!({
        "schema": "bridge.step/1", "step": 1, "name": "TOOL PATH", "code": code, "facts": facts,
    }))?;
    results.push(StepResult { number: 1, name: "TOOL PATH".into(), code, artifact });

    let (code, facts) = roster();
    let artifact = write_artifact(2, "ROSTER READ", serde_json::json!({
        "schema": "bridge.step/1", "step": 2, "name": "ROSTER READ", "code": code, "facts": facts,
    }))?;
    results.push(StepResult { number: 2, name: "ROSTER READ".into(), code, artifact });

    let (code, facts) = select();
    let artifact = write_artifact(2, "MOD SOURCE SELECT", serde_json::json!({
        "schema": "bridge.step/1", "step": 2, "name": "MOD SOURCE SELECT", "code": code, "facts": facts,
    }))?;
    results.push(StepResult { number: 2, name: "MOD SOURCE SELECT".into(), code, artifact });

    let (code, facts) = stage();
    let artifact = write_artifact(12, "STAGE DRY RUN", serde_json::json!({
        "schema": "bridge.step/1", "step": 12, "name": "STAGE DRY RUN", "code": code, "facts": facts,
    }))?;
    results.push(StepResult { number: 12, name: "STAGE DRY RUN".into(), code, artifact });
    Ok(results)
}
