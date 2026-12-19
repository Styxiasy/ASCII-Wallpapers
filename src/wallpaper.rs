//! Desktop wallpaper helper. The app renders the current scene (or converted
//! image) to a PNG in its own config folder and then asks the operating
//! system to use that file as the desktop wallpaper. No unsafe code is used:
//! the OS call goes through a small PowerShell / osascript command.

use std::path::PathBuf;
use std::process::Command;

use crate::canvas::RenderParams;
use crate::image_ascii::CustomArt;
use crate::scenes::SCENES;
use crate::security;

pub fn wallpaper_dir() -> PathBuf {
    security::config_dir().join("wallpaper")
}

/// Render the current view to `path`. Returns the path.
fn render_to_path(
    path: PathBuf,
    scene: usize,
    custom: Option<&CustomArt>,
    params: &RenderParams,
    res_idx: usize,
    time: f32,
) -> Result<PathBuf, String> {
    let (w, h, _) = security::RESOLUTIONS[security::clamp_resolution(res_idx)];
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Cannot create folder: {e}"))?;
    }
    let w = w as usize;
    let h = h as usize;
    let mut pixels = vec![0u32; w * h];
    if let Some(art) = custom {
        crate::canvas::render_custom(art, params, &mut pixels, w, h, time);
    } else {
        let sc = &SCENES[scene.min(SCENES.len() - 1)];
        crate::canvas::render_field(sc.f, params, &mut pixels, w, h, time);
    }
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in &pixels {
        rgb.push(((p >> 16) & 0xff) as u8);
        rgb.push(((p >> 8) & 0xff) as u8);
        rgb.push((p & 0xff) as u8);
    }
    let img = image::RgbImage::from_raw(w as u32, h as u32, rgb).ok_or("Bad image buffer.")?;
    img.save(&path).map_err(|e| format!("Cannot write image: {e}"))?;
    Ok(path)
}

/// Render the current view to a PNG inside the config folder. Returns the path.
pub fn render_png(
    scene: usize,
    custom: Option<&CustomArt>,
    params: &RenderParams,
    res_idx: usize,
    time: f32,
) -> Result<PathBuf, String> {
    let path = wallpaper_dir().join("ascii_wallpaper.png");
    render_to_path(path, scene, custom, params, res_idx, time)
}

/// Render the current view to a PNG in `dir`. Returns the path.
pub fn export_png(
    scene: usize,
    custom: Option<&CustomArt>,
    params: &RenderParams,
    res_idx: usize,
    time: f32,
    dir: &std::path::Path,
    stem: &str,
) -> Result<PathBuf, String> {
    let path = security::export_path(dir, stem, "png");
    render_to_path(path, scene, custom, params, res_idx, time)
}

/// Apply `path` as the desktop wallpaper on the current platform.
pub fn apply_file(path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let script = r#"
$ErrorActionPreference = 'Stop'
$p = $env:AW_WALLPAPER_PATH
if (-not (Test-Path -LiteralPath $p)) { throw 'wallpaper file missing' }
Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name WallpaperStyle -Value '10'
Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name TileWallpaper -Value '0'
Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public static class AwWallpaper { [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern bool SystemParametersInfo(int uAction, int uParam, string lpvParam, int fuWinIni); }' -ErrorAction SilentlyContinue
if (-not [AwWallpaper]::SystemParametersInfo(20, 0, $p, 3)) { exit 2 }
"#;
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script]);
        cmd.env("AW_WALLPAPER_PATH", path);
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
        let out = cmd.output().map_err(|e| format!("Cannot run PowerShell: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Wallpaper apply failed: {}", stderr.chars().take(200).collect::<String>()));
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"System Events\" to set picture of every desktop to POSIX file \"{}\"",
            path.to_string_lossy().replace('"', "\\\"")
        );
        let out = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .map_err(|e| format!("Cannot run osascript: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Wallpaper apply failed: {}", stderr.chars().take(200).collect::<String>()));
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let uri = format!("file://{}", path.to_string_lossy());
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
            .output();
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri-dark", &uri])
            .output();
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-options", "scaled"])
            .output();
        Ok(())
    }
}

pub fn render_and_apply(
    scene: usize,
    custom: Option<&CustomArt>,
    params: &RenderParams,
    res_idx: usize,
    time: f32,
) -> Result<PathBuf, String> {
    let path = render_png(scene, custom, params, res_idx, time)?;
    apply_file(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_wallpaper_png() {
        let dir = std::env::temp_dir().join("aw-wallpaper-test");
        let _ = std::fs::create_dir_all(&dir);
        let params = RenderParams::default();
        let (w, h) = (640usize, 360usize);
        let mut pixels = vec![0u32; w * h];
        crate::canvas::render_field(crate::scenes::SCENES[0].f, &params, &mut pixels, w, h, 2.0);
        let mut rgb = Vec::with_capacity(w * h * 3);
        for p in &pixels {
            rgb.push(((p >> 16) & 0xff) as u8);
            rgb.push(((p >> 8) & 0xff) as u8);
            rgb.push((p & 0xff) as u8);
        }
        let img = image::RgbImage::from_raw(w as u32, h as u32, rgb).unwrap();
        let p = dir.join("t.png");
        img.save(&p).unwrap();
        assert!(p.exists());
    }
}
