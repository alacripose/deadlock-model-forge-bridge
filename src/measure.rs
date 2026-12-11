//! Frame timing for the three surfaces, measured offscreen: no window and no swapchain.
//!
//! Each scene paints the same frame the window paints, into a throwaway `Painter`, and times that call. What this
//! measures is the cost of building a frame: the quads the grid, the sidebar, the spine and a step page produce. It
//! does not measure presentation, because a still has no compositor to wait on. The number that matters for the feel
//! is the one on this side: a frame that takes 3 ms to build cannot present in less than that.

use std::time::Instant;

use crate::app::App;
use crate::render::Painter;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 800.0;
const FRAMES: usize = 120;

fn one(app: &mut App) -> (f64, usize) {
    let start = Instant::now();
    let mut painter = Painter::default();
    app.paint(&mut painter, WIDTH, HEIGHT);
    (
        start.elapsed().as_secs_f64() * 1000.0,
        painter.vertices.len(),
    )
}

fn stats(frames: &[f64]) -> serde_json::Value {
    let mut sorted = frames.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let at = |fraction: f64| -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let index = ((sorted.len() as f64 - 1.0) * fraction).round() as usize;
        sorted[index.min(sorted.len() - 1)]
    };
    let max = sorted.last().copied().unwrap_or(0.0);
    let worst = frames
        .iter()
        .position(|value| *value == max)
        .map(|index| index as u64)
        .unwrap_or(0);
    serde_json::json!({
        "median_ms": at(0.5),
        "p95_ms": at(0.95),
        "min_ms": sorted.first().copied().unwrap_or(0.0),
        "max_ms": max,
        "worst_frame": worst,
        "mean_ms": if frames.is_empty() { 0.0 } else { frames.iter().sum::<f64>() / frames.len() as f64 },
        "frames": frames,
    })
}

/// All three surfaces, one after the other, with the quads each frame built.
pub fn run(app: &mut App, path: &str) -> Result<String, String> {
    // 1. The grid at rest.
    let mut grid = Vec::with_capacity(FRAMES);
    let mut grid_quads = 0usize;
    for _ in 0..FRAMES {
        app.advance(1.0 / 60.0);
        let (ms, quads) = one(app);
        grid_quads = quads;
        grid.push(ms);
    }

    // 2. The grid while scrolling: one notch every ten frames, all the way down, so the sample is sustained
    // scrolling and not a turn that returns to rest.
    let mut scroll = Vec::with_capacity(FRAMES);
    let mut scroll_quads = 0usize;
    let mut scroll_first = 0usize;
    let mut scroll_last = 0usize;
    for index in 0..FRAMES {
        if index % 10 == 0 {
            app.scroll_by(160.0);
        }
        app.advance(1.0 / 60.0);
        let (ms, quads) = one(app);
        if index == 0 {
            scroll_first = quads;
        }
        scroll_last = quads;
        scroll_quads = scroll_quads.max(quads);
        scroll.push(ms);
    }
    let scroll_end = app.scroll;
    let max_scroll = app.max_scroll;

    // 3. A step page opening at frame 20 and closing at frame 80.
    let mut page = Vec::with_capacity(FRAMES);
    let mut page_open_frames = Vec::new();
    let mut page_quads = 0usize;
    for index in 0..FRAMES {
        match index {
            20 => app.open_screen(),
            80 => app.close_screen(),
            40 | 60 => app.move_feature(1),
            _ => {}
        }
        app.advance(1.0 / 60.0);
        let (ms, quads) = one(app);
        page_quads = quads;
        page.push(ms);
        if app.screen.is_some() {
            page_open_frames.push(ms);
        }
    }

    let report = serde_json::json!({
        "schema": "bridge.speed/2",
        "width": WIDTH,
        "height": HEIGHT,
        "frames_per_scene": FRAMES,
        "scenes": {
            "grid_at_rest": {"quads": grid_quads, "timing": stats(&grid)},
            "grid_scrolling": {"quads": scroll_quads, "timing": stats(&scroll),
                               "scroll_end": scroll_end, "max_scroll": max_scroll,
                               "quads_first": scroll_first, "quads_last": scroll_last},
            "step_page": {"quads": page_quads, "timing": stats(&page), "open_frames": page_open_frames.len(), "open": stats(&page_open_frames)},
        },
        "note": "Offscreen: the cost of building a frame, not of presenting it. One run on this machine, 120 frames per scene at 60 Hz of simulated time."
    });
    if let Some(parent) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("speed-dir-failed: {error}"))?;
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(&report).unwrap_or_default() + "\n",
    )
    .map_err(|error| format!("speed-write-failed: {error}"))?;
    Ok(format!(
        "grid {} quads · scroll {} · page {} · wrote {path}",
        grid_quads, scroll_quads, page_quads
    ))
}
