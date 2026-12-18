//! Immediate-mode UI toolkit drawn directly on the pixel buffer.
//!
//! Modern dark "glass" look: rounded shapes with anti-aliased edges, soft
//! shadows, accent gradients and eased hover / tab / scene transitions.
//! Animation state lives in a small global store so no extra state has to be
//! threaded through the application struct.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::font;

// --- palette ---------------------------------------------------------------

pub const C_BG: u32 = 0x0007_090F;
pub const C_PANEL: u32 = 0x000E_121D;
pub const C_PANEL_TOP: u32 = 0x0012_1828;
pub const C_PANEL2: u32 = 0x0016_1C2D;
pub const C_BORDER: u32 = 0x0024_2D45;
pub const C_BTN: u32 = 0x0018_1F33;
pub const C_BTN_HOVER: u32 = 0x0023_2E4C;
#[allow(dead_code)]
pub const C_BTN_ON: u32 = 0x001D_4A66;
pub const C_ACCENT: u32 = 0x006E_E7FF;
pub const C_ACCENT2: u32 = 0x00FF_6F_D8;
pub const C_VIOLET: u32 = 0x009A_8CFF;
pub const C_TEXT: u32 = 0x00E8_EDF8;
pub const C_DIM: u32 = 0x008A_95B2;
pub const C_FAINT: u32 = 0x004E_5A76;
pub const C_GOOD: u32 = 0x0078_E6_8C;
pub const C_WARN: u32 = 0x00FF_C4_57;
pub const C_BAD: u32 = 0x00FF_6B_6B;

#[inline]
pub fn lerp_col(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a >> 16) & 0xff) as f32;
    let ag = ((a >> 8) & 0xff) as f32;
    let ab = (a & 0xff) as f32;
    let br = ((b >> 16) & 0xff) as f32;
    let bg = ((b >> 8) & 0xff) as f32;
    let bb = (b & 0xff) as f32;
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    (r << 16) | (g << 8) | bl
}

#[inline]
fn blend_px(dst: u32, src: u32, a: f32) -> u32 {
    if a <= 0.0 {
        return dst;
    }
    if a >= 1.0 {
        return src;
    }
    let dr = (dst >> 16) & 0xff;
    let dg = (dst >> 8) & 0xff;
    let db = dst & 0xff;
    let sr = (src >> 16) & 0xff;
    let sg = (src >> 8) & 0xff;
    let sb = src & 0xff;
    let r = dr as f32 + (sr as f32 - dr as f32) * a;
    let g = dg as f32 + (sg as f32 - dg as f32) * a;
    let b = db as f32 + (sb as f32 - db as f32) * a;
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

// --- global animation store ------------------------------------------------

struct AnimState {
    last: Instant,
    dt: f32,
    time: f32,
    vals: HashMap<u64, f32>,
    tab_pos: f32,
    last_tab: i32,
    tab_t: f32,
    tab_prev: i32,
    last_scene: i32,
    last_custom: bool,
    scene_t: f32,
}

static ANIM: OnceLock<Mutex<AnimState>> = OnceLock::new();

fn anim() -> &'static Mutex<AnimState> {
    ANIM.get_or_init(|| {
        Mutex::new(AnimState {
            last: Instant::now(),
            dt: 0.016,
            time: 0.0,
            vals: HashMap::new(),
            tab_pos: 0.0,
            last_tab: -1,
            tab_t: 1.0,
            tab_prev: 0,
            last_scene: -1,
            last_custom: false,
            scene_t: 1.0,
        })
    })
}

/// Call once per frame, before drawing.
pub fn begin_frame() {
    if let Ok(mut s) = anim().lock() {
        let now = Instant::now();
        let dt = now.duration_since(s.last).as_secs_f32().clamp(0.0, 0.05);
        s.last = now;
        s.dt = dt;
        s.time += dt;
    }
}

pub fn clock() -> f32 {
    anim().lock().map(|s| s.time).unwrap_or(0.0)
}

fn frame_dt() -> f32 {
    anim().lock().map(|s| s.dt).unwrap_or(0.016)
}

/// Eased value in 0..1 that moves toward `target` (0 or 1).
pub fn ease_val(key: u64, target: f32, speed: f32, dt: f32) -> f32 {
    if let Ok(mut s) = anim().lock() {
        let v = s.vals.entry(key).or_insert(target);
        let k = 1.0 - (-(dt * speed)).exp();
        *v += (target - *v) * k;
        if (*v - target).abs() < 0.002 {
            *v = target;
        }
        *v
    } else {
        target
    }
}

fn key_of(tag: u8, x: i32, y: i32, w: i32, h: i32, label: &str) -> u64 {
    let mut hsh = std::collections::hash_map::DefaultHasher::new();
    tag.hash(&mut hsh);
    x.hash(&mut hsh);
    y.hash(&mut hsh);
    w.hash(&mut hsh);
    h.hash(&mut hsh);
    label.hash(&mut hsh);
    hsh.finish()
}

/// Eased hover amount for a widget (0 = idle, 1 = hovered).
pub fn hover_val(tag: u8, x: i32, y: i32, w: i32, h: i32, label: &str, on: bool) -> f32 {
    let key = key_of(tag, x, y, w, h, label);
    ease_val(key, if on { 1.0 } else { 0.0 }, 16.0, frame_dt())
}

/// Tab indicator position, transition progress (0..1) and previous tab.
pub fn tab_state(cur: i32) -> (f32, f32, i32) {
    if let Ok(mut s) = anim().lock() {
        if s.last_tab < 0 {
            s.last_tab = cur;
            s.tab_prev = cur;
            s.tab_pos = cur as f32;
        }
        if cur != s.last_tab {
            s.tab_prev = s.last_tab;
            s.last_tab = cur;
            s.tab_t = 0.0;
        }
        let dt = s.dt;
        let k = 1.0 - (-(dt * 16.0)).exp();
        s.tab_pos += (cur as f32 - s.tab_pos) * k;
        if (cur as f32 - s.tab_pos).abs() < 0.001 {
            s.tab_pos = cur as f32;
        }
        s.tab_t = (s.tab_t + dt / 0.26).min(1.0);
        (s.tab_pos, s.tab_t, s.tab_prev)
    } else {
        (cur as f32, 1.0, cur)
    }
}

/// Veil opacity (0..1) that fades out after the scene or custom mode changes.
pub fn scene_veil(cur: i32, custom: bool) -> f32 {
    if let Ok(mut s) = anim().lock() {
        if s.last_scene != cur || s.last_custom != custom {
            if s.last_scene != -1 {
                s.scene_t = 0.0;
            }
            s.last_scene = cur;
            s.last_custom = custom;
        }
        let dt = s.dt;
        s.scene_t = (s.scene_t + dt / 0.34).min(1.0);
        let inv = 1.0 - s.scene_t;
        inv * inv * 0.9
    } else {
        0.0
    }
}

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
    // --- raw pixel helpers -------------------------------------------------

    #[inline]
    pub fn px(&mut self, x: i32, y: i32, color: u32, a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 {
            return;
        }
        let idx = y as usize * self.w + x as usize;
        self.buf[idx] = blend_px(self.buf[idx], color, a);
    }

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

    /// Translucent rectangle.
    pub fn rect_a(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: f32) {
        if w <= 0 || h <= 0 || alpha <= 0.0 {
            return;
        }
        if alpha >= 0.999 {
            self.rect(x, y, w, h, color);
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
            for xx in x0..x1 {
                let idx = yy * self.w + xx;
                self.buf[idx] = blend_px(self.buf[idx], color, alpha);
            }
        }
    }

    pub fn border(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }

    /// Filled rounded rectangle with anti-aliased corners and optional alpha.
    pub fn round_rect_a(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32, alpha: f32) {
        if w <= 0 || h <= 0 || alpha <= 0.0 {
            return;
        }
        let r = r.min(w / 2).min(h / 2).max(0);
        for row in 0..h {
            let yy = y + row;
            if yy < 0 || yy >= self.h as i32 {
                continue;
            }
            let (x0f, x1f) = if row < r {
                let d = r as f32 - (row as f32 + 0.5);
                let dx = (r as f32) - ((r as f32) * (r as f32) - d * d).max(0.0).sqrt();
                (dx, w as f32 - dx)
            } else if row >= h - r {
                let d = (row - (h - r)) as f32 + 0.5;
                let dx = (r as f32) - ((r as f32) * (r as f32) - d * d).max(0.0).sqrt();
                (dx, w as f32 - dx)
            } else {
                (0.0, w as f32)
            };
            let start = x as f32 + x0f;
            let end = x as f32 + x1f;
            if x0f <= 0.0 && x1f >= w as f32 {
                let x0 = x.max(0) as usize;
                let x1 = ((x + w) as usize).min(self.w);
                if x0 >= x1 {
                    continue;
                }
                if alpha >= 0.999 {
                    let row_buf = &mut self.buf[yy as usize * self.w + x0..yy as usize * self.w + x1];
                    row_buf.fill(color);
                } else {
                    for px in x0..x1 {
                        let idx = yy as usize * self.w + px;
                        self.buf[idx] = blend_px(self.buf[idx], color, alpha);
                    }
                }
                continue;
            }
            let ix0 = start.floor() as i32;
            let ix1 = end.ceil() as i32;
            for pxi in ix0..ix1 {
                if pxi < 0 || pxi >= self.w as i32 {
                    continue;
                }
                let cov = (end.min(pxi as f32 + 1.0) - start.max(pxi as f32)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let idx = yy as usize * self.w + pxi as usize;
                    self.buf[idx] = blend_px(self.buf[idx], color, alpha * cov);
                }
            }
        }
    }

    /// Filled rounded rectangle.
    pub fn round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        self.round_rect_a(x, y, w, h, r, color, 1.0);
    }

    /// Rounded rectangle with a vertical gradient (top to bottom) and alpha.
    pub fn round_grad_v_a(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        r: i32,
        c_top: u32,
        c_bot: u32,
        alpha: f32,
    ) {
        if w <= 0 || h <= 0 || alpha <= 0.0 {
            return;
        }
        let r = r.min(w / 2).min(h / 2).max(0);
        let denom = (h - 1).max(1) as f32;
        for row in 0..h {
            let yy = y + row;
            if yy < 0 || yy >= self.h as i32 {
                continue;
            }
            let col = lerp_col(c_top, c_bot, row as f32 / denom);
            let (x0f, x1f) = if row < r {
                let d = r as f32 - (row as f32 + 0.5);
                let dx = (r as f32) - ((r as f32) * (r as f32) - d * d).max(0.0).sqrt();
                (dx, w as f32 - dx)
            } else if row >= h - r {
                let d = (row - (h - r)) as f32 + 0.5;
                let dx = (r as f32) - ((r as f32) * (r as f32) - d * d).max(0.0).sqrt();
                (dx, w as f32 - dx)
            } else {
                (0.0, w as f32)
            };
            let start = x as f32 + x0f;
            let end = x as f32 + x1f;
            if x0f <= 0.0 && x1f >= w as f32 {
                let x0 = x.max(0) as usize;
                let x1 = ((x + w) as usize).min(self.w);
                if x0 >= x1 {
                    continue;
                }
                if alpha >= 0.999 {
                    let rb = &mut self.buf[yy as usize * self.w + x0..yy as usize * self.w + x1];
                    rb.fill(col);
                } else {
                    for px in x0..x1 {
                        let idx = yy as usize * self.w + px;
                        self.buf[idx] = blend_px(self.buf[idx], col, alpha);
                    }
                }
                continue;
            }
            let ix0 = start.floor() as i32;
            let ix1 = end.ceil() as i32;
            for pxi in ix0..ix1 {
                if pxi < 0 || pxi >= self.w as i32 {
                    continue;
                }
                let cov = (end.min(pxi as f32 + 1.0) - start.max(pxi as f32)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let idx = yy as usize * self.w + pxi as usize;
                    self.buf[idx] = blend_px(self.buf[idx], col, alpha * cov);
                }
            }
        }
    }

    pub fn round_grad_v(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c_top: u32, c_bot: u32) {
        self.round_grad_v_a(x, y, w, h, r, c_top, c_bot, 1.0);
    }

    /// Vertical gradient rectangle (not rounded).
    pub fn grad_v(&mut self, x: i32, y: i32, w: i32, h: i32, c_top: u32, c_bot: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let denom = (h - 1).max(1) as f32;
        for row in 0..h {
            let yy = y + row;
            if yy < 0 || yy >= self.h as i32 {
                continue;
            }
            let col = lerp_col(c_top, c_bot, row as f32 / denom);
            let x0 = x.max(0) as usize;
            let x1 = ((x + w) as usize).min(self.w);
            if x0 < x1 {
                let rb = &mut self.buf[yy as usize * self.w + x0..yy as usize * self.w + x1];
                rb.fill(col);
            }
        }
    }

    /// Horizontal gradient ribbon with alpha, used for accent lines and glows.
    pub fn grad_h_a(&mut self, x: i32, y: i32, w: i32, h: i32, c0: u32, c1: u32, alpha: f32) {
        if w <= 0 || h <= 0 || alpha <= 0.0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let x1 = ((x + w) as usize).min(self.w);
        let y0 = y.max(0) as usize;
        let y1 = ((y + h) as usize).min(self.h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let denom = (w - 1).max(1) as f32;
        for xx in x0..x1 {
            let col = lerp_col(c0, c1, (xx as i32 - x) as f32 / denom);
            for yy in y0..y1 {
                let idx = yy * self.w + xx;
                self.buf[idx] = blend_px(self.buf[idx], col, alpha);
            }
        }
    }

    /// Rounded outline.
    pub fn border_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32, alpha: f32) {
        if w <= 2 || h <= 2 || alpha <= 0.0 {
            return;
        }
        let r = r.min(w / 2).min(h / 2).max(0);
        self.rect_a(x + r, y, w - 2 * r, 1, color, alpha);
        self.rect_a(x + r, y + h - 1, w - 2 * r, 1, color, alpha);
        self.rect_a(x, y + r, 1, h - 2 * r, color, alpha);
        self.rect_a(x + w - 1, y + r, 1, h - 2 * r, color, alpha);
        if r <= 0 {
            return;
        }
        let rf = r as f32;
        for dy in 0..r {
            for dx in 0..r {
                let px = dx as f32 + 0.5 - rf;
                let py = dy as f32 + 0.5 - rf;
                let d = (px * px + py * py).sqrt();
                let cov = (1.0 - (d - (rf - 0.5)).abs()).clamp(0.0, 1.0);
                if cov > 0.04 {
                    let a = alpha * cov;
                    self.px(x + dx, y + dy, color, a);
                    self.px(x + w - 1 - dx, y + dy, color, a);
                    self.px(x + dx, y + h - 1 - dy, color, a);
                    self.px(x + w - 1 - dx, y + h - 1 - dy, color, a);
                }
            }
        }
    }

    /// Soft dark drop shadow behind a rectangle.
    pub fn shadow(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        for i in 1..=5 {
            let a = 0.055 - i as f32 * 0.008;
            self.round_rect_a(x - i, y + i / 2 + 1, w + i * 2, h + i, r + i, 0x0000_0000, a.max(0.012));
        }
    }

    /// Soft accent glow around a rounded rectangle.
    pub fn glow(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32, strength: f32) {
        if strength <= 0.01 {
            return;
        }
        for i in 1..=4 {
            let a = strength * (0.16 - i as f32 * 0.03);
            self.round_rect_a(x - i, y - i, w + i * 2, h + i * 2, r + i, color, a.max(0.0));
        }
    }

    /// Rounded filled circle.
    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, color: u32, alpha: f32) {
        if r <= 0 || alpha <= 0.0 {
            return;
        }
        let rf = r as f32;
        for dy in -r..=r {
            let yy = cy + dy;
            if yy < 0 || yy >= self.h as i32 {
                continue;
            }
            let d = dy as f32 + 0.5;
            let half = (rf * rf - d * d).max(0.0).sqrt();
            let start = cx as f32 - half;
            let end = cx as f32 + half;
            let ix0 = start.floor() as i32;
            let ix1 = end.ceil() as i32;
            for pxi in ix0..ix1 {
                if pxi < 0 || pxi >= self.w as i32 {
                    continue;
                }
                let cov = (end.min(pxi as f32 + 1.0) - start.max(pxi as f32)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let idx = yy as usize * self.w + pxi as usize;
                    self.buf[idx] = blend_px(self.buf[idx], color, alpha * cov);
                }
            }
        }
    }

    /// Glow ring behind a circle (used for slider thumbs and indicator dots).
    pub fn circle_glow(&mut self, cx: i32, cy: i32, r: i32, color: u32, strength: f32) {
        for i in 1..=3 {
            let a = strength * (0.20 - i as f32 * 0.05);
            self.circle(cx, cy, r + i * 2, color, a.max(0.0));
        }
    }

    /// Small chevron arrow. dir = -1 points left, 1 points right.
    pub fn chevron(&mut self, cx: i32, cy: i32, dir: i32, color: u32) {
        for i in 0..4 {
            let xx = cx - dir * (1 - i);
            let yy1 = cy - 4 + i;
            let yy2 = cy + 4 - i;
            self.rect(xx, yy1, 2, 2, color);
            self.rect(xx, yy2 - 1, 2, 2, color);
        }
    }

    // --- composite widgets ------------------------------------------------

    pub fn hover(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.mx >= x && self.mx < x + w && self.my >= y && self.my < y + h
    }

    /// Rounded glass panel with shadow, gradient fill and thin border.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.shadow(x, y, w, h, 14);
        self.round_grad_v(x, y, w, h, 14, C_PANEL_TOP, C_PANEL);
        // subtle top highlight line
        self.grad_h_a(x + 14, y, w - 28, 1, C_ACCENT, C_ACCENT2, 0.22);
        self.border_round(x, y, w, h, 14, C_BORDER, 0.9);
    }

    /// Small rounded inner card.
    pub fn card(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        self.round_rect(x, y, w, h, r, C_PANEL2);
        self.border_round(x, y, w, h, r, C_BORDER, 0.75);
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

    /// Draw a small rounded badge; returns its total width.
    pub fn pill(&mut self, x: i32, y: i32, label: &str, fg: u32, bg: u32) -> i32 {
        let tw = font::ui_width(label) as i32;
        let w = tw + 14;
        self.round_rect(x, y, w, 18, 9, bg);
        self.text(x + 7, y + 1, label, fg);
        w
    }

    /// Draw a small label/value row (no border).
    pub fn label(&mut self, x: i32, y: i32, max_x: i32, left: &str, right: &str, color: u32) {
        self.text_clip(x, y, max_x, left, C_DIM);
        self.text_right(max_x, y, right, color);
    }

    /// Clickable button. `on` draws the active state. Returns true on click.
    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, on: bool) -> bool {
        let hov = self.hover(x, y, w, h);
        let t = hover_val(1, x, y, w, h, label, hov);
        if on {
            self.glow(x, y, w, h, 9, C_ACCENT, 0.45);
            self.round_grad_v(x, y, w, h, 9, 0x001C_576F, 0x0014_3A55);
            self.border_round(x, y, w, h, 9, C_ACCENT, 0.85);
        } else {
            let base = lerp_col(C_BTN, C_BTN_HOVER, t);
            self.round_grad_v(x, y, w, h, 9, lerp_col(base, 0x0030_3E64, 0.35 + 0.25 * t), base);
            self.border_round(x, y, w, h, 9, lerp_col(C_BORDER, 0x0048_6396, t), 0.95);
        }
        let tw = font::ui_width(label) as i32;
        let tx = x + ((w - tw) / 2).max(6);
        let ty = y + (h - 16) / 2;
        let col = if on { 0x00CF_F4FF } else { lerp_col(C_DIM, C_TEXT, 0.5 + 0.5 * t) };
        self.text_clip(tx, ty, x + w - 4, label, col);
        hov && self.clicked
    }

    /// Selector row: label, value pill and two round arrow buttons.
    pub fn cycler(&mut self, x: i32, y: i32, w: i32, label: &str, value: &str, accent: u32) -> Option<i32> {
        let row_h = 26;
        self.text(x, y, label, C_DIM);
        let by = y + 20;
        let lw = 26;
        let mut delta = None;
        if self.arrow_button(x, by, lw, row_h, -1) {
            delta = Some(-1);
        }
        if self.arrow_button(x + w - lw, by, lw, row_h, 1) {
            delta = Some(1);
        }
        let vx = x + lw + 4;
        let vw = w - lw * 2 - 8;
        self.round_rect(vx, by, vw, row_h, 9, C_PANEL2);
        self.border_round(vx, by, vw, row_h, 9, C_BORDER, 0.9);
        let tw = font::ui_width(value) as i32;
        self.text_clip(vx + ((vw - tw) / 2).max(6), by + 5, vx + vw - 4, value, accent);
        delta
    }

    /// Small rounded arrow button with a chevron glyph.
    pub fn arrow_button(&mut self, x: i32, y: i32, w: i32, h: i32, dir: i32) -> bool {
        let hov = self.hover(x, y, w, h);
        let t = hover_val(2, x, y, w, h, if dir < 0 { "l" } else { "r" }, hov);
        let bg = lerp_col(C_BTN, C_BTN_HOVER, t);
        self.round_rect(x, y, w, h, 8, bg);
        self.border_round(x, y, w, h, 8, lerp_col(C_BORDER, C_ACCENT, t * 0.8), 0.95);
        self.chevron(x + w / 2 + dir, y + h / 2, dir, lerp_col(C_DIM, C_TEXT, t));
        hov && self.clicked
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
        self.text(x, y, label, C_DIM);
        self.text_right(x + w, y, &fmt, C_TEXT);
        let ty = y + 24;
        let hovered = self.hover(x, ty - 6, w, 22);
        let active = drag.map(|d| d == id).unwrap_or(false);
        if hovered && self.clicked {
            *drag = Some(id);
        }
        if !self.mouse_down && active {
            *drag = None;
        }
        let before = *value;
        if drag.map(|d| d == id).unwrap_or(false) && self.mouse_down {
            let t = ((self.mx - x) as f32 / w as f32).clamp(0.0, 1.0);
            *value = min + t * (max - min);
        }
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        let t_hov = hover_val(3, x, y, w, 40, label, hovered || active);
        // track
        self.round_rect(x, ty, w, 6, 3, 0x0019_2136);
        self.border_round(x, ty, w, 6, 3, C_BORDER, 0.8);
        let fill_w = ((w as f32) * t).max(0.0);
        if fill_w > 2.0 {
            let fw = fill_w.max(6.0).min(w as f32) as i32;
            self.round_grad_v(x, ty, fw, 6, 3, lerp_col(0x003F_C8F0, C_ACCENT, t_hov * 0.3), lerp_col(C_VIOLET, C_ACCENT, 0.35));
        }
        // thumb
        let kx = x + (t * (w - 12) as f32) as i32 + 6;
        let ky = ty + 3;
        self.circle_glow(kx, ky, 5, C_ACCENT, 0.35 + 0.55 * t_hov);
        self.circle(kx, ky, 6, 0x00F2_F8FF, 1.0);
        self.circle(kx, ky, 3, lerp_col(C_ACCENT, C_VIOLET, 0.35), 1.0);
        (*value - before).abs() > 1e-6
    }

    /// Toggle switch with animated knob; returns true when clicked.
    pub fn toggle(&mut self, x: i32, y: i32, w: i32, label: &str, on: bool) -> bool {
        let h = 24;
        let hov = self.hover(x, y, w, h);
        let t = hover_val(4, x, y, w, h, label, hov);
        let a = ease_val(key_of(5, x, y, w, h, label), if on { 1.0 } else { 0.0 }, 18.0, frame_dt());
        self.text_clip(x, y + 4, x + w - 52, label, lerp_col(C_DIM, C_TEXT, 0.35 + 0.65 * t.max(a)));
        let sw = 42;
        let sx = x + w - sw;
        let sy = y + 2;
        let bg = lerp_col(lerp_col(C_PANEL2, 0x0024_2F4C, t), 0x0030_7A9E, a);
        self.round_grad_v(sx, sy, sw, 20, 10, lerp_col(bg, C_ACCENT, 0.10 * a), bg);
        self.border_round(sx, sy, sw, 20, 10, lerp_col(lerp_col(C_BORDER, 0x0040_5A86, t), C_ACCENT, a), 0.95);
        let kx = sx + 10 + ((sw - 20) as f32 * a) as i32;
        let ky = sy + 10;
        if a > 0.05 {
            self.circle_glow(kx, ky, 6, C_ACCENT, 0.5 * a);
        }
        self.circle(kx, ky, 7, lerp_col(0x00B4_BFD8, 0x00F4_F9FF, a), 1.0);
        hov && self.clicked
    }

    /// Rounded text field with animated focus border and caret.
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
        let t = hover_val(6, x, y, w, h, label, hov || focused);
        let f = ease_val(key_of(7, x, y, w, h, label), if focused { 1.0 } else { 0.0 }, 16.0, frame_dt());
        if f > 0.05 {
            self.glow(x, y, w, h, 9, C_ACCENT, 0.5 * f);
        }
        self.round_rect(x, y, w, h, 9, lerp_col(C_PANEL2, 0x001B_2438, t));
        self.border_round(x, y, w, h, 9, lerp_col(lerp_col(C_BORDER, 0x0044_5F90, t), C_ACCENT, f), 0.95);
        let ty = y + (h - 16) / 2;
        if value.is_empty() {
            self.text_clip(x + 8, ty, x + w - 4, label, C_FAINT);
        } else {
            self.text_clip(x + 8, ty, x + w - 4, value, C_TEXT);
        }
        if focused && caret_blink {
            let tw = (font::ui_width(value) as i32 + 8).min(w - 4);
            self.rect(x + tw, ty - 1, 2, 18, C_ACCENT);
        }
        hov && self.clicked
    }

    /// Rounded progress bar with gradient fill.
    pub fn progress(&mut self, x: i32, y: i32, w: i32, h: i32, t: f32, color: u32) {
        let r = h / 2;
        self.round_rect(x, y, w, h, r, C_PANEL2);
        self.border_round(x, y, w, h, r, C_BORDER, 0.8);
        let fw = ((w - 4) as f32 * t.clamp(0.0, 1.0)) as i32;
        if fw > 2 {
            self.round_grad_v(x + 2, y + 2, fw, h - 4, (h - 4) / 2, color, lerp_col(color, C_VIOLET, 0.55));
        }
    }
}
