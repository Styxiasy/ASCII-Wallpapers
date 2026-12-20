//! ASCII Wallpapers - animated ASCII art wallpapers with live generated music,
//! ambient sound, image-to-ASCII conversion and video export.
//!
//! The whole binary is safe Rust: `#![forbid(unsafe_code)]`.
//!
//! Headless render modes (also used by CI as a smoke test):
//!   ascii-wallpapers --contact-sheet out.png
//!   ascii-wallpapers --render <scene> out.png [width] [height] [time]
//!   ascii-wallpapers --pixel <scene> out.png [width] [height] [time] [palette] [size]
//!   ascii-wallpapers --ui <tab> out.png [pixel [palette] [scene]]
//!   ascii-wallpapers --image-to-ascii <input> [output] [width] [height]
//!   ascii-wallpapers --video-to-ascii <input> <output_dir> [width] [height] [fps]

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

fn hash_pixels(pixels: &[u32]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in pixels {
        for b in p.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn render_scene_pixels(scene: usize, w: usize, h: usize, t: f32) -> Vec<u32> {
    let params = canvas::RenderParams::default();
    render_scene_with(scene, &params, w, h, t)
}

fn render_scene_with(scene: usize, params: &canvas::RenderParams, w: usize, h: usize, t: f32) -> Vec<u32> {
    let mut pixels = vec![0u32; w * h];
    let f = scenes::SCENES[scene.min(scenes::SCENES.len() - 1)].f;
    canvas::render_field(f, params, &mut pixels, w, h, t);
    pixels
}

/// Palette index from a name ("pico", "sweetie", "gameboy", "vapor"
/// or "scene") or a plain index.
fn palette_arg(s: &str) -> usize {
    let n = canvas::PIXEL_PALETTES.len();
    if let Ok(i) = s.parse::<usize>() {
        return i.min(n - 1);
    }
    let key = s.to_ascii_lowercase().replace(['-', ' ', '_'], "");
    for (i, (name, _)) in canvas::PIXEL_PALETTES.iter().enumerate() {
        let name = name.to_ascii_lowercase().replace([' ', '_'], "");
        if name.starts_with(&key) {
            return i;
        }
    }
    0
}

/// Pixel block size index from a name ("fine", "classic", "chunky") or index.
fn pixel_size_arg(s: &str) -> usize {
    if let Ok(i) = s.parse::<usize>() {
        return i.min(canvas::PIXEL_SIZES.len() - 1);
    }
    let lo = s.to_ascii_lowercase();
    if lo.starts_with('f') {
        0
    } else if lo.starts_with("ch") {
        2
    } else {
        1
    }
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
    out_line(&format!(
        "contact sheet: {} scenes, {}x{} -> {path}",
        scenes::SCENES.len(),
        w,
        h
    ));
    Ok(())
}

/// Convert a single image file to an ASCII-rendered PNG.
fn image_to_ascii_png(input: &str, output: &str, w: usize, h: usize) -> Result<(), String> {
    let art = image_ascii::CustomArt::from_path(std::path::Path::new(input))?;
    let params = canvas::RenderParams {
        custom_anim: false,
        parallax: false,
        ..canvas::RenderParams::default()
    };
    let mut pixels = vec![0u32; w * h];
    canvas::render_custom(&art, &params, &mut pixels, w, h, 0.0);
    save_png(&pixels, w, h, output)
}

/// Convert a video to ASCII art frames using ffmpeg for frame extraction.
fn video_to_ascii(
    input: &str,
    output_dir: &str,
    width: usize,
    height: usize,
    fps: u32,
) -> Result<(), String> {
    // Validate output directory.
    let out_dir = std::path::Path::new(output_dir);
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create output dir: {e}"))?;

    // Create a temp directory for extracted frames.
    let temp_dir = std::env::temp_dir().join("ascii-video-frames");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("Cannot create temp dir: {e}"))?;

    // Extract frames using ffmpeg.
    let frame_pattern = temp_dir.join("frame_%04d.png");
    let frame_pattern_str = frame_pattern.to_str().ok_or("Bad temp path.")?;
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        input,
        "-vf",
        &format!("fps={fps}"),
        "-q:v",
        "2",
        frame_pattern_str,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let status = cmd
        .status()
        .map_err(|_| "ffmpeg is required for video-to-ascii. Install ffmpeg and retry.".to_string())?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(&temp_dir);
        return Err("ffmpeg failed to extract frames from the video.".to_string());
    }

    // List extracted frames.
    let mut frames: Vec<std::path::PathBuf> = std::fs::read_dir(&temp_dir)
        .map_err(|e| format!("Cannot read temp dir: {e}"))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("png"))
                .unwrap_or(false)
        })
        .collect();
    frames.sort();

    if frames.is_empty() {
        let _ = std::fs::remove_dir_all(&temp_dir);
        return Err("No frames were extracted from the video.".to_string());
    }

    out_line(&format!("Extracted {} frames from video.", frames.len()));

    // Convert each frame to ASCII.
    let mut ascii_frames: Vec<String> = Vec::new();
    for (i, frame_path) in frames.iter().enumerate() {
        let frame_name = format!("ascii_{:05}.png", i + 1);
        let out_path = out_dir.join(&frame_name);
        let out_path_str = out_path.to_str().ok_or("Bad output path.")?;
        let frame_str = frame_path.to_str().ok_or("Bad frame path.")?;

        match image_to_ascii_png(frame_str, out_path_str, width, height) {
            Ok(()) => {
                ascii_frames.push(out_path_str.to_string());
                if (i + 1) % 10 == 0 || i + 1 == frames.len() {
                    out_line(&format!("Converted frame {}/{}", i + 1, frames.len()));
                }
            }
            Err(e) => {
                out_line(&format!("Warning: frame {} failed: {e}", i + 1));
                // Write a black placeholder so the PNG sequence stays contiguous.
                // ffmpeg's %05d pattern stops at the first missing file.
                let placeholder = vec![0u32; width * height];
                if let Err(e2) = save_png(&placeholder, width, height, out_path_str) {
                    out_line(&format!("Warning: placeholder for frame {} failed: {e2}", i + 1));
                } else {
                    ascii_frames.push(out_path_str.to_string());
                }
            }
        }
    }

    // Clean up temp dir.
    let _ = std::fs::remove_dir_all(&temp_dir);

    if ascii_frames.is_empty() {
        return Err("No frames were converted.".to_string());
    }

    out_line(&format!(
        "Converted {} frames to ASCII. Output: {}",
        ascii_frames.len(),
        output_dir
    ));

    // Try to encode back to video using ffmpeg.
    let ascii_pattern = out_dir.join("ascii_%05d.png");
    let ascii_pattern_str = ascii_pattern.to_str().ok_or("Bad pattern path.")?;
    let video_out = out_dir.join("ascii_output.mp4");
    let video_out_str = video_out.to_str().ok_or("Bad video path.")?;

    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-framerate",
        &fps.to_string(),
        "-i",
        ascii_pattern_str,
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        video_out_str,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.status() {
        Ok(status) if status.success() => {
            out_line(&format!("Encoded video: {video_out_str}"));
        }
        _ => {
            out_line("Note: ffmpeg video encoding skipped (ffmpeg may not support libx264). PNG frames are available.");
        }
    }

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
    if args.len() >= 2 && args[1] == "--scene-hashes" {
        let w: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(128);
        let h: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(72);
        let t: f32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(8.0);
        for i in 0..scenes::SCENES.len() {
            let pixels = render_scene_pixels(i, w, h, t);
            out_line(&format!("{i} {}", hash_pixels(&pixels)));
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
        out_line(&format!(
            "rendered scene {scene} ({}) at {w}x{h} -> {}",
            scenes::SCENES[scene.min(scenes::SCENES.len() - 1)].name,
            args[3]
        ));
        return;
    }
    if args.len() >= 4 && args[1] == "--pixel" {
        let scene: usize = args[2].parse().unwrap_or(0);
        let w: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1280);
        let h: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(720);
        let t: f32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(6.0);
        let pal = args.get(7).map(|s| palette_arg(s)).unwrap_or(0);
        let size = args.get(8).map(|s| pixel_size_arg(s)).unwrap_or(1);
        let params = canvas::RenderParams {
            render_mode: 1,
            pixel_palette: pal,
            pixel_size: size,
            ..canvas::RenderParams::default()
        };
        let pixels = render_scene_with(scene, &params, w, h, t);
        if let Err(e) = save_png(&pixels, w, h, &args[3]) {
            err_line(&format!("pixel render failed: {e}"));
            std::process::exit(1);
        }
        out_line(&format!(
            "pixel scene {scene} ({}) [{} / {}] at {w}x{h} -> {}",
            scenes::SCENES[scene.min(scenes::SCENES.len() - 1)].name,
            canvas::PIXEL_PALETTES[pal].0,
            canvas::PIXEL_SIZES[size],
            args[3]
        ));
        return;
    }
    if args.len() >= 4 && args[1] == "--ui" {
        let tab: u8 = args[2].parse().unwrap_or(0);
        let pixel_mode = args.get(4).map(|s| s == "pixel").unwrap_or(false);
        let palette = args.get(5).map(|s| palette_arg(s)).unwrap_or(0);
        let scene = args.get(6).and_then(|s| s.parse::<usize>().ok());
        let (fb, w, h) = app::render_still(tab, pixel_mode, palette, scene);
        if let Err(e) = save_png(&fb, w, h, &args[3]) {
            err_line(&format!("ui render failed: {e}"));
            std::process::exit(1);
        }
        out_line(&format!("ui tab {tab} rendered at {w}x{h} -> {}", args[3]));
        return;
    }
    if args.len() >= 3 && args[1] == "--image-to-ascii" {
        let input = &args[2];
        let output = args.get(3).map(|s| s.as_str()).unwrap_or("ascii_output.png");
        let w: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1280);
        let h: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(720);
        if let Err(e) = image_to_ascii_png(input, output, w, h) {
            err_line(&format!("image-to-ascii failed: {e}"));
            std::process::exit(1);
        }
        out_line(&format!("image-to-ascii: {input} -> {output}"));
        return;
    }
    if args.len() >= 3 && args[1] == "--video-to-ascii" {
        let input = &args[2];
        let output_dir = args.get(3).map(|s| s.as_str()).unwrap_or("ascii_frames");
        let w: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1280);
        let h: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(720);
        let fps: u32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(30);
        if let Err(e) = video_to_ascii(input, output_dir, w, h, fps) {
            err_line(&format!("video-to-ascii failed: {e}"));
            std::process::exit(1);
        }
        return;
    }
    if args.len() >= 4 && args[1] == "--export-video" {
        let scene: usize = args[2].parse().unwrap_or(0);
        let output = args[3].as_str();
        let frames: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(60);
        let format = if output.ends_with(".mp4") {
            crate::export::ExportFormat::Mp4
        } else {
            crate::export::ExportFormat::Avi
        };
        let dir = std::path::Path::new(output)
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let stem = std::path::Path::new(output)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("export");
        let params = canvas::RenderParams::default();
        let job = crate::export::build_job(
            dir,
            stem,
            format,
            scene,
            None,
            params,
            0,
            0,
            frames,
            85,
            0.0,
        );
        let progress = crate::export::spawn_export(job);
        for _ in 0..100000 {
            if progress.is_finished() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if let Some(e) = progress.take_error() {
            err_line(&format!("export failed: {e}"));
            std::process::exit(1);
        }
        if let Some(p) = progress.take_path() {
            out_line(&format!("exported -> {}", p.display()));
        }
        return;
    }
    if let Err(e) = app::run() {
        err_line(&format!("ASCII Wallpapers: {e}"));
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ascii-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn all_scenes_render_stably() {
        let manifest = env!("CARGO_MANIFEST_DIR");
        let path = std::path::Path::new(manifest).join("tests/scene_hashes.txt");
        let data = std::fs::read_to_string(&path)
            .expect("tests/scene_hashes.txt missing; run --scene-hashes to regenerate");
        let mut expected: std::collections::BTreeMap<usize, u64> = std::collections::BTreeMap::new();
        for line in data.lines() {
            let mut parts = line.split_whitespace();
            let idx: usize = parts.next().unwrap().parse().unwrap();
            let hash: u64 = parts.next().unwrap().parse().unwrap();
            expected.insert(idx, hash);
        }
        let w = 128usize;
        let h = 72usize;
        let t = 8.0f32;
        for i in 0..scenes::SCENES.len() {
            let pixels = render_scene_pixels(i, w, h, t);
            let hsh = hash_pixels(&pixels);
            if let Some(&exp) = expected.get(&i) {
                assert_eq!(hsh, exp, "scene {i} hash changed");
            } else {
                panic!("missing expected hash for scene {i}");
            }
        }
    }

    #[test]
    fn pixel_mode_renders_clean_palette_art() {
        let f = scenes::SCENES[0].f;
        let mut p = canvas::RenderParams::default();
        p.render_mode = 1;
        let (w, h) = (160usize, 120usize);
        let mut a = vec![0u32; w * h];
        let mut b = vec![0u32; w * h];
        canvas::render_field(f, &p, &mut a, w, h, 4.0);
        canvas::render_field(f, &p, &mut b, w, h, 4.0);
        assert_eq!(a, b, "pixel render must be deterministic");
        let colours: std::collections::HashSet<u32> = a.iter().copied().collect();
        assert!(colours.len() > 2, "pixel render is flat ({} colours)", colours.len());
        // A curated palette must only emit its own colours.
        p.pixel_palette = 1;
        let mut c = vec![0u32; w * h];
        canvas::render_field(f, &p, &mut c, w, h, 4.0);
        let pal = canvas::PIXEL_PALETTES[1].1;
        let leaked = c.iter().filter(|px| !pal.contains(px)).count();
        assert_eq!(leaked, 0, "pixel palette leaked {leaked} foreign colours");
    }

    #[test]
    fn image_to_ascii_produces_valid_png() {
        let dir = temp_dir("img");
        let input = dir.join("input.png");
        let output = dir.join("output.png");

        // Create a small test image.
        let img = image::RgbImage::from_fn(64, 48, |x, y| {
            image::Rgb([(x * 4) as u8, (y * 5) as u8, 128])
        });
        img.save(&input).unwrap();

        let result = image_to_ascii_png(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            160,
            120,
        );
        assert!(result.is_ok(), "image_to_ascii failed: {:?}", result.err());

        // Verify the output PNG is valid and has correct dimensions.
        let out_img = image::open(&output).expect("output is not a valid image");
        assert_eq!(out_img.width(), 160);
        assert_eq!(out_img.height(), 120);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn image_to_ascii_rejects_bad_path() {
        let dir = temp_dir("img-bad");
        let output = dir.join("output.png");
        let result = image_to_ascii_png(
            "/nonexistent/path/image.png",
            output.to_str().unwrap(),
            160,
            120,
        );
        assert!(result.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn video_to_ascii_returns_ffmpeg_not_found() {
        // Temporarily remove ffmpeg from PATH.
        let saved_path = std::env::var("PATH").unwrap_or_default();
        let empty_dir = temp_dir("empty-path");
        std::env::set_var("PATH", empty_dir.to_str().unwrap());

        let dir = temp_dir("vid");
        let input = dir.join("input.mp4");
        let output_dir = dir.join("frames");
        // Create a dummy input file so the path check passes (ffmpeg fails first).
        std::fs::write(&input, b"dummy").unwrap();

        let result = video_to_ascii(
            input.to_str().unwrap(),
            output_dir.to_str().unwrap(),
            320,
            240,
            30,
        );

        // Restore PATH.
        std::env::set_var("PATH", &saved_path);

        assert!(result.is_err(), "expected an error");
        let err = result.unwrap_err();
        assert!(
            err.contains("ffmpeg is required"),
            "expected ffmpeg-not-found message, got: {err}"
        );

        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&empty_dir);
    }
}
