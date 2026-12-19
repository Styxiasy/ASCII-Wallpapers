//! ASCII Wallpapers - animated ASCII art wallpapers with live generated music,
//! ambient sound, image-to-ASCII conversion and video export.
//!
//! The whole binary is safe Rust: `#![forbid(unsafe_code)]`.
//!
//! Headless render modes (also used by CI as a smoke test):
//!   ascii-wallpapers --contact-sheet out.png
//!   ascii-wallpapers --render <scene> out.png [width] [height] [time]

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod canvas;
mod export;
mod font;
mod image_ascii;
mod mathx;
mod panels;
mod panels_media;
mod scenes;
mod security;
mod ui;
mod wallpaper;

/// Write a line to stdout without panicking when no console is attached
/// (GUI-subsystem builds on Windows can have invalid standard handles).
fn out_line(msg: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{msg}");
}

/// Write a line to stderr without panicking when no console is attached.
fn err_line(msg: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{msg}");
}

fn save_png(pixels: &[u32], w: usize, h: usize, path: &str) -> Result<(), String> {
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in pixels {
        rgb.push(((p >> 16) & 0xff) as u8);
        rgb.push(((p >> 8) & 0xff) as u8);
        rgb.push((p & 0xff) as u8);
    }
    let img = image::RgbImage::from_raw(w as u32, h as u32, rgb).ok_or("Bad image buffer.")?;
    img.save(path).map_err(|e| format!("Cannot write {path}: {e}"))
}

fn render_scene_pixels(scene: usize, w: usize, h: usize, t: f32) -> Vec<u32> {
    let mut pixels = vec![0u32; w * h];
    let f = scenes::SCENES[scene.min(scenes::SCENES.len() - 1)].f;
    let params = canvas::RenderParams::default();
    canvas::render_field(f, &params, &mut pixels, w, h, t);
    pixels
}

fn contact_sheet(path: &str) -> Result<(), String> {
    let cols = 6usize;
    let tw = 304usize;
    let th = 168usize;
    let rows = (scenes::SCENES.len() + cols - 1) / cols;
    let w = cols * tw;
    let h = rows * th;
    let mut sheet = vec![0u32; w * h];
    for (i, sc) in scenes::SCENES.iter().enumerate() {
        let thumb = render_scene_pixels(i, tw, th, 12.0);
        let ox = (i % cols) * tw;
        let oy = (i / cols) * th;
        for y in 0..th {
            let dst = (oy + y) * w + ox;
            sheet[dst..dst + tw].copy_from_slice(&thumb[y * tw..y * tw + tw]);
        }
        let _ = sc;
    }
    save_png(&sheet, w, h, path)?;
    out_line(&format!("contact sheet: {} scenes, {}x{} -> {path}", scenes::SCENES.len(), w, h));
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--contact-sheet" {
        if let Err(e) = contact_sheet(&args[2]) {
            err_line(&format!("contact sheet failed: {e}"));
            std::process::exit(1);
        }
        return;
    }
    if args.len() >= 4 && args[1] == "--render" {
        let scene: usize = args[2].parse().unwrap_or(0);
        let w: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1280);
        let h: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(720);
        let t: f32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(8.0);
        let pixels = render_scene_pixels(scene, w, h, t);
        if let Err(e) = save_png(&pixels, w, h, &args[3]) {
            err_line(&format!("render failed: {e}"));
            std::process::exit(1);
        }
        out_line(&format!("rendered scene {scene} ({}) at {w}x{h} -> {}", scenes::SCENES[scene.min(scenes::SCENES.len() - 1)].name, args[3]));
        return;
    }
    if args.len() >= 4 && args[1] == "--ui" {
        let tab: u8 = args[2].parse().unwrap_or(0);
        let (fb, w, h) = app::render_still(tab);
        if let Err(e) = save_png(&fb, w, h, &args[3]) {
            err_line(&format!("ui render failed: {e}"));
            std::process::exit(1);
        }
        out_line(&format!("ui tab {tab} rendered at {w}x{h} -> {}", args[3]));
        return;
    }
    if let Err(e) = app::run() {
        err_line(&format!("ASCII Wallpapers: {e}"));
        std::process::exit(1);
    }
}
