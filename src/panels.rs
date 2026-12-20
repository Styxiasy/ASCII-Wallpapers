//! Screen layout: header, library sidebar, preview frame, right panel tabs.
//!
//! Modern dark glass design with gradient accents and eased transitions:
//! sliding tab indicator, fading tab content, soft scene cross-fade, animated
//! hover states on rows, buttons, sliders and switches.

use crate::app::{layout, App, APP_VERSION, FPS_CAPS, PREVIEW_SCALES};
use crate::audio::TRACKS;
use crate::canvas::{COLOR_MODES, PIXEL_PALETTES, PIXEL_SIZES, RAMPS};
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
        begin_frame();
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
        // soft ambient colour glows behind the panels
        let w = ui.w as i32;
        let h = ui.h as i32;
        ui.circle(60, 40, 260, C_ACCENT, 0.045);
        ui.circle(w - 40, h - 20, 300, C_VIOLET, 0.050);
        ui.circle(w / 2, h + 60, 320, C_ACCENT2, 0.025);
        self.ui_header(ui);
        self.ui_library(ui, &l);
        self.ui_center(ui, &l);
        self.ui_right(ui, &l);
    }

    fn ui_header(&mut self, ui: &mut Ui) {
        let w = ui.w as i32;
        let t = clock();
        // glass header bar
        ui.grad_v(0, 0, w, 46, 0x0012_1829, 0x000A_0E18);
        ui.rect_a(0, 45, w, 1, C_BORDER, 0.9);
        // animated accent ribbon under the header
        ui.grad_h_a(0, 44, w, 2, C_ACCENT, C_VIOLET, 0.55);
        ui.grad_h_a(w / 2, 44, w / 2, 2, C_VIOLET, C_ACCENT2, 0.45);
        let sweep = ((t * 0.22).sin() * 0.5 + 0.5) * (w as f32 + 360.0) - 360.0;
        ui.grad_h_a(sweep as i32, 44, 360, 2, 0x0000_0000, 0x00E6_FBFF, 0.10);
        ui.grad_h_a(sweep as i32 + 90, 44, 360, 2, 0x0000_0000, 0x00E6_FBFF, 0.35);

        // brand mark: glowing gradient tile with an ASCII pixel grid
        ui.glow(14, 9, 28, 28, 9, C_ACCENT, 0.55);
        ui.round_grad_v(14, 9, 28, 28, 9, 0x004F_E3FF, 0x008B_63FF);
        ui.border_round(14, 9, 28, 28, 9, 0x00D6_F4FF, 0.45);
        let cells = [0x00E9_FCFF, 0x00FF_E3_F5, 0x00FF_FF_FF];
        for (r, row) in [[1u8, 0u8, 1u8], [0, 1, 0], [1, 1, 0]].iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                if v == 1 {
                    ui.round_rect(20 + c as i32 * 6, 15 + r as i32 * 6, 4, 4, 1, cells[(r + c) % 3]);
                } else {
                    ui.round_rect_a(20 + c as i32 * 6, 15 + r as i32 * 6, 4, 4, 1, 0x0009_1B2E, 0.55);
                }
            }
        }
        ui.text(52, 10, "ASCII WALLPAPERS", C_TEXT);
        let pw = ui.pill(52 + 16 * 15 + 10, 9, &format!("v{APP_VERSION}"), C_ACCENT, 0x0012_2233);
        let _ = pw;
        ui.text(53, 27, "ANIMATED ASCII ART STUDIO", C_FAINT);

        // right side: live fps pill and hotkeys
        let fps = format!("{:.0} FPS", self.fps);
        let fw = fps.len() as i32 * 8 + 26;
        ui.round_rect(w - 14 - fw, 8, fw, 22, 11, 0x0011_1928);
        ui.border_round(w - 14 - fw, 8, fw, 22, 11, C_BORDER, 0.9);
        let pulse = 0.65 + 0.35 * (t * 2.4).sin();
        ui.circle_glow(w - 14 - fw + 11, 19, 3, C_GOOD, 0.6 * pulse);
        ui.circle(w - 14 - fw + 11, 19, 3, C_GOOD, 1.0);
        ui.text(w - 14 - fw + 19, 11, &fps, C_TEXT);
        ui.text_right(w - 14 - fw - 16, 15, "ARROWS: SCENE   SPACE: FREEZE   M: MUTE   P: PIXEL", C_FAINT);
    }

    fn ui_library(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (lx, ly, lw, lh) = l.left;
        ui.panel(lx, ly, lw, lh);
        ui.text(lx + 14, ly + 13, "LIBRARY", C_ACCENT);
        let count = format!("{} SCENES", SCENES.len());
        let cw = count.len() as i32 * 8 + 14;
        ui.pill(lx + lw - 14 - cw, ly + 11, &count, C_DIM, 0x0015_1D2F);
        ui.grad_h_a(lx + 14, ly + 34, lw - 28, 1, C_ACCENT, C_ACCENT2, 0.25);

        let btn_h = 32;
        let list = (lx + 10, ly + 42, lw - 20, lh - 42 - btn_h - 18);
        ui.round_rect(list.0, list.1, list.2, list.3, 10, 0x0009_0D16);
        ui.border_round(list.0, list.1, list.2, list.3, 10, C_BORDER, 0.8);

        let row_h = 28i32;
        let view_h = list.3 - 8;
        let max_scroll = (SCENES.len() as i32 * row_h - view_h).max(0);
        if ui.hover(list.0, list.1, list.2, list.3) && ui.wheel != 0.0 {
            self.list_scroll_target = (self.list_scroll_target - (ui.wheel * 52.0) as i32).clamp(0, max_scroll);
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
        let bar_w = 4;
        for i in first..last {
            let ry = list.1 + 4 + i * row_h - scroll;
            let row = (list.0 + 4, ry, list.2 - 8 - bar_w - 4, row_h - 3);
            if ry < list.1 + 2 || ry + row.3 > list.1 + list.3 - 2 {
                continue;
            }
            let sc = &SCENES[i as usize];
            let hov = ui.hover(row.0, row.1, row.2, row.3);
            let selected = i as usize == self.set.scene && !self.set.custom_mode;
            let t = hover_val(20, row.0, row.1, row.2, row.3, sc.name, hov);
            if selected {
                ui.glow(row.0, row.1, row.2, row.3, 8, C_ACCENT, 0.22);
                ui.round_grad_v(row.0, row.1, row.2, row.3, 8, 0x001E_4A6B, 0x0014_304E);
                ui.border_round(row.0, row.1, row.2, row.3, 8, C_ACCENT, 0.55);
                ui.round_grad_v(row.0, row.1 + 5, 3, row.3 - 10, 2, C_ACCENT, C_VIOLET);
            } else if t > 0.01 {
                ui.round_rect_a(row.0, row.1, row.2, row.3, 8, C_BTN_HOVER, t * 0.9);
                ui.border_round(row.0, row.1, row.2, row.3, 8, 0x003A_4C78, t * 0.8);
            }
            let mood_c = sc.mood.color();
            if selected {
                ui.circle_glow(row.0 + 17, row.1 + 14, 3, mood_c, 0.6);
            }
            ui.circle(row.0 + 17, row.1 + 14, 3, mood_c, 0.55 + 0.45 * t.max(if selected { 1.0 } else { 0.0 }));
            let num = format!("{:02}", i + 1);
            ui.text(row.0 + 28, row.1 + 7, &num, if selected { C_ACCENT } else { C_FAINT });
            ui.text_clip(
                row.0 + 54,
                row.1 + 7,
                row.0 + row.2 - 8,
                sc.name,
                if selected { lerp_col(0x00C4_F2FF, C_TEXT, 0.4) } else { lerp_col(C_DIM, C_TEXT, t) },
            );
            if hov && ui.clicked {
                picked = Some(i as usize);
            }
        }
        // thin scrollbar
        if max_scroll > 0 {
            let sx = list.0 + list.2 - bar_w - 3;
            let track_y = list.1 + 6;
            let track_h = list.3 - 12;
            ui.round_rect(sx, track_y, bar_w, track_h, 2, 0x0016_1D2F);
            let thumb_h = ((track_h as f32) * (view_h as f32 / (SCENES.len() as f32 * row_h as f32))).max(26.0) as i32;
            let frac = scroll as f32 / max_scroll as f32;
            let ty = track_y + ((track_h - thumb_h) as f32 * frac) as i32;
            ui.round_grad_v(sx, ty, bar_w, thumb_h, 2, C_ACCENT, C_VIOLET);
        }
        if let Some(idx) = picked {
            self.select_scene(idx);
            self.list_scroll_target = self.set.list_scroll;
        }
        // bottom button: custom image toggle
        let by = ly + lh - btn_h - 8;
        let has_custom = self.custom.is_some();
        let label = if self.set.custom_mode { "BACK TO LIBRARY" } else { "CUSTOM IMAGE" };
        if ui.button(lx + 10, by, lw - 20, btn_h, label, self.set.custom_mode) {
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
    }

    fn ui_center(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (cx, cy, cw, ch) = l.center;
        ui.panel(cx, cy, cw, ch);
        let (px, py, pw, ph) = l.preview;
        // glowing frame around the preview (the preview itself is painted later)
        ui.glow(px as i32 - 1, py as i32 - 1, pw as i32 + 2, ph as i32 + 2, 12, C_VIOLET, 0.20);
        ui.border_round(px as i32 - 2, py as i32 - 2, pw as i32 + 4, ph as i32 + 4, 12, 0x0033_4468, 0.9);
        // caption strip under the preview
        let cap_y = cy + ch - 30;
        ui.grad_h_a(cx + 14, cap_y - 6, cw - 28, 1, C_ACCENT, C_ACCENT2, 0.25);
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
        let tx = cx + 14;
        ui.text(tx, cap_y + 4, &title, C_TEXT);
        let mx = tx + title.chars().count() as i32 * 8 + 12;
        let mw = ui.pill(mx, cap_y + 3, mood_label, mood_col, lerp_col(C_PANEL2, mood_col, 0.16));
        if self.set.render_mode == 1 {
            ui.pill(mx + mw + 6, cap_y + 3, "PIXEL", 0x00FF_E0A8, 0x002B_2416);
        }
        let track = TRACKS[self.current_track().min(TRACKS.len() - 1)].name;
        let sound = Sound::all()[self.current_sound().min(Sound::all().len() - 1)].label();
        let right = format!("{track}  /  {sound}");
        ui.text_right(cx + cw - 14, cap_y + 4, &right, C_DIM);
    }

    fn ui_right(&mut self, ui: &mut Ui, l: &crate::app::Layout) {
        let (rx, ry, rw, rh) = l.right;
        ui.panel(rx, ry, rw, rh);
        // segmented tabs with a sliding gradient indicator
        let n = TABS.len() as i32;
        let pad = 10;
        let inner_w = rw - pad * 2;
        let twf = inner_w as f32 / n as f32;
        ui.round_rect(rx + pad, ry + 12, inner_w, 30, 10, 0x0009_0D16);
        ui.border_round(rx + pad, ry + 12, inner_w, 30, 10, C_BORDER, 0.8);
        let (tab_pos, tt, _prev) = tab_state(self.set.tab as i32);
        let ix = rx + pad + (tab_pos * twf) as i32 + 2;
        let iw = twf as i32 - 4;
        ui.glow(ix, ry + 15, iw, 24, 8, C_ACCENT, 0.35);
        ui.round_grad_v(ix, ry + 15, iw, 24, 8, 0x0023_5A78, 0x0018_3A56);
        ui.border_round(ix, ry + 15, iw, 24, 8, C_ACCENT, 0.65);
        for (i, name) in TABS.iter().enumerate() {
            let tx = rx + pad + (i as f32 * twf) as i32;
            let cell = twf as i32 - 2;
            let hov = ui.hover(tx, ry + 14, cell, 26);
            let k = 1.0 - (tab_pos - i as f32).abs().min(1.0);
            let lw = name.len() as i32 * 8;
            let hl = if hov { 0.35 } else { 0.0 };
            ui.text(tx + ((cell - lw) / 2).max(2), ry + 19, name, lerp_col(C_DIM, 0x00D6_F6FF, k.max(hl)));
            if hov && ui.clicked {
                self.set.tab = i as u8;
                self.focus = None;
                self.dirty();
            }
        }
        let x = rx + 14;
        let w = rw - 28;
        let top = ry + 54;
        let bottom = ry + rh - 40;
        let content_h = bottom - top;
        // eased slide-in + veil fade for tab content
        let e = 1.0 - (1.0 - tt) * (1.0 - tt) * (1.0 - tt);
        let dy = ((1.0 - e) * 14.0) as i32;
        match self.set.tab {
            0 => self.tab_scene(ui, x, top + dy, w, bottom),
            1 => self.tab_export(ui, x, top + dy, w, bottom),
            2 => self.tab_audio(ui, x, top + dy, w, bottom),
            3 => self.tab_image(ui, x, top + dy, w, bottom),
            _ => self.tab_perf(ui, x, top + dy, w, bottom),
        }
        if tt < 1.0 {
            ui.rect_a(x - 6, top - 6, w + 12, content_h + 8, C_PANEL, (1.0 - e) * 0.9);
        }
        // status line
        ui.grad_h_a(rx + 14, ry + rh - 36, rw - 28, 1, C_ACCENT, C_ACCENT2, 0.20);
        if self.status_t > 0.0 && !self.status.is_empty() {
            let col = if self.status_bad { C_BAD } else { C_GOOD };
            let pulse = 0.6 + 0.4 * (clock() * 3.0).sin();
            ui.circle_glow(rx + 20, ry + rh - 22, 3, col, 0.5 * pulse);
            ui.circle(rx + 20, ry + rh - 22, 3, col, 1.0);
            ui.text_clip(rx + 30, ry + rh - 30 + 2, rx + rw - 12, &self.status, col);
        } else {
            ui.circle(rx + 20, ry + rh - 22, 2, C_FAINT, 0.8);
            ui.text_clip(rx + 30, ry + rh - 30 + 2, rx + rw - 12, "Settings save automatically.", C_FAINT);
        }
    }

    fn tab_scene(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        let (name, mood_label, mood_col, sound) = {
            let sc = &SCENES[self.set.scene];
            (sc.name, sc.mood.label(), sc.mood.color(), sc.sound.label())
        };
        // scene title card
        let card_h = 56;
        ui.card(x, y, w, card_h, 10);
        ui.circle_glow(x + 20, y + 20, 4, mood_col, 0.5);
        ui.circle(x + 20, y + 20, 4, mood_col, 1.0);
        ui.text_clip(x + 32, y + 12, x + w - 10, &name.to_uppercase(), C_TEXT);
        ui.text(x + 32, y + 30, mood_label, mood_col);
        ui.text_right(x + w - 12, y + 30, &format!("AMB: {}", sound.to_uppercase()), C_FAINT);
        y += card_h + 10;

        // render style: two side-by-side buttons (ASCII / Pixel Art)
        let half = (w - 8) / 2;
        if ui.button(x, y, half, 28, "ASCII ART", self.set.render_mode == 0) {
            self.set.render_mode = 0;
            self.dirty();
        }
        if ui.button(x + half + 8, y, half, 28, "PIXEL ART", self.set.render_mode == 1) {
            self.set.render_mode = 1;
            self.dirty();
        }
        y += 36;

        if self.set.render_mode == 0 {
            if let Some(d) = ui.cycler(x, y, w, "CHARACTER SET", RAMPS[self.set.ramp].0, C_ACCENT) {
                let n = RAMPS.len() as i32;
                self.set.ramp = ((self.set.ramp as i32 + d).rem_euclid(n)) as usize;
                self.dirty();
            }
            y += 54;
        } else {
            if let Some(d) = ui.cycler(x, y, w, "PIXEL PALETTE", PIXEL_PALETTES[self.set.pixel_palette].0, 0x00FF_E0A8) {
                let n = PIXEL_PALETTES.len() as i32;
                self.set.pixel_palette = ((self.set.pixel_palette as i32 + d).rem_euclid(n)) as usize;
                self.dirty();
            }
            y += 54;
        }
        if let Some(d) = ui.cycler(x, y, w, "COLOUR MODE", COLOR_MODES[self.set.color_mode].0, C_ACCENT) {
            let n = COLOR_MODES.len() as i32;
            self.set.color_mode = ((self.set.color_mode as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 54;
        if self.set.render_mode == 1 {
            if let Some(d) = ui.cycler(x, y, w, "PIXEL SIZE", PIXEL_SIZES[self.set.pixel_size], 0x00FF_E0A8) {
                let n = PIXEL_SIZES.len() as i32;
                self.set.pixel_size = ((self.set.pixel_size as i32 + d).rem_euclid(n)) as usize;
                self.dirty();
            }
            y += 54;
            if ui.toggle(x, y, w, "ORDERED DITHER", self.set.pixel_dither) {
                self.set.pixel_dither = !self.set.pixel_dither;
                self.dirty();
            }
            y += 28;
        }
        ui.card(x, y, w, 128, 10);
        let sx = x + 12;
        let sw = w - 24;
        let mut sy = y + 12;
        if ui.slider(1, &mut self.drag, sx, sy, sw, "BRIGHTNESS", &mut self.set.brightness, 0.5, 1.6) {
            self.dirty();
        }
        sy += 40;
        if ui.slider(2, &mut self.drag, sx, sy, sw, "CONTRAST", &mut self.set.contrast, 0.5, 1.8) {
            self.dirty();
        }
        sy += 40;
        if ui.slider(3, &mut self.drag, sx, sy, sw, "MOTION SPEED", &mut self.set.speed, 0.2, 2.5) {
            self.dirty();
        }
        y += 138;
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
        if ui.button(x, y, w, 30, "SURPRISE ME", false) {
            let h = crate::mathx::hash2i((self.blink * 3.7) as i32, 11);
            let idx = ((h * SCENES.len() as f32) as usize + 1 + self.set.scene) % SCENES.len();
            self.select_scene(idx);
        }
        y += 38;
        // desktop wallpaper: the app renders and applies it itself
        let label = if self.wp_busy { "APPLYING WALLPAPER..." } else { "SET AS WALLPAPER" };
        if ui.button(x, y, w, 30, label, self.wp_busy) {
            if !self.wp_busy {
                self.start_wallpaper();
            }
        }
        y += 38;
        if ui.toggle(x, y, w, "AUTO FOLLOW SCENE", self.set.wallpaper_auto) {
            self.set.wallpaper_auto = !self.set.wallpaper_auto;
            if self.set.wallpaper_auto {
                self.auto_wp_timer = 0.5;
            } else {
                self.auto_wp_timer = 0.0;
            }
            self.dirty();
        }
        y += 26;
        if ui.toggle(x, y, w, "LIVE WALLPAPER (2S)", self.set.live_wallpaper) {
            self.set.live_wallpaper = !self.set.live_wallpaper;
            if self.set.live_wallpaper {
                self.live_wp_timer = 0.5;
            } else {
                self.live_wp_timer = 0.0;
            }
            self.dirty();
        }
        y += 26;
        if ui.toggle(x, y, w, "AUTO EXPORT PNG", self.set.auto_export) {
            self.set.auto_export = !self.set.auto_export;
            if self.set.auto_export {
                self.auto_exp_timer = 0.5;
            } else {
                self.auto_exp_timer = 0.0;
            }
            self.dirty();
        }
        y += 26;
        let calm = SCENES.iter().filter(|s| s.mood == Mood::Calm).count();
        let info = format!("{} scenes: {} calm, {} energetic", SCENES.len(), calm, SCENES.len() - calm);
        ui.text_clip(x, y, x + w, &info, C_FAINT);
    }

    fn tab_audio(&mut self, ui: &mut Ui, x: i32, y: i32, w: i32, _bottom: i32) {
        let mut y = y;
        if !self.audio_ok {
            ui.round_rect_a(x, y, w, 44, 10, C_WARN, 0.10);
            ui.text_clip(x + 12, y + 8, x + w - 8, "NO AUDIO DEVICE ON THIS BUILD", C_WARN);
            ui.text_clip(x + 12, y + 24, x + w - 8, "Windows and macOS play live.", C_DIM);
            y += 54;
        }
        let tr = self.current_track().min(TRACKS.len() - 1);
        let val = TRACKS[tr].name.to_string();
        if let Some(d) = ui.cycler(x, y, w, "MUSIC TRACK", &val, C_ACCENT2) {
            let n = TRACKS.len() as i32;
            self.set.track_manual = ((tr as i32 + d).rem_euclid(n)) as usize;
            self.set.auto_track = false;
            self.dirty();
        }
        y += 54;
        if ui.toggle(x, y, w, "AUTO TRACK BY MOOD", self.set.auto_track) {
            self.set.auto_track = !self.set.auto_track;
            if !self.set.auto_track {
                self.set.track_manual = tr;
            }
            self.dirty();
        }
        y += 28;
        let mood_txt = if TRACKS[tr].style == 3 {
            "Chiptune: pulse leads, triangle bass, noise drums"
        } else if TRACKS[tr].energetic {
            "Modern synth pop: pads, bass, soft drums"
        } else {
            "Dreamy chill: pads, e-piano, bells"
        };
        ui.text_clip(x, y, x + w, mood_txt, C_FAINT);
        y += 20;
        // three-column mini mixer
        ui.card(x, y, w, 134, 10);
        let sx = x + 12;
        let sw = w - 24;
        let mut sy = y + 12;
        let mut mv = self.set.music as f32 / 1000.0;
        if ui.slider(10, &mut self.drag, sx, sy, sw, "MUSIC VOLUME", &mut mv, 0.0, 1.0) {
            self.set.music = (mv * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        sy += 40;
        let mut av = self.set.ambient as f32 / 1000.0;
        if ui.slider(11, &mut self.drag, sx, sy, sw, "AMBIENCE VOLUME", &mut av, 0.0, 1.0) {
            self.set.ambient = (av * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        sy += 40;
        let mut gv = self.set.master as f32 / 1000.0;
        if ui.slider(12, &mut self.drag, sx, sy, sw, "MASTER VOLUME", &mut gv, 0.0, 1.0) {
            self.set.master = (gv * 1000.0).round().clamp(0.0, 1000.0) as u32;
            self.dirty();
        }
        y += 146;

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
        y += 54;
        if ui.toggle(x, y, w, "MUTE ALL (M)", self.set.muted) {
            self.set.muted = !self.set.muted;
            self.dirty();
        }
        y += 32;
        ui.text_clip(x, y, x + w, "Tracks are synthesized live in high quality.", C_FAINT);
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
        y += 54;
        let scale = PREVIEW_SCALES[self.set.preview_scale.min(PREVIEW_SCALES.len() - 1)];
        if let Some(d) = ui.cycler(x, y, w, "PREVIEW QUALITY", scale, C_ACCENT) {
            let n = PREVIEW_SCALES.len() as i32;
            self.set.preview_scale = ((self.set.preview_scale as i32 + d).rem_euclid(n)) as usize;
            self.dirty();
        }
        y += 54;
        if ui.toggle(x, y, w, "ECO WHEN UNFOCUSED", self.set.eco) {
            self.set.eco = !self.set.eco;
            self.dirty();
        }
        y += 30;
        if ui.toggle(x, y, w, "REDUCED MOTION", self.set.reduced_motion) {
            self.set.reduced_motion = !self.set.reduced_motion;
            self.dirty();
        }
        y += 30;
        if ui.toggle(x, y, w, "PARALLAX DEPTH", self.set.parallax) {
            self.set.parallax = !self.set.parallax;
            self.dirty();
        }
        y += 30;
        // live stats card
        let rows = [
            ("PREVIEW GRID", format!("{} x {}", self.preview_w, self.preview_h)),
            ("RENDER TIME", format!("{:.2} ms / frame", self.frame_ms)),
            ("LOOP RATE", format!("{:.1} FPS", self.fps)),
            ("SCENE CLOCK", format!("{:.1} s", self.time)),
        ];
        ui.card(x, y, w, 28 + rows.len() as i32 * 20 + 8, 10);
        let mut sy = y + 14;
        for (k, v) in rows.iter() {
            ui.label(x + 12, sy, x + w - 12, k, v, C_TEXT);
            sy += 20;
        }
        y += 28 + 4 * 20 + 20;
        ui.text_clip(x, y, x + w, "ECO drops to 5 FPS when another", C_FAINT);
        y += 18;
        ui.text_clip(x, y, x + w, "window is in front (games, work).", C_FAINT);
        y += 24;
        ui.text_clip(x, y, x + w, "Half preview quality renders fewer", C_FAINT);
        y += 18;
        ui.text_clip(x, y, x + w, "cells and stays light on the CPU.", C_FAINT);
        let _ = security::FPS_CHOICES;
    }
}
