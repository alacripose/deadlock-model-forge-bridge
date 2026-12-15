//! The family palette register, read by name from the planet shell tokens.
//!
//! The register is F:/planet-shploingus/crates/planet-shell/src/tokens.rs. Its DARK theme
//! declares every colour in OKLCH; this module reads those declarations and maps them to
//! the sRGB the painter consumes. A missing token is named, never replaced by a guess.

use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const REGISTER: &str = "F:/planet-shploingus/crates/planet-shell/src/tokens.rs";
pub const REVISION: &str = "0681998281e1e45607899ab6f097ee31b1aa3766";

#[derive(Clone, Debug)]
pub struct Palette {
    pub source: String,
    pub revision: String,
    pub digest: String,
    colors: BTreeMap<String, [f32; 4]>,
}

static PALETTE: OnceLock<Palette> = OnceLock::new();

pub fn init(source: &str, revision: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(source)
        .map_err(|error| format!("palette-register-unreadable: {source}: {error}"))?;
    let digest = format!("blake3:{}", blake3::hash(text.as_bytes()).to_hex());
    let colors = parse_dark(&text)?;
    let palette = Palette {
        source: source.to_string(),
        revision: revision.to_string(),
        digest,
        colors,
    };
    let _ = PALETTE.set(palette);
    Ok(())
}

pub fn loaded() -> &'static Palette {
    PALETTE.get().unwrap_or_else(|| panic!("palette-not-loaded: {}", REGISTER))
}

pub fn color(name: &str) -> [f32; 4] {
    loaded().color(name)
}

impl Palette {
    pub fn color(&self, name: &str) -> [f32; 4] {
        self.colors.get(name).copied().unwrap_or_else(|| {
            panic!(
                "palette-entry-missing: {name} in {} ({})",
                self.source, self.digest
            )
        })
    }

    pub fn names(&self) -> Vec<&str> {
        self.colors.keys().map(String::as_str).collect()
    }
}

pub fn write_report(path: &str) -> std::io::Result<()> {
    let palette = loaded();
    let report = serde_json::json!({
        "schema": "bridge.family-palette/1",
        "register": palette.source,
        "revision": palette.revision,
        "digest": palette.digest,
        "tokens": palette.names(),
        "note": "Every colour is read by token name from the family register; no colour literal is used by the bridge."
    });
    let text = serde_json::to_string_pretty(&report).unwrap_or_default() + "
";
    std::fs::write(path, text)
}

fn parse_dark(text: &str) -> Result<BTreeMap<String, [f32; 4]>, String> {
    let mut colors = BTreeMap::new();
    let mut in_dark = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("pub static DARK") {
            in_dark = true;
            continue;
        }
        if !in_dark {
            continue;
        }
        if line.starts_with("});") {
            break;
        }
        let Some((name, rest)) = line.split_once(":") else {
            continue;
        };
        let name = name.trim();
        if name == "name" {
            continue;
        }
        let Some(start) = rest.find("oklch(") else {
            continue;
        };
        let Some(end) = rest[start..].find(")") else {
            continue;
        };
        let args = &rest[start + 6..start + end];
        let values: Vec<f32> = args
            .split(",")
            .filter_map(|value| value.trim().parse::<f32>().ok())
            .collect();
        if values.len() != 3 {
            return Err(format!("palette-entry-unreadable: {name}"));
        }
        colors.insert(name.to_string(), oklch(values[0], values[1], values[2]));
    }
    if colors.is_empty() {
        return Err("palette-register-empty: no DARK oklch entries".to_string());
    }
    Ok(colors)
}

fn oklch(lightness: f32, chroma: f32, hue_degrees: f32) -> [f32; 4] {
    let lightness = lightness as f64;
    let chroma = chroma as f64;
    let hue = (hue_degrees as f64).to_radians();
    let a = chroma * hue.cos();
    let b = chroma * hue.sin();

    let l_ = lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);

    let linear = [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
    ];
    [
        encode(linear[0]),
        encode(linear[1]),
        encode(linear[2]),
        1.0,
    ]
}

fn encode(channel: f64) -> f32 {
    let encoded = if channel <= 0.003_130_8 {
        12.92 * channel
    } else {
        1.055 * channel.clamp(0.0, 1.0).powf(1.0 / 2.4) - 0.055
    };
    ((encoded.clamp(0.0, 1.0) * 255.0).round() as f32) / 255.0
}
