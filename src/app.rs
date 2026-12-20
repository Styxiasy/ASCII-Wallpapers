//! Application state, settings persistence, input handling and the preview
//! renderer.

use std::sync::Arc;
use std::time::Instant;

use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window};
use serde::{Deserialize, Serialize};

use crate::audio::{self, Control, TRACKS};
use crate::canvas::{self, RenderParams, COLOR_MODES, RAMPS, RENDER_MODES};
use crate::export::{ExportFormat, ExportProgress};
use crate::image_ascii::{self, CustomArt};
use crate::scenes::{Sound, SCENES};
use crate::security;

pub const INIT_W: usize = 1280;
pub const INIT_H: usize = 820;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const FPS_CAPS: &[usize] = &[24, 30, 60, 120];
pub const PREVIEW_SCALES: &[&str] = &["Full", "Half"];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub scene: usize,
    pub ramp: usize,
    pub color_mode: usize,
    pub brightness: f32,
    pub contrast: f32,
    pub speed: f32,
    pub scanlines: bool,
    pub paused: bool,
    // audio
    pub music: u32,
    pub ambient: u32,
    pub master: u32,
    pub muted: bool,
    pub auto_track: bool,
    pub track_manual: usize,
    pub amb_override: usize, // 0 = auto (follow scene), else sound index
    // export
    pub res_idx: usize,
    pub exp_fps_idx: usize,
    pub frames: u32,
    pub quality: u8,
    pub export_stem: String,
    pub export_dir: String,
    pub export_format: u8,
    // performance
    pub fps_cap_idx: usize,
    pub preview_scale: usize,
    pub eco: bool,
    // custom image
    pub image_dir: String,
    pub image_path: String,
    pub custom_invert: bool,
    pub custom_anim: bool,
    pub custom_mode: bool,
    pub wallpaper_auto: bool,
    pub parallax: bool,
    pub reduced_motion: bool,
    pub render_mode: usize,
    pub pixel_palette: usize,
    pub pixel_size: usize,
    pub pixel_dither: bool,
    pub live_wallpaper: bool,
    pub auto_export: bool,
    // ui
    pub tab: u8,
    pub list_scroll: i32,
    pub img_scroll: i32,
}

impl Default for Settings {
    fn default() -> Self {
        let base = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string());
        let export_dir = std::env::current_dir()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .or_else(|| std::env::current_dir().ok())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        Self {
            scene: 0,
            ramp: 0,
            color_mode: 0,
            brightness: 1.0,
            contrast: 1.0,
            speed: 1.0,
            scanlines: true,
            paused: false,
            music: 700,
            ambient: 450,
            master: 800,
            muted: false,
            auto_track: true,
            track_manual: 0,
            amb_override: 0,
            res_idx: 1,
            exp_fps_idx: 1,
            frames: 300,
            quality: 92,
            export_stem: "ascii_wallpaper".to_string(),
            export_dir,
            export_format: 0,
            fps_cap_idx: 2,
            preview_scale: 0,
            eco: true,
            image_dir: base,
            image_path: String::new(),
            custom_invert: false,
            custom_anim: true,
            custom_mode: false,
            wallpaper_auto: false,
            parallax: true,
            reduced_motion: false,
            render_mode: 0,
            pixel_palette: 0,
            pixel_size: 1,
            pixel_dither: true,
            live_wallpaper: false,
            auto_export: false,
            tab: 0,
            list_scroll: 0,
            img_scroll: 0,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let s = security::read_settings_limited()
            .and_then(|txt| serde_json::from_str::<Settings>(&txt).ok())
            .unwrap_or_default();
        s.clamped()
    }

    pub fn clamped(mut self) -> Self {
        self.scene = self.scene.min(SCENES.len().saturating_sub(1));
        self.ramp = self.ramp.min(RAMPS.len() - 1);
        self.color_mode = self.color_mode.min(COLOR_MODES.len() - 1);
        self.render_mode = self.render_mode.min(RENDER_MODES.len() - 1);
        self.pixel_palette = self.pixel_palette.min(canvas::PIXEL_PALETTES.len() - 1);
        self.pixel_size = self.pixel_size.min(canvas::PIXEL_SIZES.len() - 1);
        self.brightness = clamp_finite(self.brightness, 0.4, 1.8, 1.0);
        self.contrast = clamp_finite(self.contrast, 0.4, 2.0, 1.0);
        self.speed = clamp_finite(self.speed, 0.1, 3.0, 1.0);
        self.music = self.music.min(1000);
        self.ambient = self.ambient.min(1000);
        self.master = self.master.min(1000);
        self.track_manual = self.track_manual.min(TRACKS.len() - 1);
        self.amb_override = self.amb_override.min(Sound::all().len() - 1);
        self.res_idx = security::clamp_resolution(self.res_idx);
        self.exp_fps_idx = security::clamp_fps(self.exp_fps_idx);
        self.frames = security::clamp_frames(self.frames);
        self.quality = self.quality.clamp(60, 100);
        self.export_format = self.export_format.min(1);
        self.fps_cap_idx = self.fps_cap_idx.min(FPS_CAPS.len() - 1);
        self.preview_scale = self.preview_scale.min(PREVIEW_SCALES.len() - 1);
        self.tab = self.tab.min(4);
        self.export_stem = truncate_str(&self.export_stem, 80);
        self.export_dir = truncate_str(&self.export_dir, 260);
        self.image_dir = truncate_str(&self.image_dir, 260);
        self.image_path = truncate_str(&self.image_path, 260);
        self.list_scroll = self.list_scroll.max(0);
        self.img_scroll = self.img_scroll.max(0);
        if self.custom_mode && self.image_path.is_empty() {
            self.custom_mode = false;
        }
        self
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = security::write_settings_atomic(&json);
        }
    }

    pub fn render_params(&self) -> RenderParams {
        RenderParams {
            ramp: self.ramp,
            color_mode: self.color_mode,
            brightness: self.brightness,
            contrast: self.contrast,
            speed: self.speed,
            custom_invert: self.custom_invert,
            custom_anim: self.custom_anim,
            parallax: self.parallax,
            reduced_motion: self.reduced_motion,
            render_mode: self.render_mode,
            pixel_palette: self.pixel_palette,
            pixel_size: self.pixel_size,
            pixel_dither: self.pixel_dither,
        }
    }
}

fn clamp_finite(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        fallback
    }
}

fn truncate_str(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

pub struct Layout {
    pub left: (i32, i32, i32, i32),
    pub center: (i32, i32, i32, i32),
    pub right: (i32, i32, i32, i32),
    pub preview: (usize, usize, usize, usize),
}

pub fn layout(w: usize, h: usize) -> Layout {
    let hh = 46i32;
    let left_w = 244i32;
    let right_w = 300i32;
    let pad = 8i32;
    let left = (pad, hh + pad, left_w, h as i32 - hh - pad * 2);
    let right = (w as i32 - right_w - pad, hh + pad, right_w, h as i32 - hh - pad * 2);
    let cx = left.0 + left.2 + pad;
    let cw = right.0 - pad - cx;
    let center = (cx, hh + pad, cw, h as i32 - hh - pad * 2);
    // preview inside the centre panel, leaving a caption strip at the bottom
    let px = (center.0 + 8).max(0) as usize;
    let py = (center.1 + 8).max(0) as usize;
    let pw = (center.2 - 16).max(0) as usize;
    let ph = (center.3 - 16 - 30).max(0) as usize;
    Layout {
        left,
        center,
        right,
        preview: (px, py, pw, ph),
    }
}

pub struct App {
    pub fb: Vec<u32>,
    pub pbuf: Vec<u32>,
    pub pbuf_w: usize,
    pub pbuf_h: usize,
    pub w: usize,
    pub h: usize,
    pub set: Settings,
    pub time: f32,
    pub frame_ms: f32,
    pub fps: f32,
    pub drag: Option<u32>,
    pub focus: Option<u32>,
    pub focus_set: bool,
    pub typed: Vec<char>,
    pub backspace: bool,
    pub enter: bool,
    pub keys: Vec<Key>,
    pub mouse_down: bool,
    pub mx: i32,
    pub my: i32,
    pub clicked: bool,
    pub wheel: f32,
    pub list_scroll_target: i32,
    pub images: Vec<String>,
    pub custom: Option<Arc<CustomArt>>,
    pub custom_name: String,
    pub custom_status: String,
    pub export: Option<ExportProgress>,
    pub export_result: String,
    pub export_progress: f32,
    pub status: String,
    pub status_t: f32,
    pub status_bad: bool,
    pub audio_ctl: Arc<Control>,
    _audio: Option<audio::AudioHandle>,
    pub audio_ok: bool,
    pub dirty: bool,
    pub save_timer: f32,
    pub blink: f32,
    pub quit: bool,
    pub active: bool,
    pub preview_w: usize,
    pub preview_h: usize,
    pub wp_busy: bool,
    pub wp_rx: Option<std::sync::mpsc::Receiver<(String, bool)>>,
    pub auto_wp_timer: f32,
    pub live_wp_timer: f32,
    pub exp_busy: bool,
    pub exp_rx: Option<std::sync::mpsc::Receiver<(String, bool)>>,
    pub auto_exp_timer: f32,
}

impl App {
    pub fn init() -> Self {
        let set = Settings::load();
        let ctl = Arc::new(Control::default());
        let audio_handle = audio::start(ctl.clone());
        let audio_ok = audio_handle.is_some();
        let mut app = Self {
            fb: vec![0; INIT_W * INIT_H],
            pbuf: Vec::new(),
            pbuf_w: 0,
            pbuf_h: 0,
            w: INIT_W,
            h: INIT_H,
            time: 0.0,
            frame_ms: 0.0,
            fps: 0.0,
            drag: None,
            focus: None,
            focus_set: false,
            typed: Vec::new(),
            backspace: false,
            enter: false,
            keys: Vec::new(),
            mouse_down: false,
            mx: 0,
            my: 0,
            clicked: false,
            wheel: 0.0,
            list_scroll_target: set.list_scroll,
            images: Vec::new(),
            custom: None,
            custom_name: String::new(),
            custom_status: String::new(),
            export: None,
            export_result: String::new(),
            export_progress: 0.0,
            status: if audio_ok {
                "Ready. Pick a wallpaper and press Play.".to_string()
            } else {
                "Audio device not available. Everything else works.".to_string()
            },
            status_t: 6.0,
            status_bad: false,
            audio_ctl: ctl,
            _audio: audio_handle,
            audio_ok,
            dirty: false,
            save_timer: 0.0,
            blink: 0.0,
            quit: false,
            active: true,
            preview_w: 0,
            preview_h: 0,
            wp_busy: false,
            wp_rx: None,
            auto_wp_timer: 0.0,
            live_wp_timer: 2.0,
            exp_busy: false,
            exp_rx: None,
            auto_exp_timer: 0.0,
            set,
        };
        // Prepare the image list lazily if a path is already stored.
        if !app.set.image_path.is_empty() && std::path::Path::new(&app.set.image_path).is_file() {
            let _ = app.load_custom_from(&app.set.image_path.clone());
        }
        app.push_audio();
        app
    }

    pub fn set_status(&mut self, msg: &str, bad: bool) {
        self.status = msg.to_string();
        self.status_t = 7.0;
        self.status_bad = bad;
    }

    pub fn dirty(&mut self) {
        self.dirty = true;
        self.save_timer = 1.5;
        if self.set.wallpaper_auto {
            self.auto_wp_timer = 1.5;
        }
    }

    pub fn current_track(&self) -> usize {
        if self.set.auto_track {
            if self.set.render_mode == 1 {
                audio::CHIPTUNE_TRACK
            } else {
                let sc = &SCENES[self.set.scene];
                audio::track_for_mood(sc.mood == crate::scenes::Mood::Calm, self.set.scene)
            }
        } else {
            self.set.track_manual.min(TRACKS.len() - 1)
        }
    }

    pub fn current_sound(&self) -> usize {
        if self.set.amb_override != 0 {
            self.set.amb_override
        } else if self.set.custom_mode {
            0
        } else {
            audio::sound_index(SCENES[self.set.scene].sound)
        }
    }

    pub fn push_audio(&self) {
        use std::sync::atomic::Ordering;
        self.audio_ctl.track.store(self.current_track(), Ordering::Relaxed);
        self.audio_ctl.sound.store(self.current_sound(), Ordering::Relaxed);
        self.audio_ctl.music.store(self.set.music, Ordering::Relaxed);
        self.audio_ctl.ambient.store(self.set.ambient, Ordering::Relaxed);
        self.audio_ctl.master.store(self.set.master, Ordering::Relaxed);
        self.audio_ctl.muted.store(self.set.muted, Ordering::Relaxed);
    }

    pub fn select_scene(&mut self, idx: usize) {
        self.set.scene = idx.min(SCENES.len() - 1);
        self.set.custom_mode = false;
        if self.set.auto_track {
            self.set.track_manual = self.current_track();
        }
        self.dirty();
        if self.set.auto_export {
            self.auto_exp_timer = 0.5;
        }
    }

    pub fn load_custom_from(&mut self, path: &str) -> bool {
        let p = std::path::Path::new(path);
        match CustomArt::from_path(p) {
            Ok(art) => {
                self.custom_status = format!(
                    "Loaded {}x{} -> ASCII grid {}x{}",
                    art.src_w, art.src_h, art.w, art.h
                );
                self.custom_name = p
                    .file_name()
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.custom = Some(Arc::new(art));
                self.set.image_path = path.to_string();
                self.dirty();
                true
            }
            Err(e) => {
                self.custom_status = format!("Error: {e}");
                self.set_status(&format!("Image rejected: {e}"), true);
                false
            }
        }
    }

    pub fn scan_images(&mut self) {
        let dir = std::path::PathBuf::from(self.set.image_dir.trim());
        if !dir.is_dir() {
            self.images.clear();
            self.custom_status = "Folder not found.".to_string();
            return;
        }
        self.images = image_ascii::scan_folder(&dir);
        self.set.img_scroll = 0;
        self.custom_status = format!("{} image(s) found.", self.images.len());
    }

    /// Read mouse and keyboard from the window.
    pub fn poll_input(&mut self, window: &Window, dt: f32) {
        let prev_down = self.mouse_down;
        let (mx, my) = window
            .get_mouse_pos(MouseMode::Discard)
            .unwrap_or((0.0, 0.0));
        self.mx = mx as i32;
        self.my = my as i32;
        self.mouse_down = window.get_mouse_down(MouseButton::Left);
        self.clicked = self.mouse_down && !prev_down;
        self.wheel = window.get_scroll_wheel().map(|(_, y)| y).unwrap_or(0.0);
        self.keys = window.get_keys_pressed(KeyRepeat::Yes);
        self.blink += dt;
        let shift = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        self.typed.clear();
        self.backspace = false;
        self.enter = false;
        if self.focus.is_some() {
            for k in &self.keys {
                match k {
                    Key::Backspace => self.backspace = true,
                    Key::Enter => self.enter = true,
                    Key::Escape => self.focus = None,
                    _ => {
                        if let Some(c) = key_char(*k, shift) {
                            self.typed.push(c);
                        }
                    }
                }
            }
        }
        self.focus_set = false;
        // Global hotkeys (only when not typing).
        if self.focus.is_none() {
            let keys = self.keys.clone();
            for k in &keys {
                match k {
                    Key::Escape => self.quit = true,
                    Key::Left => self.select_scene((self.set.scene + SCENES.len() - 1) % SCENES.len()),
                    Key::Right => self.select_scene((self.set.scene + 1) % SCENES.len()),
                    Key::Space => {
                        self.set.paused = !self.set.paused;
                        self.dirty();
                    }
                    Key::M => {
                        self.set.muted = !self.set.muted;
                        self.dirty();
                    }
                    Key::P => {
                        self.set.render_mode = (self.set.render_mode + 1) % RENDER_MODES.len();
                        self.dirty();
                    }
                    _ => {}
                }
            }
        }
        if self.clicked && self.focus.is_some() {
            // Cleared later if no text field claimed the click this frame.
        }
    }

    /// Advance clocks, render the preview into the framebuffer and draw the UI.
    pub fn update(&mut self, dt: f32) -> (usize, usize) {
        // timers
        if self.time.is_finite() && dt > 0.0 {
            self.fps = if self.fps == 0.0 { 1.0 / dt } else { self.fps * 0.9 + (1.0 / dt) * 0.1 };
        }
        if !self.set.paused {
            self.time += dt * self.set.speed;
            if self.time > 1.0e7 {
                self.time = 0.0;
            }
        }
        if self.status_t > 0.0 {
            self.status_t -= dt;
        }
        if self.dirty {
            self.save_timer -= dt;
            if self.save_timer <= 0.0 {
                self.dirty = false;
                self.save_timer = 0.0;
                self.set.save();
            }
        }
        // export progress
        if let Some(exp) = &self.export {
            let done = exp.frames_done() as f32;
            self.export_progress = if exp.total > 0 { (done / exp.total as f32).min(1.0) } else { 0.0 };
            if exp.is_finished() {
                if let Some(e) = exp.take_error() {
                    self.set_status(&format!("Export failed: {e}"), true);
                    self.export_result = e;
                } else if let Some(p) = exp.take_path() {
                    self.set_status(&format!("Saved: {}", p.display()), false);
                    self.export_result = format!("Saved to {}", p.display());
                }
                self.export = None;
            }
        }
        // poll wallpaper job
        if self.wp_busy {
            let done = self.wp_rx.as_ref().and_then(|rx| rx.try_recv().ok());
            if let Some((msg, bad)) = done {
                self.set_status(&msg, bad);
                self.wp_busy = false;
                self.wp_rx = None;
            }
        }
        // poll auto-export job
        if self.exp_busy {
            let done = self.exp_rx.as_ref().and_then(|rx| rx.try_recv().ok());
            if let Some((msg, bad)) = done {
                self.set_status(&msg, bad);
                self.exp_busy = false;
                self.exp_rx = None;
            }
        }
        // auto follow scene
        if self.set.wallpaper_auto {
            if self.auto_wp_timer > 0.0 {
                self.auto_wp_timer -= dt;
                if self.auto_wp_timer <= 0.0 {
                    self.auto_wp_timer = 0.0;
                    if !self.wp_busy {
                        self.start_wallpaper();
                    }
                }
            }
        } else {
            self.auto_wp_timer = 0.0;
        }
        // live wallpaper (re-apply at a low rate)
        if self.set.live_wallpaper {
            if self.wp_busy {
                self.live_wp_timer = 0.5;
            } else {
                self.live_wp_timer -= dt;
                if self.live_wp_timer <= 0.0 {
                    self.live_wp_timer = 2.0;
                    self.start_wallpaper();
                }
            }
        } else {
            self.live_wp_timer = 0.0;
        }
        // auto export (independent)
        if self.set.auto_export {
            if self.exp_busy {
                self.auto_exp_timer = 0.5;
            } else {
                self.auto_exp_timer -= dt;
                if self.auto_exp_timer <= 0.0 {
                    self.auto_exp_timer = 1.5;
                    self.start_auto_export();
                }
            }
        } else {
            self.auto_exp_timer = 0.0;
        }
        self.push_audio();
        let layout = layout(self.w, self.h);
        // UI first (it paints the panels and the preview frame), then the
        // rendered ASCII preview is copied into the reserved centre region.
        self.draw_ui();
        self.render_preview(&layout);
        (self.w, self.h)
    }

    fn render_preview(&mut self, l: &Layout) {
        let t0 = Instant::now();
        let (px, py, pw, ph) = l.preview;
        if pw < 16 || ph < 16 {
            return;
        }
        // Preview internal resolution: Full or Half (Half is faster and lets
        // the app stay light while a game runs in the foreground).
        // ASCII snaps the internal size to whole character cells; pixel art
        // uses the exact preview size so every block stays a crisp square.
        let (rw, rh) = if self.set.render_mode == 1 {
            if self.set.preview_scale == 1 {
                ((pw / 2).max(64), (ph / 2).max(48))
            } else {
                (pw.max(64), ph.max(48))
            }
        } else if self.set.preview_scale == 1 {
            ((pw / 2 / 8 * 8).max(64), (ph / 2 / 12 * 12).max(48))
        } else {
            ((pw / 8 * 8).max(64), (ph / 12 * 12).max(48))
        };
        if self.pbuf.len() != rw * rh {
            self.pbuf = vec![0u32; rw * rh];
            self.pbuf_w = rw;
            self.pbuf_h = rh;
        }
        let params = self.set.render_params();
        self.pbuf.fill(canvas::BG_BASE);
        if self.set.custom_mode {
            if let Some(art) = self.custom.clone() {
                canvas::render_custom(&art, &params, &mut self.pbuf, rw, rh, self.time);
            }
        } else {
            let sc = &SCENES[self.set.scene];
            canvas::render_field(sc.f, &params, &mut self.pbuf, rw, rh, self.time);
        }
        // copy / upscale into the centre panel region of the framebuffer
        let (ox, oy) = (px, py);
        if rw == pw && rh == ph {
            for yy in 0..rh.min(ph) {
                let src = &self.pbuf[yy * rw..yy * rw + pw.min(rw)];
                let dst_y = oy + yy;
                if dst_y < self.h && ox + src.len() <= self.w {
                    self.fb[dst_y * self.w + ox..dst_y * self.w + ox + src.len()].copy_from_slice(src);
                }
            }
        } else {
            let sx_ratio = rw as f32 / pw as f32;
            let sy_ratio = rh as f32 / ph as f32;
            for yy in 0..ph {
                let sy = ((yy as f32 * sy_ratio) as usize).min(rh - 1);
                let dy = oy + yy;
                if dy >= self.h {
                    break;
                }
                for xx in 0..pw {
                    let sx = ((xx as f32 * sx_ratio) as usize).min(rw - 1);
                    let dx = ox + xx;
                    if dx >= self.w {
                        break;
                    }
                    self.fb[dy * self.w + dx] = self.pbuf[sy * rw + sx];
                }
            }
        }
        // fill the unused remainder of the preview frame with the base colour
        let _ = (px, py, pw, ph);
        self.preview_w = rw;
        self.preview_h = rh;
        if self.set.scanlines {
            let mut y = oy + 1;
            while y < (oy + ph).min(self.h) {
                let row = &mut self.fb[y * self.w + ox..y * self.w + (ox + pw).min(self.w)];
                for p in row.iter_mut() {
                    *p = (*p >> 1) & 0x007F_7F7F;
                }
                y += 2;
            }
        }
        // Rounded preview corners and a soft cross-fade veil when the scene
        // (or custom image mode) changes.
        {
            let key = self.set.scene as i32 + if self.set.custom_mode { 1000 } else { 0 };
            let veil = crate::ui::scene_veil(key, self.set.custom_mode);
            let rad = 10i32;
            let mask = crate::ui::C_PANEL;
            let mr = ((mask >> 16) & 0xff) as f32;
            let mg = ((mask >> 8) & 0xff) as f32;
            let mb = (mask & 0xff) as f32;
            let pw_i = pw as i32;
            let ph_i = ph as i32;
            for yy in 0..ph_i {
                let dy = oy as i32 + yy;
                if dy < 0 || dy >= self.h as i32 {
                    continue;
                }
                let yc = if yy < rad {
                    rad - yy
                } else if yy >= ph_i - rad {
                    yy - (ph_i - rad) + 1
                } else {
                    0
                };
                for xx in 0..pw_i {
                    let dx = ox as i32 + xx;
                    if dx < 0 || dx >= self.w as i32 {
                        continue;
                    }
                    let xc = if xx < rad {
                        rad - xx
                    } else if xx >= pw_i - rad {
                        xx - (pw_i - rad) + 1
                    } else {
                        0
                    };
                    let mut a = veil;
                    if xc > 0 && yc > 0 {
                        let d = ((xc * xc + yc * yc) as f32).sqrt();
                        if d > rad as f32 {
                            a = 1.0;
                        } else if d > rad as f32 - 1.6 {
                            a = a.max((d - (rad as f32 - 1.6)) / 1.6);
                        }
                    }
                    if a > 0.001 {
                        let idx = dy as usize * self.w + dx as usize;
                        let dst = self.fb[idx];
                        let r = ((dst >> 16) & 0xff) as f32;
                        let g = ((dst >> 8) & 0xff) as f32;
                        let b = (dst & 0xff) as f32;
                        let r = (r + (mr - r) * a) as u32;
                        let g = (g + (mg - g) * a) as u32;
                        let b = (b + (mb - b) * a) as u32;
                        self.fb[idx] = (r << 16) | (g << 8) | b;
                    }
                }
            }
        }
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        self.frame_ms = if self.frame_ms == 0.0 {
            ms
        } else {
            self.frame_ms * 0.9 + ms * 0.1
        };
    }

    pub fn start_export(&mut self, format: ExportFormat) {
        if self.export.is_some() {
            return;
        }
        if format == ExportFormat::Mp4 {
            // MP4 needs ffmpeg; warn early instead of failing at frame 1.
        }
        let dir = std::path::PathBuf::from(self.set.export_dir.trim());
        let job = crate::export::build_job(
            &dir,
            &self.set.export_stem,
            format,
            self.set.scene,
            if self.set.custom_mode { self.custom.clone() } else { None },
            self.set.render_params(),
            self.set.res_idx,
            self.set.exp_fps_idx,
            self.set.frames,
            self.set.quality,
            self.time,
        );
        self.export_result.clear();
        self.export_progress = 0.0;
        self.export = Some(crate::export::spawn_export(job));
        self.set_status("Export started in the background...", false);
        self.dirty();
    }

    pub fn start_wallpaper(&mut self) {
        if self.wp_busy {
            return;
        }
        let scene = self.set.scene;
        let custom = if self.set.custom_mode { self.custom.clone() } else { None };
        let params = self.set.render_params();
        let res_idx = self.set.res_idx;
        let time = self.time;
        let (tx, rx) = std::sync::mpsc::channel();
        self.wp_rx = Some(rx);
        self.wp_busy = true;
        std::thread::Builder::new()
            .name("ascii-wallpaper".into())
            .spawn(move || {
                let custom_ref = custom.as_ref().map(|a| a.as_ref());
                let r = crate::wallpaper::render_and_apply(scene, custom_ref, &params, res_idx, time);
                let (msg, bad) = match &r {
                    Ok(p) => (format!("Wallpaper set: {}", p.display()), false),
                    Err(e) => (format!("Wallpaper failed: {e}"), true),
                };
                let _ = tx.send((msg, bad));
            })
            .ok();
    }

    pub fn start_auto_export(&mut self) {
        if self.exp_busy {
            return;
        }
        let scene = self.set.scene;
        let custom = if self.set.custom_mode { self.custom.clone() } else { None };
        let params = self.set.render_params();
        let res_idx = self.set.res_idx;
        let time = self.time;
        let dir = self.set.export_dir.clone();
        let stem = self.set.export_stem.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.exp_rx = Some(rx);
        self.exp_busy = true;
        std::thread::Builder::new()
            .name("ascii-export-png".into())
            .spawn(move || {
                let custom_ref = custom.as_ref().map(|a| a.as_ref());
                let r = crate::wallpaper::export_png(scene, custom_ref, &params, res_idx, time, std::path::Path::new(&dir), &stem);
                let (msg, bad) = match &r {
                    Ok(p) => (format!("Exported: {}", p.display()), false),
                    Err(e) => (format!("Export failed: {e}"), true),
                };
                let _ = tx.send((msg, bad));
            })
            .ok();
    }

    pub fn finish(&mut self) {
        if self.dirty {
            self.set.save();
            self.dirty = false;
        }
    }
}

/// Map a minifb key to a printable ASCII character.
pub fn key_char(k: Key, shift: bool) -> Option<char> {
    let c = match k {
        Key::A => 'a', Key::B => 'b', Key::C => 'c', Key::D => 'd', Key::E => 'e',
        Key::F => 'f', Key::G => 'g', Key::H => 'h', Key::I => 'i', Key::J => 'j',
        Key::K => 'k', Key::L => 'l', Key::M => 'm', Key::N => 'n', Key::O => 'o',
        Key::P => 'p', Key::Q => 'q', Key::R => 'r', Key::S => 's', Key::T => 't',
        Key::U => 'u', Key::V => 'v', Key::W => 'w', Key::X => 'x', Key::Y => 'y',
        Key::Z => 'z',
        Key::Key0 => '0', Key::Key1 => '1', Key::Key2 => '2', Key::Key3 => '3',
        Key::Key4 => '4', Key::Key5 => '5', Key::Key6 => '6', Key::Key7 => '7',
        Key::Key8 => '8', Key::Key9 => '9',
        Key::Minus => '-', Key::Equal => '=', Key::Comma => ',', Key::Period => '.',
        Key::Slash => '/', Key::Backslash => '\\', Key::Semicolon => ';',
        Key::Apostrophe => '\'', Key::Backquote => '`', Key::LeftBracket => '[',
        Key::RightBracket => ']', Key::Space => ' ',
        _ => return None,
    };
    if shift {
        let up = match c {
            'a'..='z' => c.to_ascii_uppercase(),
            '-' => '_',
            '=' => '+',
            ',' => '<',
            '.' => '>',
            '/' => '?',
            ';' => ':',
            '\'' => '"',
            '`' => '~',
            '[' => '{',
            ']' => '}',
            '\\' => '|',
            '0' => ')',
            '1' => '!',
            '2' => '@',
            '3' => '#',
            '4' => '$',
            '5' => '%',
            '6' => '^',
            '7' => '&',
            '8' => '*',
            '9' => '(',
            other => other,
        };
        Some(up)
    } else {
        Some(c)
    }
}

/// Render one still of the UI (used by the `--ui` CLI mode and by CI to
/// check the layout without a display).
pub fn render_still(
    tab: u8,
    pixel_mode: bool,
    palette: usize,
    scene: Option<usize>,
) -> (Vec<u32>, usize, usize) {
    let mut app = App::init();
    app.w = INIT_W;
    app.h = INIT_H;
    app.fb = vec![0u32; INIT_W * INIT_H];
    app.set.tab = tab.min(4);
    if pixel_mode {
        app.set.render_mode = 1;
        app.set.pixel_palette = palette.min(canvas::PIXEL_PALETTES.len() - 1);
    }
    if let Some(s) = scene {
        app.set.scene = s.min(SCENES.len() - 1);
    }
    app.fps = 60.0;
    app.time = 8.0;
    app.mx = -20;
    app.my = -20;
    app.dirty = false; // never write settings from a headless still
    let l = layout(app.w, app.h);
    app.draw_ui();
    app.render_preview(&l);
    app.dirty = false;
    (app.fb, app.w, app.h)
}

/// Open the window and run the main loop.
pub fn run() -> Result<(), String> {
    use minifb::WindowOptions;
    let mut window = Window::new(
        "ASCII Wallpapers",
        INIT_W,
        INIT_H,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .map_err(|e| format!("Cannot create window: {e}"))?;

    let mut app = App::init();
    let mut last = Instant::now();
    let mut last_fb_update = Instant::now();

    while window.is_open() && !app.quit {
        // handle resize
        let (ww, wh) = window.get_size();
        if ww >= 320 && wh >= 240 && (ww != app.w || wh != app.h) {
            app.w = ww;
            app.h = wh;
            app.fb = vec![0u32; ww * wh];
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().clamp(0.0, 0.25);
        last = now;
        app.poll_input(&window, dt);
        app.active = window.is_active();
        let (w, h) = app.update(dt);
        window
            .update_with_buffer(&app.fb, w, h)
            .map_err(|e| format!("Display error: {e}"))?;

        // Frame pacing: the preview animates at the chosen cap; when the
        // window is inactive and eco mode is on we drop to a low rate so the
        // app does not take CPU from games or other work.
        let mut cap = FPS_CAPS[app.set.fps_cap_idx.min(FPS_CAPS.len() - 1)];
        if app.set.eco && !app.active {
            cap = 5;
        }
        let target = std::time::Duration::from_secs_f32(1.0 / cap as f32);
        let elapsed = last_fb_update.elapsed();
        if elapsed < target {
            std::thread::sleep(target - elapsed);
        }
        last_fb_update = Instant::now();
        // save settings even if a game steals focus for a long time
        if app.dirty && app.save_timer <= 0.0 {
            app.finish();
        }
    }
    app.finish();
    Ok(())
}
