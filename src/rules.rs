//! The unmapped-bone page: every bone no rule answers, each row carrying the mod bone, the hero bone it is
//! offered, the evidence and its state, with three buttons.
//!
//! The file is `reports/steps/chain/unmapped-rules.json`, written by `tools/rule_rows.py` from the model's own
//! `Skeleton` bone names and `forge.bonerules.suggest`. The page proposes a state; it decides nothing. A button
//! sets the row's decision and `S` writes every decision back into the same file, so the choice is data the
//! porter shows and not a policy hidden in the caller. The solve reads that file: a decided row becomes a map row
//! in `chain/porter_bind.py`, and an undecided bone with weights stays a named refusal.

use std::path::Path;

use crate::render::{self, Painter};

pub const PATH: &str = "reports/steps/chain/unmapped-rules.json";
/// The bind the page explains, read for its solve counts so the footer reports what the solve last answered.
pub const BIND: &str = "reports/steps/chain/bind-facts.json";
/// A row is 44 pixels: the bone and its state on one line, the offered hero bone and the evidence under it.
pub const ROW: f32 = 44.0;
/// How many rows the viewport shows at once. The list is longer than this (174 rows), so the page scrolls; a row
/// is never dropped from the file to make it fit.
pub const VISIBLE: usize = 12;

/// What a decision can be. `MAPPED` needs the offered hero bone; the other two need none.
pub const STATES: [&str; 3] = ["MAPPED", "EXTRA", "IGNORED"];

pub struct Row {
    pub bone: String,
    /// The hero bone this row offers, from the rule set's own proposal.
    pub target: String,
    pub evidence: String,
    pub proposed_state: String,
    /// `Some(state)` once a person has chosen; `None` while it is only a proposal.
    pub decided: Option<String>,
}

pub struct RuleSet {
    pub hero: String,
    pub mod_name: String,
    pub source: String,
    pub rules: usize,
    pub sources: usize,
    pub rows: Vec<Row>,
    pub code: String,
    /// The first row the viewport shows. Moved by the keyboard so the selected row stays on screen.
    pub first: usize,
    /// What the solve last answered, read from `bind-facts.json`.
    pub solve: String,
    /// Rectangles of the three buttons, per row, for the pointer.
    buttons: Vec<(f32, f32, f32, f32, usize, &'static str)>,
    pub hover: Option<(usize, &'static str)>,
}

impl RuleSet {
    pub fn load() -> Self {
        let path = Path::new(PATH);
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::refused("rule-set-absent");
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self::refused("rule-set-unreadable");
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
                        target: row
                            .get("target")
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
        let mut rules = Self {
            hero: value
                .get("hero")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            mod_name: value
                .get("mod")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            source: value
                .get("source")
                .and_then(|value| value.as_str())
                .unwrap_or(PATH)
                .to_string(),
            rules: value
                .get("rules")
                .and_then(|value| value.as_u64())
                .unwrap_or(0) as usize,
            sources: value
                .get("sources")
                .and_then(|value| value.as_u64())
                .unwrap_or(0) as usize,
            rows,
            code: "OK".to_string(),
            first: 0,
            solve: String::new(),
            buttons: Vec::new(),
            hover: None,
        };
        rules.solve = solve_line();
        rules
    }

    fn refused(code: &str) -> Self {
        Self {
            hero: String::new(),
            mod_name: String::new(),
            source: PATH.to_string(),
            rules: 0,
            sources: 0,
            rows: Vec::new(),
            code: code.to_string(),
            first: 0,
            solve: solve_line(),
            buttons: Vec::new(),
            hover: None,
        }
    }

    pub fn undecided(&self) -> usize {
        self.rows.iter().filter(|row| row.decided.is_none()).count()
    }

    pub fn decided(&self) -> usize {
        self.rows.len() - self.undecided()
    }

    /// The state a row offers when nobody has decided it: the proposal, or the offer if the row can be mapped.
    pub fn offered(&self, row: &Row) -> String {
        if !row.target.is_empty() {
            "MAPPED".to_string()
        } else {
            row.proposed_state.clone()
        }
    }

    /// Set one row, refusing a `MAPPED` decision that has no hero bone to point at.
    pub fn set(&mut self, row: usize, state: &str) -> Result<(), String> {
        let Some(entry) = self.rows.get_mut(row) else {
            return Err("rule-row-absent".to_string());
        };
        // **The three states are a list, not a habit.** A key or a pointer that names anything else is
        // refused by name, so a typo cannot become a decision the solve never reads.
        if !STATES.contains(&state) {
            return Err(format!("rule-state-unknown: {state}"));
        }
        if state == "MAPPED" && entry.target.is_empty() {
            return Err("rule-set-row-has-no-offer".to_string());
        }
        entry.decided = Some(state.to_string());
        Ok(())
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
        let text =
            std::fs::read_to_string(PATH).map_err(|error| format!("rule-set-read: {error}"))?;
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
        // The file keeps its own provenance: load takes source from the rule set and defaults it to
        // PATH; a save that dropped it would rewrite the file with a source it no longer names.
        value["source"] = serde_json::Value::String(self.source.clone());
        value["decided_count"] = serde_json::json!(self.decided());
        value["undecided_count"] = serde_json::json!(self.undecided());
        let text = serde_json::to_string_pretty(&value)
            .map_err(|error| format!("rule-set-encode: {error}"))?;
        std::fs::write(PATH, text + "\n").map_err(|error| format!("rule-set-write: {error}"))
    }

    /// The page: one row per bone, the hero bone it is offered, the evidence and three buttons. The list scrolls
    /// under a fixed viewport; `selected` is moved onto the screen before anything is drawn.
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
        painter.rect(left, top, width, height, render::surface());
        painter.border(left, top, width, height, render::line());
        painter.rect(left, top, width, 2.0, render::gold());

        let header = if self.rows.is_empty() {
            "No bones need a decision".to_string()
        } else {
            format!("{} bones need a decision", self.rows.len())
        };
        painter.text(left + 18.0, top + 16.0, 2.2, render::ink(), &header);
        let sub = format!(
            "Hero: {}  ·  Mod: {}  ·  {} rules  ·  {} bones  ·  {} of {} decided",
            self.hero,
            self.mod_name,
            self.rules,
            self.sources,
            self.decided(),
            self.rows.len()
        );
        painter.text(left + 18.0, top + 42.0, 1.1, render::muted(), &sub);
        let code = crate::app::plain_code(&self.code);
        let tone = if self.code == "OK" {
            render::ok()
        } else {
            render::refused()
        };
        let wide = crate::font::width(&code, 1.3);
        painter.text(left + width - 18.0 - wide, top + 18.0, 1.3, tone, &code);
        painter.rect(left + 18.0, top + 62.0, width - 36.0, 1.0, render::line());
        // Column names, so a row is read the same way every time.
        painter.text(left + 30.0, top + 66.0, 0.9, render::muted(), "Mod bone");
        painter.text(
            left + 250.0,
            top + 66.0,
            0.9,
            render::muted(),
            "Hero bone offered",
        );
        painter.text(
            left + width - 210.0,
            top + 66.0,
            0.9,
            render::muted(),
            "State · decide",
        );

        let fit = (((height - 96.0 - 34.0) / ROW).floor() as usize).clamp(1, VISIBLE);
        let count = self.rows.len();
        if selected < self.first {
            self.first = selected;
        }
        if count > fit && selected >= self.first + fit {
            self.first = selected + 1 - fit;
        }
        self.first = self.first.min(count.saturating_sub(fit));

        for (index, row) in self.rows.iter().enumerate().skip(self.first).take(fit) {
            let y = top + 84.0 + (index - self.first) as f32 * ROW;
            if y + ROW > top + height - 34.0 {
                break;
            }
            let decided = row.decided.clone();
            if decided.is_some() {
                painter.rect(
                    left + 12.0,
                    y,
                    width - 24.0,
                    ROW - 6.0,
                    render::surface_lift(),
                );
            }
            painter.rect(
                left + 18.0,
                y,
                2.0,
                ROW - 6.0,
                if decided.is_some() {
                    render::ok()
                } else {
                    render::gold()
                },
            );
            painter.text(
                left + 30.0,
                y + 6.0,
                1.3,
                render::ink(),
                &clip(&row.bone, 26),
            );
            let offer = if row.target.is_empty() {
                "no same-name hero bone".to_string()
            } else {
                row.target.clone()
            };
            painter.text(
                left + 250.0,
                y + 6.0,
                1.2,
                if row.target.is_empty() {
                    render::muted()
                } else {
                    render::ink()
                },
                &clip(&offer, 30),
            );
            painter.text(
                left + 30.0,
                y + 24.0,
                0.85,
                render::muted(),
                &clip(&row.evidence, 108),
            );

            let raw_state = decided.clone().unwrap_or_else(|| self.offered(row));
            let state = crate::app::plain_state(&raw_state);
            let state_width = crate::font::width(&state, 1.0);
            let state_x = left + width - 18.0 - state_width;
            painter.text(
                state_x,
                y + 6.0,
                1.0,
                if decided.is_some() {
                    render::ok()
                } else {
                    render::muted()
                },
                &state,
            );

            let labels: [(&str, &'static str); 3] = [
                ("Map", "MAPPED"),
                ("Keep extra", "EXTRA"),
                ("Ignore", "IGNORED"),
            ];
            let mut x = left + width - 18.0;
            for (label, target) in labels.iter().rev() {
                let w = crate::font::width(label, 0.85) + 14.0;
                x -= w;
                let chosen = row.decided.as_deref() == Some(*target);
                let open = *target != "MAPPED" || !row.target.is_empty();
                if chosen {
                    painter.rect(x, y + 18.0, w, 16.0, render::gold());
                } else if open {
                    painter.border(x, y + 18.0, w, 16.0, render::line());
                }
                painter.text(
                    x + 7.0,
                    y + 22.0,
                    0.85,
                    if chosen {
                        render::ground()
                    } else if open {
                        render::muted()
                    } else {
                        render::line()
                    },
                    label,
                );
                if open {
                    self.buttons.push((x, y + 18.0, w, 16.0, index, target));
                }
                x -= 5.0;
            }
        }

        let last = (self.first + fit).min(count);
        let footer = if count == 0 {
            "No rows · Esc closes".to_string()
        } else {
            format!(
                "{} of {} decided · rows {}-{} of {} · S saves · Up/Down moves · PgUp/PgDn pages · Esc closes",
                self.decided(),
                count,
                self.first + 1,
                last,
                count
            )
        };
        painter.text(
            left + 18.0,
            top + height - 24.0,
            1.0,
            render::muted(),
            &footer,
        );
        painter.text(
            left + 18.0,
            top + height - 12.0,
            0.85,
            render::muted(),
            &clip(&self.solve, 150),
        );
    }
}

/// The solve's last answer, from `bind-facts.json`: its code, its mapped count and its refusal.
fn solve_line() -> String {
    let Ok(text) = std::fs::read_to_string(BIND) else {
        return "Last solve: the bind facts file is missing".to_string();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return "Last solve: the bind facts file cannot be read".to_string();
    };
    let code = value
        .get("code")
        .and_then(|value| value.as_str())
        .unwrap_or("bind-code-absent");
    let states = value.get("map").and_then(|map| map.get("states"));
    let mapped = states
        .and_then(|states| states.get("MAPPED"))
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    let unmatched = states
        .and_then(|states| states.get("UNMATCHED"))
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    let processed = value
        .get("solve")
        .and_then(|solve| solve.get("processed"))
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    format!(
        "Last solve: {} · {} mapped · {} unmatched · {} processed",
        crate::app::plain_code(code),
        mapped,
        unmatched,
        processed
    )
}

/// A short cut of a long line, so a row stays one row.
fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{cut}…")
}
