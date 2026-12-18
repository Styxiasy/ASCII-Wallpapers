//! Screen layout: header, library sidebar, preview frame, right panel tabs.

use crate::app::{layout, App, APP_VERSION, FPS_CAPS, PREVIEW_SCALES};
use crate::audio::TRACKS;
use crate::canvas::{COLOR_MODES, RAMPS};
use crate::scenes::{Mood, Sound, SCENES};
use crate::security;
use crate::ui::*;

const TABS: &[&str] = &["SCENE", "EXPORT", "AUDIO", "IMAGE", "PERF"];

pub const F_STEM: u32 = 1;
pub const F_EXPORT_DIR: u32 = 2;
pub const F_IMG_DIR: u32 = 3;
pub const F_IMG_PATH: u32 = 4;

impl App {
    pub fn draw_ui(&mut self) {
        let mut fb = std::mem::take(&mut self.fb);
        {
            let mut ui = Ui {
                buf: &mut fb,
                w: self.w,
                h: self.h,
                mx: self.mx,
                my: self.my,
                mouse_down: self.mouse_down,
                clicked: self.clicked,
                wheel: self.wheel,
            };
            self.ui_all(&mut ui);
        }
        self.fb = fb;
        // A click that no text field claimed releases the keyboard focus.
        if self.clicked && !self.focus_set {
            self.focus = None;
        }
    }

    fn ui_all(&mut self, ui: &mut Ui) {
        let l = layout(ui.w, ui.h);
        ui.rect(0, 0, ui.w as i32, ui.h as i32, C_BG);
        self.ui_header(ui);
        self.ui_library(ui, &l);
        self.ui_center(ui, &l);
        self.ui_right(ui, &l);
    }

    fn ui_header(&mut self, ui: &mut Ui) {
        let w = ui.w as i32;
        ui.rect(0, 0, w, 46, C_PANEL);
        ui.rect(0, 45, w, 1, C_BORDER);
        // brand mark: three coloured cells
        ui.rect(14, 12, 6, 6, C_ACCENT);
        ui.rect(22, 12, 6, 6, 0x007A_E0_FF);
        ui.rect(30, 12, 6, 6, C_ACCENT2);
        ui.rect(14, 22, 6, 6, 0x007A_E0_FF);
        ui.rect(22, 22, 6, 6, C_ACCENT2);
        ui.rect(30, 22, 6, 6, C_ACCENT);
        ui.text(48, 14, "ASCII WALLPAPERS", C_TEXT);
        let sub = format!("v{APP_VERSION}");
        ui.text(48 + 16 * 22, 14, &sub, C_FAINT);
        // right side: fps and hotkeys
        let fps = format!("{:.0} FPS", self.fps);
        ui.text_right(w - 14, 8, &fps, C_ACCENT);
        ui.text_right(w - 14, 26, "ARROWS: SCENE  SPACE: FREEZE  M: MUTE", C_FAINT);
    }

    fn ui_library(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (lx, ly, lw, lh) = l.left;
        ui.panel(lx, ly, lw, lh);
        ui.text(lx + 10, ly + 10, "LIBRARY", C_ACCENT);
        let count = format!("{}", SCENES.len());
        ui.text_right(lx + lw - 10, ly + 10, &count, C_DIM);
        let btn_h = 28;
        let list = (lx + 6, ly + 34, lw - 12, lh - 34 - btn_h - 12);
        ui.rect(list.0, list.1, list.2, list.3, 0x0009_0C16);
        ui.border(list.0, list.1, list.2, list.3, C_BORDER);

        let row_h = 26i32;
        let view_h = list.3 - 8;
        let max_scroll = (SCENES.len() as i32 * row_h - view_h).max(0);
        if ui.hover(list.0, list.1, list.2, list.3) && ui.wheel != 0.0 {
            self.list_scroll_target = (self.list_scroll_target - (ui.wheel * 46.0) as i32).clamp(0, max_scroll);
        }
        // keep the selected row visible
        let sel_y = self.set.scene as i32 * row_h;
        if sel_y < self.list_scroll_target {
            self.list_scroll_target = sel_y;
        }
        if sel_y + row_h > self.list_scroll_target + view_h {
            self.list_scroll_target = sel_y + row_h - view_h;
        }
        self.list_scroll_target = self.list_scroll_target.clamp(0, max_scroll);
        let diff = self.list_scroll_target - self.set.list_scroll;
        if diff.abs() <= 2 {
            self.set.list_scroll = self.list_scroll_target;
        } else {
            self.set.list_scroll += diff / 3;
        }
        let scroll = self.set.list_scroll;
        let first = (scroll / row_h).max(0);
        let last = ((scroll + view_h) / row_h + 2).min(SCENES.len() as i32);
        let mut picked: Option<usize> = None;
        for i in first..last {
            let ry = list.1 + 4 + i * row_h - scroll;
            let row = (list.0 + 2, ry, list.2 - 4, row_h - 2);
            if ry < list.1 + 2 || ry + row.3 > list.1 + list.3 - 2 {
                continue;
            }
            let sc = &SCENES[i as usize];
            let hov = ui.hover(row.0, row.1, row.2, row.3);
            let selected = i as usize == self.set.scene && !self.set.custom_mode;
            let bg = if selected {
                0x001C_3A57
            } else if hov {
                C_BTN_HOVER
            } else {
                0x0009_0C16
            };
            ui.rect(row.0, row.1, row.2, row.3, bg);
            if selected {
                ui.rect(row.0, row.1, 3, row.3, C_ACCENT);
            }
            ui.rect(row.0 + 10, row.1 + 9, 6, 6, sc.mood.color());
            let num = format!("{:02}", i + 1);
            ui.text(row.0 + 22, row.1 + 5, &num, if selected { C_ACCENT } else { C_FAINT });
            ui.text_clip(
                row.0 + 46,
                row.1 + 5,
                row.0 + row.2 - 6,
                sc.name,
                if selected || hov { C_TEXT } else { C_DIM },
            );
            if hov && ui.clicked {
                picked = Some(i as usize);
            }
        }
        if let Some(idx) = picked {
            self.select_scene(idx);
            self.list_scroll_target = self.set.list_scroll;
        }
        // bottom button: custom image toggle
        let by = ly + lh - btn_h - 6;
        let has_custom = self.custom.is_some();
        let label = if self.set.custom_mode { "BACK TO LIBRARY" } else { "CUSTOM IMAGE" };
        if ui.button(lx + 8, by, lw - 16, btn_h, label, self.set.custom_mode) {
            if self.set.custom_mode {
                self.set.custom_mode = false;
                self.dirty();
            } else if has_custom {
                self.set.custom_mode = true;
                self.dirty();
            } else {
                self.set.tab = 3;
                self.set_status("Load an image in the IMAGE tab first.", false);
            }
        }
        if !has_custom && !self.set.custom_mode {
            // dim overlay text hint inside the button
            ui.text_clip(lx + 8, by + 20, lx + lw - 8, "", C_FAINT);
        }
    }

    fn ui_center(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (cx, cy, cw, ch) = l.center;
        ui.panel(cx, cy, cw, ch);
        let (px, py, pw, ph) = l.preview;
        ui.border(px as i32 - 1, py as i32 - 1, pw as i32 + 2, ph as i32 + 2, 0x001E_2A44);
        // caption strip under the preview
        let cap_y = cy + ch - 26;
        ui.rect(cx + 8, cap_y - 4, cw - 16, 1, C_BORDER);
        let (title, mood_label, mood_col) = if self.set.custom_mode {
            let t = if self.custom_name.is_empty() {
                "CUSTOM IMAGE".to_string()
            } else {
                format!("CUSTOM: {}", self.custom_name.to_ascii_uppercase())
            };
            (t, "CUSTOM", 0x0078_E6_8C)
        } else {
            let sc = &SCENES[self.set.scene];
            (sc.name.to_uppercase(), sc.mood.label(), sc.mood.color())
        };
        ui.text(cx + 12, cap_y + 2, &title, C_TEXT);
        let mx = cx + 12 + title.chars().count() as i32 * 8 + 16;
        ui.text(mx, cap_y + 2, mood_label, mood_col);
        let track = TRACKS[self.current_track().min(TRACKS.len() - 1)].name;
        let sound = Sound::all()[self.current_sound().min(Sound::all().len() - 1)].label();
        let right = format!("{}  |  {}", track, sound);
        ui.text_right(cx + cw - 12, cap_y + 2, &right, C_DIM);
    }

    fn ui_right(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (rx, ry, rw, rh) = l.right;
        ui.panel(rx, ry, rw, rh);
        // tabs
        let n = TABS.len() as i32;
        let inner_w = rw - 16;
        let tw = inner_w / n;
        for (i, name) in TABS.iter().enumerate() {
            let tx = rx + 8 + i as i32 * tw;
            let t = tx + tw - 2;
            let on = self.set.tab as usize == i;
            let hov = ui.hover(tx, ry + 8, t - tx, 26);
            let bg = if on {
                0x001B_3D5A
            } else if hov {
                C_BTN_HOVER
            } else {
                C_PANEL2
            };
            ui.rect(tx, ry + 8, t - tx, 26, bg);
            ui.border(tx, ry + 8, t - tx, 26, if on { C_ACCENT } else { C_BORDER });
            let lw = name.len() as i32 * 8;
            ui.text(tx + ((t - tx - lw) / 2).max(2), ry + 13, name, if on { C_ACCENT } else { C_DIM });
            if hov && ui.clicked {
                self.set.tab = i as u8;
                self.focus = None;
                self.dirty();
            }
        }
        let x = rx + 12;
        let w = rw - 24;
        let top = ry + 46;
        let bottom = ry + rh - 34;
        match self.set.tab {
            0 => self.tab_scene(ui, x, top, w, bottom),
            1 => self.tab_export(ui, x, top, w, bottom),
            2 => self.tab_audio(ui, x, top, w, bottom),
            3 => self.tab_image(ui, x, top, w, bottom),
            _ => self.tab_perf(ui, x, top, w, bottom),
        }
        // status line
        ui.rect(rx + 8, ry + rh - 30, rw - 16, 1, C_BORDER);
        if self.status_t > 0.0 && !self.status.is_empty() {
            let col = if self.status_bad { C_BAD } else { C_GOOD };
            ui.text_clip(rx + 12, ry + rh - 24, rx + rw - 10, &self.status, col);
        } else {
            ui.text_clip(rx + 12, ry + rh - 24, rx + rw - 10, "Settings save automatically.", C_FAINT);
        }
    }

    fn tab_scene(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        let (name, mood_label, mood_col, sound) = {
            let sc = &SCENES[self.set.scene];
            (sc.name, sc.mood.label(), sc.mood.color(), sc.sound.label())
        };
        ui.text_clip(x, y, x + w, &name.to_uppercase(), C_TEXT);
        y += 22;
        ui.text(x, y, mood_label, mood_col);
        let amb = format!("AMBIENCE: {}", sound.to_uppercase());
        ui.text_right(x + w, y, &amb, C_FAINT);
        y += 28;

        if let Some(d) = ui.cycler(x, y, w, "CHARACTER SET", RAMPS[self.set.ramp].0, C_ACCENT) {
            let n = RAMPS.len() as i32;
            self.set.ramp = ((self.set.ramp as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        if let Some(d) = ui.cycler(x, y, w, "COLOUR MODE", COLOR_MODES[self.set.color_mode].0, C_ACCENT) {
            let n = COLOR_MODES.len() as i32;
            self.set.color_mode = ((self.set.color_mode as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        if ui.slider(1, &mut self.drag, x, y, w, "BRIGHTNESS", &mut self.set.brightness, 0.5, 1.6) {
            self.dirty();
        }
        y += 42;
        if ui.slider(2, &mut self.drag, x, y, w, "CONTRAST", &mut self.set.contrast, 0.5, 1.8) {
            self.dirty();
        }
        y += 42;
        if ui.slider(3, &mut self.drag, x, y, w, "MOTION SPEED", &mut self.set.speed, 0.2, 2.5) {
            self.dirty();
        }
        y += 44;
        if ui.toggle(x, y, w, "CRT SCANLINES", self.set.scanlines) {
            self.set.scanlines = !self.set.scanlines;
            self.dirty();
        }
        y += 26;
        if ui.toggle(x, y, w, "FREEZE MOTION (SPACE)", self.set.paused) {
            self.set.paused = !self.set.paused;
            self.dirty();
        }
        y += 32;
        if ui.button(x, y, w, 28, "SURPRISE ME", false) {
            let h = crate::mathx::hash2i((self.blink * 3.7) as i32, 11);
            let idx = ((h * SCENES.len() as f32) as usize + 1 + self.set.scene) % SCENES.len();
            self.select_scene(idx);
        }
        y += 40;
        let calm = SCENES.iter().filter(|s| s.mood == Mood::Calm).count();
        let info = format!("{} scenes: {} calm, {} energetic", SCENES.len(), calm, SCENES.len() - calm);
        ui.text_clip(x, y, x + w, &info, C_FAINT);
    }

    fn tab_audio(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        if !self.audio_ok {
            ui.text_clip(x, y, x + w, "NO AUDIO DEVICE ON THIS BUILD", C_WARN);
            y += 20;
            ui.text_clip(x, y, x + w, "Windows and macOS builds play", C_DIM);
            y += 18;
            ui.text_clip(x, y, x + w, "the generated music and ambience.", C_DIM);
            y += 26;
        }
        let tr = self.current_track().min(TRACKS.len() - 1);
        let val = format!("{}", TRACKS[tr].name);
        if let Some(d) = ui.cycler(x, y, w, "MUSIC TRACK", &val, C_ACCENT2) {
            let n = TRACKS.len() as i32;
            self.set.track_manual = ((tr as i32 + d).rem_euclid(n)) as usize;
            self.set.auto_track = false;
            self.dirty();
        }
        y += 46;
        if ui.toggle(x, y, w, "AUTO TRACK BY MOOD", self.set.auto_track) {
            self.set.auto_track = !self.set.auto_track;
            if !self.set.auto_track {
                self.set.track_manual = tr;
            }
            self.dirty();
        }
        y += 26;
        let mood_txt = if TRACKS[tr].energetic {
            "Energetic: synth, bass, drums"
        } else {
            "Dreamy: pads, bells, slow arps"
        };
        ui.text_clip(x, y, x + w, &mood_txt, C_DIM);
        y += 28;

        let mut mv = self.set.music as f32 / 1000.0;
        if ui.slider(10, &mut self.drag, x, y, w, "MUSIC VOLUME", &mut mv, 0.0, 1.0) {
            self.set.music = (mv * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        y += 42;
        let mut av = self.set.ambient as f32 / 1000.0;
        if ui.slider(11, &mut self.drag, x, y, w, "AMBIENCE VOLUME", &mut av, 0.0, 1.0) {
            self.set.ambient = (av * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        y += 42;
        let mut gv = self.set.master as f32 / 1000.0;
        if ui.slider(12, &mut self.drag, x, y, w, "MASTER VOLUME", &mut gv, 0.0, 1.0) {
            self.set.master = (gv * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        y += 42;

        let sounds = Sound::all();
        let cur = self.current_sound().min(sounds.len() - 1);
        let sval = if self.set.amb_override == 0 {
            format!("Auto: {}", sounds[cur].label())
        } else {
            sounds[cur].label().to_string()
        };
        if let Some(d) = ui.cycler(x, y, w, "BACKGROUND SOUND", &sval, C_ACCENT) {
            let n = sounds.len() as i32;
            self.set.amb_override = ((cur as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        if ui.toggle(x, y, w, "MUTE ALL (M)", self.set.muted) {
            self.set.muted = !self.set.muted;
            self.dirty();
        }
        y += 30;
        ui.text_clip(x, y, x + w, "Tracks are synthesized live.", C_FAINT);
        y += 18;
        ui.text_clip(x, y, x + w, "No audio files are bundled.", C_FAINT);
    }

    fn tab_perf(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        let cap = FPS_CAPS[self.set.fps_cap_idx.min(FPS_CAPS.len() - 1)];
        let val = format!("{cap} FPS");
        if let Some(d) = ui.cycler(x, y, w, "MAX FRAME RATE", &val, C_ACCENT) {
            let n = FPS_CAPS.len() as i32;
            self.set.fps_cap_idx = ((self.set.fps_cap_idx as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        let scale = PREVIEW_SCALES[self.set.preview_scale.min(PREVIEW_SCALES.len() - 1)];
        if let Some(d) = ui.cycler(x, y, w, "PREVIEW QUALITY", scale, C_ACCENT) {
            let n = PREVIEW_SCALES.len() as i32;
            self.set.preview_scale = ((self.set.preview_scale as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        if ui.toggle(x, y, w, "ECO WHEN UNFOCUSED", self.set.eco) {
            self.set.eco = !self.set.eco;
            self.dirty();
        }
        y += 30;
        let l1 = format!("Preview grid: {} x {}", self.preview_w, self.preview_h);
        ui.text_clip(x, y, x + w, &l1, C_DIM);
        y += 20;
        let l2 = format!("Render time: {:.2} ms / frame", self.frame_ms);
        ui.text_clip(x, y, x + w, &l2, C_DIM);
        y += 20;
        let l3 = format!("Loop rate: {:.1} FPS", self.fps);
        ui.text_clip(x, y, x + w, &l3, C_DIM);
        y += 20;
        let l4 = format!("Scene clock: {:.1} s", self.time);
        ui.text_clip(x, y, x + w, &l4, C_DIM);
        y += 30;
        ui.text_clip(x, y, x + w, "ECO drops to 5 FPS when another", C_FAINT);
        y += 18;
        ui.text_clip(x, y, x + w, "window is in front (games, work).", C_FAINT);
        y += 26;
        ui.text_clip(x, y, x + w, "Half preview quality renders fewer", C_FAINT);
        y += 18;
        ui.text_clip(x, y, x + w, "cells and stays light on the CPU.", C_FAINT);
        let _ = security::FPS_CHOICES;
    }
}
