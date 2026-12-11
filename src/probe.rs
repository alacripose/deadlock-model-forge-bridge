//! The forge's presence in a Blender instance, as a file the landing page reads before it will run.
//!
//! The landing page is public, so it cannot look at a disk. It reads `forge-status.json` beside itself, which
//! this probe writes, and refuses to run unless every path it checked is there. When a path is missing the file
//! names it, so the refusal on the page names the same path this probe did.

use std::path::{Path, PathBuf};

use serde_json::json;

/// The forge checkout, and the two addon trees a Blender instance needs to run the porter.
pub const FORGE_ROOT: &str = "C:/Users/ala/Documents/deadlock-model-forge";
pub const WORKBENCH: &str =
    "C:/Users/ala/Documents/deadlock-model-forge/blender/hero_retarget_workbench";
pub const EXTENSION: &str = "extensions/user_default/pulse_src_ops";

/// Write the status file and return its code: `forge-installed`, or the first missing path as a refusal.
pub fn write(out: &Path, blender_home: &Path) -> Result<String, String> {
    let extension: PathBuf = blender_home.join(EXTENSION);
    let checks = [
        ("forge-root", Path::new(FORGE_ROOT).to_path_buf()),
        (
            "hero-retarget-workbench",
            Path::new(WORKBENCH).to_path_buf(),
        ),
        ("pulse-src-ops", extension),
    ];
    let rows: Vec<serde_json::Value> = checks
        .iter()
        .map(|(name, path)| {
            json!({
                "name": name,
                "path": path.display().to_string(),
                "present": path.exists(),
            })
        })
        .collect();
    let missing: Vec<String> = checks
        .iter()
        .filter(|(_, path)| !path.exists())
        .map(|(name, path)| format!("{name} {}", path.display()))
        .collect();
    let (installed, code) = if missing.is_empty() {
        (true, "forge-installed".to_string())
    } else {
        (
            false,
            format!("forge-not-installed-in-blender: {}", missing.join(", ")),
        )
    };
    let status = json!({
        "schema": "bridge.forge-status/1",
        "blender_home": blender_home.display().to_string(),
        "installed": installed,
        "code": code,
        "checked": rows,
    });
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("status-dir-failed: {error}"))?;
    }
    std::fs::write(
        out,
        serde_json::to_string_pretty(&status).unwrap_or_default() + "\n",
    )
    .map_err(|error| format!("status-write-failed: {error}"))?;
    Ok(code)
}
