//! Defensive limits and hardening helpers.
//!
//! The app is fully offline: it has no network code, no auto-update, no
//! dynamic library loading and no unsafe code (`#![forbid(unsafe_code)]` in
//! main.rs). Every external input (image files, the settings file, export
//! names, frame counts, resolution presets) is validated and clamped here.

use std::path::{Path, PathBuf};

use image::RgbImage;

use crate::image_ascii;

/// Maximum size of a user image file.
pub const MAX_IMAGE_BYTES: u64 = 64 * 1024 * 1024;
/// Maximum side length of a user image.
pub const MAX_IMAGE_SIDE: u32 = 8192;
/// Maximum pixel count of a user image (decompression bomb guard).
pub const MAX_IMAGE_PIXELS: u64 = 40_000_000;
/// Maximum frame count for video export.
pub const MAX_FRAMES: u32 = 36_000;
/// Maximum size of the settings file we are willing to parse.
pub const MAX_SETTINGS_BYTES: u64 = 64 * 1024;
/// Maximum length of an export file name.
pub const MAX_FILENAME_LEN: usize = 80;

/// Export resolutions (width, height). Only these values are accepted.
pub const RESOLUTIONS: &[(u32, u32, &str)] = &[
    (1280, 720, "720p"),
    (1920, 1080, "1080p"),
    (2560, 1440, "1440p"),
    (3840, 2160, "4K"),
];

pub const FPS_CHOICES: &[u32] = &[24, 30, 60];

pub fn check_dimensions(w: u32, h: u32) -> Result<(), String> {
    if w == 0 || h == 0 {
        return Err("Image has no pixels.".to_string());
    }
    if w > MAX_IMAGE_SIDE || h > MAX_IMAGE_SIDE {
        return Err(format!("Image side is too large. Limit is {MAX_IMAGE_SIDE} px."));
    }
    if w as u64 * h as u64 > MAX_IMAGE_PIXELS {
        return Err("Image has too many pixels.".to_string());
    }
    Ok(())
}

/// Load and validate an image file (allowlist, size cap, dimension cap).
pub fn load_image_secure(path: &Path) -> Result<RgbImage, String> {
    image_ascii::decode_limited(path, MAX_IMAGE_BYTES)
}

/// Clean a user supplied export name. Keeps ASCII letters, digits, '-', '_',
/// '.', ' '. Everything else is removed. Path separators can never survive.
pub fn sanitize_filename(name: &str) -> String {
    let mut out: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.'))
        .take(MAX_FILENAME_LEN)
        .collect();
    let trimmed = out.trim_matches(|c: char| c == '.' || c == ' ' || c == '-').to_string();
    out = trimmed;
    if out.is_empty() {
        out = "ascii_wallpaper".to_string();
    }
    out
}

/// Build a final output path inside `dir`: sanitized stem + forced extension.
/// Refuses non-allowlisted extensions.
pub fn export_path(dir: &Path, name: &str, ext: &str) -> PathBuf {
    let ext = match ext.to_ascii_lowercase().as_str() {
        "avi" => "avi",
        "mp4" => "mp4",
        _ => "avi",
    };
    let mut stem = sanitize_filename(name);
    // Drop a trailing extension in the stem so "x.avi" + avi does not become
    // "x.avi.avi".
    if let Some(dot) = stem.rfind('.') {
        if dot > 0 {
            stem.truncate(dot);
        }
    }
    if stem.is_empty() {
        stem = "ascii_wallpaper".to_string();
    }
    dir.join(format!("{stem}.{ext}"))
}

/// Clamp a frame count from the UI or settings to the supported range.
pub fn clamp_frames(n: u32) -> u32 {
    n.clamp(1, MAX_FRAMES)
}

pub fn clamp_resolution(idx: usize) -> usize {
    idx.min(RESOLUTIONS.len() - 1)
}

pub fn clamp_fps(idx: usize) -> usize {
    idx.min(FPS_CHOICES.len() - 1)
}

/// Directory for the settings file, chosen without reading the registry.
pub fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("ASCII-Wallpapers");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("ascii-wallpapers");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home).join(".config").join("ascii-wallpapers");
        }
    }
    std::env::temp_dir().join("ascii-wallpapers")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

/// Read the settings file with a size cap. Returns None on any problem.
pub fn read_settings_limited() -> Option<String> {
    use std::io::Read;
    let p = settings_path();
    let meta = std::fs::metadata(&p).ok()?;
    if !meta.is_file() || meta.len() > MAX_SETTINGS_BYTES {
        return None;
    }
    let f = std::fs::File::open(&p).ok()?;
    let mut s = String::new();
    f.take(MAX_SETTINGS_BYTES).read_to_string(&mut s).ok()?;
    Some(s)
}

/// Write the settings file atomically (temp file + rename).
pub fn write_settings_atomic(json: &str) -> std::io::Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join("settings.json.tmp");
    let dst = dir.join("settings.json");
    std::fs::write(&tmp, json.as_bytes())?;
    match std::fs::rename(&tmp, &dst) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_strips_traversal_and_bad_chars() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "etcpasswd");
        assert_eq!(sanitize_filename("my:wall?paper*"), "mywallpaper");
        assert_eq!(sanitize_filename("   ..."), "ascii_wallpaper");
        assert_eq!(sanitize_filename(""), "ascii_wallpaper");
        assert_eq!(sanitize_filename("night rain 01"), "night rain 01");
    }

    #[test]
    fn export_path_forces_extension() {
        let p = export_path(Path::new("/tmp/out"), "scene.avi", "avi");
        assert_eq!(p, Path::new("/tmp/out/scene.avi"));
        let p = export_path(Path::new("/tmp/out"), "../../evil", "mp4");
        assert_eq!(p, Path::new("/tmp/out/evil.mp4"));
        let p = export_path(Path::new("/tmp/out"), "x", "exe");
        assert_eq!(p, Path::new("/tmp/out/x.avi"));
    }

    #[test]
    fn limits() {
        assert!(check_dimensions(0, 10).is_err());
        assert!(check_dimensions(9000, 10).is_err());
        assert!(check_dimensions(8000, 8000).is_err()); // 64M pixels > cap
        assert!(check_dimensions(1920, 1080).is_ok());
        assert_eq!(clamp_frames(0), 1);
        assert_eq!(clamp_frames(999_999), MAX_FRAMES);
    }
}
