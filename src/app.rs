//! The bridge window: four content views, a tile grid, the 15-step spine, and the decision page.
//!
//! The layout follows the family Settings baseline: a segmented tab row over the content, a section label with
//! the view's own counts at its right, option tiles that carry a title, their numbers and their own picture, and
//! a footer bar with the artifact digest. No prose on a screen: every value is a number, a name, or a code.

use crate::content::Content;
use crate::render::{self, Painter};
use crate::rules::RuleSet;
use crate::steps::Screen;

pub const SIDEBAR: f32 = 300.0;
pub const ROW: f32 = 22.0;
pub const TILE_H: f32 = 132.0;
/// The segmented tab row: the Settings baseline puts the page tabs over the page, not in a column.
pub const TAB_Y: f32 = 24.0;
pub const TAB_H: f32 = 32.0;
pub const TAB_W: f32 = 128.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Projects,
    Models,
    Materials,
    Clips,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Projects, Tab::Models, Tab::Materials, Tab::Clips];
}

/// One content tile: a label, its numbers, its own picture, and `OK` or a refusal code.
#[derive(Clone)]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub code: String,
    /// Twenty-five cells of the row's identicon, 0..=255.
    pub cells: [u8; 25],
    /// The row's own numbers, scaled by the view before they are drawn.
    pub bars: Vec<f32>,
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
    pub sidebar_tab: usize,
    pub sidebar_indicator: f32,
    pub influence_cap: u8,
    pub steps: Vec<Step>,
    pub content: Content,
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
    pub fn new(discovery: &crate::forge::Discovery) -> Self {
        let content = Content::measure(discovery);
        let tiles = content.tiles();
        let status = discovery.status();
        Self {
            tab: Tab::Projects,
            sidebar_tab: 0,
            sidebar_indicator: 0.0,
            influence_cap: 4,
            steps: crate::guide::steps(),
            content,
            tiles,
            column: 0,
            hover_tab: None,
            hover_tile: None,
            selected: 0,
            status,
            time: 0.0,
            tab_changed_at: 0.0,
            tab_indicator: 0.0,
            current_step: 0,
            tile_rects: Vec::new(),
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
        self.sidebar_tab = 1;
        self.rule_row = 0;
    }

    pub fn close_rules(&mut self) {
        self.rules_open = false;
        self.sidebar_tab = 0;
    }

    pub const SIDEBAR_TABS: [&str; 2] = ["GUIDE", "RULES"];

    pub fn sidebar_tab_rect(index: usize) -> (f32, f32, f32, f32) {
        let w = (SIDEBAR - 32.0 - 8.0) / 2.0;
        (16.0 + index as f32 * (w + 8.0), 72.0, w, 24.0)
    }

    pub fn hit_sidebar_tab(&self, x: f32, y: f32) -> Option<usize> {
        for index in 0..Self::SIDEBAR_TABS.len() {
            let (rx, ry, rw, rh) = Self::sidebar_tab_rect(index);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh {
                return Some(index);
            }
        }
        None
    }

    pub fn select_sidebar_tab(&mut self, index: usize) {
        let target = index.min(Self::SIDEBAR_TABS.len() - 1);
        if target == 1 {
            self.open_rules();
        } else {
            self.sidebar_tab = 0;
            self.close_rules();
        }
    }

    /// The influence cap is four unless a ModelDoc node step is ready, so eight is never offered blind.
    pub fn modeldoc_node_ready(&self) -> bool {
        self.screens
            .iter()
            .any(|screen| screen.number == 13 && screen.state == "OK")
    }

    pub fn toggle_cap(&mut self) {
        if self.influence_cap == 4 {
            if self.modeldoc_node_ready() {
                self.influence_cap = 8;
                self.status = "INFLUENCE CAP 8".to_string();
            } else {
                self.status = "cap-8-needs-modeldoc-node".to_string();
            }
        } else {
            self.influence_cap = 4;
            self.status = "INFLUENCE CAP 4".to_string();
        }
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

    /// Set the decision on the row the keyboard is on and write it into the file. The solve reads that file; the
    /// app never decides a bone on the solve's behalf.
    pub fn mark_rule(&mut self, state: &str) {
        self.status = match self.rules.set(self.rule_row, state) {
            Ok(()) => match self.rules.save() {
                Ok(()) => format!(
                    "{state} SAVED · {} OF {} DECIDED",
                    self.rules.decided(),
                    self.rules.rows.len()
                ),
                Err(code) => code,
            },
            Err(code) => code,
        };
    }

    pub fn save_rules(&mut self) {
        self.status = match self.rules.save() {
            Ok(()) => format!(
                "RULE SET SAVED · {} OF {} DECIDED",
                self.rules.decided(),
                self.rules.rows.len()
            ),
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
        let ease = (delta * 14.0).clamp(0.0, 1.0);
        self.scroll += (self.scroll_target - self.scroll) * ease;
    }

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
        self.scroll = 0.0;
        self.scroll_target = 0.0;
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
                self.status = format!("{} OK", tile.label);
                self.current_step = (self.current_step + 1).min(self.steps.len() - 1);
            }
            Some(tile) => self.status = tile.code,
            None => self.status = "tile-absent".to_string(),
        }
    }

    /// The tab strip's rectangles, shared by the painter and the pointer so a click lands where the button is.
    pub fn tab_rect(index: usize) -> (f32, f32, f32, f32) {
        let left = SIDEBAR + 28.0;
        (left + index as f32 * (TAB_W + 8.0), TAB_Y, TAB_W, TAB_H)
    }

    pub fn paint(&mut self, painter: &mut Painter, width: f32, height: f32) {
        let index = Tab::ALL
            .iter()
            .position(|tab| *tab == self.tab)
            .unwrap_or(0);
        let indicator_target = index as f32 * (TAB_W + 8.0);
        self.tab_indicator += (indicator_target - self.tab_indicator) * 0.25;

        painter.rect(0.0, 0.0, width, height, render::GROUND);
        painter.rect(0.0, 0.0, SIDEBAR, height, render::SURFACE);
        painter.rect(SIDEBAR - 1.0, 0.0, 1.0, height, render::LINE);
        painter.text(24.0, 24.0, 2.2, render::INK, "PORTER");
        painter.text(24.0, 48.0, 1.0, render::MUTED, "T-FORGE-BRIDGE-0001");

        // The tabbed sidebar: a harness-style pair of tabs over the guide and rules surfaces.
        let active_sidebar = if self.rules_open { 1 } else { self.sidebar_tab.min(1) };
        let tab_w = (SIDEBAR - 32.0 - 8.0) / 2.0;
        let sidebar_target = active_sidebar as f32 * (tab_w + 8.0);
        self.sidebar_indicator += (sidebar_target - self.sidebar_indicator) * 0.25;
        for (index, label) in Self::SIDEBAR_TABS.iter().enumerate() {
            let (x, y, w, h) = Self::sidebar_tab_rect(index);
            let active = index == active_sidebar;
            painter.rect(
                x,
                y,
                w,
                h,
                if active { render::SURFACE_LIFT } else { render::GROUND },
            );
            painter.border(x, y, w, h, if active { render::LINE } else { render::GROUND });
            let wide = crate::font::width(label, 1.1);
            painter.text(
                x + (w - wide) / 2.0,
                y + 7.0,
                1.1,
                if active { render::INK } else { render::MUTED },
                label,
            );
        }
        painter.rect(16.0 + self.sidebar_indicator, 96.0, tab_w, 2.0, render::GOLD);

        if !self.rules_open {
        // The guide spine: one row per step, its code at the right, the progress bar above it.
        let spine_y = 122.0;
        painter.text(24.0, spine_y - 18.0, 1.2, render::MUTED, "STEPS");
        let done = self.current_step as f32 / self.steps.len().max(1) as f32;
        painter.rect(20.0, spine_y - 4.0, SIDEBAR - 40.0, 2.0, render::LINE);
        painter.rect(
            20.0,
            spine_y - 4.0,
            (SIDEBAR - 40.0) * done,
            2.0,
            render::GOLD,
        );
        for (row, step) in self.steps.iter().enumerate() {
            let y = spine_y + 12.0 + row as f32 * ROW;
            if y > height - 76.0 {
                break;
            }
            let active = row == self.current_step;
            if active {
                let pulse = 0.5 + 0.5 * (self.time * 2.0).sin();
                painter.rect(
                    16.0,
                    y - 4.0,
                    SIDEBAR - 32.0,
                    ROW - 2.0,
                    render::SURFACE_LIFT,
                );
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
        // The bottom of the sidebar carries the two facts the porter runs by, as the baseline's footer does.
        } else {
            painter.text(24.0, 104.0, 1.2, render::MUTED, "SOLVE");
            let decided = self.rules.decided();
            let total = self.rules.rows.len();
            painter.text(24.0, 122.0, 1.4, render::INK, &format!("{} / {} DECIDED", decided, total));
            painter.text(24.0, 144.0, 1.0, render::GOLD, &self.rules.solve);
            if self.rules.rows.is_empty() {
                painter.text(24.0, 168.0, 1.1, render::REFUSED, &self.rules.code);
            }
            for (row, entry) in self.rules.rows.iter().enumerate().take(15) {
                let y = 170.0 + row as f32 * ROW;
                if y > height - 86.0 {
                    break;
                }
                let state = entry
                    .decided
                    .clone()
                    .unwrap_or_else(|| self.rules.offered(entry));
                let active = row == self.rule_row && self.rules_open;
                if active {
                    painter.rect(16.0, y - 4.0, SIDEBAR - 32.0, ROW - 2.0, render::SURFACE_LIFT);
                }
                painter.text(24.0, y, 1.15, if active { render::INK } else { render::MUTED }, &clip(&entry.bone, 18));
                let tone = if state == "MAPPED" {
                    render::OK
                } else if state == "IGNORED" {
                    render::MUTED
                } else {
                    render::GOLD
                };
                let wide = crate::font::width(&state, 0.95);
                painter.text(SIDEBAR - 22.0 - wide, y + 1.0, 0.95, tone, &state);
            }
        }
        painter.rect(20.0, height - 66.0, SIDEBAR - 40.0, 1.0, render::LINE);
        painter.text(24.0, height - 56.0, 1.0, render::GOLD, "MAPPED");
        let cap = format!("INFLUENCE CAP {} · C", self.influence_cap);
        painter.text(
            24.0,
            height - 40.0,
            1.0,
            if self.influence_cap == 8 { render::OK } else { render::MUTED },
            &cap,
        );
        painter.text(
            24.0,
            height - 24.0,
            0.9,
            render::MUTED,
            if self.modeldoc_node_ready() {
                "MODELDOC NODE READY"
            } else {
                "MODELDOC NODE REQUIRED FOR 8"
            },
        );

        // The segmented tab row, with the moving underline from the baseline's own tab control.
        let left = SIDEBAR + 28.0;
        painter.rect(left, TAB_Y + self.tab_indicator, TAB_W, 2.0, render::GOLD);
        for (at, tab) in Tab::ALL.iter().enumerate() {
            let (x, y, w, h) = Self::tab_rect(at);
            let active = *tab == self.tab;
            let hovered = self.hover_tab == Some(at);
            painter.rect(
                x,
                y,
                w,
                h,
                if active {
                    render::SURFACE_LIFT
                } else if hovered {
                    render::SURFACE
                } else {
                    render::GROUND
                },
            );
            painter.border(
                x,
                y,
                w,
                h,
                if active { render::LINE } else { render::GROUND },
            );
            let label = format!("{} {}", tab_name(at), self.tiles[at].len());
            let wide = crate::font::width(&label, 1.2);
            painter.text(
                x + (w - wide) / 2.0,
                y + 11.0,
                1.2,
                if active { render::INK } else { render::MUTED },
                &label,
            );
        }
        let badge = format!(
            "MAPPED · INFLUENCE {} · {}",
            self.influence_cap, self.steps[self.current_step].name
        );
        let wide = crate::font::width(&badge, 1.0);
        painter.text(width - 28.0 - wide, TAB_Y + 11.0, 1.0, render::GOLD, &badge);

        // The section label, with this view's own counts at its right.
        let section_y = TAB_Y + TAB_H + 20.0;
        painter.text(left, section_y, 1.6, render::INK, tab_name(index));
        let counts = format!(
            "{} ROWS · {} · {}",
            self.content.rows(index),
            self.content.view_code(index),
            self.status
        );
        let wide = crate::font::width(&counts, 1.0);
        painter.text(
            width - 28.0 - wide,
            section_y + 2.0,
            1.0,
            render::MUTED,
            &counts,
        );
        let anchor_line = if index == 2 {
            let dropped = crate::guide::value()
                .get("render_paths")
                .and_then(|paths| paths.get("dropped_names"))
                .and_then(|value| value.as_u64())
                .unwrap_or(0);
            format!(
                "{} · PBR CSDK13 DROPPED {} · CSDK12 CARRY",
                self.steps[self.current_step].anchor, dropped
            )
        } else {
            self.steps[self.current_step].anchor.to_string()
        };
        painter.text(
            left,
            section_y + 18.0,
            1.0,
            render::MUTED,
            &clip(&anchor_line, 110),
        );
        painter.rect(
            left,
            section_y + 32.0,
            width - left - 28.0,
            1.0,
            render::LINE,
        );

        let gap = 16.0;
        let columns = 3.0;
        let tile_w = ((width - left - 28.0) - gap * (columns - 1.0)) / columns;
        let count = self.current_tiles().len();
        self.tile_rects.clear();

        let viewport_top = section_y + 44.0;
        let viewport = ((height - 56.0) - viewport_top).max(0.0);
        let rows = (count as f32 / columns).ceil();
        let content = (rows * (TILE_H + gap) - gap).max(0.0);
        self.max_scroll = (content - viewport).max(0.0);
        if self.scroll_target > self.max_scroll {
            self.scroll_target = self.max_scroll;
        }
        if self.scroll > self.max_scroll {
            self.scroll = self.max_scroll;
        }
        let grid_top = viewport_top - self.scroll;

        if count == 0 {
            painter.rect(left, grid_top, width - left - 28.0, TILE_H, render::SURFACE);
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
                self.content.view_code(index),
            );
            return;
        }

        let tiles = self.current_tiles().to_vec();
        let largest = self
            .tiles
            .get(index)
            .map(|rows| {
                rows.iter()
                    .flat_map(|tile| tile.bars.iter().copied())
                    .fold(0.0f32, f32::max)
            })
            .unwrap_or(0.0)
            .max(1.0);
        for (at, tile) in tiles.iter().enumerate() {
            let column = at as f32 % columns;
            let row = (at as f32 / columns).floor();
            let base_x = left + column * (tile_w + gap);
            let base_y = grid_top + row * (TILE_H + gap);
            if base_y + TILE_H < viewport_top || base_y > height - 56.0 {
                continue;
            }
            let age = self.time - self.tab_changed_at - at as f32 * 0.035;
            let appear = (age / 0.22).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - appear) * (1.0 - appear);
            let hovered = self.hover_tile == Some(at);
            let selected = at == self.selected;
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
                TILE_H,
                [colour[0], colour[1], colour[2], alpha],
            );
            if selected {
                painter.border(base_x, y, tile_w, TILE_H, render::GOLD);
            } else if hovered {
                painter.border(base_x, y, tile_w, TILE_H, render::LINE);
            }
            painter.rect(
                base_x,
                y,
                3.0,
                TILE_H,
                if tile.code == "OK" {
                    render::OK
                } else {
                    render::REFUSED
                },
            );
            painter.text(
                base_x + 16.0,
                y + 14.0,
                1.5,
                render::INK,
                &clip(&tile.label, 22),
            );
            painter.text(
                base_x + 16.0,
                y + 38.0,
                1.0,
                render::MUTED,
                &clip(&tile.value, 30),
            );

            // The picture: the row's identicon, five cells by five, ten pixels each.
            let plate_x = base_x + tile_w - 16.0 - 50.0;
            let plate_y = y + 12.0;
            painter.rect(plate_x - 4.0, plate_y - 4.0, 58.0, 58.0, render::GROUND);
            for (cell, value) in tile.cells.iter().enumerate() {
                let cx = plate_x + (cell % 5) as f32 * 10.0;
                let cy = plate_y + (cell / 5) as f32 * 10.0;
                let tone = 0.25 + 0.75 * (*value as f32 / 255.0);
                painter.rect(
                    cx,
                    cy,
                    9.0,
                    9.0,
                    [
                        render::GOLD[0] * tone,
                        render::GOLD[1] * tone,
                        render::GOLD[2] * tone,
                        1.0,
                    ],
                );
            }
            // The bars: the row's own numbers, scaled against the largest in this view.
            for (bar, reading) in tile.bars.iter().take(4).enumerate() {
                let value = (reading / largest).clamp(0.0, 1.0);
                let bx = base_x + 16.0 + bar as f32 * 22.0;
                painter.rect(bx, y + TILE_H - 40.0, 16.0, 1.0, render::LINE);
                painter.rect(
                    bx,
                    y + TILE_H - 12.0 - 26.0 * value,
                    16.0,
                    26.0 * value,
                    render::LINE,
                );
            }
            let code_colour = if tile.code == "OK" {
                render::OK
            } else {
                render::REFUSED
            };
            let wide = crate::font::width(&tile.code, 1.0);
            painter.text(
                base_x + tile_w - 16.0 - wide,
                y + TILE_H - 26.0,
                1.0,
                code_colour,
                &tile.code,
            );
            self.tile_rects.push((base_x, y, tile_w, TILE_H));
        }

        if self.max_scroll > 0.0 {
            let track = viewport;
            let bar = (track * (viewport / content.max(1.0))).max(28.0);
            let travel = (track - bar).max(0.0);
            let position = viewport_top + travel * (self.scroll / self.max_scroll);
            painter.rect(width - 12.0, viewport_top, 2.0, track, render::LINE);
            painter.rect(width - 13.0, position, 4.0, bar, render::GOLD);
        }

        // The footer bar: the artifact this window was measured from, and its digest.
        painter.rect(
            SIDEBAR + 1.0,
            height - 26.0,
            width - SIDEBAR - 1.0,
            1.0,
            render::LINE,
        );
        painter.text(
            left,
            height - 18.0,
            0.9,
            render::MUTED,
            &clip(&self.content.source, 84),
        );
        let digest = clipped(&self.content.digest, 30);
        let wide = crate::font::width(&digest, 0.9);
        painter.text(
            width - 28.0 - wide,
            height - 18.0,
            0.9,
            render::GOLD,
            &digest,
        );

        if let Some(at) = self.screen {
            self.paint_screen(painter, width, height, at);
        }

        if self.rules_open {
            let left = SIDEBAR + 28.0;
            let top = 88.0;
            self.rules.paint(
                painter,
                left,
                top,
                width - left - 28.0,
                height - top - 34.0,
                self.rule_row,
            );
            if self.rule_row < self.rules.rows.len() && self.rule_row >= self.rules.first {
                let y = top + 84.0 + (self.rule_row - self.rules.first) as f32 * crate::rules::ROW;
                painter.border(
                    left + 12.0,
                    y,
                    width - left - 52.0,
                    crate::rules::ROW - 6.0,
                    render::GOLD,
                );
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
            painter.text(
                left + 18.0,
                top + 80.0,
                1.2,
                render::REFUSED,
                "feature-absent",
            );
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
        for index in 0..Tab::ALL.len() {
            let (rx, ry, rw, rh) = Self::tab_rect(index);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh {
                self.hover_tab = Some(index);
                return true;
            }
        }
        self.hover_tab = None;
        false
    }
}

pub fn tab_name(index: usize) -> &'static str {
    match index {
        0 => "PROJECTS",
        1 => "MODELS",
        2 => "MATERIALS",
        3 => "CLIPS",
        _ => "VIEW",
    }
}

/// A short cut of a long line, so a label stays one line.
fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{cut}…")
}

/// A digest shortened from the left, so a reader still sees it ends the same way.
fn clipped(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let tail: String = text
        .chars()
        .skip(text.chars().count() - (limit - 1))
        .collect();
    format!("…{tail}")
}
