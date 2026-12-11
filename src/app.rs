//! The bridge window: content tabs, a tile grid, and the 15-step guided spine.
//!
//! No prose on a screen. Every tile carries a value or a refusal code. The projects tab is the family roster,
//! one tile per declared project (56), so the grid is the register rather than a hand-picked subset.

use crate::render::{self, Painter};
use crate::roster::Roster;
use crate::rules::RuleSet;
use crate::steps::Screen;

pub const SIDEBAR: f32 = 300.0;
pub const ROW: f32 = 22.0;
/// A roster tile is shorter than the first grid's, so more than three rows fit before the rail is needed.
pub const TILE_H: f32 = 104.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Projects,
    Models,
    Materials,
    Clips,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Projects, Tab::Models, Tab::Materials, Tab::Clips];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Projects => "PROJECTS",
            Tab::Models => "MODELS",
            Tab::Materials => "MATERIALS",
            Tab::Clips => "CLIPS",
        }
    }
}

/// One content tile. `code` is `OK` or a refusal code; it is never a sentence.
#[derive(Clone)]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub code: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Ready,
    NeedsBlender,
    Refused(&'static str),
}

impl StepState {
    pub fn code(self) -> &'static str {
        match self {
            StepState::Ready => "OK",
            StepState::NeedsBlender => "blender-run-required",
            StepState::Refused(code) => code,
        }
    }
}

pub struct Step {
    pub number: u8,
    pub name: &'static str,
    pub anchor: &'static str,
    pub state: StepState,
}

pub struct App {
    pub tab: Tab,
    pub steps: Vec<Step>,
    pub tiles: Vec<Vec<Tile>>,
    pub column: usize,
    pub hover_tab: Option<usize>,
    pub hover_tile: Option<usize>,
    pub selected: usize,
    pub status: String,
    pub time: f32,
    pub tab_changed_at: f32,
    pub tab_indicator: f32,
    pub current_step: usize,
    pub tile_rects: Vec<(f32, f32, f32, f32)>,
    pub features: usize,
    pub roster_rows: usize,
    pub roster_absent: usize,
    pub scroll: f32,
    pub scroll_target: f32,
    pub max_scroll: f32,
    /// The step screen that is open, if one is. `None` is the grid.
    pub screen: Option<usize>,
    pub feature: usize,
    pub screens: Vec<Screen>,
    /// The unmapped-bone page, opened with `R`. Its rows are a decision to make, not a policy to read.
    pub rules: RuleSet,
    pub rules_open: bool,
    pub rule_row: usize,
}

impl App {
    pub fn new(discovery: &crate::forge::Discovery, roster: &Roster) -> Self {
        let tiles = vec![
            roster.tiles(),
            discovery.model_tiles(),
            discovery.material_tiles(),
            discovery.clip_tiles(),
        ];
        Self {
            tab: Tab::Projects,
            steps: crate::guide::steps(),
            tiles,
            column: 0,
            hover_tab: None,
            hover_tile: None,
            selected: 0,
            status: if roster.is_empty() {
                roster.status()
            } else {
                discovery.status()
            },
            time: 0.0,
            tab_changed_at: 0.0,
            tab_indicator: 0.0,
            current_step: 0,
            tile_rects: Vec::new(),
            features: crate::guide::feature_count(),
            roster_rows: roster.len(),
            roster_absent: roster.absent(),
            scroll: 0.0,
            scroll_target: 0.0,
            max_scroll: 0.0,
            screen: None,
            feature: 0,
            screens: crate::steps::screens(),
            rules: RuleSet::load(),
            rules_open: false,
            rule_row: 0,
        }
    }

    pub fn open_rules(&mut self) {
        self.rules = RuleSet::load();
        self.rules_open = true;
        self.rule_row = 0;
    }

    pub fn close_rules(&mut self) {
        self.rules_open = false;
    }

    pub fn move_rule(&mut self, step: i32) {
        let count = self.rules.rows.len() as i32;
        if count == 0 {
            return;
        }
        self.rule_row = (self.rule_row as i32 + step).rem_euclid(count) as usize;
    }

    /// A page at a time. The viewport follows the cursor, so PgDn moves a screen and keeps the row under it.
    pub fn move_rule_page(&mut self, pages: i32) {
        self.move_rule(pages * crate::rules::VISIBLE as i32);
    }

    /// Set the decision on the row the keyboard is on, and keep the file in step with the window.
    pub fn mark_rule(&mut self, state: &str) {
        self.rules.set(self.rule_row, state);
        let undecided = self.rules.undecided();
        self.status = match self.rules.save() {
            Ok(()) => format!("{state} SAVED, {undecided} UNDECIDED"),
            Err(code) => code,
        };
    }

    pub fn save_rules(&mut self) {
        self.status = match self.rules.save() {
            Ok(()) => format!("RULE SET SAVED, {} UNDECIDED", self.rules.undecided()),
            Err(code) => code,
        };
    }

    /// A pointer press on the rules page: a button decides its row, and nothing else on the page reacts.
    pub fn click_rules(&mut self, x: f32, y: f32) -> bool {
        match self.rules.hit(x, y) {
            Some((row, state)) => {
                self.rule_row = row;
                self.mark_rule(state);
                true
            }
            None => false,
        }
    }

    pub fn hover_rules(&mut self, x: f32, y: f32) {
        self.rules.hover = self.rules.hit(x, y);
    }

    /// Open the screen of the step the spine is on. A screen is the step's own page, over the grid.
    pub fn open_screen(&mut self) {
        self.screen = Some(self.current_step.min(self.screens.len().saturating_sub(1)));
        self.feature = 0;
    }

    pub fn close_screen(&mut self) {
        self.screen = None;
    }

    pub fn move_feature(&mut self, step: i32) {
        let Some(index) = self.screen else { return };
        let count = self.screens[index].features.len() as i32;
        if count == 0 {
            return;
        }
        self.feature = (self.feature as i32 + step).rem_euclid(count) as usize;
    }

    pub fn advance(&mut self, delta: f32) {
        self.time += delta;
        // The rail follows the wheel with the same ease the tab indicator uses, so a fast wheel is not a jump.
        let ease = (delta * 14.0).clamp(0.0, 1.0);
        self.scroll += (self.scroll_target - self.scroll) * ease;
    }

    /// Move the grid. The target is clamped here; `paint` clamps again against the content it measured, because
    /// a tab with fewer tiles has less to scroll and a stale target would leave the grid past its own end.
    pub fn scroll_by(&mut self, delta: f32) {
        self.scroll_target = (self.scroll_target + delta).max(0.0);
    }

    pub fn current_tiles(&self) -> &[Tile] {
        match self.tab {
            Tab::Projects => &self.tiles[0],
            Tab::Models => &self.tiles[1],
            Tab::Materials => &self.tiles[2],
            Tab::Clips => &self.tiles[3],
        }
    }

    pub fn next_tab(&mut self, step: i32) {
        let index = Tab::ALL
            .iter()
            .position(|tab| *tab == self.tab)
            .unwrap_or(0) as i32;
        let next = (index + step).rem_euclid(Tab::ALL.len() as i32) as usize;
        self.tab = Tab::ALL[next];
        self.selected = 0;
        self.column = 0;
        self.tab_changed_at = self.time;
    }

    pub fn move_selection(&mut self, step: i32) {
        let count = self.current_tiles().len() as i32;
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + step).rem_euclid(count) as usize;
    }

    pub fn activate(&mut self) {
        let tile = self.current_tiles().get(self.selected).cloned();
        match tile {
            Some(tile) if tile.code == "OK" => {
                self.status = format!("{} OK", tile.label.to_uppercase());
                self.current_step = (self.current_step + 1).min(self.steps.len() - 1);
            }
            Some(tile) => self.status = tile.code,
            None => self.status = "tile-absent".to_string(),
        }
    }

    pub fn paint(&mut self, painter: &mut Painter, width: f32, height: f32) {
        let tab_y = 32.0;
        let tab_h = 40.0;
        let indicator_target = Tab::ALL
            .iter()
            .position(|tab| *tab == self.tab)
            .unwrap_or(0) as f32
            * tab_h;
        self.tab_indicator += (indicator_target - self.tab_indicator) * 0.25;

        painter.rect(0.0, 0.0, SIDEBAR, height, render::SURFACE);
        painter.rect(SIDEBAR - 1.0, 0.0, 1.0, height, render::LINE);
        painter.text(24.0, tab_y - 18.0, 2.0, render::MUTED, "CONTENT");

        painter.rect(
            20.0,
            tab_y + self.tab_indicator,
            2.0,
            tab_h - 8.0,
            render::GOLD,
        );
        for (index, tab) in Tab::ALL.iter().enumerate() {
            let y = tab_y + index as f32 * tab_h;
            let active = *tab == self.tab;
            let hovered = self.hover_tab == Some(index);
            if hovered || active {
                painter.rect(
                    16.0,
                    y + 4.0,
                    SIDEBAR - 32.0,
                    tab_h - 8.0,
                    if active {
                        render::SURFACE_LIFT
                    } else {
                        render::SURFACE
                    },
                );
            }
            let shift = if hovered { 6.0 } else { 0.0 };
            painter.text(
                34.0 + shift,
                y + 14.0,
                2.0,
                if active { render::INK } else { render::MUTED },
                tab.label(),
            );
            let count = self.tiles[index].len();
            let value = format!("{count}");
            let wide = crate::font::width(&value, 1.5);
            painter.text(SIDEBAR - 34.0 - wide, y + 15.0, 1.5, render::MUTED, &value);
        }

        let spine_y = tab_y + 4.0 * tab_h + 26.0;
        painter.text(24.0, spine_y - 18.0, 2.0, render::MUTED, "GUIDE");
        let done = self.current_step as f32 / self.steps.len() as f32;
        painter.rect(20.0, spine_y - 4.0, SIDEBAR - 40.0, 2.0, render::LINE);
        painter.rect(
            20.0,
            spine_y - 4.0,
            (SIDEBAR - 40.0) * done,
            2.0,
            render::GOLD,
        );

        for (index, step) in self.steps.iter().enumerate() {
            let y = spine_y + 12.0 + index as f32 * ROW;
            if y > height - 60.0 {
                break;
            }
            let active = index == self.current_step;
            if active {
                let pulse = 0.5 + 0.5 * (self.time * 2.0).sin();
                painter.rect(16.0, y - 4.0, SIDEBAR - 32.0, ROW - 2.0, render::SURFACE);
                painter.rect(
                    16.0,
                    y - 4.0,
                    2.0,
                    ROW - 2.0,
                    [
                        render::GOLD[0],
                        render::GOLD[1],
                        render::GOLD[2],
                        0.4 + 0.6 * pulse,
                    ],
                );
            }
            let colour = if active { render::INK } else { render::MUTED };
            painter.text(24.0, y, 1.4, colour, &format!("{:02}", step.number));
            painter.text(48.0, y, 1.4, colour, step.name);
            let code = step.state.code();
            let wide = crate::font::width(code, 1.0);
            let tone = match step.state {
                StepState::Ready => render::OK,
                StepState::NeedsBlender => render::MUTED,
                StepState::Refused(_) => render::REFUSED,
            };
            if (SIDEBAR - 24.0 - wide) > 48.0 + crate::font::width(step.name, 1.4) + 8.0 {
                painter.text(SIDEBAR - 24.0 - wide, y + 1.0, 1.0, tone, code);
            }
        }

        let left = SIDEBAR + 28.0;
        let top = 28.0;
        painter.text(
            left,
            top,
            2.4,
            render::INK,
            self.steps[self.current_step].name,
        );
        let mode = "MAPPED";
        let wide = crate::font::width(mode, 1.6);
        painter.rect(
            width - 28.0 - wide - 20.0,
            top - 4.0,
            wide + 20.0,
            26.0,
            render::SURFACE,
        );
        painter.text(
            width - 28.0 - wide - 10.0,
            top + 4.0,
            1.6,
            render::GOLD,
            mode,
        );
        let anchor = self.steps[self.current_step].anchor;
        painter.text(left, top + 28.0, 1.2, render::MUTED, anchor);
        let roster = if self.roster_rows == 0 {
            "ROSTER ABSENT".to_string()
        } else if self.roster_absent == 0 {
            format!("ROSTER {:02}", self.roster_rows)
        } else {
            format!("ROSTER {:02}  NOT-HERE {:02}", self.roster_rows, self.roster_absent)
        };
        let features = format!("FEATURES {:02}", self.features);
        let roster_width = painter.text(left, top + 46.0, 1.0, render::MUTED, &roster);
        painter.text(
            left + roster_width + 18.0,
            top + 46.0,
            1.0,
            render::MUTED,
            &features,
        );

        let gap = 16.0;
        let columns = 3.0;
        let tile_w = ((width - left - 28.0) - gap * (columns - 1.0)) / columns;
        let tile_h = TILE_H;
        let count = self.current_tiles().len();
        self.tile_rects.clear();

        // The rail is measured from the content, not from a remembered height: a tab with 56 tiles scrolls and a
        // tab with three does not, and the same code answers both.
        let viewport_top = top + 64.0;
        let viewport = ((height - 34.0) - viewport_top).max(0.0);
        let rows = (count as f32 / columns).ceil();
        let content = (rows * (tile_h + gap) - gap).max(0.0);
        self.max_scroll = (content - viewport).max(0.0);
        if self.scroll_target > self.max_scroll {
            self.scroll_target = self.max_scroll;
        }
        if self.scroll > self.max_scroll {
            self.scroll = self.max_scroll;
        }
        let grid_top = viewport_top - self.scroll;

        if count == 0 {
            painter.rect(left, grid_top, width - left - 28.0, tile_h, render::SURFACE);
            painter.text(
                left + 18.0,
                grid_top + 20.0,
                1.6,
                render::MUTED,
                "TILE-ABSENT",
            );
            painter.text(
                left + 18.0,
                grid_top + 46.0,
                1.2,
                render::REFUSED,
                &self.status,
            );
            return;
        }

        let tiles = self.current_tiles().to_vec();
        for (index, tile) in tiles.iter().enumerate() {
            let column = index as f32 % columns;
            let row = (index as f32 / columns).floor();
            let base_x = left + column * (tile_w + gap);
            let base_y = grid_top + row * (tile_h + gap);
            // Cull rather than break: a scrolled grid draws its later rows above the fold, and `break` would stop
            // the first row that left the top of the viewport.
            if base_y + tile_h < viewport_top || base_y > height - 34.0 {
                continue;
            }
            let age = self.time - self.tab_changed_at - index as f32 * 0.035;
            let appear = (age / 0.22).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - appear) * (1.0 - appear);
            let hovered = self.hover_tile == Some(index);
            let selected = index == self.selected;
            let lift = if hovered { 7.0 } else { 0.0 };
            let y = base_y - lift + (1.0 - ease) * 14.0;
            let colour = if hovered || selected {
                render::SURFACE_LIFT
            } else {
                render::SURFACE
            };
            let alpha = 0.25 + 0.75 * ease;
            painter.rect(
                base_x,
                y,
                tile_w,
                tile_h,
                [colour[0], colour[1], colour[2], alpha],
            );
            if selected {
                painter.border(base_x, y, tile_w, tile_h, render::GOLD);
            } else if hovered {
                painter.border(base_x, y, tile_w, tile_h, render::LINE);
            }
            painter.rect(
                base_x,
                y,
                3.0,
                tile_h,
                if tile.code == "OK" {
                    render::OK
                } else {
                    render::REFUSED
                },
            );
            painter.text(
                base_x + 16.0,
                y + 16.0,
                1.6,
                render::INK,
                &tile.label.to_uppercase(),
            );
            painter.text(base_x + 16.0, y + 44.0, 1.2, render::MUTED, &tile.value);
            let code_colour = if tile.code == "OK" {
                render::OK
            } else {
                render::REFUSED
            };
            painter.text(
                base_x + 16.0,
                y + tile_h - 24.0,
                1.2,
                code_colour,
                &tile.code,
            );
            self.tile_rects.push((base_x, y, tile_w, tile_h));
        }

        if self.max_scroll > 0.0 {
            let track = viewport;
            let bar = (track * (viewport / content.max(1.0))).max(28.0);
            let travel = (track - bar).max(0.0);
            let position = viewport_top + travel * (self.scroll / self.max_scroll);
            painter.rect(width - 12.0, viewport_top, 2.0, track, render::LINE);
            painter.rect(width - 13.0, position, 4.0, bar, render::GOLD);
        }

        if let Some(index) = self.screen {
            self.paint_screen(painter, width, height, index);
        }

        if self.rules_open {
            let left = SIDEBAR + 28.0;
            let top = 96.0;
            self.rules.paint(
                painter,
                left,
                top,
                width - left - 28.0,
                height - top - 40.0,
                self.rule_row,
            );
            if self.rule_row < self.rules.rows.len() && self.rule_row >= self.rules.first {
                let y = top + 70.0 + (self.rule_row - self.rules.first) as f32 * crate::rules::ROW;
                painter.border(left + 12.0, y, width - left - 52.0, crate::rules::ROW - 6.0, render::GOLD);
            }
        }
    }

    /// A step's own page over the grid: the forge function it calls, and the code for each one.
    fn paint_screen(&self, painter: &mut Painter, width: f32, height: f32, index: usize) {
        let screen = &self.screens[index];
        let left = SIDEBAR + 28.0;
        let top = 96.0;
        let w = width - left - 28.0;
        let h = height - top - 40.0;
        // The grid stays under the page, dimmed, so the screen reads as a page over it and not a second column.
        painter.rect(
            SIDEBAR + 1.0,
            0.0,
            width - SIDEBAR - 1.0,
            height,
            [0.0, 0.0, 0.0, 0.55],
        );
        painter.rect(left, top, w, h, render::SURFACE);
        painter.border(left, top, w, h, render::LINE);
        painter.rect(left, top, w, 2.0, render::GOLD);

        painter.text(
            left + 18.0,
            top + 16.0,
            2.2,
            render::INK,
            &format!("{:02}  {}", screen.number, screen.name),
        );
        let code = screen.step_code();
        let tone = if code == "OK" {
            render::OK
        } else if code.starts_with("blender") {
            render::MUTED
        } else {
            render::REFUSED
        };
        let wide = crate::font::width(code, 1.4);
        painter.text(left + w - 18.0 - wide, top + 20.0, 1.4, tone, code);
        let under = format!("{}  ·  {}", screen.anchor, screen.summary());
        painter.text(left + 18.0, top + 44.0, 1.1, render::MUTED, &under);
        painter.rect(left + 18.0, top + 64.0, w - 36.0, 1.0, render::LINE);

        if screen.features.is_empty() {
            painter.text(left + 18.0, top + 80.0, 1.2, render::REFUSED, "feature-absent");
        }
        for (row, feature) in screen.features.iter().enumerate() {
            let y = top + 78.0 + row as f32 * 24.0;
            if y > top + h - 46.0 {
                break;
            }
            let active = row == self.feature;
            if active {
                painter.rect(left + 10.0, y - 5.0, w - 20.0, 22.0, render::SURFACE_LIFT);
            }
            painter.text(
                left + 18.0,
                y,
                1.3,
                if active { render::INK } else { render::MUTED },
                &feature.id,
            );
            let anchor = crate::font::width(&feature.anchor, 1.0);
            painter.text(
                left + (w - anchor) / 2.0,
                y + 2.0,
                1.0,
                render::MUTED,
                &feature.anchor,
            );
            let code = crate::font::width(&feature.code, 1.0);
            let tone = if feature.code == "OK" {
                render::OK
            } else {
                render::REFUSED
            };
            painter.text(left + w - 18.0 - code, y + 1.0, 1.0, tone, &feature.code);
        }
        painter.text(
            left + 18.0,
            top + h - 24.0,
            1.0,
            render::MUTED,
            "ENTER CLOSES · UP/DOWN MOVE · ESC CLOSES OR QUITS",
        );
    }

    pub fn hit_tile(&mut self, x: f32, y: f32) {
        let mut found = None;
        for (index, (rx, ry, rw, rh)) in self.tile_rects.iter().enumerate() {
            if x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh {
                found = Some(index);
                break;
            }
        }
        self.hover_tile = found;
        if let Some(index) = found {
            self.selected = index;
        }
    }

    pub fn hit_tab(&mut self, x: f32, y: f32) -> bool {
        if x > SIDEBAR {
            self.hover_tab = None;
            return false;
        }
        let tab_y = 32.0;
        let tab_h = 40.0;
        let index = ((y - tab_y) / tab_h).floor();
        if (0.0..4.0).contains(&index) && (tab_y..tab_y + 4.0 * tab_h).contains(&y) {
            self.hover_tab = Some(index as usize);
            return true;
        }
        self.hover_tab = None;
        false
    }
}
