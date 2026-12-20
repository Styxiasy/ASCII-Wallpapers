//! ASCII frame renderer: turns a scene field (or a converted image) into
//! coloured glyphs on a 32-bit pixel buffer.
//!
//! Cell geometry is fixed: 7 px wide, 8 px tall (a trimmed 8x8 glyph with
//! its empty right column removed), which shows many more cells of detail.

use std::sync::OnceLock;

use font8x8::{UnicodeFonts, BASIC_FONTS};

use crate::image_ascii::CustomArt;
use crate::scenes::Field;

pub const CELL_W: usize = 7;
pub const CELL_H: usize = 8;

pub const BG_BASE: u32 = 0x0005_060A;

/// Character ramps from sparse (dark) to dense (bright). The Detail ramp is
/// sorted by real glyph ink at runtime, so brightness steps stay even.
pub const RAMPS: &[(&str, &str)] = &[
    ("Detail", " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"),
    ("Classic", " .:-=+*#%@"),
    ("Minimal", " .:#@"),
    ("Binary", " 01"),
    ("Bubbles", " .oO@"),
    ("Shade", " .,:;+*&%#"),
];

pub const COLOR_MODES: &[(&str, &str)] = &[
    ("Scene", "scene"),
    ("Mono", "mono"),
    ("Phosphor", "phosphor"),
    ("Amber", "amber"),
    ("Ice", "ice"),
    ("Vapor", "vapor"),
];

#[derive(Clone, Debug)]
pub struct RenderParams {
    pub ramp: usize,
    pub color_mode: usize,
    pub brightness: f32,
    pub contrast: f32,
    pub speed: f32,
    pub custom_invert: bool,
    pub custom_anim: bool,
    pub parallax: bool,
    pub reduced_motion: bool,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            ramp: 0,
            color_mode: 0,
            brightness: 1.0,
            contrast: 1.0,
            speed: 1.0,
            custom_invert: false,
            custom_anim: true,
            parallax: true,
            reduced_motion: false,
        }
    }
}

#[inline]
fn pack(c: [f32; 3]) -> u32 {
    let r = (c[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let g = (c[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let b = (c[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    (r << 16) | (g << 8) | b
}

#[inline]
fn apply_color_mode(mode: usize, v: f32, col: [f32; 3]) -> [f32; 3] {
    match mode {
        1 => [v, v, v],
        2 => [v * 0.25, v, v * 0.42],
        3 => [v, v * 0.66, v * 0.18],
        4 => [v * 0.45, v * 0.82, v],
        5 => {
            // Vaporwave: cyan in the lows, pink in the highs.
            [
                v * (0.35 + 0.65 * v) + col[0] * 0.25,
                v * (0.75 - 0.35 * v) + col[1] * 0.15,
                v * (1.05 - 0.2 * v) + col[2] * 0.25,
            ]
        }
        _ => col,
    }
}

#[inline]
fn shape(v: f32, p: &RenderParams) -> f32 {
    let c = (v - 0.5) * p.contrast + 0.5;
    // A gentle lift keeps mid-tones readable on dark wallpapers.
    (c * p.brightness).clamp(0.0, 1.0).powf(0.85)
}

/// Number of lit pixels in one glyph. Used to order the Detail ramp by real
/// visual density instead of relying only on the hand-written order.
fn glyph_ink(ch: u8) -> u32 {
    let g = match BASIC_FONTS.get(ch as char) {
        Some(g) => g,
        None => return 0,
    };
    g.iter().map(|row| row.count_ones()).sum()
}

fn detail_ramp() -> &'static [u8] {
    static DETAIL: OnceLock<Vec<u8>> = OnceLock::new();
    DETAIL.get_or_init(|| {
        let src = RAMPS[0].1.as_bytes();
        let mut glyphs: Vec<(u32, usize, u8)> = src
            .iter()
            .enumerate()
            .map(|(i, &ch)| (glyph_ink(ch), i, ch))
            .collect();
        glyphs.sort_by_key(|&(ink, i, _)| (ink, i));
        glyphs.into_iter().map(|(_, _, ch)| ch).collect()
    })
}

fn ramp_bytes(p: &RenderParams) -> &'static [u8] {
    let idx = p.ramp.min(RAMPS.len() - 1);
    if idx == 0 {
        detail_ramp()
    } else {
        RAMPS[idx].1.as_bytes()
    }
}

/// Paint one cell: background block + 8x8 glyph. `cx`/`cy` are grid coords.
#[inline]
fn paint_cell(
    pixels: &mut [u32],
    w: usize,
    cx: usize,
    cy: usize,
    ch: u8,
    fg: u32,
    bg: u32,
) {
    let px = cx * CELL_W;
    let py = cy * CELL_H;
    for yy in py..py + CELL_H {
        let row = &mut pixels[yy * w + px..yy * w + px + CELL_W];
        row.fill(bg);
    }
    if ch == b' ' {
        return;
    }
    let g = match BASIC_FONTS.get(ch as char) {
        Some(g) => g,
        None => return,
    };
    let gy = py + (CELL_H - 8) / 2;
    for (ry, bits) in g.iter().enumerate() {
        if *bits == 0 {
            continue;
        }
        let row = &mut pixels[(gy + ry) * w + px..(gy + ry) * w + px + CELL_W];
        for rx in 0..CELL_W {
            if (*bits >> rx) & 1 != 0 {
                row[rx] = fg;
            }
        }
    }
}

/// Render a procedural scene field into `pixels` (size w*h, 0x00RRGGBB).
/// `t` is the scene time in seconds, already multiplied by speed.
pub fn render_field(f: Field, p: &RenderParams, pixels: &mut [u32], w: usize, h: usize, t: f32) {
    pixels.fill(BG_BASE);
    render_field_into(f, p, pixels, w, h, t, 0, 0, w, h);
}

/// Same as `render_field` but only draws into the sub-rectangle (ox, oy, rw, rh)
/// of a larger buffer. Grid is aligned to the sub-rectangle origin.
pub fn render_field_into(
    f: Field,
    p: &RenderParams,
    pixels: &mut [u32],
    w: usize,
    _h: usize,
    t: f32,
    ox: usize,
    oy: usize,
    rw: usize,
    rh: usize,
) {
    let cols = rw / CELL_W;
    let rows = rh / CELL_H;
    if cols == 0 || rows == 0 {
        return;
    }
    let ramp = ramp_bytes(p);
    let n = ramp.len();
    let asp = rw as f32 / rh as f32;
    let inv_h = 1.0 / rh as f32;
    let cm = p.color_mode.min(COLOR_MODES.len() - 1);
    let parallax = p.parallax && !p.reduced_motion;
    for cy in 0..rows {
        let y0 = ((cy as f32 + 0.5) * CELL_H as f32) * inv_h - 0.5;
        for cx in 0..cols {
            let x0 = ((cx as f32 + 0.5) * CELL_W as f32) * inv_h - asp * 0.5;
            let (x, y) = if parallax {
                (
                    x0 + 0.03 * (t * 0.07).sin() * (1.0 - (y0 + 0.5)),
                    y0 + 0.015 * (t * 0.05).cos(),
                )
            } else {
                (x0, y0)
            };
            let (raw_v, raw_c) = f(x, y, t);
            let v = shape(raw_v, p);
            let col = apply_color_mode(cm, v, raw_c);
            let idx = ((v * (n - 1) as f32) + 0.0001) as usize;
            let ch = ramp[idx.min(n - 1)];
            let shade = 0.22 + 0.78 * v;
            let fg = pack([col[0] * shade + 0.06, col[1] * shade + 0.06, col[2] * shade + 0.06]);
            let bgk = 0.035 + 0.11 * v;
            let bg = pack([
                col[0] * bgk + 0.016,
                col[1] * bgk + 0.019,
                col[2] * bgk + 0.031,
            ]);
            paint_cell(pixels, w, ox + cx, oy + cy, ch, fg, bg);
        }
    }
}

/// Render a user-converted image as ASCII. The image is sampled from its
/// pre-fitted cell grid so any output resolution keeps the aspect ratio.
pub fn render_custom(art: &CustomArt, p: &RenderParams, pixels: &mut [u32], w: usize, h: usize, t: f32) {
    pixels.fill(BG_BASE);
    render_custom_into(art, p, pixels, w, h, t, 0, 0, w, h);
}

pub fn render_custom_into(
    art: &CustomArt,
    p: &RenderParams,
    pixels: &mut [u32],
    w: usize,
    _h: usize,
    t: f32,
    ox: usize,
    oy: usize,
    rw: usize,
    rh: usize,
) {
    let cols = rw / CELL_W;
    let rows = rh / CELL_H;
    if cols == 0 || rows == 0 {
        return;
    }
    let ramp = ramp_bytes(p);
    let n = ramp.len();
    let cm = p.color_mode.min(COLOR_MODES.len() - 1);
    for cy in 0..rows {
        for cx in 0..cols {
            let mut u = (cx as f32 + 0.5) / cols as f32;
            let mut v = (cy as f32 + 0.5) / rows as f32;
            let custom_anim = p.custom_anim && !p.reduced_motion;
            let parallax = p.parallax && !p.reduced_motion;
            let mut shine = 0.0f32;
            if custom_anim {
                // Living picture: gentle horizontal shimmer + light sweep.
                let amp = 0.0045 * (1.0 + 2.0 * v);
                let du = amp * ((v * 5.0 + t * 0.55) * std::f32::consts::TAU).sin();
                u = (u + du).clamp(0.0, 1.0);
                let sweep = (u + v * 0.6 - t * 0.12).rem_euclid(1.6);
                shine = (-(sweep * 9.0).powi(2)).exp() * 0.35;
                v = (v + 0.006 * (t * 0.35 + u * 3.0).sin()).clamp(0.0, 1.0);
            }
            if parallax {
                u = (u + 0.01 * (t * 0.07).sin()).clamp(0.0, 1.0);
                v = (v + 0.006 * (t * 0.05).cos()).clamp(0.0, 1.0);
            }
            let rgb = art.sample(u, v);
            let mut r = rgb[0] as f32 / 255.0;
            let mut g = rgb[1] as f32 / 255.0;
            let mut b = rgb[2] as f32 / 255.0;
            let mut lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            if p.custom_invert {
                lum = 1.0 - lum;
                r = 1.0 - r;
                g = 1.0 - g;
                b = 1.0 - b;
            }
            let bright = (lum * (0.9 + 0.5 * lum) + shine).clamp(0.0, 1.0);
            let vv = shape(bright, p);
            // Rebuild colour from the pixel colour, scaled by shaped value.
            let denom = lum.max(0.04);
            let scale = vv / denom;
            let raw = [(r * scale).clamp(0.0, 1.6), (g * scale).clamp(0.0, 1.6), (b * scale).clamp(0.0, 1.6)];
            let col = apply_color_mode(cm, vv, raw);
            let idx = ((vv * (n - 1) as f32) + 0.0001) as usize;
            let ch = ramp[idx.min(n - 1)];
            let shade = 0.22 + 0.78 * vv;
            let fg = pack([col[0] * shade + 0.05, col[1] * shade + 0.05, col[2] * shade + 0.05]);
            let bgk = 0.035 + 0.10 * vv;
            let bg = pack([raw[0] * bgk + 0.016, raw[1] * bgk + 0.019, raw[2] * bgk + 0.031]);
            paint_cell(pixels, w, ox + cx, oy + cy, ch, fg, bg);
        }
    }
}
