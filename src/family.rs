//! Family look writers: contour, design tokens, layout and motion.
#![allow(dead_code)]

use crate::palette;
use crate::render::Painter;
pub const CONTOUR_JS: &str =
    "blake3:d0e3218f58c7f6d773f25c9d387e8374e7584154d02356023629eaa1ccbdd3c9";
pub const CONTOUR_JSON: &str =
    "blake3:7fbbf2621774c2f05e7bf364e3555ec48495c3925808fe2986e0c3a8d889352b";
pub const CONTOUR_THEME_CSS: &str =
    "blake3:f7ad2c2b488d1957e565846a63c6249f13cd894304db052084399bdfc5ff1b54";
pub const CONTROLS_CSS: &str =
    "blake3:4e5b796df6fdf821c86396faad75579d566a4d5fe64209355b8fc3624475b4ea";
pub const APP_BASE: &str =
    "blake3:f83c21b4931dde32e3e178157d10eb27167358e31561ae05e9322f86d0edf1c6";
pub const FAMILY_LOOK_JSON: &str =
    "blake3:111089174a15d83bf735e2985bf07f73b18509f7a27925254516f87ca5a18198";
pub const FAMILY_LOOK_MD: &str =
    "blake3:22d2593318d9a2c851cee2b94793548fc6875dcc9807f0166a3c6d01e8ba7271";
pub const DESIGN_WRITER: &str =
    "blake3:1fdafe55a056c18323bb96e5687eec0a834f63afb2b2dbb5033c70b9f8c611a1";
pub const LAYOUT_WRITER: &str =
    "blake3:2bc2711b2243b7e8a20be0efc7b194004d907e6911c5c79db9ce3cc13b4c5efb";
pub const DEVKIT_CONTOUR: &str =
    "blake3:3d4b4ca232a377494f6fba094325474533858cae16c611d68681b9e7257e5cbc";
pub const UNITS_W: f32 = 81.9;
pub const UNITS_H: f32 = 121.348;
pub const CORNER_BAND_X: f32 = 16.38;
pub const CORNER_BAND_Y: f32 = 23.48;
pub const CORNER_UNITS: f32 = 27.8;
pub const BAR_HEIGHT: f32 = 48.0;
pub const CLIP_PAD: f32 = 0.5;
pub const FRAME_PAD: f32 = 1.5;
pub const CORNER_PX: f32 = (CORNER_UNITS * BAR_HEIGHT) / UNITS_H;
pub const SHAPE_LEFT: f32 = 445.05;
pub const SHAPE_RIGHT: f32 = 526.95;
pub const SHAPE_TOP: f32 = 514.348;
pub const SHAPE_BOTTOM: f32 = 635.652;
const LOOP: [[f32; 2]; 8] = [
    [461.43, 634.0],
    [510.57, 634.0],
    [525.0, 612.17],
    [525.0, 537.83],
    [510.57, 516.0],
    [461.43, 516.0],
    [447.0, 537.83],
    [447.0, 612.17],
];
const OWNER: [usize; 8] = [0, 1, 1, 2, 2, 3, 3, 0];
const ENDS: [[f32; 4]; 8] = [
    [461.43, 634.0, 510.57, 634.0],
    [510.57, 634.0, 525.0, 612.17],
    [525.0, 612.17, 525.0, 537.83],
    [525.0, 537.83, 510.57, 516.0],
    [510.57, 516.0, 461.43, 516.0],
    [461.43, 516.0, 447.0, 537.83],
    [447.0, 537.83, 447.0, 612.17],
    [447.0, 612.17, 461.43, 634.0],
];
const SEGMENTS: [[f32; 6]; 8] = [
    [473.52, 635.652, 498.48, 635.652, 510.57, 634.0],
    [520.71, 634.0, 525.0, 625.15, 525.0, 612.17],
    [526.95, 591.52, 526.95, 558.48, 525.0, 537.83],
    [525.0, 524.85, 520.71, 516.0, 510.57, 516.0],
    [498.48, 514.348, 473.52, 514.348, 461.43, 516.0],
    [451.29, 516.0, 447.0, 524.85, 447.0, 537.83],
    [445.05, 558.48, 445.05, 591.52, 447.0, 612.17],
    [447.0, 625.15, 451.29, 634.0, 461.43, 634.0],
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Paper,
    Card,
    Glass,
    Tint,
    Ink,
    Accent,
    Bare,
}
impl Material {
    pub fn layer(self) -> (f32, f32) {
        match self {
            Material::Paper => (0.52, 0.38),
            Material::Card => (0.56, 0.32),
            Material::Glass => (0.42, 0.24),
            Material::Tint => (0.40, 0.44),
            Material::Ink => (0.32, 0.34),
            Material::Accent => (0.42, 0.46),
            Material::Bare => (0.0, 0.0),
        }
    }
    pub fn wash(self) -> [f32; 3] {
        let color = match self {
            Material::Paper | Material::Card => palette::color("window"),
            Material::Glass => palette::color("panel"),
            Material::Tint => palette::color("accent"),
            Material::Ink => palette::color("text"),
            Material::Accent => palette::color("hazard_light"),
            Material::Bare => [0.0, 0.0, 0.0, 0.0],
        };
        [color[0], color[1], color[2]]
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Reveal,
    Pop,
    Fold,
    Snap,
    Sweep,
}
impl Motion {
    pub fn name(self) -> &'static str {
        match self {
            Motion::Reveal => "reveal",
            Motion::Pop => "pop",
            Motion::Fold => "fold",
            Motion::Snap => "snap",
            Motion::Sweep => "sweep",
        }
    }
    pub fn millis(self) -> f32 {
        match self {
            Motion::Snap => 140.0,
            _ => 220.0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Sample {
    pub alpha: f32,
    pub dx: f32,
    pub dy: f32,
    pub sx: f32,
    pub sy: f32,
}

pub fn sample(motion: Motion, elapsed_ms: f32, reduced: bool) -> Sample {
    if reduced {
        return Sample {
            alpha: 1.0,
            dx: 0.0,
            dy: 0.0,
            sx: 1.0,
            sy: 1.0,
        };
    }
    let x = (elapsed_ms / motion.millis().max(1.0)).clamp(0.0, 1.0);
    let v = bezier(x);
    match motion {
        Motion::Reveal => Sample {
            alpha: v,
            dx: 0.0,
            dy: 3.0 * (1.0 - v),
            sx: 1.0,
            sy: 1.0,
        },
        Motion::Pop => {
            let over = (x * std::f32::consts::PI).sin() * 0.012;
            Sample {
                alpha: (x * 3.0).clamp(0.0, 1.0),
                dx: 0.0,
                dy: 4.0 * (1.0 - v),
                sx: 0.96 + 0.04 * v + over,
                sy: 0.96 + 0.04 * v + over,
            }
        }
        Motion::Fold => Sample {
            alpha: v,
            dx: 0.0,
            dy: -6.0 * (1.0 - v),
            sx: 1.0,
            sy: 0.94 + 0.06 * v,
        },
        Motion::Snap => Sample {
            alpha: (x * 4.0).clamp(0.0, 1.0),
            dx: 0.0,
            dy: -2.0 * (1.0 - v),
            sx: 0.992 + 0.008 * v,
            sy: 0.992 + 0.008 * v,
        },
        Motion::Sweep => Sample {
            alpha: v,
            dx: 6.0 * (1.0 - v),
            dy: 0.0,
            sx: 1.0,
            sy: 1.0,
        },
    }
}

pub fn bezier(x: f32) -> f32 {
    let bx = |t: f32| {
        3.0 * (1.0 - t) * (1.0 - t) * t * 0.22 + 3.0 * (1.0 - t) * t * t * 0.28 + t * t * t
    };
    let by = |t: f32| 3.0 * (1.0 - t) * (1.0 - t) * t * 0.68 + 3.0 * (1.0 - t) * t * t + t * t * t;
    let mut low = 0.0f32;
    let mut high = 1.0f32;
    for _ in 0..18 {
        let mid = (low + high) * 0.5;
        if bx(mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    by((low + high) * 0.5)
}

/// Port of popit-shell/ui/contour.js contourPath, returning a sampled closed loop.
pub fn contour_points(width: f32, height: f32, pad: f32) -> Vec<[f32; 2]> {
    let inset = pad.min(width / 6.0).min(height / 6.0);
    let box_w = (width - 2.0 * inset).max(2.0);
    let box_h = (height - 2.0 * inset).max(2.0);
    let scale = (CORNER_PX / CORNER_BAND_Y)
        .min(box_h / 3.0 / CORNER_BAND_Y)
        .min(box_w / 3.0 / CORNER_BAND_X);
    let right = inset + box_w;
    let bottom = inset + box_h;
    let corners = [
        [inset - SHAPE_LEFT * scale, bottom - SHAPE_BOTTOM * scale],
        [right - SHAPE_RIGHT * scale, bottom - SHAPE_BOTTOM * scale],
        [right - SHAPE_RIGHT * scale, inset - SHAPE_TOP * scale],
        [inset - SHAPE_LEFT * scale, inset - SHAPE_TOP * scale],
    ];
    let loop_points: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let [tx, ty] = corners[OWNER[i]];
            [LOOP[i][0] * scale + tx, LOOP[i][1] * scale + ty]
        })
        .collect();
    let mut points = Vec::new();
    for i in 0..8 {
        let e = ENDS[i];
        let seg = SEGMENTS[i];
        let start = loop_points[i];
        let end = loop_points[(i + 1) % 8];
        let c1 = [
            start[0] + (seg[0] - e[0]) * scale,
            start[1] + (seg[1] - e[1]) * scale,
        ];
        let c2 = [
            end[0] + (seg[2] - e[2]) * scale,
            end[1] + (seg[3] - e[3]) * scale,
        ];
        for step in 0..6 {
            let t = step as f32 / 6.0;
            let u = 1.0 - t;
            let x = u * u * u * start[0]
                + 3.0 * u * u * t * c1[0]
                + 3.0 * u * t * t * c2[0]
                + t * t * t * end[0];
            let y = u * u * u * start[1]
                + 3.0 * u * u * t * c1[1]
                + 3.0 * u * t * t * c2[1]
                + t * t * t * end[1];
            points.push([x, y]);
        }
    }
    points
}

pub fn points_at(x: f32, y: f32, width: f32, height: f32, pad: f32) -> Vec<[f32; 2]> {
    contour_points(width, height, pad)
        .into_iter()
        .map(|p| [p[0] + x, p[1] + y])
        .collect()
}

pub fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

/// Paint one family contour surface: clipped body, material wash, frame stroke.
#[allow(clippy::too_many_arguments)]
pub fn surface(
    painter: &mut Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    material: Material,
    active: bool,
    hovered: bool,
    alpha: f32,
) {
    if w < 2.0 || h < 2.0 || alpha <= 0.0 {
        return;
    }
    let base = if active {
        palette::color("title_active")
    } else if hovered {
        palette::color("button_hover")
    } else {
        palette::color("window")
    };
    let base = [base[0], base[1], base[2], alpha];
    let fill = points_at(x, y, w, h, CLIP_PAD);
    painter.polygon(&fill, base);
    let (opacity, rim) = material.layer();
    if opacity > 0.0 {
        let wash = material.wash();
        let layer = [
            wash[0],
            wash[1],
            wash[2],
            (opacity * 0.55 * alpha).min(0.85),
        ];
        painter.polygon(&fill, layer);
        painter.rect(
            x + 10.0,
            y + CLIP_PAD + 1.0,
            (w - 20.0).max(1.0),
            1.0,
            [wash[0], wash[1], wash[2], rim * 0.55 * alpha],
        );
    }
    let frame = points_at(x, y, w, h, FRAME_PAD);
    let primary = palette::color("accent");
    let edge = palette::color("hazard_light");
    let ink = palette::color("text");
    let stroke = if active {
        mix(primary, edge, 0.85)
    } else if hovered {
        mix(primary, ink, 0.45)
    } else {
        mix(primary, ink, 0.18)
    };
    let (_, width) = (0.62f32, 1.5f32);
    let tone = [stroke[0], stroke[1], stroke[2], 0.95 * alpha];
    painter.stroke(&frame, width, tone, true);
}

pub fn window_frame(painter: &mut Painter, width: f32, height: f32) {
    let frame = contour_points(width, height, FRAME_PAD);
    let mut color = palette::color("accent");
    color[3] = 0.85;
    painter.stroke(&frame, 1.5, color, true);
}

/// Moving contour sheen inside a bar or tile; the phase comes from family motion time.
pub fn sheen(painter: &mut Painter, x: f32, y: f32, w: f32, _h: f32, time: f32, alpha: f32) {
    if w < 80.0 || alpha <= 0.0 {
        return;
    }
    let travel = (time * 0.22).fract();
    let band_w = 54.0;
    let px = x + 12.0 + (w - 24.0 - band_w) * travel;
    let mut tone = palette::color("text");
    tone[3] = 0.12 * alpha;
    painter.rect(px, y + 8.0, band_w, 1.5, tone);
    painter.rect(px + 12.0, y + 11.0, band_w * 0.55, 1.0, tone);
}

pub fn write_register_report(path: &str) -> std::io::Result<()> {
    let report = serde_json::json!({
        "schema": "bridge.family-registers/1",
        "writers": {
            "contour": {"source": "F:/Documents/popit-shell/ui/contour.js", "digest": CONTOUR_JS, "register": "F:/Documents/popit-shell/ui/contour.json", "register_digest": CONTOUR_JSON},
            "design": {"source": "F:/Documents/popit-shell/tools/landing_project_style.py", "digest": DESIGN_WRITER, "tokens": "F:/Documents/popit-shell/ui/contour-theme.css", "tokens_digest": CONTOUR_THEME_CSS, "controls": "F:/Documents/popit-shell/ui/controls.css", "controls_digest": CONTROLS_CSS, "app_base": "F:/Documents/popit-shell/app_base.py", "app_base_digest": APP_BASE},
            "layout": {"source": "F:/Documents/popit-shell/tools/landing_project_render.py", "digest": LAYOUT_WRITER, "family_look": "F:/Documents/popit-shell/tools/family_look.json", "family_look_digest": FAMILY_LOOK_JSON, "family_look_doc": "F:/Documents/popit-shell/docs/family-look.md", "family_look_doc_digest": FAMILY_LOOK_MD},
            "motion": {"source": "F:/Documents/popit-shell/ui/contour-theme.css", "digest": CONTOUR_THEME_CSS, "devkit": "orchestration-devkit/src/contour.rs", "devkit_digest": DEVKIT_CONTOUR, "profiles": ["reveal", "pop", "fold", "snap", "sweep"], "millis": [220, 220, 220, 140, 220], "bezier": [0.22, 0.68, 0.28, 1.0]},
            "palette": {"register": palette::loaded().source, "revision": palette::loaded().revision, "digest": palette::loaded().digest}
        },
        "contour": {
            "corner_px": [7.67, 11.0], "corner_units": CORNER_UNITS, "bar_height": BAR_HEIGHT, "clip_pad": CLIP_PAD, "frame_pad": FRAME_PAD, "stroke_width": 1.5, "frame": "popit", "stroke_mix": 0.62,
            "materials": ["paper", "card", "glass", "tint", "ink", "accent", "bare"]
        },
        "layout_furniture": ["bar", "status", "body", "foot"],
        "surfaces_drawn": ["window frame", "sidebar card", "tab bar cells", "content tiles", "step screen", "rules plate", "addon controls plate", "action controls"]
    });
    let text = serde_json::to_string_pretty(&report).unwrap_or_default() + "\n";
    std::fs::write(path, text)
}
