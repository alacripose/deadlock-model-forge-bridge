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

/// A PNG with uncompressed deflate blocks, so a still is viewable without a new dependency.
fn write_png(path: &str, rgba: &[u8]) -> Result<(), String> {
    const W: usize = WIDTH as usize;
    const H: usize = HEIGHT as usize;
    let mut raw: Vec<u8> = Vec::with_capacity((W * 3 + 1) * H);
    for y in 0..H {
        raw.push(0);
        for x in 0..W {
            let index = (y * W + x) * 4;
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
                crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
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
    ihdr.extend_from_slice(&WIDTH.to_be_bytes());
    ihdr.extend_from_slice(&HEIGHT.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).map_err(|error| format!("still-write-failed: {error}"))
}
