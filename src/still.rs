//! One frame written to a file, offscreen: no window, no compositor, no desktop.
//!
//! The grid, the sidebar and the rail are painted by the same `App::paint` the window uses, into a texture instead of
//! a surface, and read back. A still is evidence of the drawing, not of the motion: motion is measured in
//! `reports/speed.json` by frame times, because one picture cannot show an ease.

use crate::app::App;
use crate::render::{Painter, Renderer};

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 800;

pub fn render(app: &mut App, path: &str) -> Result<String, String> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .map_err(|error| format!("adapter-absent: {error}"))?;
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|error| format!("device-absent: {error}"))?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("still"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let renderer = Renderer::new(&device, format);
    let mut painter = Painter::default();
    app.paint(&mut painter, WIDTH as f32, HEIGHT as f32);
    renderer.draw(
        &device,
        &queue,
        &view,
        &painter,
        WIDTH as f32,
        HEIGHT as f32,
    );

    let bytes_per_row = WIDTH * 4;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("still readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("still copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(HEIGHT),
            },
        },
        size,
    );
    queue.submit(Some(encoder.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|error| format!("device-poll: {error}"))?;
    let data = slice
        .get_mapped_range()
        .map_err(|error| format!("map-failed: {error}"))?
        .to_vec();
    buffer.unmap();
    if path.to_lowercase().ends_with(".png") {
        write_png(path, &data)?;
    } else {
        write_bmp(path, &data)?;
    }
    Ok(format!(
        "still {WIDTH}x{HEIGHT} {} quads -> {path}",
        painter.vertices.len()
    ))
}

/// A 24-bit BMP, written bottom-up. No encoder crate, so the still depends on nothing that is not already here.
fn write_bmp(path: &str, rgba: &[u8]) -> Result<(), String> {
    let width = WIDTH as usize;
    let height = HEIGHT as usize;
    let stride = width * 3;
    let pad = (4 - stride % 4) % 4;
    let image = (stride + pad) * height;
    let size = 54 + image;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(image as u32).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..height).rev() {
        for x in 0..width {
            let index = (y * width + x) * 4;
            out.push(rgba[index + 2]);
            out.push(rgba[index + 1]);
            out.push(rgba[index]);
        }
        out.extend(std::iter::repeat_n(0u8, pad));
    }
    std::fs::write(path, out).map_err(|error| format!("still-write-failed: {error}"))
}

/// Downscale a 24/32-bit BMP window capture to a viewable PNG.
pub fn preview_bmp(input: &str, output: &str, max_width: u32) -> Result<String, String> {
    let bytes =
        std::fs::read(input).map_err(|error| format!("preview-read-failed: {input}: {error}"))?;
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Err("preview-not-bmp".to_string());
    }
    let offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap());
    let height_raw = i32::from_le_bytes(bytes[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());
    if width <= 0 || height_raw == 0 || (bpp != 24 && bpp != 32) {
        return Err("preview-bmp-format".to_string());
    }
    let width = width as usize;
    let height = height_raw.unsigned_abs() as usize;
    let top_down = true;
    let channels = (bpp / 8) as usize;
    let stride = (width * channels).div_ceil(4) * 4;
    let scale = (width as u32).div_ceil(max_width).max(1) as usize;
    let out_w = (width / scale).max(1);
    let out_h = (height / scale).max(1);
    let mut rgba = vec![0u8; out_w * out_h * 4];
    for y in 0..out_h {
        for x in 0..out_w {
            let sx = (x * scale).min(width - 1);
            let sy = (y * scale).min(height - 1);
            let row = if top_down { sy } else { height - 1 - sy };
            let index = offset + row * stride + sx * channels;
            if index + 2 >= bytes.len() {
                return Err("preview-bmp-truncated".to_string());
            }
            let out = (y * out_w + x) * 4;
            rgba[out] = bytes[index + 2];
            rgba[out + 1] = bytes[index + 1];
            rgba[out + 2] = bytes[index];
            rgba[out + 3] = 255;
        }
    }
    write_png_size(output, &rgba, out_w as u32, out_h as u32)?;
    Ok(format!("preview {out_w}x{out_h} -> {output}"))
}

/// Crop and downscale a BMP window capture to a viewable PNG.
pub fn preview_bmp_crop(
    input: &str,
    output: &str,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    max_width: u32,
) -> Result<String, String> {
    let bytes =
        std::fs::read(input).map_err(|error| format!("preview-read-failed: {input}: {error}"))?;
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Err("preview-not-bmp".to_string());
    }
    let offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap());
    let height_raw = i32::from_le_bytes(bytes[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());
    if width <= 0 || height_raw == 0 || (bpp != 24 && bpp != 32) {
        return Err("preview-bmp-format".to_string());
    }
    let width = width as usize;
    let height = height_raw.unsigned_abs() as usize;
    let top_down = true;
    let channels = (bpp / 8) as usize;
    let stride = (width * channels).div_ceil(4) * 4;
    let crop_x = (x as usize).min(width.saturating_sub(1));
    let crop_y = (y as usize).min(height.saturating_sub(1));
    let crop_w = (w as usize).min(width - crop_x).max(1);
    let crop_h = (h as usize).min(height - crop_y).max(1);
    let scale = (crop_w as u32).div_ceil(max_width).max(1) as usize;
    let out_w = (crop_w / scale).max(1);
    let out_h = (crop_h / scale).max(1);
    let mut rgba = vec![0u8; out_w * out_h * 4];
    for row_out in 0..out_h {
        for column_out in 0..out_w {
            let sx = crop_x + (column_out * scale).min(crop_w - 1);
            let row = if top_down {
                crop_y + (row_out * scale).min(crop_h - 1)
            } else {
                height - crop_y - crop_h + (row_out * scale).min(crop_h - 1)
            };
            let index = offset + row * stride + sx * channels;
            if index + 2 >= bytes.len() {
                return Err("preview-bmp-truncated".to_string());
            }
            let out = (row_out * out_w + column_out) * 4;
            rgba[out] = bytes[index + 2];
            rgba[out + 1] = bytes[index + 1];
            rgba[out + 2] = bytes[index];
            rgba[out + 3] = 255;
        }
    }
    write_png_size(output, &rgba, out_w as u32, out_h as u32)?;
    Ok(format!("preview {out_w}x{out_h} -> {output}"))
}

/// A PNG with uncompressed deflate blocks, so a still is viewable without a new dependency.
fn write_png(path: &str, rgba: &[u8]) -> Result<(), String> {
    write_png_size(path, rgba, WIDTH, HEIGHT)
}

/// A PNG at an arbitrary size, for a downscaled window capture.
fn write_png_size(path: &str, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
    let w = width as usize;
    let h = height as usize;
    let mut raw: Vec<u8> = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let index = (y * w + x) * 4;
            raw.push(rgba[index]);
            raw.push(rgba[index + 1]);
            raw.push(rgba[index + 2]);
        }
    }
    let mut zlib: Vec<u8> = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (index, block) in blocks.iter().enumerate() {
        zlib.push(if index + 1 == blocks.len() { 1 } else { 0 });
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for byte in &raw {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
    fn crc32(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xffff_ffff;
        for byte in data {
            crc ^= *byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc_input: Vec<u8> = Vec::with_capacity(4 + data.len());
        crc_input.extend_from_slice(kind);
        crc_input.extend_from_slice(data);
        out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
    }
    let mut out: Vec<u8> = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr: Vec<u8> = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).map_err(|error| format!("still-write-failed: {error}"))
}
