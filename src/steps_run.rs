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
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, depth - 1, extensions, found);
        } else if let Some(extension) = path.extension().and_then(|value| value.to_str()) {
            if extensions
                .iter()
                .any(|wanted| wanted.eq_ignore_ascii_case(extension))
            {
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
    let Some(vpk) = candidates
        .iter()
        .find(|candidate| Path::new(candidate).is_file())
    else {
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
            let compiler = root
                .join("game")
                .join("bin")
                .join("win64")
                .join("resourcecompiler.exe");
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

/// Blender's own user directories, pointed at F:, so no run writes its config, scripts or extensions to C:.
fn point_blender_home(command: &mut Command) {
    let home = "F:/Documents/deadlock-model-forge-bridge/tools/blender-home";
    command
        .env("BLENDER_USER_CONFIG", format!("{home}/config"))
        .env("BLENDER_USER_SCRIPTS", format!("{home}/scripts"))
        .env("BLENDER_USER_EXTENSIONS", format!("{home}/extensions"));
}

fn read_facts(path: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn run_chain_script(script: &str, args: &[&str]) -> Result<(Option<i32>, String, String), String> {
    let blender = tools::blender();
    let Some(exe) = blender.path.clone() else {
        return Err("blender-absent".to_string());
    };
    let mut command = Command::new(&exe);
    command
        .arg("-b")
        .arg("--factory-startup")
        .arg("--python")
        .arg(script)
        .arg("--");
    for arg in args {
        command.arg(arg);
    }
    point_blender_home(&mut command);
    let output = command
        .output()
        .map_err(|error| format!("blender-run-failed: {error}"))?;
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    ))
}

/// A mod body bound to a hero rig: the two sides are different, so every refusal is a real one.
fn mod_bind() -> (String, serde_json::Value) {
    let facts_path = Path::new("reports/steps/chain/bind-facts.json");
    let _ = std::fs::remove_file(facts_path);
    let hero = Path::new(CHAIN_VMDL);
    let hero_digest = std::fs::read(hero)
        .map(|bytes| digest(&bytes))
        .unwrap_or_default();
    let mod_vmdl = "F:/mods/weref_content/models/heroes_wip/werewolf/werewolf.vmdl";
    if !Path::new(mod_vmdl).is_file() {
        return (
            "mod-body-absent".to_string(),
            serde_json::json!({ "missing": mod_vmdl, "function": "chain/porter_bind.py" }),
        );
    }
    let run = run_chain_script(
        "chain/porter_bind.py",
        &[
            CHAIN_VMDL,
            mod_vmdl,
            &facts_path.display().to_string(),
            &hero_digest,
        ],
    );
    let (exit, stdout, stderr) = match run {
        Ok(values) => values,
        Err(code) => {
            return (
                code.clone(),
                serde_json::json!({ "missing": "blender.exe through the forge's resolver" }),
            )
        }
    };
    let Some(mut facts) = read_facts(facts_path) else {
        return (
            "bind-script-wrote-nothing".to_string(),
            serde_json::json!({
                "missing": "bind-facts.json from the bind script",
                "exit": exit,
                "stderr_tail": stderr.lines().rev().take(6).collect::<Vec<_>>(),
                "stdout_tail": stdout.lines().rev().take(4).collect::<Vec<_>>(),
            }),
        );
    };
    if let Some(path) = facts
        .get("proof")
        .and_then(|value| value.get("path"))
        .and_then(|value| value.as_str())
    {
        let proof_digest = std::fs::read(path)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default();
        facts["proof"]["digest"] = serde_json::Value::String(proof_digest);
    }
    if let Some(body) = facts.get("mod_body_dmx").and_then(|value| value.as_str()) {
        let body_digest = std::fs::read(body)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default();
        facts["mod_body_digest"] = serde_json::Value::String(body_digest);
    }
    let code = facts
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("bind-code-absent")
        .to_string();
    (code, facts)
}

/// The stage and the compile, through the forge's `compile_stage`, on an F: CSDK root.
fn stage_compile() -> (String, serde_json::Value) {
    let facts_path = Path::new("reports/steps/chain/compile-facts.json");
    let _ = std::fs::remove_file(facts_path);
    let run = run_chain_script(
        "chain/stage_compile.py",
        &[&facts_path.display().to_string()],
    );
    let (exit, _stdout, stderr) = match run {
        Ok(values) => values,
        Err(code) => {
            return (
                code.clone(),
                serde_json::json!({ "missing": "blender.exe" }),
            )
        }
    };
    let Some(facts) = read_facts(facts_path) else {
        return (
            "compile-script-wrote-nothing".to_string(),
            serde_json::json!({
                "missing": "compile-facts.json from the stage script",
                "exit": exit,
                "stderr_tail": stderr.lines().rev().take(6).collect::<Vec<_>>(),
            }),
        );
    };
    let code = facts
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("compile-code-absent")
        .to_string();
    (code, facts)
}

/// Step 13: produce and verify the real ModelDoc node through forge/modeldoc.py.
fn modeldoc_node() -> (String, serde_json::Value) {
    let facts_path = Path::new("reports/steps/chain/modeldoc-node-facts.json");
    let _ = std::fs::remove_file(facts_path);
    let project = "F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app";
    let run = run_chain_script(
        "chain/modeldoc_node.py",
        &[project, &facts_path.display().to_string()],
    );
    let (exit, _stdout, stderr) = match run {
        Ok(values) => values,
        Err(code) => {
            return (
                code.clone(),
                serde_json::json!({ "missing": "blender.exe through the forge's resolver" }),
            )
        }
    };
    let Some(mut facts) = read_facts(facts_path) else {
        return (
            "modeldoc-script-wrote-nothing".to_string(),
            serde_json::json!({
                "missing": "modeldoc-node-facts.json from the modeldoc node script",
                "exit": exit,
                "stderr_tail": stderr.lines().rev().take(6).collect::<Vec<_>>(),
            }),
        );
    };
    let source = facts
        .get("source")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();
    let node = facts
        .get("node")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();
    facts["source_digest"] = serde_json::Value::String(
        std::fs::read(source)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default(),
    );
    facts["node_digest"] = serde_json::Value::String(
        std::fs::read(&node)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default(),
    );
    facts["exit"] = serde_json::json!(exit);
    facts["stderr_tail"] = serde_json::json!(stderr.lines().rev().take(4).collect::<Vec<_>>());
    let mut code = facts
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("modeldoc-code-absent")
        .to_string();
    if code == "OK" && (node.is_empty() || !Path::new(&node).is_file()) {
        code = "modeldoc-node-absent".to_string();
        facts["missing"] = serde_json::Value::String(node.to_string());
    }
    (code, facts)
}
/// Step 14: pack and install the compiled addon through the addon's own release route.
fn package() -> (String, serde_json::Value) {
    let facts_path = Path::new("reports/steps/chain/package-facts.json");
    let _ = std::fs::remove_file(facts_path);
    let s2v = tools::s2v();
    let (csdk, _) = tools::csdk();
    let project = "F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app";
    let csdk_root = csdk
        .path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let s2v_cli = s2v
        .path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    if csdk_root.is_empty() {
        return (
            "resourcecompiler-absent".to_string(),
            serde_json::json!({
                "missing": "CSDK tree through the forge's resolver", "checked": csdk.checked, "rule": csdk.rule,
            }),
        );
    }
    if s2v_cli.is_empty() {
        return (
            "s2v-cli-absent".to_string(),
            serde_json::json!({
                "missing": "Source2Viewer-CLI.exe through the forge's resolver", "checked": s2v.checked, "rule": s2v.rule,
            }),
        );
    }
    let pak_out = "F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/artifacts/ports/bridge_hornet.vpk";
    let deadlock_root = "D:/SteamLibrary/steamapps/common/Deadlock";
    let run = run_chain_script(
        "chain/release_package.py",
        &[
            project,
            &csdk_root,
            &s2v_cli,
            deadlock_root,
            pak_out,
            &facts_path.display().to_string(),
        ],
    );
    let (exit, _stdout, stderr) = match run {
        Ok(values) => values,
        Err(code) => {
            return (
                code.clone(),
                serde_json::json!({ "missing": "blender.exe through the forge's resolver" }),
            )
        }
    };
    let Some(mut facts) = read_facts(facts_path) else {
        return (
            "package-script-wrote-nothing".to_string(),
            serde_json::json!({
                "missing": "package-facts.json from the release package script",
                "exit": exit,
                "stderr_tail": stderr.lines().rev().take(6).collect::<Vec<_>>(),
            }),
        );
    };
    let pak = facts
        .get("pack")
        .and_then(|value| value.get("pak"))
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();
    facts["pak_digest"] = serde_json::Value::String(
        std::fs::read(&pak)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default(),
    );
    facts["s2v"] = resolved_facts(&s2v);
    facts["csdk"] = resolved_facts(&csdk);
    facts["exit"] = serde_json::json!(exit);
    facts["stderr_tail"] = serde_json::json!(stderr.lines().rev().take(4).collect::<Vec<_>>());
    let code = facts
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("package-code-absent")
        .to_string();
    (code, facts)
}
fn collect_key_files(dir: &Path, depth: usize, found: &mut Vec<String>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_lowercase();
        if name == "target" || name == ".git" || name == "reports" || name == "artifacts" {
            continue;
        }
        if path.is_dir() {
            collect_key_files(&path, depth - 1, found);
        } else if name.ends_with(".key") || name.ends_with(".pem") || name == "id_ed25519" {
            found.push(path.display().to_string());
        }
    }
}

/// Step 15: call the separate local signing service, or record its verified absence, with no key read.
fn signer() -> (String, serde_json::Value) {
    let readme = std::fs::read_to_string("README.md").unwrap_or_default();
    let mut declaration = None;
    let mut rule = None;
    for (index, line) in readme.lines().enumerate() {
        if line.contains("local signing service") && line.contains("later") {
            declaration = Some(format!("README.md:{} |{}|", index + 1, line));
        }
        if line.contains("Signing is a separate local service") {
            rule = Some(format!("README.md:{} |{}|", index + 1, line));
        }
    }
    let mut key_files = Vec::new();
    collect_key_files(Path::new("."), 5, &mut key_files);
    let missing = match &declaration {
        Some(line) => format!("a separate local signing service: {line} is the declaration; no executable, endpoint or protocol is declared in this tree"),
        None => "a separate local signing service: no declaration, executable, endpoint or protocol is found in this tree".to_string(),
    };
    (
        "signer-unreachable".to_string(),
        serde_json::json!({
            "function": "separate local signing service",
            "service": "local signing service",
            "declaration": declaration,
            "rule": rule,
            "service_declared": declaration.is_some(),
            "service_executable": null,
            "service_endpoint": null,
            "answered": [],
            "not_answered": ["local signing service"],
            "key_read": false,
            "key_files_in_tree": key_files,
            "missing": missing,
            "why": "the app never holds, reads or passes a signing key; contract 37 lines 803-819 and 38 lines 822-837",
        }),
    )
}

/// The hero this chain ports, the VPK it comes out of, the extracted vmdl, and the chain script.
pub const CHAIN_VMDL: &str =
    "reports/steps/chain/hornet/models/heroes_staging/hornet_v3/hornet.vmdl";
pub const CHAIN_VPK: &str = "D:/SteamLibrary/steamapps/common/Deadlock/game/citadel/pak01_dir.vpk";
pub const CHAIN_GAMEINFO: &str =
    "D:/SteamLibrary/steamapps/common/Deadlock/game/citadel/gameinfo.gi";
pub const CHAIN_SCRIPT: &str = "chain/porter_chain.py";

/// A real extraction from the installed VPK, through the resolved CLI, into a cache under reports/.
fn chain_extract() -> (String, serde_json::Value) {
    let vmdl = Path::new(CHAIN_VMDL);
    let resolved = tools::s2v();
    let mut files = Vec::new();
    if vmdl.is_file() {
        walk(
            Path::new("reports/steps/chain/hornet"),
            6,
            &["vmdl", "dmx", "vtex", "vmat", "vnmclip"],
            &mut files,
        );
        let bytes = std::fs::read(vmdl).unwrap_or_default();
        return (
            "OK".to_string(),
            serde_json::json!({
                "function": "forge/live.py:727 model.extract",
                "hero": "hero_hornet",
                "vpk": CHAIN_VPK,
                "tree": "F:/Documents/deadlock-model-forge-bridge/reports/steps/chain/hornet",
                "vmdl": CHAIN_VMDL,
                "vmdl_bytes": bytes.len(),
                "vmdl_digest": digest(&bytes),
                "files_extracted": files.len(),
                "already_extracted": true,
                "cli": resolved_facts(&resolved),
            }),
        );
    }
    let Some(cli) = resolved.path.clone() else {
        return (
            "s2v-cli-absent".to_string(),
            serde_json::json!({
                "missing": "Source2Viewer-CLI.exe through the forge's resolver",
                "function": "forge/live.py:727 model.extract",
                "s2v": resolved_facts(&resolved),
            }),
        );
    };
    let root = Path::new("reports/steps/chain/hornet");
    let _ = std::fs::create_dir_all(root);
    let run = Command::new(&cli)
        .arg("-i")
        .arg(CHAIN_VPK)
        .arg("--game")
        .arg(CHAIN_GAMEINFO)
        .arg("--vpk_filepath")
        .arg("models/heroes_staging/hornet_v3/hornet.vmdl_c")
        .arg("-o")
        .arg(root)
        .arg("-d")
        .output();
    let exit = run.as_ref().ok().and_then(|output| output.status.code());
    let stdout = run
        .as_ref()
        .map(|output| String::from_utf8_lossy(&output.stdout).to_string())
        .unwrap_or_default();
    walk(
        root,
        6,
        &["vmdl", "dmx", "vtex", "vmat", "vnmclip"],
        &mut files,
    );
    let digest_text = std::fs::read(vmdl)
        .map(|bytes| digest(&bytes))
        .unwrap_or_default();
    let code = if exit == Some(0) && vmdl.is_file() {
        "OK"
    } else {
        "s2v-extract-failed"
    };
    (
        code.to_string(),
        serde_json::json!({
            "function": "forge/live.py:727 model.extract",
            "hero": "hero_hornet",
            "vpk_filepath": "models/heroes_staging/hornet_v3/hornet.vmdl_c",
            "vpk": CHAIN_VPK,
            "tree": root.display().to_string(),
            "vmdl": CHAIN_VMDL,
            "vmdl_digest": digest_text,
            "files_extracted": files.len(),
            "exit": exit,
            "stdout_tail": stdout.lines().rev().take(2).collect::<Vec<_>>(),
            "cli": resolved_facts(&resolved),
        }),
    )
}

/// Import, map, solve, modeldoc and proof, in headless Blender, through `chain/porter_chain.py`.
fn hero_chain() -> (String, serde_json::Value) {
    let vmdl = Path::new(CHAIN_VMDL);
    let facts_path = Path::new("reports/steps/chain/chain-facts.json");
    if !vmdl.is_file() {
        return (
            "chain-extraction-absent".to_string(),
            serde_json::json!({
                "missing": CHAIN_VMDL,
                "function": "chain/porter_chain.py needs the extracted vmdl",
            }),
        );
    }
    let blender = tools::blender();
    let Some(exe) = blender.path.clone() else {
        return (
            "blender-absent".to_string(),
            serde_json::json!({
                "missing": "blender.exe through the forge's resolver",
                "checked": blender.checked,
            }),
        );
    };
    let vmdl_digest = std::fs::read(vmdl)
        .map(|bytes| digest(&bytes))
        .unwrap_or_default();
    let _ = std::fs::remove_file(facts_path);
    let mut command = Command::new(&exe);
    point_blender_home(&mut command);
    let run = command
        .arg("-b")
        .arg("--factory-startup")
        .arg("--python")
        .arg(CHAIN_SCRIPT)
        .arg("--")
        .arg(vmdl)
        .arg(facts_path)
        .arg(&vmdl_digest)
        .output();
    let exit = run.as_ref().ok().and_then(|output| output.status.code());
    let stderr = run
        .as_ref()
        .map(|output| String::from_utf8_lossy(&output.stderr).to_string())
        .unwrap_or_default();
    let Ok(text) = std::fs::read_to_string(facts_path) else {
        return (
            "chain-script-wrote-nothing".to_string(),
            serde_json::json!({
                "missing": "chain-facts.json from the chain script",
                "exit": exit,
                "stderr_tail": stderr.lines().rev().take(6).collect::<Vec<_>>(),
                "blender": resolved_facts(&blender),
            }),
        );
    };
    let mut facts: serde_json::Value = serde_json::from_str(&text).unwrap_or(serde_json::json!({}));
    // The digests that need BLAKE3 are computed here: Blender's interpreter carries no blake3 package.
    if let Some(body) = facts.get("body_dmx").and_then(|value| value.as_str()) {
        let body_digest = std::fs::read(body)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default();
        facts["body_dmx_digest"] = serde_json::Value::String(body_digest);
    }
    if let Some(path) = facts
        .get("proof")
        .and_then(|value| value.get("path"))
        .and_then(|value| value.as_str())
    {
        let proof_digest = std::fs::read(path)
            .map(|bytes| digest(&bytes))
            .unwrap_or_default();
        facts["proof"]["digest"] = serde_json::Value::String(proof_digest);
    }
    facts["blender"] = resolved_facts(&blender);
    facts["exit"] = serde_json::json!(exit);
    facts["stderr_tail"] = serde_json::json!(stderr.lines().rev().take(4).collect::<Vec<_>>());
    let code = facts
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("chain-code-absent")
        .to_string();
    (code, facts)
}

pub fn run() -> Result<Vec<StepResult>, String> {
    let mut results = Vec::new();
    let mut push =
        |number: u8, name: &str, code: String, facts: serde_json::Value| -> Result<(), String> {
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
            results.push(StepResult {
                number,
                name: name.to_string(),
                code,
                artifact,
            });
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
    let (code, facts) = chain_extract();
    push(0, "EXTRACT HERO", code, facts)?;
    let (code, facts) = hero_chain();
    push(4, "HERO CHAIN", code, facts)?;
    let (code, facts) = mod_bind();
    push(5, "MOD BIND", code, facts)?;
    let (code, facts) = stage_compile();
    let mut facts = facts;
    let (stage_code, stage_facts) = stage();
    facts["preflight"] = serde_json::json!({ "code": stage_code, "facts": stage_facts });
    push(12, "COMPILE CSDK13", code, facts)?;
    let (code, facts) = modeldoc_node();
    push(13, "MODELDOC NODE", code, facts)?;
    let (code, facts) = package();
    push(14, "PACKAGE", code, facts)?;
    let (code, facts) = signer();
    push(15, "SIGN RECEIPT", code, facts)?;
    Ok(results)
}

fn push_step(
    results: &mut Vec<StepResult>,
    number: u8,
    name: &str,
    code: String,
    facts: serde_json::Value,
) -> Result<(), String> {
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
    results.push(StepResult {
        number,
        name: name.to_string(),
        code,
        artifact,
    });
    Ok(())
}

/// Blender-side work that runs without interactivity: extract, hero chain, mod bind.
pub fn run_blender() -> Result<Vec<StepResult>, String> {
    let mut results = Vec::new();
    let (code, facts) = chain_extract();
    push_step(&mut results, 0, "EXTRACT HERO", code, facts)?;
    let (code, facts) = hero_chain();
    push_step(&mut results, 4, "HERO CHAIN", code, facts)?;
    let (code, facts) = mod_bind();
    push_step(&mut results, 5, "MOD BIND", code, facts)?;
    Ok(results)
}

/// CSDK13 and release work: compile, ModelDoc node, package/install and signer attempt.
pub fn run_csdk13() -> Result<Vec<StepResult>, String> {
    let mut results = Vec::new();
    let (code, facts) = stage_compile();
    let mut facts = facts;
    let (stage_code, stage_facts) = stage();
    facts["preflight"] = serde_json::json!({ "code": stage_code, "facts": stage_facts });
    push_step(&mut results, 12, "COMPILE CSDK13", code, facts)?;
    let (code, facts) = modeldoc_node();
    push_step(&mut results, 13, "MODELDOC NODE", code, facts)?;
    let (code, facts) = package();
    push_step(&mut results, 14, "PACKAGE", code, facts)?;
    let (code, facts) = signer();
    push_step(&mut results, 15, "SIGN RECEIPT", code, facts)?;
    Ok(results)
}
