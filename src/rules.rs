//! The unmapped-bone page: every bone no rule answers, each shown as a row with two buttons.
//!
//! The file is `reports/steps/chain/unmapped-rules.json`, written by `tools/rule_rows.py` from the model's own
//! `Skeleton` bone names and `forge.bonerules.suggest`. The page proposes a state; it decides nothing. A button sets
//! the row's decision, and `S` writes the decisions back into the same file, so the choice is data the porter shows
//! and not a policy hidden in the caller.

use std::path::Path;

use crate::render::{self, Painter};

pub const PATH: &str = "reports/steps/chain/unmapped-rules.json";
/// A row is 38 pixels: fourteen rows plus the header and the footer fit one 800-pixel frame, so no row is cut off.
pub const ROW: f32 = 38.0;
/// How many rows the viewport shows at once. The list is longer than this on a real bind (174 rows), so the page
/// scrolls; a row is never dropped from the file to make it fit.
pub const VISIBLE: usize = 14;

pub struct Row {
    pub bone: String,
    pub proposed_state: String,
    pub evidence: String,
    /// `Some(state)` once a person has chosen; `None` while it is only a proposal.
    pub decided: Option<String>,
}

pub struct RuleSet {
    pub hero: String,
    pub source: String,
    pub rules: usize,
    pub sources: usize,
    pub rows: Vec<Row>,
    pub code: String,
    /// The first row the viewport shows. Moved by the keyboard so the selected row stays on screen.
    pub first: usize,
    /// Rectangles of the two buttons, per row, for the pointer.
    buttons: Vec<(f32, f32, f32, f32, usize, &'static str)>,
    pub hover: Option<(usize, &'static str)>,
}

impl RuleSet {
    pub fn load() -> Self {
        let path = Path::new(PATH);
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self {
                hero: String::new(),
                source: PATH.to_string(),
                rules: 0,
                sources: 0,
                rows: Vec::new(),
                code: "rule-set-absent".to_string(),
                first: 0,
                buttons: Vec::new(),
                hover: None,
            };
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self {
                hero: String::new(),
                source: PATH.to_string(),
                rules: 0,
                sources: 0,
                rows: Vec::new(),
                code: "rule-set-unreadable".to_string(),
                first: 0,
                buttons: Vec::new(),
                hover: None,
            };
        };
        let rows = value
            .get("rows")
            .and_then(|rows| rows.as_array())
            .map(|rows| {
                rows.iter()
                    .map(|row| Row {
                        bone: row
                            .get("bone")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_string(),
                        proposed_state: row
                            .get("proposed_state")
                            .and_then(|value| value.as_str())
                            .unwrap_or("EXTRA")
                            .to_string(),
                        evidence: row
                            .get("evidence")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_string(),
                        decided: row
                            .get("decided")
                            .and_then(|value| value.as_str())
                            .map(str::to_string),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            hero: value
                .get("hero")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            source: value
                .get("source")
                .and_then(|value| value.as_str())
                .unwrap_or(PATH)
                .to_string(),
            rules: value.get("rules").and_then(|value| value.as_u64()).unwrap_or(0) as usize,
            sources: value.get("sources").and_then(|value| value.as_u64()).unwrap_or(0) as usize,
            rows,
            code: "OK".to_string(),
            first: 0,
            buttons: Vec::new(),
            hover: None,
        }
    }

    pub fn undecided(&self) -> usize {
        self.rows.iter().filter(|row| row.decided.is_none()).count()
    }

    pub fn set(&mut self, row: usize, state: &str) {
        if let Some(entry) = self.rows.get_mut(row) {
            entry.decided = Some(state.to_string());
        }
    }

    /// A pointer hit on a button: `(row, state)`.
    pub fn hit(&self, x: f32, y: f32) -> Option<(usize, &'static str)> {
        for (bx, by, bw, bh, row, state) in &self.buttons {
            if x >= *bx && x <= bx + bw && y >= *by && y <= by + bh {
                return Some((*row, state));
            }
        }
        None
    }

    /// Write the decisions back into the rule-set file, so the choice survives the window.
    pub fn save(&self) -> Result<(), String> {
        let text = std::fs::read_to_string(PATH).map_err(|error| format!("rule-set-read: {error}"))?;
        let mut value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("rule-set-parse: {error}"))?;
        let rows = value
            .get_mut("rows")
            .and_then(|rows| rows.as_array_mut())
            .ok_or_else(|| "rule-set-has-no-rows".to_string())?;
        for (index, row) in rows.iter_mut().enumerate() {
            if let Some(decided) = self.rows.get(index).and_then(|row| row.decided.clone()) {
                row["decided"] = serde_json::Value::String(decided);
            }
        }
        value["decided_count"] = serde_json::json!(self.rows.len() - self.undecided());
        let text = serde_json::to_string_pretty(&value).map_err(|error| format!("rule-set-encode: {error}"))?;
        std::fs::write(PATH, text + "\n").map_err(|error| format!("rule-set-write: {error}"))
    }

    /// The page: one row per bone, the proposal, its evidence, and two buttons. The list scrolls under a fixed
    /// viewport; `selected` is moved onto the screen before anything is drawn, so the box is never off-page.
    pub fn paint(
        &mut self,
        painter: &mut Painter,
        left: f32,
        top: f32,
        width: f32,
        height: f32,
        selected: usize,
    ) {
        self.buttons.clear();
        painter.rect(
            left - 28.0,
            0.0,
            width + 56.0,
            top + height + 40.0,
            [0.0, 0.0, 0.0, 0.55],
        );
        painter.rect(left, top, width, height, render::SURFACE);
        painter.border(left, top, width, height, render::LINE);
        painter.rect(left, top, width, 2.0, render::GOLD);

        let header = if self.rows.is_empty() {
            "NO BONES NEED A DECISION".to_string()
        } else {
            format!("{} BONES NEED A DECISION", self.rows.len())
        };
        painter.text(left + 18.0, top + 16.0, 2.2, render::INK, &header);
        let sub = format!(
            "{} · {} RULES · {} BONES · {} DECIDED · FROM {}",
            self.hero.to_uppercase(),
            self.rules,
            self.sources,
            self.rows.len() - self.undecided(),
            clip(&self.source, 40)
        );
        painter.text(left + 18.0, top + 42.0, 1.1, render::MUTED, &sub);
        let code = self.code.as_str();
        let tone = if code == "OK" { render::OK } else { render::REFUSED };
        let wide = crate::font::width(code, 1.3);
        painter.text(left + width - 18.0 - wide, top + 18.0, 1.3, tone, code);
        painter.rect(left + 18.0, top + 62.0, width - 36.0, 1.0, render::LINE);

        // The viewport: as many whole rows as the frame holds, and the selection kept inside it.
        let fit = (((height - 70.0 - 34.0) / ROW).floor() as usize).clamp(1, VISIBLE);
        let count = self.rows.len();
        if selected < self.first {
            self.first = selected;
        }
        if count > fit && selected >= self.first + fit {
            self.first = selected + 1 - fit;
        }
        self.first = self.first.min(count.saturating_sub(fit));

        for (index, row) in self.rows.iter().enumerate().skip(self.first).take(fit) {
            let y = top + 70.0 + (index - self.first) as f32 * ROW;
            if y + ROW > top + height - 34.0 {
                break;
            }
            let decided = row.decided.clone();
            if decided.is_some() {
                painter.rect(left + 12.0, y, width - 24.0, ROW - 6.0, render::SURFACE_LIFT);
            }
            painter.rect(
                left + 18.0,
                y,
                2.0,
                ROW - 6.0,
                if decided.is_some() { render::OK } else { render::GOLD },
            );
            painter.text(left + 30.0, y + 6.0, 1.4, render::INK, &row.bone);
            painter.text(
                left + 30.0,
                y + 24.0,
                0.9,
                render::MUTED,
                &clip(&row.evidence, 96),
            );
            let state = decided.clone().unwrap_or_else(|| row.proposed_state.clone());
            let state_width = crate::font::width(&state, 1.0);
            let state_x = left + width - 18.0 - state_width;
            painter.text(
                state_x,
                y + 6.0,
                1.0,
                if decided.is_some() { render::OK } else { render::MUTED },
                &state,
            );

            let buttons: [(&str, &'static str); 2] = [("MARK EXTRA", "EXTRA"), ("MARK IGNORED", "IGNORED")];
            let mut x = state_x - 12.0;
            for (label, target) in buttons.iter().rev() {
                let w = crate::font::width(label, 0.85) + 14.0;
                x -= w;
                let chosen = row.decided.as_deref() == Some(*target);
                if chosen {
                    painter.rect(x, y + 17.0, w, 15.0, render::GOLD);
                } else {
                    painter.border(x, y + 17.0, w, 15.0, render::LINE);
                }
                painter.text(
                    x + 7.0,
                    y + 21.0,
                    0.85,
                    if chosen { render::GROUND } else { render::MUTED },
                    label,
                );
                self.buttons.push((x, y + 17.0, w, 15.0, index, target));
                x -= 6.0;
            }
        }

        let last = (self.first + fit).min(count);
        let footer = if count == 0 {
            "NO ROWS · ESC CLOSES".to_string()
        } else {
            format!(
                "{} OF {} DECIDED · ROWS {}-{} OF {} · S SAVES · UP/DOWN MOVE · PGUP/PGDN PAGE · ESC CLOSES",
                count - self.undecided(),
                count,
                self.first + 1,
                last,
                count
            )
        };
        painter.text(left + 18.0, top + height - 22.0, 1.0, render::MUTED, &footer);
    }
}

/// A short cut of a long evidence line, so a row stays one row.
fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{cut}…")
}
