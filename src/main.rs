mod actions;
mod addon;
mod app;
mod content;
mod family;
mod font;
mod forge;
mod guide;
mod measure;
mod palette;
mod probe;
mod render;
mod rules;
mod steps;
mod steps_run;
mod still;
mod tools;

use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use app::App;
use render::{Gpu, Painter};

struct Speed {
    start: Instant,
    first_frame: Option<f64>,
    frames: Vec<f64>,
    total: usize,
    last: Option<Instant>,
    limit: Option<usize>,
}

impl Speed {
    fn new(limit: Option<usize>) -> Self {
        Self {
            start: Instant::now(),
            first_frame: None,
            frames: Vec::new(),
            total: 0,
            last: None,
            limit,
        }
    }

    fn frame(&mut self) {
        let now = Instant::now();
        if self.first_frame.is_none() {
            self.first_frame = Some(now.duration_since(self.start).as_secs_f64() * 1000.0);
        }
        if let Some(last) = self.last {
            self.frames
                .push(now.duration_since(last).as_secs_f64() * 1000.0);
        }
        self.total += 1;
        self.last = Some(now);
    }

    fn done(&self) -> bool {
        match self.limit {
            Some(limit) => self.total >= limit,
            None => false,
        }
    }

    fn write(&self, grid_build: f64) {
        let mut sorted = self.frames.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = if sorted.is_empty() {
            0.0
        } else {
            sorted[sorted.len() / 2]
        };
        let report = serde_json::json!({
            "schema": "bridge.speed/1",
            "samples": self.total,
            "intervals": self.frames.len(),
            "frames_drawn": self.total,
            "cold_start_ms": self.first_frame.unwrap_or(0.0),
            "grid_build_ms": grid_build,
            "frame_ms_median": median,
            "frame_ms": self.frames,
            "note": "One run on this machine. No target number is claimed below these samples."
        });
        let path = std::path::Path::new("reports/speed.json");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(
            path,
            serde_json::to_string_pretty(&report).unwrap_or_default(),
        );
    }
}

struct App2 {
    gpu: Option<Gpu>,
    state: App,
    speed: Speed,
    pointer: (f32, f32),
    grid_build: f64,
    last_tick: Instant,
    launch_report: Option<String>,
}

impl ApplicationHandler for App2 {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Deadlock Model Forge Bridge - Porter")
                        .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0))
                        .with_position(winit::dpi::LogicalPosition::new(80.0, 60.0))
                        .with_window_level(winit::window::WindowLevel::AlwaysOnTop),
                )
                .expect("window"),
        );
        let instance = wgpu::Instance::default();
        match Gpu::new(&instance, window) {
            Ok(gpu) => self.gpu = Some(gpu),
            Err(code) => {
                eprintln!("{code}");
                let _ = std::fs::create_dir_all("reports");
                let _ = std::fs::write(
                    "reports/window-error.txt",
                    format!(
                        "{code}
"
                    ),
                );
                std::process::exit(1);
            }
        }
        if let Some(gpu) = self.gpu.as_ref() {
            gpu.window.request_redraw();
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // A frame is requested from the loop itself so the instrument does not
        // depend on a compositor sending RedrawRequested on its own.
        if let Some(gpu) = self.gpu.as_ref() {
            gpu.window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if self.speed.total > 0 {
            self.speed.write(self.grid_build);
            if let Some(path) = self.launch_report.as_deref() {
                let title = self
                    .gpu
                    .as_ref()
                    .map(|gpu| gpu.window.title())
                    .unwrap_or_default();
                let visible = self
                    .gpu
                    .as_ref()
                    .and_then(|gpu| gpu.window.is_visible())
                    .unwrap_or(false);
                let report = serde_json::json!({"schema":"bridge.launch/1","title":title,"frames_drawn":self.speed.total,"pid":std::process::id(),"window_visible":visible,"process_state":"exited-cleanly"});
                let _ = std::fs::write(
                    path,
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                        + "
",
                );
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    if size.width > 0 && size.height > 0 {
                        gpu.config.width = size.width;
                        gpu.config.height = size.height;
                        gpu.surface.configure(&gpu.device, &gpu.config);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = (position.x as f32, position.y as f32);
                if self.state.rules_open {
                    self.state.hover_rules(self.pointer.0, self.pointer.1);
                } else {
                    let tab = self.state.hit_tab(self.pointer.0, self.pointer.1);
                    if !tab {
                        self.state.hit_tile(self.pointer.0, self.pointer.1);
                    }
                }
                self.state.hover_addon(self.pointer.0, self.pointer.1);
                if let Some(gpu) = self.gpu.as_ref() {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(index) = self.state.hit_sidebar_tab(self.pointer.0, self.pointer.1) {
                    self.state.select_sidebar_tab(index);
                } else if self.state.rules_open {
                    self.state.click_rules(self.pointer.0, self.pointer.1);
                } else if self.state.hit_tab(self.pointer.0, self.pointer.1) {
                    let index = self.state.hover_tab.map(|index| index as i32).unwrap_or(0);
                    let current = app::Tab::ALL
                        .iter()
                        .position(|tab| *tab == self.state.tab)
                        .unwrap_or(0) as i32;
                    self.state.next_tab(index - current);
                } else if !self.state.click_action(self.pointer.0, self.pointer.1)
                    && !self.state.click_addon(self.pointer.0, self.pointer.1)
                {
                    self.state.activate();
                }
                if let Some(gpu) = self.gpu.as_ref() {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let step = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => lines * 56.0,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32,
                };
                let addon_left = self
                    .gpu
                    .as_ref()
                    .map(|gpu| gpu.config.width as f32 - app::ADDON_W)
                    .unwrap_or(99999.0);
                if self.pointer.0 >= addon_left {
                    self.state.scroll_addon(step);
                } else {
                    self.state.scroll_by(-step);
                }
                if let Some(gpu) = self.gpu.as_ref() {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return;
                }
                match event.logical_key {
                    // Escape closes the step screen first, and only quits from the grid. Enter opens the screen
                    // of the step the spine is on, and closes it again, so one key walks in and out.
                    Key::Named(NamedKey::Escape) => {
                        if self.state.rules_open {
                            self.state.close_rules();
                        } else if self.state.screen.is_some() {
                            self.state.close_screen();
                        } else {
                            event_loop.exit();
                        }
                    }
                    Key::Character(letter) if letter.eq_ignore_ascii_case("c") => {
                        if !self.state.rules_open {
                            self.state.toggle_cap();
                        }
                    }
                    // `R` opens the unmapped-bone page and closes it again. On the page, `E` and `I` decide the row
                    // the keyboard is on and `S` writes the decisions back, so the page is usable without a mouse.
                    Key::Character(letter) if letter.eq_ignore_ascii_case("r") => {
                        if self.state.rules_open {
                            self.state.close_rules();
                        } else {
                            self.state.open_rules();
                        }
                    }
                    Key::Character(letter)
                        if self.state.rules_open && letter.eq_ignore_ascii_case("e") =>
                    {
                        self.state.mark_rule("EXTRA");
                    }
                    Key::Character(letter)
                        if self.state.rules_open && letter.eq_ignore_ascii_case("i") =>
                    {
                        self.state.mark_rule("IGNORED");
                    }
                    Key::Character(letter)
                        if self.state.rules_open && letter.eq_ignore_ascii_case("s") =>
                    {
                        self.state.save_rules();
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        if self.state.rules_open {
                            self.state.move_rule(1);
                        } else if self.state.screen.is_some() {
                            self.state.move_feature(1);
                        } else {
                            self.state.move_selection(1);
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        if self.state.rules_open {
                            self.state.move_rule(-1);
                        } else if self.state.screen.is_some() {
                            self.state.move_feature(-1);
                        } else {
                            self.state.move_selection(-1);
                        }
                    }
                    // A page at a time on the decision page: the list is longer than a frame, so PgDn and PgUp move
                    // the viewport with the cursor instead of the cursor off the page.
                    Key::Named(NamedKey::PageDown) => {
                        if self.state.rules_open {
                            self.state.move_rule_page(1);
                        }
                    }
                    Key::Named(NamedKey::PageUp) => {
                        if self.state.rules_open {
                            self.state.move_rule_page(-1);
                        }
                    }
                    Key::Named(NamedKey::ArrowRight) => self.state.next_tab(1),
                    Key::Named(NamedKey::ArrowLeft) => self.state.next_tab(-1),
                    Key::Named(NamedKey::Tab) => self.state.next_tab(1),
                    Key::Named(NamedKey::Enter) => {
                        if self.state.screen.is_some() {
                            self.state.close_screen();
                        } else {
                            self.state.open_screen();
                        }
                    }
                    _ => return,
                }
                if let Some(gpu) = self.gpu.as_ref() {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                let Some(gpu) = self.gpu.as_ref() else {
                    return;
                };
                let now = Instant::now();
                let delta = now.duration_since(self.last_tick).as_secs_f32();
                self.last_tick = now;
                self.state.advance(delta.min(0.05));

                let width = gpu.config.width as f32;
                let height = gpu.config.height as f32;
                let mut painter = Painter::default();
                let build = Instant::now();
                self.state.paint(&mut painter, width, height);
                self.grid_build = build.elapsed().as_secs_f64() * 1000.0;

                let frame = match gpu.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(frame) => frame,
                    wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                        gpu.surface.configure(&gpu.device, &gpu.config);
                        gpu.window.request_redraw();
                        return;
                    }
                    _ => {
                        gpu.window.request_redraw();
                        return;
                    }
                };
                let view = frame
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                gpu.renderer
                    .draw(&gpu.device, &gpu.queue, &view, &painter, width, height);
                gpu.queue.present(frame);
                self.speed.frame();
                let trace = serde_json::json!({"frames_drawn": self.speed.total, "limit": self.speed.limit, "paint_ms": self.grid_build, "title": gpu.window.title(), "visible": gpu.window.is_visible(), "pid": std::process::id()});
                let _ = std::fs::write(
                    "reports/frame-trace.json",
                    serde_json::to_string(&trace).unwrap_or_default(),
                );
                if self.speed.done() {
                    self.speed.write(self.grid_build);
                    event_loop.exit();
                    return;
                }
                gpu.window.request_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    let _ = std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = palette::init(palette::REGISTER, palette::REVISION) {
        eprintln!("REFUSED {error}");
        std::process::exit(1);
    }
    if let Err(error) = font::init(font::FONT_PATH, font::FONT_LICENCE) {
        eprintln!("REFUSED {error}");
        std::process::exit(1);
    }
    let _ = palette::write_report("reports/family-palette.json");
    let _ = font::write_metrics("reports/font-metrics.json");
    let launch_report = std::env::args()
        .position(|arg| arg == "--launch-report")
        .and_then(|at| std::env::args().nth(at + 1));
    let limit = std::env::args()
        .position(|arg| arg == "--frames")
        .and_then(|at| std::env::args().nth(at + 1))
        .and_then(|value| value.parse::<usize>().ok())
        .or_else(|| {
            std::env::args()
                .find(|arg| arg == "--speed")
                .map(|_| 120usize)
        });
    // `--measure <file.json>` times the three surfaces offscreen: the grid at rest, the grid scrolling, and a step
    // page opening and closing. No window.
    if let Some(index) = std::env::args().position(|argument| argument == "--measure") {
        let output = std::env::args()
            .nth(index + 1)
            .unwrap_or_else(|| "reports/speed.json".to_string());
        let discovery = forge::Discovery::load();
        let mut state = App::new(&discovery);
        let _ = state.content.write(std::path::Path::new(content::PATH));
        match measure::run(&mut state, &output) {
            Ok(line) => println!("{line}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--content` measures the four content views and writes `reports/content.json`: the rows, their numbers and
    // the cells of their pictures. The window paints from the same measure, so the file and the grid agree.
    if std::env::args().any(|argument| argument == "--content") {
        let discovery = forge::Discovery::load();
        let content = content::Content::measure(&discovery);
        match content.write(std::path::Path::new(content::PATH)) {
            Ok(()) => {
                for view in 0..content.views.len() {
                    println!(
                        "{} {} rows {}",
                        content.views[view].name,
                        content.rows(view),
                        content.view_code(view)
                    );
                }
                println!("digest {}", content.digest);
            }
            Err(error) => {
                eprintln!("REFUSED content-write-failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--decide <row> <STATE>` sets one row through the page's own `set` and `save`, so a decision can be made
    // headless by the same code the buttons call. The solve then reads the file; the caller decides nothing.
    if let Some(index) = std::env::args().position(|argument| argument == "--decide") {
        let row = std::env::args()
            .nth(index + 1)
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        let state = std::env::args()
            .nth(index + 2)
            .unwrap_or_else(|| "MAPPED".to_string());
        let mut rules = rules::RuleSet::load();
        match rules.set(row, &state).and_then(|()| rules.save()) {
            Ok(()) => {
                let bone = rules
                    .rows
                    .get(row)
                    .map(|entry| entry.bone.clone())
                    .unwrap_or_default();
                let target = rules
                    .rows
                    .get(row)
                    .map(|entry| entry.target.clone())
                    .unwrap_or_default();
                println!(
                    "row {row} {bone} {state} {target} · {} of {} decided",
                    rules.decided(),
                    rules.rows.len()
                );
            }
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--forge-probe <file.json> [--blender-home <dir>]` writes the status the landing page gates on.
    if let Some(index) = std::env::args().position(|argument| argument == "--forge-probe") {
        let out = std::env::args()
            .nth(index + 1)
            .unwrap_or_else(|| "site/forge-status.json".to_string());
        let home = std::env::args()
            .position(|argument| argument == "--blender-home")
            .and_then(|at| std::env::args().nth(at + 1))
            .unwrap_or_else(|| tools::blender_home().display().to_string());
        match probe::write(std::path::Path::new(&out), std::path::Path::new(&home)) {
            Ok(code) => println!("{code} -> {out}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--steps` runs the steps that need no Blender run and writes one artifact each.
    if std::env::args().any(|argument| argument == "--steps") {
        match steps_run::run() {
            Ok(rows) => {
                for row in rows {
                    println!(
                        "{:02} {:<18} {:<26} {}",
                        row.number, row.name, row.code, row.artifact
                    );
                }
            }
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--still <file.bmp>` paints one frame into a texture and reads it back: no window, no compositor. The
    // entrance is settled first, so the picture is the grid at rest and not the first frame of the fade.
    if let Some(index) = std::env::args().position(|argument| argument == "--still") {
        let output = std::env::args()
            .nth(index + 1)
            .unwrap_or_else(|| "reports/still.bmp".to_string());
        let discovery = forge::Discovery::load();
        let mut state = App::new(&discovery);
        let _ = state.content.write(std::path::Path::new(content::PATH));
        for _ in 0..40 {
            state.advance(0.02);
        }
        // `--step <n>` paints the screen of that step instead of the grid, so a screen can be looked at the same
        // way: offscreen, one frame, no window.
        if let Some(at) = std::env::args().position(|argument| argument == "--step") {
            if let Some(number) = std::env::args()
                .nth(at + 1)
                .and_then(|value| value.parse::<usize>().ok())
            {
                state.current_step = number
                    .saturating_sub(1)
                    .min(state.screens.len().saturating_sub(1));
                state.open_screen();
            }
        }
        match still::render(&mut state, &output) {
            Ok(line) => println!("{line}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    // `--rules-still <file.bmp>` draws the unmapped-bone page offscreen, in the same shape as `--still`, so a page of
    // decisions can be checked without a window or a click.
    if let Some(index) = std::env::args().position(|argument| argument == "--rules-still") {
        let output = std::env::args()
            .nth(index + 1)
            .unwrap_or_else(|| "reports/rules.bmp".to_string());
        let discovery = forge::Discovery::load();
        let mut state = App::new(&discovery);
        let _ = state.content.write(std::path::Path::new(content::PATH));
        state.open_rules();
        if let Some(at) = std::env::args().position(|argument| argument == "--rule") {
            if let Some(row) = std::env::args()
                .nth(at + 1)
                .and_then(|value| value.parse::<usize>().ok())
            {
                state.rule_row = row.min(state.rules.rows.len().saturating_sub(1));
            }
        }
        for _ in 0..12 {
            state.advance(0.02);
        }
        match still::render(&mut state, &output) {
            Ok(line) => println!("{line}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(index) = std::env::args().position(|argument| argument == "--bmp-crop") {
        let input = std::env::args().nth(index + 1).unwrap_or_default();
        let output = std::env::args().nth(index + 2).unwrap_or_default();
        let x = std::env::args()
            .nth(index + 3)
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let y = std::env::args()
            .nth(index + 4)
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let w = std::env::args()
            .nth(index + 5)
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(640);
        let h = std::env::args()
            .nth(index + 6)
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(400);
        match still::preview_bmp_crop(&input, &output, x, y, w, h, 640) {
            Ok(line) => println!("{line}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(index) = std::env::args().position(|argument| argument == "--bmp-preview") {
        let input = std::env::args()
            .nth(index + 1)
            .unwrap_or_else(|| "lives/window.bmp".to_string());
        let output = std::env::args()
            .nth(index + 2)
            .unwrap_or_else(|| "reports/window-preview.png".to_string());
        match still::preview_bmp(&input, &output, 640) {
            Ok(line) => println!("{line}"),
            Err(code) => {
                eprintln!("REFUSED {code}");
                std::process::exit(1);
            }
        }
        return;
    }
    let discovery = forge::Discovery::load();
    let _ = discovery.write(std::path::Path::new("reports/discovery.json"));
    let state = App::new(&discovery);
    let _ = state.content.write(std::path::Path::new(content::PATH));
    let event_loop = EventLoop::new().expect("event-loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App2 {
        gpu: None,
        state,
        speed: Speed::new(limit),
        pointer: (0.0, 0.0),
        grid_build: 0.0,
        last_tick: Instant::now(),
        launch_report,
    };
    event_loop.run_app(&mut app).expect("event-loop-run");
}
