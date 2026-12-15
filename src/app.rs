//! The bridge window: family surfaces, content views, step spine, rules page and real addon controls.
use std::sync::mpsc::{self, Receiver, Sender};

use crate::actions::{self, Action};
use crate::addon::AddonUi;
use crate::content::Content;
use crate::family::{self, Material, Motion};
use crate::render::{self, Painter};
use crate::rules::RuleSet;
use crate::steps::Screen;

pub const SIDEBAR: f32 = 300.0;
pub const ADDON_W: f32 = 340.0;
pub const ROW: f32 = 22.0;
pub const TILE_H: f32 = 132.0;
pub const BAR_H: f32 = 48.0;
pub const TAB_Y: f32 = 60.0;
pub const TAB_H: f32 = 30.0;
pub const TAB_W: f32 = 128.0;
pub const ACTION_Y: f32 = 98.0;
pub const ACTION_H: f32 = 30.0;
pub const SECTION_Y: f32 = 138.0;
pub const FOOT: f32 = 26.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab { Projects, Models, Materials, Clips }
impl Tab { pub const ALL: [Tab; 4] = [Tab::Projects, Tab::Models, Tab::Materials, Tab::Clips]; }

#[derive(Clone)]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub code: String,
    pub cells: [u8; 25],
    pub bars: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepState { Ready, NeedsBlender, Refused(&'static str) }
impl StepState {
    pub fn code(self) -> &'static str {
        match self { StepState::Ready => "OK", StepState::NeedsBlender => "blender-run-required", StepState::Refused(code) => code }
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
    pub screen: Option<usize>,
    pub feature: usize,
    pub screens: Vec<Screen>,
    pub rules: RuleSet,
    pub rules_open: bool,
    pub rule_row: usize,
    pub addon: AddonUi,
    pub addon_scroll: f32,
    pub addon_max_scroll: f32,
    pub addon_content_h: f32,
    pub addon_rects: Vec<(f32, f32, f32, f32, String, String)>,
    pub addon_hover: Option<usize>,
    pub action_rects: Vec<(f32, f32, f32, f32, Action)>,
    pub hover_action: Option<usize>,
    tx: Sender<String>,
    rx: Receiver<String>,
}

impl App {
    pub fn new(discovery: &crate::forge::Discovery) -> Self {
        let content = Content::measure(discovery);
        let tiles = content.tiles();
        let status = discovery.status();
        let addon = crate::addon::load();
        let (tx, rx) = mpsc::channel();
        let _ = family::write_register_report("reports/family-registers.json");
        Self {
            tab: Tab::Projects, sidebar_tab: 0, sidebar_indicator: 0.0, influence_cap: 4,
            steps: crate::guide::steps(), content, tiles, column: 0, hover_tab: None, hover_tile: None,
            selected: 0, status, time: 0.0, tab_changed_at: 0.0, tab_indicator: 0.0, current_step: 0,
            tile_rects: Vec::new(), scroll: 0.0, scroll_target: 0.0, max_scroll: 0.0,
            screen: None, feature: 0, screens: crate::steps::screens(), rules: RuleSet::load(),
            rules_open: false, rule_row: 0, addon, addon_scroll: 0.0, addon_max_scroll: 0.0,
            addon_content_h: 0.0, addon_rects: Vec::new(), addon_hover: None,
            action_rects: Vec::new(), hover_action: None, tx, rx,
        }
    }

    pub fn main_left() -> f32 { SIDEBAR + 28.0 }
    pub fn main_right(width: f32) -> f32 { (width - ADDON_W - 12.0).max(Self::main_left() + 240.0) }

    pub fn actions() -> Vec<Action> {
        vec![Action::RunSteps, Action::RunBlender, Action::RunCsdk13, Action::OpenMaterial, Action::OpenModelDoc]
    }

    pub fn dispatch(&mut self, action: Action) {
        let label = action.label();
        self.status = format!("STARTING {label}");
        actions::start(action, self.tx.clone());
    }

    pub fn click_action(&mut self, x: f32, y: f32) -> bool {
        let found = self.action_rects.iter().find(|(rx, ry, rw, rh, _)| x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh).map(|(_, _, _, _, action)| action.clone());
        let Some(action) = found else { return false; };
        if matches!(action, Action::OpenModelDoc) && !self.modeldoc_node_ready() {
            self.status = "refused: modeldoc-blender-required".to_string();
            actions::note("OPEN MODELDOC", "refused: modeldoc-blender-required");
            return true;
        }
        self.dispatch(action);
        true
    }

    pub fn click_addon(&mut self, x: f32, y: f32) -> bool {
        let found = self.addon_rects.iter().find(|(rx, ry, rw, rh, _, _)| x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh).cloned();
        let Some((_, _, _, _, operator, label)) = found else { return false; };
        self.dispatch(Action::AddonOperator(operator, label));
        true
    }

    pub fn hover_addon(&mut self, x: f32, y: f32) {
        self.addon_hover = self.addon_rects.iter().position(|(rx, ry, rw, rh, _, _)| x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh);
        self.hover_action = self.action_rects.iter().position(|(rx, ry, rw, rh, _)| x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh);
    }

    pub fn scroll_addon(&mut self, delta: f32) {
        self.addon_scroll = (self.addon_scroll + delta).clamp(0.0, self.addon_max_scroll);
    }

    pub fn open_rules(&mut self) {
        self.rules = RuleSet::load(); self.rules_open = true; self.sidebar_tab = 1; self.rule_row = 0;
    }
    pub fn close_rules(&mut self) { self.rules_open = false; self.sidebar_tab = 0; }
    pub const SIDEBAR_TABS: [&'static str; 2] = ["GUIDE", "RULES"];

    pub fn sidebar_tab_rect(index: usize) -> (f32, f32, f32, f32) {
        let w = (SIDEBAR - 32.0 - 8.0) / 2.0;
        (16.0 + index as f32 * (w + 8.0), 60.0, w, 26.0)
    }

    pub fn hit_sidebar_tab(&self, x: f32, y: f32) -> Option<usize> {
        for index in 0..Self::SIDEBAR_TABS.len() {
            let (rx, ry, rw, rh) = Self::sidebar_tab_rect(index);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh { return Some(index); }
        }
        None
    }

    pub fn select_sidebar_tab(&mut self, index: usize) {
        let target = index.min(Self::SIDEBAR_TABS.len() - 1);
        if target == 1 { self.open_rules(); } else { self.sidebar_tab = 0; self.close_rules(); }
    }

    pub fn modeldoc_node_ready(&self) -> bool {
        self.screens.iter().any(|screen| screen.number == 13 && screen.state == "OK")
    }

    pub fn toggle_cap(&mut self) {
        if self.influence_cap == 4 {
            if self.modeldoc_node_ready() { self.influence_cap = 8; self.status = "INFLUENCE CAP 8".to_string(); }
            else { self.status = "cap-8-needs-modeldoc-node".to_string(); }
        } else {
            self.influence_cap = 4; self.status = "INFLUENCE CAP 4".to_string();
        }
    }

    pub fn move_rule(&mut self, step: i32) {
        let count = self.rules.rows.len() as i32;
        if count == 0 { return; }
        self.rule_row = (self.rule_row as i32 + step).rem_euclid(count) as usize;
    }

    pub fn move_rule_page(&mut self, pages: i32) {
        self.move_rule(pages * crate::rules::VISIBLE as i32);
    }

    pub fn mark_rule(&mut self, state: &str) {
        self.status = match self.rules.set(self.rule_row, state) {
            Ok(()) => match self.rules.save() {
                Ok(()) => format!("{state} SAVED · {} OF {} DECIDED", self.rules.decided(), self.rules.rows.len()),
                Err(code) => code,
            },
            Err(code) => code,
        };
    }

    pub fn save_rules(&mut self) {
        self.status = match self.rules.save() {
            Ok(()) => format!("RULE SET SAVED · {} OF {} DECIDED", self.rules.decided(), self.rules.rows.len()),
            Err(code) => code,
        };
    }

    pub fn click_rules(&mut self, x: f32, y: f32) -> bool {
        match self.rules.hit(x, y) {
            Some((row, state)) => { self.rule_row = row; self.mark_rule(state); true }
            None => false,
        }
    }

    pub fn hover_rules(&mut self, x: f32, y: f32) { self.rules.hover = self.rules.hit(x, y); }

    pub fn open_screen(&mut self) {
        self.screen = Some(self.current_step.min(self.screens.len().saturating_sub(1)));
        self.feature = 0;
    }
    pub fn close_screen(&mut self) { self.screen = None; }

    pub fn move_feature(&mut self, step: i32) {
        let Some(index) = self.screen else { return };
        let count = self.screens[index].features.len() as i32;
        if count == 0 { return; }
        self.feature = (self.feature as i32 + step).rem_euclid(count) as usize;
    }

    pub fn advance(&mut self, delta: f32) {
        self.time += delta;
        let ease = (delta * 14.0).clamp(0.0, 1.0);
        self.scroll += (self.scroll_target - self.scroll) * ease;
        while let Ok(line) = self.rx.try_recv() {
            self.status = clip(&line, 110);
        }
    }

    pub fn scroll_by(&mut self, delta: f32) {
        self.scroll_target = (self.scroll_target + delta).max(0.0);
    }

    pub fn current_tiles(&self) -> &[Tile] {
        match self.tab {
            Tab::Projects => &self.tiles[0], Tab::Models => &self.tiles[1],
            Tab::Materials => &self.tiles[2], Tab::Clips => &self.tiles[3],
        }
    }

    pub fn next_tab(&mut self, step: i32) {
        let index = Tab::ALL.iter().position(|tab| *tab == self.tab).unwrap_or(0) as i32;
        let next = (index + step).rem_euclid(Tab::ALL.len() as i32) as usize;
        self.tab = Tab::ALL[next];
        self.selected = 0; self.column = 0; self.scroll = 0.0; self.scroll_target = 0.0;
        self.tab_changed_at = self.time;
    }

    pub fn move_selection(&mut self, step: i32) {
        let count = self.current_tiles().len() as i32;
        if count == 0 { return; }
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

    pub fn tab_rect(index: usize) -> (f32, f32, f32, f32) {
        let left = Self::main_left();
        (left + index as f32 * (TAB_W + 8.0), TAB_Y, TAB_W, TAB_H)
    }

    pub fn paint(&mut self, painter: &mut Painter, width: f32, height: f32) {
        let index = Tab::ALL.iter().position(|tab| *tab == self.tab).unwrap_or(0);
        let indicator_target = index as f32 * (TAB_W + 8.0);
        self.tab_indicator += (indicator_target - self.tab_indicator) * 0.25;

        painter.rect(0.0, 0.0, width, height, render::ground());
        family::surface(painter, 4.0, 4.0, width - 8.0, BAR_H, Material::Paper, false, false, 1.0);
        painter.text(24.0, 18.0, 2.2, render::ink(), "PORTER");
        painter.text(132.0, 24.0, 1.0, render::muted(), "T-FORGE-BRIDGE-0001 · DEADLOCK MODEL FORGE BRIDGE");
        let top_badge = format!("{} · INFLUENCE CAP {} · {}", self.status, self.influence_cap, self.steps[self.current_step].name);
        let top_wide = crate::font::width(&top_badge, 0.9);
        painter.text(width - 26.0 - top_wide, 24.0, 0.9, render::gold(), &clip(&top_badge, 70));
        family::sheen(painter, 8.0, 4.0, width - 16.0, BAR_H, self.time, 1.0);

        family::surface(painter, 6.0, 56.0, SIDEBAR - 12.0, height - 62.0, Material::Glass, false, false, 0.98);
        let active_sidebar = if self.rules_open { 1 } else { self.sidebar_tab.min(1) };
        let tab_w = (SIDEBAR - 32.0 - 8.0) / 2.0;
        let sidebar_target = active_sidebar as f32 * (tab_w + 8.0);
        self.sidebar_indicator += (sidebar_target - self.sidebar_indicator) * 0.25;
        let pop = family::sample(Motion::Pop, self.time * 1000.0, false);
        for (at, label) in Self::SIDEBAR_TABS.iter().enumerate() {
            let (x, y, w, h) = Self::sidebar_tab_rect(at);
            let active = at == active_sidebar;
            let shift = if active { pop.dy * 0.4 } else { 0.0 };
            family::surface(painter, x, y + shift, w, h, if active { Material::Card } else { Material::Glass }, active, false, if active { pop.alpha.max(0.65) } else { 1.0 });
            let wide = crate::font::width(label, 1.1);
            painter.text(x + (w - wide) / 2.0, y + shift + 8.0, 1.1, if active { render::ink() } else { render::muted() }, label);
        }
        painter.rect(16.0 + self.sidebar_indicator, 88.0, tab_w, 2.0, render::gold());

        if !self.rules_open {
            let spine_y = 112.0;
            painter.text(24.0, spine_y - 18.0, 1.2, render::muted(), "STEPS");
            let done = self.current_step as f32 / self.steps.len().max(1) as f32;
            family::surface(painter, 16.0, spine_y - 8.0, SIDEBAR - 32.0, 10.0, Material::Tint, false, false, 1.0);
            painter.rect(22.0, spine_y - 4.0, SIDEBAR - 44.0, 2.0, render::line());
            painter.rect(22.0, spine_y - 4.0, (SIDEBAR - 44.0) * done, 2.0, render::gold());
            for (row, step) in self.steps.iter().enumerate() {
                let y = spine_y + 10.0 + row as f32 * ROW;
                if y > height - 76.0 { break; }
                let active = row == self.current_step;
                if active {
                    let pulse = 0.5 + 0.5 * (self.time * 2.0).sin();
                    family::surface(painter, 16.0, y - 4.0, SIDEBAR - 32.0, ROW - 2.0, Material::Tint, true, false, 0.45 + 0.55 * pulse);
                }
                let colour = if active { render::ink() } else { render::muted() };
                painter.text(24.0, y, 1.3, colour, &format!("{:02}", step.number));
                painter.text(48.0, y, 1.3, colour, step.name);
                let code = step.state.code();
                let wide = crate::font::width(code, 0.95);
                let tone = match step.state {
                    StepState::Ready => render::ok(), StepState::NeedsBlender => render::muted(),
                    StepState::Refused(_) => render::refused(),
                };
                if (SIDEBAR - 24.0 - wide) > 48.0 + crate::font::width(step.name, 1.3) + 6.0 {
                    painter.text(SIDEBAR - 24.0 - wide, y + 1.0, 0.95, tone, code);
                }
            }
        } else {
            painter.text(24.0, 104.0, 1.2, render::muted(), "SOLVE");
            let decided = self.rules.decided();
            let total = self.rules.rows.len();
            painter.text(24.0, 122.0, 1.4, render::ink(), &format!("{} / {} DECIDED", decided, total));
            painter.text(24.0, 144.0, 1.0, render::gold(), &self.rules.solve);
            if self.rules.rows.is_empty() { painter.text(24.0, 168.0, 1.1, render::refused(), &self.rules.code); }
            for (row, entry) in self.rules.rows.iter().enumerate().take(15) {
                let y = 170.0 + row as f32 * ROW;
                if y > height - 86.0 { break; }
                let state = entry.decided.clone().unwrap_or_else(|| self.rules.offered(entry));
                let active = row == self.rule_row && self.rules_open;
                if active { family::surface(painter, 16.0, y - 4.0, SIDEBAR - 32.0, ROW - 2.0, Material::Tint, true, false, 0.9); }
                painter.text(24.0, y, 1.15, if active { render::ink() } else { render::muted() }, &clip(&entry.bone, 18));
                let tone = if state == "MAPPED" { render::ok() } else if state == "IGNORED" { render::muted() } else { render::gold() };
                let wide = crate::font::width(&state, 0.95);
                painter.text(SIDEBAR - 22.0 - wide, y + 1.0, 0.95, tone, &state);
            }
        }
        painter.rect(20.0, height - 66.0, SIDEBAR - 40.0, 1.0, render::line());
        painter.text(24.0, height - 54.0, 1.0, render::gold(), "MAPPED");
        let cap = format!("INFLUENCE CAP {} · C", self.influence_cap);
        painter.text(24.0, height - 38.0, 1.0, if self.influence_cap == 8 { render::ok() } else { render::muted() }, &cap);
        painter.text(24.0, height - 22.0, 0.9, render::muted(), if self.modeldoc_node_ready() { "MODELDOC NODE READY" } else { "MODELDOC NODE REQUIRED FOR 8" });

        let left = Self::main_left();
        let right = Self::main_right(width);
        let main_w = right - left;
        let tab_age = (self.time - self.tab_changed_at) * 1000.0;
        let fold = family::sample(Motion::Fold, tab_age, false);
        painter.rect(left + self.tab_indicator, TAB_Y + TAB_H + 2.0, TAB_W, 2.0, render::gold());
        for (at, tab) in Tab::ALL.iter().enumerate() {
            let (x, y, w, h) = Self::tab_rect(at);
            let active = *tab == self.tab;
            let hovered = self.hover_tab == Some(at);
            let shift = if active { fold.dy } else { 0.0 };
            family::surface(painter, x, y + shift, w, h, if active { Material::Card } else { Material::Glass }, active, hovered, if active { fold.alpha.max(0.7) } else { 1.0 });
            let label = format!("{} {}", tab_name(at), self.tiles[at].len());
            let wide = crate::font::width(&label, 1.1);
            painter.text(x + (w - wide) / 2.0, y + shift + 9.0, 1.1, if active { render::ink() } else { render::muted() }, &label);
        }
        let snap = family::sample(Motion::Snap, self.time * 1000.0, false);
        let actions = Self::actions();
        let gap = 8.0;
        let aw = ((main_w - gap * (actions.len() as f32 - 1.0)) / actions.len() as f32).max(40.0);
        self.action_rects.clear();
        for (at, action) in actions.into_iter().enumerate() {
            let ax = left + at as f32 * (aw + gap);
            let ay = ACTION_Y + snap.dy;
            let hovered = self.hover_action == Some(at);
            let allowed = !matches!(action, Action::OpenModelDoc) || self.modeldoc_node_ready();
            let material = match action {
                Action::OpenMaterial | Action::OpenModelDoc => Material::Accent,
                Action::RunCsdk13 => Material::Card,
                _ => Material::Paper,
            };
            family::surface(painter, ax, ay, aw, ACTION_H, material, matches!(action, Action::OpenMaterial) && hovered, hovered, if allowed { (0.6 + 0.4 * snap.alpha).min(1.0) } else { 0.78 });
            let label = clip(&action.label(), 24);
            let wide = crate::font::width(&label, 0.95);
            painter.text(ax + ((aw - wide) / 2.0).max(4.0), ay + 10.0, 0.95, if allowed { render::ink() } else { render::muted() }, &label);
            self.action_rects.push((ax, ay, aw, ACTION_H, action));
        }

        let section_y = SECTION_Y;
        painter.text(left, section_y, 1.6, render::ink(), tab_name(index));
        let counts = format!("{} ROWS · {} · {}", self.content.rows(index), self.content.view_code(index), clip(&self.status, 42));
        let wide = crate::font::width(&counts, 0.95);
        painter.text(right - wide, section_y + 2.0, 0.95, render::muted(), &counts);
        let anchor_line = if index == 2 {
            let dropped = crate::guide::value().get("render_paths").and_then(|paths| paths.get("dropped_names")).and_then(|value| value.as_u64()).unwrap_or(0);
            format!("{} · PBR CSDK13 DROPPED {} · CSDK12 CARRY", self.steps[self.current_step].anchor, dropped)
        } else {
            self.steps[self.current_step].anchor.to_string()
        };
        painter.text(left, section_y + 18.0, 0.95, render::muted(), &clip(&anchor_line, 80));
        painter.rect(left, section_y + 32.0, main_w, 1.0, render::line());

        let gap = 16.0;
        let columns = 2.0;
        let tile_w = ((main_w - gap) / columns).max(120.0);
        let count = self.current_tiles().len();
        self.tile_rects.clear();
        let viewport_top = section_y + 44.0;
        let viewport = ((height - 56.0) - viewport_top).max(0.0);
        let rows = (count as f32 / columns).ceil();
        let content_h = (rows * (TILE_H + gap) - gap).max(0.0);
        self.max_scroll = (content_h - viewport).max(0.0);
        if self.scroll_target > self.max_scroll { self.scroll_target = self.max_scroll; }
        if self.scroll > self.max_scroll { self.scroll = self.max_scroll; }
        let grid_top = viewport_top - self.scroll;
        if count == 0 {
            family::surface(painter, left, grid_top, main_w, TILE_H, Material::Glass, false, false, 1.0);
            painter.text(left + 18.0, grid_top + 20.0, 1.6, render::muted(), "TILE-ABSENT");
            painter.text(left + 18.0, grid_top + 46.0, 1.2, render::refused(), self.content.view_code(index));
        } else {
            let tiles = self.current_tiles().to_vec();
            let largest = self.tiles.get(index).map(|list| list.iter().flat_map(|tile| tile.bars.iter().copied()).fold(0.0f32, f32::max)).unwrap_or(0.0).max(1.0);
            let pop = family::sample(Motion::Pop, (self.time - self.tab_changed_at) * 1000.0, false);
            for (at, tile) in tiles.iter().enumerate() {
                let column = at as f32 % columns;
                let row = (at as f32 / columns).floor();
                let base_x = left + column * (tile_w + gap);
                let base_y = grid_top + row * (TILE_H + gap);
                if base_y + TILE_H < viewport_top || base_y > height - 56.0 { continue; }
                let age = (self.time - self.tab_changed_at) - at as f32 * 0.035;
                let reveal = family::sample(Motion::Reveal, (age * 1000.0).max(0.0), false);
                let hovered = self.hover_tile == Some(at);
                let selected = at == self.selected;
                let lift = if hovered { 7.0 } else { 0.0 };
                let sel_dy = if selected { pop.dy * 0.3 } else { 0.0 };
                let y = base_y - lift + sel_dy + (1.0 - reveal.alpha) * 10.0;
                let alpha = 0.25 + 0.75 * reveal.alpha;
                family::surface(painter, base_x, y, tile_w, TILE_H, if selected { Material::Paper } else { Material::Card }, selected, hovered, alpha);
                painter.rect(base_x + 10.0, y + 10.0, 2.0, TILE_H - 20.0, if tile.code == "OK" { render::ok() } else { render::refused() });
                painter.text(base_x + 20.0, y + 14.0, 1.5, render::ink(), &clip(&tile.label, 24));
                painter.text(base_x + 20.0, y + 38.0, 1.0, render::muted(), &clip(&tile.value, 32));
                let plate_x = base_x + tile_w - 16.0 - 50.0;
                let plate_y = y + 12.0;
                painter.rect(plate_x - 4.0, plate_y - 4.0, 58.0, 58.0, render::ground());
                for (cell, value) in tile.cells.iter().enumerate() {
                    let cx = plate_x + (cell % 5) as f32 * 10.0;
                    let cy = plate_y + (cell / 5) as f32 * 10.0;
                    let tone = 0.25 + 0.75 * (*value as f32 / 255.0);
                    painter.rect(cx, cy, 9.0, 9.0, [render::gold()[0] * tone, render::gold()[1] * tone, render::gold()[2] * tone, 1.0]);
                }
                for (bar, reading) in tile.bars.iter().take(4).enumerate() {
                    let value = (reading / largest).clamp(0.0, 1.0);
                    let bx = base_x + 20.0 + bar as f32 * 22.0;
                    painter.rect(bx, y + TILE_H - 40.0, 16.0, 1.0, render::line());
                    painter.rect(bx, y + TILE_H - 12.0 - 26.0 * value, 16.0, 26.0 * value, render::line());
                }
                let code_colour = if tile.code == "OK" { render::ok() } else { render::refused() };
                let code_wide = crate::font::width(&tile.code, 1.0);
                painter.text(base_x + tile_w - 16.0 - code_wide, y + TILE_H - 26.0, 1.0, code_colour, &tile.code);
                if selected { family::sheen(painter, base_x + 12.0, y + 6.0, tile_w - 24.0, 26.0, self.time, 1.0); }
                self.tile_rects.push((base_x, y, tile_w, TILE_H));
            }
        }

        if self.max_scroll > 0.0 {
            let track = viewport;
            let bar = (track * (viewport / content_h.max(1.0))).max(28.0);
            let travel = (track - bar).max(0.0);
            let position = viewport_top + travel * (self.scroll / self.max_scroll);
            painter.rect(right - 4.0, viewport_top, 2.0, track, render::line());
            painter.rect(right - 5.0, position, 4.0, bar, render::gold());
        }
        painter.text(left, height - 46.0, 0.95, render::gold(), &clip(&format!("ACTION · {}", self.status), 86));
        family::surface(painter, 4.0, height - FOOT - 4.0, width - 8.0, FOOT, Material::Glass, false, false, 1.0);
        painter.text(left, height - 18.0, 0.9, render::muted(), &clip(&self.content.source, 70));
        let digest = clipped(&self.content.digest, 28);
        let wide = crate::font::width(&digest, 0.9);
        painter.text(width - 24.0 - wide, height - 18.0, 0.9, render::gold(), &digest);

        self.paint_addon(painter, width, height);
        if let Some(at) = self.screen { self.paint_screen(painter, width, height, at); }
        if self.rules_open {
            let top = 56.0;
            self.rules.paint(painter, left, top, main_w, height - top - 40.0, self.rule_row);
            if self.rule_row < self.rules.rows.len() && self.rule_row >= self.rules.first {
                let y = top + 84.0 + (self.rule_row - self.rules.first) as f32 * crate::rules::ROW;
                painter.border(left + 12.0, y, main_w - 24.0, crate::rules::ROW - 6.0, render::gold());
            }
        }
        family::window_frame(painter, width, height);
    }

    fn paint_addon(&mut self, painter: &mut Painter, width: f32, height: f32) {
        let x = width - ADDON_W + 4.0;
        let y = 56.0;
        let w = ADDON_W - 12.0;
        let h = height - 64.0;
        family::surface(painter, x, y, w, h, Material::Glass, false, false, 0.98);
        painter.text(x + 14.0, y + 12.0, 1.4, render::ink(), "ADDON CONTROLS");
        painter.text(x + 14.0, y + 30.0, 0.9, render::muted(), &clip(&format!("{} · {} PANELS · {} CONTROLS", self.addon.addon.to_uppercase(), self.addon.panel_count, self.addon.control_count), 44));
        let digest = self.addon.files.iter().find(|row| row.0 == "ui.py").map(|row| row.2.clone()).unwrap_or_default();
        painter.text(x + 14.0, y + 44.0, 0.8, render::gold(), &clip(&format!("ui.py {}", digest), 52));
        painter.rect(x + 12.0, y + 58.0, w - 24.0, 1.0, render::line());
        let view_top = y + 66.0;
        let view_bottom = height - 16.0;
        let view_h = (view_bottom - view_top).max(1.0);
        self.addon_rects.clear();
        let mut cursor = view_top - self.addon_scroll;
        let panel_list = self.addon.panels.clone();
        for panel in panel_list.iter() {
            let header_h = 20.0;
            if cursor + header_h >= view_top && cursor <= view_bottom {
                painter.text(x + 14.0, cursor + 4.0, 1.05, render::gold(), &clip(&format!("{} · {}", panel.label, panel.idname), 42));
            }
            cursor += header_h;
            if panel.controls.is_empty() {
                if cursor >= view_top && cursor <= view_bottom {
                    painter.text(x + 20.0, cursor + 2.0, 0.85, render::muted(), &format!("properties mirror · {}:{}", panel.source, panel.line));
                }
                cursor += 18.0;
            }
            for control in panel.controls.iter() {
                let row_h = 22.0;
                let ry = cursor + 1.0;
                let visible = ry + row_h > view_top && ry < view_bottom;
                if visible {
                    let rect_index = self.addon_rects.len();
                    let hovered = self.addon_hover == Some(rect_index);
                    let sweep = family::sample(Motion::Sweep, self.time * 1000.0, false);
                    family::surface(painter, x + 12.0, ry, w - 24.0, row_h, Material::Card, hovered, hovered, (0.55 + 0.45 * sweep.alpha).min(1.0));
                    painter.text(x + 18.0, ry + 6.0, 0.9, render::ink(), &clip(&control.text, 16));
                    let op = clip(&control.operator, 17);
                    let wide = crate::font::width(&op, 0.75);
                    painter.text(x + w - 16.0 - wide, ry + 7.0, 0.75, render::gold(), &op);
                    self.addon_rects.push((x + 12.0, ry, w - 24.0, row_h, control.operator.clone(), control.text.clone()));
                }
                cursor += row_h + 2.0;
            }
            cursor += 6.0;
        }
        self.addon_content_h = (cursor - (view_top - self.addon_scroll)).max(0.0);
        self.addon_max_scroll = (self.addon_content_h - view_h).max(0.0);
        if self.addon_scroll > self.addon_max_scroll { self.addon_scroll = self.addon_max_scroll; }
        if self.addon_max_scroll > 0.0 {
            let bar = (view_h * (view_h / self.addon_content_h.max(1.0))).max(26.0);
            let travel = (view_h - bar).max(0.0);
            let pos = view_top + travel * (self.addon_scroll / self.addon_max_scroll);
            painter.rect(x + w - 6.0, view_top, 2.0, view_h, render::line());
            painter.rect(x + w - 7.0, pos, 4.0, bar, render::gold());
        }
    }

    fn paint_screen(&self, painter: &mut Painter, width: f32, height: f32, index: usize) {
        let screen = &self.screens[index];
        let left = Self::main_left();
        let right = Self::main_right(width);
        let top = 56.0;
        let px = left + 6.0;
        let py = top + 2.0;
        let pw = (right - left - 12.0).max(120.0);
        let ph = (height - top - 40.0).max(120.0);
        let fold = family::sample(Motion::Fold, (self.time - self.tab_changed_at) * 1000.0, false);
        family::surface(painter, px, py + fold.dy, pw, ph, Material::Paper, true, false, fold.alpha.max(0.75));
        painter.text(px + 18.0, py + 16.0, 2.0, render::ink(), &format!("{:02}  {}", screen.number, screen.name));
        let code = screen.step_code();
        let tone = if code == "OK" { render::ok() } else if code.starts_with("blender") { render::muted() } else { render::refused() };
        let wide = crate::font::width(code, 1.3);
        painter.text(px + pw - 18.0 - wide, py + 20.0, 1.3, tone, code);
        let under = format!("{}  ·  {}", screen.anchor, screen.summary());
        painter.text(px + 18.0, py + 44.0, 1.0, render::muted(), &clip(&under, 96));
        painter.rect(px + 18.0, py + 64.0, pw - 36.0, 1.0, render::line());
        if screen.features.is_empty() {
            painter.text(px + 18.0, py + 80.0, 1.2, render::refused(), "feature-absent");
        }
        for (row, feature) in screen.features.iter().enumerate() {
            let y = py + 78.0 + row as f32 * 24.0;
            if y > py + ph - 46.0 { break; }
            let active = row == self.feature;
            if active {
                let sweep = family::sample(Motion::Sweep, self.time * 1000.0, false);
                family::surface(painter, px + 10.0, y - 5.0, pw - 20.0, 22.0, Material::Tint, true, false, (0.55 + 0.45 * sweep.alpha).min(1.0));
            }
            painter.text(px + 18.0, y, 1.2, if active { render::ink() } else { render::muted() }, &clip(&feature.id, 24));
            let anchor = crate::font::width(&feature.anchor, 0.95);
            painter.text(px + (pw - anchor) / 2.0, y + 2.0, 0.95, render::muted(), &feature.anchor);
            let code = crate::font::width(&feature.code, 0.95);
            let tone = if feature.code == "OK" { render::ok() } else { render::refused() };
            painter.text(px + pw - 18.0 - code, y + 1.0, 0.95, tone, &feature.code);
        }
        painter.text(px + 18.0, py + ph - 24.0, 0.95, render::muted(), "ENTER CLOSES · UP/DOWN MOVE · ESC CLOSES OR QUITS");
    }

    pub fn hit_tile(&mut self, x: f32, y: f32) {
        let mut found = None;
        for (index, (rx, ry, rw, rh)) in self.tile_rects.iter().enumerate() {
            if x >= *rx && x <= rx + rw && y >= *ry && y <= ry + rh { found = Some(index); break; }
        }
        self.hover_tile = found;
        if let Some(index) = found { self.selected = index; }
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
    match index { 0 => "PROJECTS", 1 => "MODELS", 2 => "MATERIALS", 3 => "CLIPS", _ => "VIEW" }
}

fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit { return text.to_string(); }
    let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{cut}…")
}

fn clipped(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit { return text.to_string(); }
    let tail: String = text.chars().skip(text.chars().count() - (limit - 1)).collect();
    format!("…{tail}")
}
