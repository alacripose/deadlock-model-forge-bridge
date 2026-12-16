//! UI actions: start Blender and CSDK13 steps, open family engine tools, drive addon operators.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Sender;

#[derive(Clone)]
pub enum Action {
    RunSteps,
    RunBlender,
    RunCsdk13,
    OpenMaterial,
    OpenModelDoc,
    AddonOperator(String, String),
}

impl Action {
    pub fn label(&self) -> String {
        match self {
            Action::RunSteps => "Run all steps".to_string(),
            Action::RunBlender => "Run Blender steps".to_string(),
            Action::RunCsdk13 => "Run CSDK 13 steps".to_string(),
            Action::OpenMaterial => "Open Material Editor".to_string(),
            Action::OpenModelDoc => "Open ModelDoc".to_string(),
            Action::AddonOperator(_op, label) => {
                if label.trim().is_empty() {
                    "Run Blender control".to_string()
                } else {
                    label.clone()
                }
            }
        }
    }
}

pub fn start(action: Action, sender: Sender<String>) {
    let label = action.label();
    let _ = write_receipt(&label, "started");
    std::thread::spawn(move || {
        let result = execute(&action);
        let _ = write_receipt(&label, &result);
        let _ = sender.send(format!("{label}: {result}"));
    });
}

fn execute(action: &Action) -> String {
    match action {
        Action::RunSteps => match crate::steps_run::run() {
            Ok(rows) => format!("{} steps ran and wrote their files", rows.len()),
            Err(code) => format!("Stopped: {}", crate::app::plain_code(&code)),
        },
        Action::RunBlender => match crate::steps_run::run_blender() {
            Ok(rows) => format!("{} Blender steps ran and wrote their files", rows.len()),
            Err(code) => format!("Stopped: {}", crate::app::plain_code(&code)),
        },
        Action::RunCsdk13 => match crate::steps_run::run_csdk13() {
            Ok(rows) => format!("{} CSDK 13 steps ran and wrote their files", rows.len()),
            Err(code) => format!("Stopped: {}", crate::app::plain_code(&code)),
        },
        Action::OpenMaterial => open_editor("met", first_asset("vmat")),
        Action::OpenModelDoc => open_editor("modeldoc_editor", first_asset("vmdl")),
        Action::AddonOperator(op, _label) => invoke_addon(op),
    }
}

pub fn note(label: &str, result: &str) {
    let _ = write_receipt(label, result);
}

fn write_receipt(label: &str, result: &str) -> std::io::Result<()> {
    let dir = Path::new("reports");
    std::fs::create_dir_all(dir)?;
    let row = serde_json::json!({
        "schema": "bridge.ui-action/1",
        "label": label,
        "result": result,
        "elapsed_unix": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
    });
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ui-actions.jsonl"))?;
    writeln!(file, "{}", serde_json::to_string(&row).unwrap_or_default())
}

fn walk_first(dir: &Path, ext: &str, depth: usize) -> Option<PathBuf> {
    if depth > 5 || !dir.is_dir() {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    let mut folders = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if path
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| value.eq_ignore_ascii_case(ext))
                .unwrap_or(false)
            {
                return Some(path);
            }
        } else if path.is_dir() {
            folders.push(path);
        }
    }
    folders.sort();
    for folder in folders {
        if let Some(found) = walk_first(&folder, ext, depth + 1) {
            return Some(found);
        }
    }
    None
}

fn first_asset(ext: &str) -> Option<String> {
    let roots = [
        "C:/Users/ala/Downloads/Reduced_CSDK_13/content",
        "F:/mods/weref_content",
        "C:/Users/ala/Documents/deadlock-model-forge/artifacts/dota-tools",
        "reports/steps/chain/hornet",
    ];
    for root in roots {
        if let Some(found) = walk_first(Path::new(root), ext, 0) {
            return Some(found.display().to_string());
        }
    }
    None
}

fn open_editor(tool: &str, asset: Option<String>) -> String {
    let (csdk, _) = crate::tools::csdk();
    let Some(root) = csdk.path else {
        return "Stopped: the CSDK folder is missing".to_string();
    };
    let bin = root.join("game/bin/win64");
    let exe = bin.join("deadlock.exe");
    if !exe.is_file() {
        return format!("Stopped: deadlock.exe is missing at {}", exe.display());
    }
    if tool == "modeldoc_editor" && !bin.join("tools/modeldoc_editor.dll").is_file() {
        return "Stopped: the ModelDoc editor file is missing".to_string();
    }
    let mut command = Command::new(&exe);
    command.current_dir(&bin).env("VPROJECT", "1").args([
        "-tools",
        "-multiple_tools_instances",
        "-allowmultiple",
        "-clientonly",
        "-insecure",
        "-allowdebug",
        "-admin",
        "-vguimessages",
        "-toconsole",
        "-danger_mode_ignore_schema_mismatches",
    ]);
    if let Some(path) = asset.as_deref() {
        command.arg("-asset").arg(path);
    }
    let tool_name = if tool == "modeldoc_editor" {
        "ModelDoc"
    } else {
        "Material Editor"
    };
    match command.spawn() {
        Ok(child) => format!(
            "Started {} (process {}) with asset {}",
            tool_name,
            child.id(),
            asset.unwrap_or_else(|| "none".to_string())
        ),
        Err(error) => format!("Stopped: the editor did not start: {error}"),
    }
}

fn invoke_addon(operator: &str) -> String {
    let blender = crate::tools::blender();
    let Some(exe) = blender.path else {
        return "Stopped: Blender is missing".to_string();
    };
    let home = "F:/Documents/deadlock-model-forge-bridge/tools/blender-home";
    let expr = format!("import sys; sys.path.insert(0, r\"C:/Users/ala/Documents/deadlock-model-forge/blender\"); import bpy; import hero_retarget_workbench as h; h.register(); bpy.ops.{}()", operator);
    let mut command = Command::new(&exe);
    command
        .env("BLENDER_USER_CONFIG", format!("{home}/config"))
        .env("BLENDER_USER_SCRIPTS", format!("{home}/scripts"))
        .env("BLENDER_USER_EXTENSIONS", format!("{home}/extensions"))
        .arg("--python-expr")
        .arg(expr);
    match command.spawn() {
        Ok(child) => format!("Started the Blender control (process {})", child.id()),
        Err(error) => format!("Stopped: Blender did not start: {error}"),
    }
}
