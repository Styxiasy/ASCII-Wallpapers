//! Right-panel tabs for video export and the image-to-ASCII studio.

use std::sync::atomic::Ordering;

use crate::app::App;
use crate::export::ExportFormat;
use crate::scenes::SCENES;
use crate::security;
use crate::ui::*;

use crate::panels::{F_EXPORT_DIR, F_IMG_DIR, F_IMG_PATH, F_STEM};

fn edit_string(typed: &[char], backspace: bool, enter: bool, value: &mut String, max_len: usize) -> bool {
    let mut changed = false;
    for &c in typed {
        if value.chars().count() < max_len && (c.is_ascii_graphic() || c == ' ') {
            value.push(c);
            changed = true;
        }
    }
    if backspace {
        value.pop();
        changed = true;
    }
    if !enter {
        // keep focus
    }
    changed
}

impl App {
    pub fn tab_export(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        // resolution
        let res_label = {
            let (rw, rh, name) = security::RESOLUTIONS[self.set.res_idx.min(security::RESOLUTIONS.len() - 1)];
            format!("{name}  {rw}x{rh}")
        };
        if let Some(d) = ui.cycler(x, y, w, "RESOLUTION", &res_label, C_ACCENT) {
            let n = security::RESOLUTIONS.len() as i32;
            self.set.res_idx = ((self.set.res_idx as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        let fps = security::FPS_CHOICES[self.set.exp_fps_idx.min(security::FPS_CHOICES.len() - 1)];
        if let Some(d) = ui.cycler(x, y, w, "FRAME RATE", &format!("{fps} fps"), C_ACCENT) {
            let n = security::FPS_CHOICES.len() as i32;
            self.set.exp_fps_idx = ((self.set.exp_fps_idx as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 46;
        let fmt = if self.set.export_format == 0 { ExportFormat::Avi } else { ExportFormat::Mp4 };
        let fmt_label = if fmt == ExportFormat::Avi {
            "AVI (built-in)"
        } else {
            "MP4 (needs ffmpeg)"
        };
        if let Some(d) = ui.cycler(x, y, w, "FORMAT", fmt_label, C_ACCENT) {
            self.set.export_format = ((self.set.export_format as i32 + d).rem_euclid(2)) as u8;
            self.dirty();
        }
        y += 48;

        // frame count
        ui.label(x, y, x + w, "FRAMES", &format!("{}", self.set.frames), C_TEXT);
        y += 22;
        let bw = (w - 12) / 4;
        if ui.button(x, y, bw, 24, "-100", false) {
            self.set.frames = security::clamp_frames(self.set.frames.saturating_sub(100));
            self.dirty();
        }
        if ui.button(x + bw + 4, y, bw, 24, "-30", false) {
            self.set.frames = security::clamp_frames(self.set.frames.saturating_sub(30));
            self.dirty();
        }
        if ui.button(x + (bw + 4) * 2, y, bw, 24, "+30", false) {
            self.set.frames = security::clamp_frames(self.set.frames.saturating_add(30));
            self.dirty();
        }
        if ui.button(x + (bw + 4) * 3, y, bw, 24, "+100", false) {
            self.set.frames = security::clamp_frames(self.set.frames.saturating_add(100));
            self.dirty();
        }
        y += 30;
        let secs = self.set.frames as f32 / fps as f32;
        ui.text_clip(x, y, x + w, &format!("Length: {:.1} s  (max {} frames)", secs, security::MAX_FRAMES), C_FAINT);
        y += 24;

        let mut q = self.set.quality as f32;
        if ui.slider(20, &mut self.drag, x, y, w, "JPEG QUALITY", &mut q, 60.0, 100.0) {
            self.set.quality = q.round().clamp(60.0, 100.0) as u8;
            self.dirty();
        }
        y += 44;

        // file name
        if self.focus == Some(F_STEM) {
            if edit_string(&self.typed.clone(), self.backspace, self.enter, &mut self.set.export_stem, 60) {
                self.dirty();
            }
            if self.enter {
                self.focus = None;
            }
        }
        ui.text(x, y, "FILE NAME", C_DIM);
        y += 18;
        let hit = ui.text_field(x, y, w, 26, "file name", &self.set.export_stem, self.focus == Some(F_STEM), self.blink % 0.9 < 0.55);
        if hit {
            self.focus = Some(F_STEM);
            self.focus_set = true;
        }
        y += 32;

        // output folder
        if self.focus == Some(F_EXPORT_DIR) {
            if edit_string(&self.typed.clone(), self.backspace, self.enter, &mut self.set.export_dir, 200) {
                self.dirty();
            }
            if self.enter {
                self.focus = None;
            }
        }
        ui.text(x, y, "OUTPUT FOLDER", C_DIM);
        y += 18;
        let hit = ui.text_field(x, y, w, 26, "folder path", &self.set.export_dir, self.focus == Some(F_EXPORT_DIR), self.blink % 0.9 < 0.55);
        if hit {
            self.focus = Some(F_EXPORT_DIR);
            self.focus_set = true;
        }
        y += 34;

        let busy = self.export.is_some();
        if busy {
            let is_cancel = ui.button(x, y, w, 28, "CANCEL EXPORT", false);
            if is_cancel {
                if let Some(exp) = &self.export {
                    exp.cancel.store(true, Ordering::Relaxed);
                }
            }
            y += 34;
            ui.progress(x, y, w, 16, self.export_progress, C_ACCENT);
            y += 22;
            let (done, total) = match &self.export {
                Some(e) => (e.frames_done(), e.total),
                None => (0, 0),
            };
            ui.label(x, y, x + w, "EXPORTING", &format!("{} / {}  {:.0}%", done, total, self.export_progress * 100.0), C_ACCENT);
            y += 24;
        } else {
            if ui.button(x, y, w, 30, "EXPORT VIDEO", false) {
                self.start_export(fmt);
            }
            y += 38;
        }
        // info lines
        let out_dir = std::path::PathBuf::from(self.set.export_dir.trim());
        let target = security::export_path(&out_dir, &self.set.export_stem, fmt.ext());
        let line = format!("-> {}", target.display());
        ui.text_clip(x, y, x + w, &line, C_DIM);
        y += 20;
        let scene_name = if self.set.custom_mode {
            "custom image".to_string()
        } else {
            SCENES[self.set.scene].name.to_string()
        };
        let l2 = format!("Scene: {scene_name}");
        ui.text_clip(x, y, x + w, &l2, C_FAINT);
        y += 20;
        if !self.export_result.is_empty() {
            ui.text_clip(x, y, x + w, &self.export_result, C_GOOD);
        }
    }

    pub fn tab_image(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        ui.text_clip(x, y, x + w, "OWN IMAGE TO ASCII", C_TEXT);
        y += 22;
        ui.text_clip(x, y, x + w, "PNG/JPG/BMP. Max 64 MB, 8192 px.", C_FAINT);
        y += 24;

        // folder field + scan button
        if self.focus == Some(F_IMG_DIR) {
            if edit_string(&self.typed.clone(), self.backspace, self.enter, &mut self.set.image_dir, 200) {
                self.dirty();
            }
            if self.enter {
                self.focus = None;
            }
        }
        let field_w = w - 76;
        let hit = ui.text_field(x, y, field_w, 26, "image folder", &self.set.image_dir, self.focus == Some(F_IMG_DIR), self.blink % 0.9 < 0.55);
        if hit {
            self.focus = Some(F_IMG_DIR);
            self.focus_set = true;
        }
        if ui.button(x + field_w + 6, y, 70, 26, "SCAN", false) {
            self.focus = None;
            self.scan_images();
        }
        y += 32;

        // image list
        let list = (x, y, w, 128);
        ui.round_rect(list.0, list.1, list.2, list.3, 10, 0x0009_0D16);
        ui.border_round(list.0, list.1, list.2, list.3, 10, C_BORDER, 0.8);
        let row_h = 22i32;
        let view_h = list.3 - 6;
        let count = self.images.len() as i32;
        let max_scroll = (count * row_h - view_h).max(0);
        if ui.hover(list.0, list.1, list.2, list.3) && ui.wheel != 0.0 {
            self.set.img_scroll = (self.set.img_scroll - (ui.wheel * 40.0) as i32).clamp(0, max_scroll);
        }
        self.set.img_scroll = self.set.img_scroll.clamp(0, max_scroll);
        if self.images.is_empty() {
            ui.text_clip(x + 8, y + 10, x + w - 8, "Press SCAN to list images.", C_FAINT);
            ui.text_clip(x + 8, y + 30, x + w - 8, "Then click a file to convert it.", C_FAINT);
        }
        let scroll = self.set.img_scroll;
        let first = (scroll / row_h).max(0);
        let last = ((scroll + view_h) / row_h + 2).min(count);
        let mut picked: Option<String> = None;
        for i in first..last {
            let ry = list.1 + 3 + i * row_h - scroll;
            let row = (list.0 + 2, ry, list.2 - 4, row_h - 1);
            if ry < list.1 + 2 || ry + row.3 > list.1 + list.3 - 2 {
                continue;
            }
            let path = &self.images[i as usize];
            let active = self.custom_name == std::path::Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            let hov = ui.hover(row.0, row.1, row.2, row.3);
            if active {
                ui.round_grad_v(row.0, row.1, row.2, row.3, 7, 0x001E_4A6B, 0x0014_304E);
                ui.border_round(row.0, row.1, row.2, row.3, 7, C_ACCENT, 0.55);
            } else if hov {
                ui.round_rect(row.0, row.1, row.2, row.3, 7, C_BTN_HOVER);
            }
            let name = std::path::Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            ui.text_clip(row.0 + 8, row.1 + 3, row.0 + row.2 - 4, &name, if active { C_TEXT } else if hov { C_TEXT } else { C_DIM });
            if hov && ui.clicked {
                picked = Some(path.clone());
            }
        }
        y += 134;
        if let Some(p) = picked {
            if self.load_custom_from(&p) {
                self.set.custom_mode = true;
                self.set.amb_override = 0;
                self.set_status("Image converted to ASCII art.", false);
                self.dirty();
            }
        }

        // direct path field + load
        if self.focus == Some(F_IMG_PATH) {
            if edit_string(&self.typed.clone(), self.backspace, self.enter, &mut self.set.image_path, 200) {
                self.dirty();
            }
            if self.enter {
                self.focus = None;
            }
        }
        let hit = ui.text_field(x, y, w, 26, "or type a full image path", &self.set.image_path, self.focus == Some(F_IMG_PATH), self.blink % 0.9 < 0.55);
        if hit {
            self.focus = Some(F_IMG_PATH);
            self.focus_set = true;
        }
        y += 32;
        if ui.button(x, y, w, 28, "LOAD IMAGE", false) {
            self.focus = None;
            let p = self.set.image_path.trim().to_string();
            if p.is_empty() {
                self.custom_status = "Type a path or pick a file above.".to_string();
            } else if self.load_custom_from(&p) {
                self.set.custom_mode = true;
                self.set_status("Image converted to ASCII art.", false);
            }
        }
        y += 36;

        // options
        if ui.toggle(x, y, w, "INVERT LIGHT / DARK", self.set.custom_invert) {
            self.set.custom_invert = !self.set.custom_invert;
            self.dirty();
        }
        y += 26;
        if ui.toggle(x, y, w, "LIVING MOTION", self.set.custom_anim) {
            self.set.custom_anim = !self.set.custom_anim;
            self.dirty();
        }
        y += 30;

        if self.set.custom_mode {
            if ui.button(x, y, w, 28, "BACK TO SCENES", false) {
                self.set.custom_mode = false;
                self.dirty();
            }
        } else if self.custom.is_some() {
            if ui.button(x, y, w, 28, "SHOW IN PREVIEW", false) {
                self.set.custom_mode = true;
                self.dirty();
            }
        }
        y += 36;

        // status lines (up to 3)
        let status = self.custom_status.clone();
        let mut line = String::new();
        let mut ly = y;
        for word in status.split_whitespace() {
            if line.chars().count() + word.chars().count() + 1 > (w / 8) as usize {
                ui.text_clip(x, ly, x + w, &line, if line.starts_with("Error") { C_BAD } else { C_DIM });
                ly += 18;
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            ui.text_clip(x, ly, x + w, &line, if line.starts_with("Error") { C_BAD } else { C_DIM });
        }
    }
}
