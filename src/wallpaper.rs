//! Desktop wallpaper helper: render the current scene to a PNG and apply it
//! with OS commands (no unsafe code).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::app::Settings;
use crate::canvas;
use crate::scenes;

pub fn wallpaper_dir() -> PathBuf {
    let base = dirs_config();
    let d = base.join("wallpaper");
    let _ = fs::create_dir_all(&d);
    d
}

fn dirs_config() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(p) = std::env::var("APPDATA") {
            return PathBuf::from(p).join("ASCII-Wallpapers");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("ASCII-Wallpapers");
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("ascii-wallpapers");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config").join("ascii-wallpapers");
        }
    }
    PathBuf::from(".").join("ASCII-Wallpapers")
}

pub fn render_png(set: &Settings, scene_idx: usize, custom_pixels: Option<&[u32]>, custom_w: usize, custom_h: usize, time: f32) -> Result<PathBuf, String> {
    let (w, h) = set.export_dims();
    let mut pixels = vec![0u32; w * h];
    if set.custom_mode {
        if let Some(src) = custom_pixels {
            canvas::render_custom_image(src, custom_w, custom_h, set, &mut pixels, w, h);
        } else {
            return Err("No custom image loaded.".into());
        }
    } else {
        let f = scenes::SCENES[scene_idx.min(scenes::SCENES.len() - 1)].f;
        canvas::render_field(f, &set.render_params(), &mut pixels, w, h, time);
    }
    let path = wallpaper_dir().join("ascii_wallpaper.png");
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in &pixels {
        rgb.push(((p >> 16) & 0xff) as u8);
        rgb.push(((p >> 8) & 0xff) as u8);
        rgb.push((p & 0xff) as u8);
    }
    let img = image::RgbImage::from_raw(w as u32, h as u32, rgb).ok_or("Bad image buffer.")?;
    img.save(&path).map_err(|e| format!("Cannot write wallpaper PNG: {e}"))?;
    Ok(path)
}

pub fn apply_file(path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let ps = format!(
            "Add-Type -MemberDefinition '[DllImport(\"user32.dll\",SetLastError=true)] public static extern bool SystemParametersInfoW(int uAction,int uParam,string lpvParam,int fuWinIni);' -Name U -Namespace W; [W.U]::SystemParametersInfoW(20,0,'{}',3)",
            path.display().to_string().replace('\'', "''")
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps])
            .output()
            .map_err(|e| format!("powershell: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"System Events\" to tell every desktop to set picture to \"{}\"",
            path.display()
        );
        let out = Command::new("osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| format!("osascript: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let p = path.display().to_string();
        let mut ok = false;
        for (prog, args) in [
            ("gsettings", vec!["set", "org.gnome.desktop.background", "picture-uri", &format!("file://{}", p)]),
            ("gsettings", vec!["set", "org.gnome.desktop.background", "picture-uri-dark", &format!("file://{}", p)]),
        ] {
            if Command::new(prog).args(&args).status().map(|s| s.success()).unwrap_or(false) {
                ok = true;
            }
        }
        if !ok {
            // try feh / nitrogen as fallback
            if Command::new("feh").args(["--bg-scale", &p]).status().map(|s| s.success()).unwrap_or(false) {
                ok = true;
            } else if Command::new("nitrogen").args(["--set-scaled", &p]).status().map(|s| s.success()).unwrap_or(false) {
                ok = true;
            }
        }
        if ok { Ok(()) } else { Err("No supported wallpaper tool found (gsettings/feh/nitrogen).".into()) }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = path;
        Err("Wallpaper apply is not supported on this platform.".into())
    }
}

pub fn render_and_apply(set: &Settings, scene_idx: usize, custom_pixels: Option<&[u32]>, custom_w: usize, custom_h: usize, time: f32) -> Result<(), String> {
    let path = render_png(set, scene_idx, custom_pixels, custom_w, custom_h, time)?;
    apply_file(&path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_wallpaper_png() {
        let set = Settings::default();
        let p = render_png(&set, 0, None, 0, 0, 1.0).unwrap();
        assert!(p.exists());
    }
}
