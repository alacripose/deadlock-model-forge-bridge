//! Real text: Microsoft Segoe UI, rasterized by swash.
//!
//! The family design register declares no font file, so this is the licensed text font
//! already on this machine. Every glyph is shaped from the font, never drawn by hand.
//! Line height and advance come from the font metrics, not from a guessed cell.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use swash::scale::image::Image;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::Format;

pub const FONT_PATH: &str = "C:/Windows/Fonts/segoeui.ttf";
pub const FONT_LICENCE: &str =
    "Microsoft Segoe UI, licensed with Windows under the Microsoft Software License Terms";
pub const FONT_DIGEST: &str =
    "blake3:f0215d5f6bfcc916038c987a6dff051f80109f472021130ca049d050026ff665";

pub struct Font {
    data: Vec<u8>,
    offset: u32,
    key: swash::CacheKey,
    path: String,
    digest: String,
    licence: String,
}

static FONT: OnceLock<Font> = OnceLock::new();
static SCALE: OnceLock<Mutex<ScaleContext>> = OnceLock::new();
static CACHE: OnceLock<Mutex<HashMap<(u32, u32), Image>>> = OnceLock::new();

pub fn init(path: &str, licence: &str) -> Result<(), String> {
    let data = std::fs::read(path).map_err(|error| format!("font-unreadable: {path}: {error}"))?;
    let digest = format!("blake3:{}", blake3::hash(&data).to_hex());
    let font = swash::FontRef::from_index(&data, 0)
        .ok_or_else(|| format!("font-unreadable: {path} is not a font"))?;
    let offset = font.offset;
    let key = font.key;
    let loaded = Font {
        data,
        offset,
        key,
        path: path.to_string(),
        digest,
        licence: licence.to_string(),
    };
    let _ = FONT.set(loaded);
    Ok(())
}

pub fn loaded() -> &'static Font {
    FONT.get()
        .unwrap_or_else(|| panic!("font-not-loaded: {}", FONT_PATH))
}

pub fn size_for(scale: f32) -> f32 {
    (7.0 * scale).max(6.0)
}

pub fn width(text: &str, scale: f32) -> f32 {
    loaded().width(text, size_for(scale))
}

pub fn advance(character: char, size: f32) -> f32 {
    loaded().advance(character, size)
}

pub fn metrics(size: f32) -> swash::Metrics {
    loaded().metrics(size)
}

#[allow(dead_code)]
pub fn line_height(scale: f32) -> f32 {
    let size = size_for(scale);
    let metrics = metrics(size);
    (metrics.ascent + metrics.descent + metrics.leading).max(size)
}

pub fn rasterize(character: char, size: f32) -> Option<Image> {
    loaded().rasterize(character, size)
}

pub fn write_metrics(path: &str) -> std::io::Result<()> {
    let font = loaded();
    let size = size_for(1.0);
    let metrics = font.metrics(size);
    let line_height = metrics.ascent + metrics.descent + metrics.leading;
    let advance_m = font.advance(char::from_u32(77).unwrap(), size);
    let advance_i = font.advance(char::from_u32(105).unwrap(), size);
    let report = serde_json::json!({
        "schema": "bridge.font-metrics/1",
        "font": "Segoe UI",
        "path": font.path,
        "licence": font.licence,
        "digest": font.digest,
        "expected_digest": FONT_DIGEST,
        "digest_matches": font.digest == FONT_DIGEST,
        "size_px": size,
        "ascent": metrics.ascent,
        "descent": metrics.descent,
        "leading": metrics.leading,
        "line_height": line_height,
        "line_height_gt_size": line_height > size,
        "advance_M": advance_m,
        "advance_i": advance_i,
        "advance_M_gt_advance_i": advance_m > advance_i,
        "note": "Measured from the font metrics at the bridge label size; no hand-drawn cell."
    });
    let text = serde_json::to_string_pretty(&report).unwrap_or_default()
        + "
";
    std::fs::write(path, text)
}

impl Font {
    fn as_ref(&self) -> swash::FontRef<'_> {
        swash::FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }

    pub fn metrics(&self, size: f32) -> swash::Metrics {
        self.as_ref().metrics(&[]).scale(size)
    }

    pub fn advance(&self, character: char, size: f32) -> f32 {
        let font = self.as_ref();
        let glyph = font.charmap().map(character);
        font.glyph_metrics(&[]).scale(size).advance_width(glyph)
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars()
            .map(|character| self.advance(character, size))
            .sum()
    }

    pub fn rasterize(&self, character: char, size: f32) -> Option<Image> {
        let key = (character as u32, size.to_bits());
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(image) = cache.lock().unwrap().get(&key) {
            return Some(image.clone());
        }
        let context = SCALE.get_or_init(|| Mutex::new(ScaleContext::new()));
        let mut context = context.lock().unwrap();
        let font = self.as_ref();
        let mut scaler = context.builder(font).size(size).hint(true).build();
        let glyph = font.charmap().map(character);
        let image = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .render(&mut scaler, glyph)?;
        cache.lock().unwrap().insert(key, image.clone());
        Some(image)
    }
}
