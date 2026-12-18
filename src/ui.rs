//! Tiny immediate-mode UI toolkit drawn directly on the pixel buffer.

use crate::font;

pub const C_BG: u32 = 0x0008_0A11;
pub const C_PANEL: u32 = 0x000F_1320;
pub const C_PANEL2: u32 = 0x0015_1A2B;
pub const C_BORDER: u32 = 0x0024_2D45;
pub const C_BTN: u32 = 0x001A_2137;
pub const C_BTN_HOVER: u32 = 0x0028_3558;
pub const C_BTN_ON: u32 = 0x0023_4C6E;
pub const C_ACCENT: u32 = 0x005F_E3FF;
pub const C_ACCENT2: u32 = 0x00FF_5F_A8;
pub const C_TEXT: u32 = 0x00DC_E3F2;
pub const C_DIM: u32 = 0x0080_8DA8;
pub const C_FAINT: u32 = 0x004C_5770;
pub const C_GOOD: u32 = 0x0078_E6_8C;
pub const C_WARN: u32 = 0x00FF_C4_57;
pub const C_BAD: u32 = 0x00FF_6B_6B;

pub struct Ui<'a> {
    pub buf: &'a mut [u32],
    pub w: usize,
    pub h: usize,
    pub mx: i32,
    pub my: i32,
    pub mouse_down: bool,
    pub clicked: bool,
    pub wheel: f32,
}

impl<'a> Ui<'a> {
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = ((x + w) as usize).min(self.w);
        let y1 = ((y + h) as usize).min(self.h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = &mut self.buf[yy * self.w + x0..yy * self.w + x1];
            row.fill(color);
        }
    }

    pub fn border(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }

    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.rect(x, y, w, h, C_PANEL);
        self.border(x, y, w, h, C_BORDER);
    }

    pub fn hover(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.mx >= x && self.mx < x + w && self.my >= y && self.my < y + h
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, color: u32) {
        if x >= 0 && y >= 0 {
            font::text_ui(self.buf, self.w, self.h, x as usize, y as usize, s, color);
        }
    }

    pub fn text_clip(&mut self, x: i32, y: i32, max_x: i32, s: &str, color: u32) {
        if x >= 0 && y >= 0 && max_x > x {
            font::text_ui_clip(self.buf, self.w, self.h, x as usize, y as usize, max_x as usize, s, color);
        }
    }

    pub fn text_right(&mut self, right_x: i32, y: i32, s: &str, color: u32) {
        let w = font::ui_width(s) as i32;
        self.text(right_x - w, y, s, color);
    }

    /// Draw a small label/value row (no border).
    pub fn label(&mut self, x: i32, y: i32, max_x: i32, left: &str, right: &str, color: u32) {
        self.text_clip(x, y, max_x, left, C_DIM);
        self.text_right(max_x, y, right, color);
    }

    /// Clickable button. `on` draws the active state. Returns true on click.
    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, on: bool) -> bool {
        let hov = self.hover(x, y, w, h);
        let bg = if on {
            C_BTN_ON
        } else if hov {
            C_BTN_HOVER
        } else {
            C_BTN
        };
        self.rect(x, y, w, h, bg);
        self.border(x, y, w, h, if on { C_ACCENT } else if hov { 0x003A_4C78 } else { C_BORDER });
        let tw = font::ui_width(label) as i32;
        let tx = x + ((w - tw) / 2).max(6);
        let ty = y + (h - 16) / 2;
        self.text_clip(tx, ty, x + w - 4, label, if on { C_ACCENT } else { C_TEXT });
        hov && self.clicked
    }

    /// Selector row: "< value >" with click zones on both arrows.
    pub fn cycler(&mut self, x: i32, y: i32, w: i32, label: &str, value: &str, accent: u32) -> Option<i32> {
        let row_h = 22;
        self.text(x, y, label, C_DIM);
        let by = y + 18;
        let lw = 22;
        let mut delta = None;
        if self.button(x, by, lw, row_h, "<", false) {
            delta = Some(-1);
        }
        if self.button(x + w - lw, by, lw, row_h, ">", false) {
            delta = Some(1);
        }
        let vx = x + lw + 2;
        let vw = w - lw * 2 - 4;
        self.rect(vx, by, vw, row_h, C_PANEL2);
        self.border(vx, by, vw, row_h, C_BORDER);
        let tw = font::ui_width(value) as i32;
        self.text_clip(vx + ((vw - tw) / 2).max(4), by + 3, vx + vw - 4, value, accent);
        delta
    }

    /// Horizontal slider with label and formatted value. Returns true if the
    /// value changed this frame. `drag` tracks the active widget id.
    pub fn slider(
        &mut self,
        id: u32,
        drag: &mut Option<u32>,
        x: i32,
        y: i32,
        w: i32,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
    ) -> bool {
        let fmt = format!("{:.2}", *value);
        self.label(x, y, x + w, label, &fmt, C_TEXT);
        let ty = y + 22;
        let hovered = self.hover(x, ty - 4, w, 18);
        if hovered && self.clicked {
            *drag = Some(id);
        }
        if !self.mouse_down && drag.map(|d| d == id).unwrap_or(false) {
            *drag = None;
        }
        let before = *value;
        if drag.map(|d| d == id).unwrap_or(false) && self.mouse_down {
            let t = ((self.mx - x) as f32 / w as f32).clamp(0.0, 1.0);
            *value = min + t * (max - min);
        }
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        self.rect(x, ty, w, 6, C_PANEL2);
        self.border(x, ty, w, 6, C_BORDER);
        let fill_w = ((w as f32 - 2.0) * t) as i32;
        self.rect(x + 1, ty + 1, fill_w, 4, 0x002A_5E_86);
        let kx = x + (t * (w - 10) as f32) as i32;
        self.rect(kx, ty - 3, 10, 12, if hovered || drag.map(|d| d == id).unwrap_or(false) { C_ACCENT } else { 0x0048_93B8 });
        (*value - before).abs() > 1e-6
    }

    /// Toggle switch; returns true when clicked.
    pub fn toggle(&mut self, x: i32, y: i32, w: i32, label: &str, on: bool) -> bool {
        let h = 22;
        let hov = self.hover(x, y, w, h);
        self.text_clip(x, y + 3, x + w - 46, label, if on { C_TEXT } else { C_DIM });
        let sx = x + w - 42;
        let sw = 40;
        self.rect(sx, y + 2, sw, 18, if on { 0x0020_5A_78 } else { C_PANEL2 });
        self.border(sx, y + 2, sw, 18, if on { C_ACCENT } else if hov { 0x003A_4C78 } else { C_BORDER });
        let kx = if on { sx + sw - 17 } else { sx + 3 };
        self.rect(kx, y + 5, 14, 12, if on { C_ACCENT } else { C_FAINT });
        hov && self.clicked
    }

    /// Text field. Draws editable text with a caret. Key events are fed by the
    /// app through `typed` / `backspace` / `enter`.
    pub fn text_field(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: &str,
        value: &str,
        focused: bool,
        caret_blink: bool,
    ) -> bool {
        let hov = self.hover(x, y, w, h);
        self.rect(x, y, w, h, C_PANEL2);
        self.border(x, y, w, h, if focused { C_ACCENT } else if hov { 0x003A_4C78 } else { C_BORDER });
        let ty = y + (h - 16) / 2;
        if value.is_empty() {
            self.text_clip(x + 6, ty, x + w - 4, label, C_FAINT);
        } else {
            self.text_clip(x + 6, ty, x + w - 4, value, C_TEXT);
        }
        if focused && caret_blink {
            let tw = (font::ui_width(value) as i32 + 6).min(w - 4);
            self.rect(x + tw, ty - 1, 2, 18, C_ACCENT);
        }
        hov && self.clicked
    }

    /// Thin progress bar.
    pub fn progress(&mut self, x: i32, y: i32, w: i32, h: i32, t: f32, color: u32) {
        self.rect(x, y, w, h, C_PANEL2);
        self.border(x, y, w, h, C_BORDER);
        let fw = (((w - 2) as f32) * t.clamp(0.0, 1.0)) as i32;
        self.rect(x + 1, y + 1, fw, h - 2, color);
    }
}
