//! The bridge page content writer.
//!
//! The bridge window and the bundled site page read every page string from this
//! table. `pins_json` writes the pins that the family dev kit renders into
//! `site/index.html`. The `page-pins` binary prints those pins so the committed
//! file is refreshed from the writer rather than edited by hand.
#![allow(dead_code)]

pub const TITLE: &str = "Model Forge Bridge";
pub const ID: &str = "T-FORGE-BRIDGE-0001";
pub const WINDOW_TITLE: &str = "Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001";
pub const EYEBROW: &str = "PORTER";
pub const GUIDE_HEADING: &str = "GUIDE";
pub const STATE_MAPPED: &str = "MAPPED";
pub const STATE_EXTRA: &str = "EXTRA";
pub const STATE_IGNORED: &str = "IGNORED";
pub const STATE_UNMATCHED: &str = "UNMATCHED";
pub const MODE: &str = STATE_MAPPED;
pub const MODE_CAP: &str = "INFLUENCE CAP 4";
pub const MODE_READ_ONLY: &str = "READ ONLY";
pub const TAB_LABELS: [&str; 4] = ["PROJECTS", "MODELS", "MATERIALS", "CLIPS"];
pub const VIEW_FALLBACK: &str = "VIEW";
pub const TILE_ABSENT: &str = "TILE-ABSENT";
pub const FEATURE_ABSENT: &str = "feature-absent";
pub const GUIDE_CLOSE_HINT: &str = "ENTER CLOSES · UP/DOWN MOVE · ESC CLOSES OR QUITS";
pub const NO_BONES: &str = "NO BONES NEED A DECISION";
pub const NO_ROWS: &str = "NO ROWS · ESC CLOSES";
pub const NO_OFFER: &str = "no same-name hero bone";
pub const COLUMN_MOD_BONE: &str = "MOD BONE";
pub const COLUMN_OFFERED: &str = "OFFERED HERO BONE";
pub const COLUMN_STATE: &str = "STATE · DECIDE";
pub const DECISION_LABELS: [(&str, &str); 3] = [
    ("MAP", STATE_MAPPED),
    (STATE_EXTRA, STATE_EXTRA),
    ("IGNORE", STATE_IGNORED),
];

pub const PAGE_SCHEMA: &str = "deadlock-model-forge-bridge.page/1";
pub const THEME: &str = "#0c0e11";
pub const STYLES: [&str; 2] = ["controls.css", "bridge.css"];
pub const HEADER_STATE: &str = "port not started";
pub const LAST_RUN_HEADING: &str = "Last run";
pub const ACTION_FORGE_LABEL: &str = "forge";
pub const ACTION_BRIDGE_LABEL: &str = "bridge";
pub const FORGE_URL: &str = "https://github.com/alacripose/deadlock-model-forge";
pub const BRIDGE_URL: &str = "https://github.com/alacripose/deadlock-model-forge-bridge";
pub const NOSCRIPT_TEXT: &str = "no status read without a script";
pub const SCRIPTS: [(&str, bool); 5] = [
    ("contour.js", false),
    ("contour-boot.js", true),
    ("contour-audit.js", true),
    ("forge-gate.js", true),
    ("app.js", true),
];
pub const FOOTER_FORGE_TITLE: &str = "forge probe";
pub const FOOTER_FORGE_TEXT: &str = "forge status not read";
pub const FOOTER_DIGEST_TITLE: &str = "digest source";
pub const FOOTER_DIGEST_TEXT: &str = "digests in data";

pub fn tab_label(index: usize) -> &'static str {
    TAB_LABELS.get(index).copied().unwrap_or(VIEW_FALLBACK)
}

pub fn mode_line(step: &str) -> String {
    format!("{} · INFLUENCE 4 · {step}", STATE_MAPPED)
}

pub fn rows_line(rows: usize, code: &str, status: &str) -> String {
    format!("{rows} ROWS · {code} · {status}")
}

pub fn saved_rule_line(state: &str, decided: usize, total: usize) -> String {
    format!("{state} SAVED · {decided} OF {total} DECIDED")
}

pub fn saved_rules_line(decided: usize, total: usize) -> String {
    format!("RULE SET SAVED · {decided} OF {total} DECIDED")
}

pub fn bones_line(count: usize) -> String {
    if count == 0 {
        NO_BONES.to_string()
    } else {
        format!("{count} BONES NEED A DECISION")
    }
}

pub fn rules_sub_line(
    hero: &str,
    mod_name: &str,
    rules: usize,
    bones: usize,
    decided: usize,
    total: usize,
) -> String {
    format!("{hero}  ·  {mod_name}  ·  {rules} RULES  ·  {bones} BONES  ·  {decided} OF {total} DECIDED")
}

pub fn rules_footer(decided: usize, count: usize, first: usize, last: usize) -> String {
    if count == 0 {
        NO_ROWS.to_string()
    } else {
        format!(
            "{decided} OF {count} DECIDED · ROWS {}-{last} OF {count} · S SAVES · UP/DOWN · PGUP/PGDN · ESC CLOSES",
            first + 1
        )
    }
}

pub fn solve_absent_line() -> String {
    "SOLVE bind-facts-absent".to_string()
}

pub fn solve_unreadable_line() -> String {
    "SOLVE bind-facts-unreadable".to_string()
}

pub fn solve_line(code: &str, mapped: u64, unmatched: u64, processed: u64) -> String {
    format!("SOLVE {code} · MAPPED {mapped} · UNMATCHED {unmatched} · SOLVED {processed}")
}

pub fn pins_json() -> String {
    let scripts: Vec<serde_json::Value> = SCRIPTS
        .iter()
        .map(|(src, module)| {
            if *module {
                serde_json::json!({ "src": src, "module": true })
            } else {
                serde_json::json!({ "src": src })
            }
        })
        .collect();
    let value = serde_json::json!({
        "schema": PAGE_SCHEMA,
        "title": TITLE,
        "theme": THEME,
        "styles": STYLES,
        "header": { "title": TITLE, "state": HEADER_STATE },
        "blocks": [
            { "type": "identity", "heading": LAST_RUN_HEADING, "ids": ["rows"] },
            {
                "type": "actions",
                "items": [
                    { "label": ACTION_FORGE_LABEL, "href": FORGE_URL },
                    { "label": ACTION_BRIDGE_LABEL, "href": BRIDGE_URL }
                ]
            },
            { "type": "noscript", "text": NOSCRIPT_TEXT }
        ],
        "scripts": scripts,
        "footer": {
            "spans": [
                { "id": "forge", "class": "mono", "title": FOOTER_FORGE_TITLE, "text": FOOTER_FORGE_TEXT },
                { "id": "digest", "class": "mono", "title": FOOTER_DIGEST_TITLE, "text": FOOTER_DIGEST_TEXT }
            ]
        }
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_pins_come_from_the_writer() {
        let committed = include_str!("../site/index.pins.json").replace("\r\n", "\n");
        assert_eq!(committed, pins_json());
    }

    #[test]
    fn tabs_read_the_writer_labels() {
        for (index, label) in TAB_LABELS.iter().enumerate() {
            assert_eq!(tab_label(index), *label);
        }
        assert_eq!(tab_label(TAB_LABELS.len()), VIEW_FALLBACK);
    }
}
