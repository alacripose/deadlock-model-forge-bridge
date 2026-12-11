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
            format!("{} features, anchors present", self.features.len())
        } else {
            format!(
                "{} features, {} anchor-absent",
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
