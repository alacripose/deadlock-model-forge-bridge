//! The steps that need no interactive Blender, each measured against this machine and each writing one artifact.
//!
//! Every tool is resolved the way `forge/paths.py` resolves it, not by a PATH lookup: the saved setting, then PATH,
//! then the tool roots, then the Steam libraries, then the bounded walk of Downloads and Desktop. A code may say
//! "absent" only when that whole order returned nothing, and then the artifact lists every path it checked.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::forge;
use crate::tools;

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

fn resolved_facts(resolved: &tools::Resolved) -> serde_json::Value {
    let version = resolved
        .path
        .as_ref()
        .map(|path| tools::first_line(path, "--version"))
        .unwrap_or_default();
    serde_json::json!({
        "path": resolved.display(),
        "rule": resolved.rule,
        "version": version,
        "digest": resolved.path.as_ref().map(|path| tools::digest(path)).unwrap_or_default(),
        "checked": resolved.checked,
    })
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
    Ok((
        "OK".to_string(),
        serde_json::json!({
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
        }),
    ))
}

/// The tool path check, through the forge's resolver.
fn tool_path() -> (String, serde_json::Value) {
    let resolved = tools::s2v();
    let facts = resolved_facts(&resolved);
    match resolved.path {
        Some(_) => ("OK".to_string(), facts),
        None => ("s2v-cli-absent".to_string(), facts),
    }
}

/// The roster read: the hero table, out of the game's own VPK, through the resolved CLI.
fn roster() -> (String, serde_json::Value) {
    let candidates = [
        "D:/SteamLibrary/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "C:/Program Files (x86)/Steam/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "C:/Program Files/Steam/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
        "F:/SteamLibrary/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk",
    ];
    let Some(vpk) = candidates.iter().find(|candidate| Path::new(candidate).is_file()) else {
        return (
            "game-install-absent".to_string(),
            serde_json::json!({
                "missing": "a Deadlock install: none of these holds game/citadel/pak01_dir.vpk",
                "function": "forge/live.py:508 list_heroes",
                "searched": candidates,
            }),
        );
    };
    let resolved = tools::s2v();
    let Some(cli) = resolved.path.clone() else {
        return (
            "s2v-cli-absent".to_string(),
            serde_json::json!({
                "missing": "Source2Viewer-CLI.exe through the forge's resolver",
                "function": "forge/live.py:508 list_heroes",
                "vpk": vpk,
                "s2v": resolved_facts(&resolved),
            }),
        );
    };
    let out = Path::new("reports/steps/heroes-read");
    let _ = std::fs::remove_dir_all(out);
    let _ = std::fs::create_dir_all(out);
    // The arguments `forge/live.py:48-55` builds: `-i <vpk> --game <gameinfo.gi>` and then the request. Passing
    // `--vpk` was refused by the CLI itself: "Argument '--vpk' is not recognized.", exit 1.
    let gameinfo = Path::new(vpk)
        .parent()
        .map(|parent| parent.join("gameinfo.gi"))
        .unwrap_or_default();
    let run = Command::new(&cli)
        .arg("-i")
        .arg(vpk)
        .arg("--game")
        .arg(&gameinfo)
        .arg("--vpk_filepath")
        .arg("scripts/heroes.vdata_c")
        .arg("-o")
        .arg(out)
        .arg("-d")
        .output();
    let (exit, stdout, stderr) = match run {
        Ok(output) => (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).to_string(),
            String::from_utf8_lossy(&output.stderr).to_string(),
        ),
        Err(error) => {
            return (
                "hero-read-failed".to_string(),
                serde_json::json!({
                    "missing": "the CLI could not be started",
                    "error": error.to_string(),
                    "function": "forge/live.py:508 list_heroes",
                    "vpk": vpk,
                }),
            )
        }
    };
    let mut files = Vec::new();
    walk(out, 3, &["vdata", "vdata_c", "txt", "kv3"], &mut files);
    let mut rows = Vec::new();
    let mut models = 0usize;
    let mut heroes = 0usize;
    let mut names: Vec<String> = Vec::new();
    for file in &files {
        let bytes = std::fs::read(file).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes).to_string();
        models += text.matches(".vmdl").count();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("hero_") && trimmed.ends_with('=') {
                heroes += 1;
                if names.len() < 8 {
                    names.push(trimmed.trim_end_matches('=').trim().to_string());
                }
            }
        }
        rows.push(serde_json::json!({
            "file": file.display().to_string(),
            "bytes": bytes.len(),
            "digest": digest(&bytes),
            "hero_blocks": heroes,
            "model_paths": text.matches(".vmdl").count(),
        }));
    }
    let code = if exit == Some(0) && heroes > 0 && models > 0 {
        "OK"
    } else if exit == Some(0) {
        "hero-table-empty"
    } else {
        "hero-read-failed"
    };
    (
        code.to_string(),
        serde_json::json!({
            "function": "forge/live.py:508 list_heroes",
            "vpk": vpk,
            "cli": resolved_facts(&resolved),
            "exit": exit,
            "files": rows,
            "heroes": heroes,
            "hero_names": names,
            "model_paths": models,
            "parsed_by": "forge/live.py:508 list_heroes reads this same table; the count here is the bridge's own reading of the decompiled file",
            "stdout_tail": stdout.lines().rev().take(3).collect::<Vec<_>>(),
            "stderr_tail": stderr.lines().rev().take(3).collect::<Vec<_>>(),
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

/// The stage dry-run: the CSDK tree the forge resolves, its compiler, and the build the tree carries.
fn stage() -> (String, serde_json::Value) {
    let (csdk, _) = tools::csdk();
    let blender = tools::blender();
    let source = Path::new(MODS).join("weref_content");
    match csdk.path.clone() {
        Some(root) => {
            let compiler = root.join("game").join("bin").join("win64").join("resourcecompiler.exe");
            let (build, date) = tools::read_build(&root);
            (
                "OK".to_string(),
                serde_json::json!({
                    "function": "forge/compile.py:164 compile_stage",
                    "tree": root.display().to_string(),
                    "rule": csdk.rule,
                    "compiler": compiler.display().to_string(),
                    "compiler_digest": tools::digest(&compiler),
                    "build": build,
                    "version_date": date,
                    "blender": resolved_facts(&blender),
                    "source": source.display().to_string(),
                    "stage_root": source.join("content/citadel_addons").display().to_string(),
                    "dry_run": true,
                    "wrote_nothing": true,
                }),
            )
        }
        None => (
            "resourcecompiler-absent".to_string(),
            serde_json::json!({
                "missing": "game/bin/win64/resourcecompiler.exe under a CSDK tree",
                "function": "forge/compile.py:164 compile_stage",
                "checked": csdk.checked,
                "rule": csdk.rule,
                "blender": resolved_facts(&blender),
            }),
        ),
    }
}

/// Step 3: Blender, resolved by the forge's order, and the modeldoc module imported inside it.
fn modeldoc() -> (String, serde_json::Value) {
    let blender = tools::blender();
    let Some(exe) = blender.path.clone() else {
        return (
            "blender-absent".to_string(),
            serde_json::json!({
                "missing": "blender.exe through the forge's resolver",
                "function": "forge/modeldoc.py:257 render-meshes",
                "checked": blender.checked,
                "rule": blender.rule,
            }),
        );
    };
    let version = tools::first_line(&exe, "--version");
    let expr = "import sys;sys.path.insert(0,r'C:/Users/ala/Documents/deadlock-model-forge');\
import forge.modeldoc as m;\
print('MODELDOC_OK',m.__file__,len([n for n in dir(m) if not n.startswith('_')]))";
    let run = Command::new(&exe)
        .arg("--background")
        .arg("--factory-startup")
        .arg("--python-expr")
        .arg(expr)
        .output();
    let (exit, stdout, stderr) = match run {
        Ok(output) => (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).to_string(),
            String::from_utf8_lossy(&output.stderr).to_string(),
        ),
        Err(error) => {
            return (
                "blender-run-failed".to_string(),
                serde_json::json!({
                    "missing": "Blender could not be started",
                    "error": error.to_string(),
                    "path": exe.display().to_string(),
                }),
            )
        }
    };
    let marker = stdout
        .lines()
        .find(|line| line.starts_with("MODELDOC_OK"))
        .map(str::to_string);
    let code = match (&marker, exit) {
        (Some(_), Some(0)) => "OK",
        _ => "modeldoc-import-refused",
    };
    (
        code.to_string(),
        serde_json::json!({
            "function": "forge/modeldoc.py:257 render-meshes, :318 body-groups",
            "blender": resolved_facts(&blender),
            "version": version,
            "exit": exit,
            "import": marker,
            "stdout_tail": stdout.lines().rev().take(4).collect::<Vec<_>>(),
            "stderr_tail": stderr.lines().rev().take(4).collect::<Vec<_>>(),
            "meshes_rendered": 0,
            "why": "no compiled model document was chosen: step 2 selected a source addon, and extraction is that step's own function (forge/live.py:727 model.extract), which needs the resolved s2v CLI on a VPK",
        }),
    )
}

pub fn run() -> Result<Vec<StepResult>, String> {
    let mut results = Vec::new();
    let mut push = |number: u8, name: &str, code: String, facts: serde_json::Value| -> Result<(), String> {
        let artifact = write_artifact(
            number,
            name,
            serde_json::json!({
                "schema": "bridge.step/1",
                "step": number,
                "name": name,
                "code": code,
                "facts": facts,
            }),
        )?;
        results.push(StepResult { number, name: name.to_string(), code, artifact });
        Ok(())
    };
    let (code, facts) = discover()?;
    push(1, "DISCOVER", code, facts)?;
    let (code, facts) = tool_path();
    push(1, "TOOL PATH", code, facts)?;
    let (code, facts) = roster();
    push(2, "ROSTER READ", code, facts)?;
    let (code, facts) = select();
    push(2, "MOD SOURCE SELECT", code, facts)?;
    let (code, facts) = modeldoc();
    push(3, "READ MODELDOC", code, facts)?;
    let (code, facts) = stage();
    push(12, "STAGE DRY RUN", code, facts)?;
    Ok(results)
}
