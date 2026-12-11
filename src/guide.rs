//! The 15-step spine, read from `reports/guide-map.json` so the report and the
//! window cannot disagree.

use crate::app::{Step, StepState};

const MAP: &str = include_str!("../reports/guide-map.json");

pub fn value() -> serde_json::Value {
    serde_json::from_str(MAP).unwrap_or_default()
}

pub fn steps() -> Vec<Step> {
    let map = value();
    let rows = map
        .get("steps")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let features = map
        .get("features")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let mut steps = Vec::new();
    for row in rows {
        let number = row
            .get("number")
            .and_then(|value| value.as_u64())
            .unwrap_or(0) as u8;
        let name = match row.get("name").and_then(|value| value.as_str()) {
            Some(name) => leak(name),
            None => "STEP",
        };
        let code = row
            .get("state")
            .and_then(|value| value.as_str())
            .unwrap_or("ok");
        let state = if code == "ok" {
            StepState::Ready
        } else if code == "blender-run-required" {
            StepState::NeedsBlender
        } else {
            StepState::Refused(leak(code.strip_prefix("refused:").unwrap_or(code)))
        };
        let anchor = features
            .iter()
            .find(|feature| {
                feature.get("step").and_then(|value| value.as_u64()) == Some(number as u64)
            })
            .and_then(|feature| feature.get("anchor"))
            .and_then(|value| value.as_str())
            .unwrap_or("forge:absent");
        steps.push(Step {
            number,
            name,
            anchor: leak(anchor),
            state,
        });
    }
    steps
}

pub fn feature_count() -> usize {
    value()
        .get("features")
        .and_then(|value| value.as_array())
        .map(|rows| rows.len())
        .unwrap_or(0)
}

/// Step names and refusal codes live for the whole process, so a small leak keeps
/// `&'static str` without a second table of constants beside the report.
fn leak(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}
