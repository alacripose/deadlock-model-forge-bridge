//! The 15 steps as screens, each naming the forge function the step calls.
//!
//! The map is `reports/guide-map.json`: a step's state and the features that carry it. A feature's anchor is a
//! `file:line` in the forge tree, so the screen can say more than "planned": it names the function, and it measures
//! whether the file the function lives in is on this disk. That is the whole claim a screen makes. A step whose
//! work is Blender's keeps `blender-run-required`, and a step that is not wired keeps its refusal code rather than
//! being drawn as if it worked.

use std::path::Path;

use crate::guide;

/// The forge checkout the anchors point into. `DMF_FORGE_ROOT` overrides it.
pub const FORGE_ROOT: &str = "C:/Users/ala/Documents/deadlock-model-forge";

pub struct Feature {
    pub id: String,
    pub anchor: String,
    pub code: String,
}

pub struct Screen {
    pub number: u8,
    #[allow(dead_code)]
    pub name: String,
    pub anchor: String,
    pub state: String,
    pub features: Vec<Feature>,
    /// How many features the forge file for this step is missing.
    pub absent: usize,
}

fn root() -> String {
    std::env::var("DMF_FORGE_ROOT").unwrap_or_else(|_| FORGE_ROOT.to_string())
}

impl Screen {
    /// `OK`, or the code the step already carries. A step that cannot run says so before any anchor is measured.
    pub fn step_code(&self) -> &str {
        self.state.as_str()
    }

    pub fn summary(&self) -> String {
        if self.absent == 0 {
            format!(
                "{} features; every source file is present",
                self.features.len()
            )
        } else {
            format!(
                "{} features; {} source files are missing",
                self.features.len(),
                self.absent
            )
        }
    }
}

/// Every step, in order, with the features the map assigns to it.
pub fn screens() -> Vec<Screen> {
    let map = guide::value();
    let forge = root();
    let forge_present = Path::new(&forge).is_dir();
    let features = map
        .get("features")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let mut screens = Vec::new();
    for row in map
        .get("steps")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default()
    {
        let number = row
            .get("number")
            .and_then(|value| value.as_u64())
            .unwrap_or(0) as u8;
        let name = row
            .get("name")
            .and_then(|value| value.as_str())
            .unwrap_or("STEP")
            .to_string();
        let state = match row
            .get("state")
            .and_then(|value| value.as_str())
            .unwrap_or("ok")
        {
            "ok" => "OK".to_string(),
            other => other.trim_start_matches("refused:").to_string(),
        };
        let mut rows: Vec<Feature> = Vec::new();
        let mut anchor = "forge:absent".to_string();
        for feature in &features {
            if feature.get("step").and_then(|value| value.as_u64()) != Some(number as u64) {
                continue;
            }
            let id = feature
                .get("id")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();
            let at = feature
                .get("anchor")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();
            if anchor == "forge:absent" && !at.is_empty() {
                anchor = at.clone();
            }
            let file = at.split(':').next().unwrap_or("").to_string();
            let code = if !forge_present {
                "forge-root-absent".to_string()
            } else if file.is_empty() || !Path::new(&forge).join(&file).exists() {
                "anchor-absent".to_string()
            } else {
                "OK".to_string()
            };
            rows.push(Feature {
                id,
                anchor: at,
                code,
            });
        }
        let absent = rows.iter().filter(|row| row.code != "OK").count();
        screens.push(Screen {
            number,
            name,
            anchor,
            state,
            features: rows,
            absent,
        });
    }
    screens
}

/// Plain name for a step number, so the window says what the step does.
pub fn step_plain_name(number: u8) -> &'static str {
    match number {
        1 => "Find model files",
        2 => "Choose the model",
        3 => "Read the model in ModelDoc",
        4 => "Pick the body",
        5 => "Read materials",
        6 => "Map bones",
        7 => "Solve the bone mapping",
        8 => "Cap weights at 4",
        9 => "Render in CSDK 12",
        10 => "Render in CSDK 13",
        11 => "Compare materials",
        12 => "Compile for CSDK 13",
        13 => "Merge the ModelDoc node",
        14 => "Package the mod",
        15 => "Sign the receipt",
        _ => "Step",
    }
}

/// One plain sentence saying what a step does.
pub fn step_plain_what(number: u8) -> &'static str {
    match number {
        1 => "Scan the folders for mods, addons and Blender files.",
        2 => "Pick the live model or VPK to work from.",
        3 => "Read the model's meshes and body groups from ModelDoc.",
        4 => "Choose the body part and stage its components.",
        5 => "List the material slots and read their .vmat files.",
        6 => "Match the mod's bones to the hero's bones.",
        7 => "Fill the bone plan from the solved mapping.",
        8 => "Merge and fold weights to at most 4 influences per vertex.",
        9 => "Render the model with the CSDK 12 path.",
        10 => "Render the model with the CSDK 13 path.",
        11 => "Compare the CSDK 12 and CSDK 13 material results.",
        12 => "Compile the model into a CSDK 13 .vmdl file.",
        13 => "Merge the compiled model into the ModelDoc node.",
        14 => "Pack the staged files into a VPK package.",
        15 => "Hash the result and sign the receipt.",
        _ => "A step in the bridge.",
    }
}

/// Plain name for a feature id, so the screen says what the feature does.
pub fn feature_plain_name(id: &str) -> &'static str {
    match id {
        "discovery.scan" => "Scan the mod folders",
        "discovery.scan-roots" => "Read the scan folders",
        "discovery.report" => "Write the discovery report",
        "discovery.vpk-row" => "List VPK packages",
        "discovery.addon-row" => "List addon folders",
        "discovery.blend-row" => "List Blender files",
        "roster.live" => "Read the live roster",
        "vpk.list" => "List VPK contents",
        "model.extract" => "Extract the model",
        "model.render-meshes" => "Read the meshes",
        "model.body-groups" => "Read the body groups",
        "model.body-mesh" => "Read the body mesh",
        "component.inventory" => "List the components",
        "component.stage" => "Stage the components",
        "component.bodygroup-merge" => "Merge the body groups",
        "materials.stage-list" => "List the material slots",
        "materials.vmat-read" => "Read the material files",
        "bones.scan" => "Scan the bones",
        "bones.manual-entry" => "Enter a bone by hand",
        "bones.rules-learn" => "Learn bone rules",
        "bones.rules-store" => "Save the bone rules",
        "solve.mapping" => "Solve the bone mapping",
        "solve.plan-fill" => "Fill the bone plan",
        "weights.merge" => "Merge the weights",
        "weights.fold" => "Fold the weights",
        "skeleton.cache" => "Cache the skeleton",
        "compile.vmdl" => "Compile the model",
        "compile.stage" => "Stage the compiled model",
        "modeldoc.merge" => "Merge into ModelDoc",
        "receipt.hash" => "Hash the result",
        "tool.s2v" => "Find the S2V tool",
        "tracker.vpk" => "Track the VPK",
        _ => "Forge feature",
    }
}

/// One plain sentence saying what a feature does.
pub fn feature_plain_what(id: &str) -> &'static str {
    match id {
        "discovery.scan" => "Walk the scan folders and list every mod it finds.",
        "discovery.scan-roots" => "Read the folder list the addon scans for mods.",
        "discovery.report" => "Write the list of found mods to a report file.",
        "discovery.vpk-row" => "Show each mod that ships as a VPK package.",
        "discovery.addon-row" => "Show each mod that ships as an addon folder.",
        "discovery.blend-row" => "Show each mod that has a Blender file.",
        "roster.live" => "Read the list of models the live game ships.",
        "vpk.list" => "List the files inside a VPK package.",
        "model.extract" => "Copy the chosen model's files out of the VPK.",
        "model.render-meshes" => "Read the model's meshes from ModelDoc.",
        "model.body-groups" => "Read the model's body groups from ModelDoc.",
        "model.body-mesh" => "Read the mesh of the chosen body part.",
        "component.inventory" => "List the components found in the model.",
        "component.stage" => "Copy the chosen components into the staging folder.",
        "component.bodygroup-merge" => "Merge the staged body groups into one model.",
        "materials.stage-list" => "List the material slots on the staged model.",
        "materials.vmat-read" => "Read each .vmat file and its parameters.",
        "bones.scan" => "Read the bone names from the mod and the hero.",
        "bones.manual-entry" => "Add a bone pair by hand when no rule matches.",
        "bones.rules-learn" => "Learn bone-name rules from the pairs already made.",
        "bones.rules-store" => "Save the learned bone rules to the rule store.",
        "solve.mapping" => "Match each mod bone to a hero bone with the rules.",
        "solve.plan-fill" => "Fill the bone plan from the solved mapping.",
        "weights.merge" => "Merge weights that point at the same hero bone.",
        "weights.fold" => "Fold the weights down to at most 4 per vertex.",
        "skeleton.cache" => "Write the skeleton cache for the render step.",
        "compile.vmdl" => "Compile the model into a CSDK 13 .vmdl file.",
        "compile.stage" => "Copy the compiled model into the staging folder.",
        "modeldoc.merge" => "Merge the compiled model into the ModelDoc node.",
        "receipt.hash" => "Hash the packaged result for the receipt.",
        "tool.s2v" => "Find the Source 2 Viewer tool path.",
        "tracker.vpk" => "Track the VPK package and its contents.",
        _ => "A forge function this step calls.",
    }
}
