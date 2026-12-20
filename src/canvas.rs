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

/// Output style. 0 = ASCII glyph cells, 1 = chunky pixel-art blocks.
pub const RENDER_MODES: &[(&str, &str)] = &[("ASCII Art", "ascii"), ("Pixel Art", "pixel")];

/// Pixel-art block sizes, from fine to chunky. Each value is the target art
/// width in art pixels; the block size is derived from the output width.
pub const PIXEL_SIZES: &[&str] = &["Fine", "Classic", "Chunky"];
const PIXEL_TARGET_W: [usize; 3] = [240, 160, 96];

// Curated retro palettes (packed 0xRRGGBB). An empty palette means "auto":
// 5 levels per channel (125 colours) built from the scene's own colours.
const PAL_PICO8: &[u32] = &[
    0x000000, 0x1D2B53, 0x7E2553, 0x008751, 0xAB5236, 0x5F574F, 0xC2C3C7, 0xFFF1E8,
    0xFF004D, 0xFFA300, 0xFFEC27, 0x00E436, 0x29ADFF, 0x83769C, 0xFF77A8, 0xFFCCAA,
];
const PAL_SWEETIE: &[u32] = &[
    0x1A1C2C, 0x5D275D, 0xB13E53, 0xEF7D57, 0xFFCD75, 0xA7F070, 0x38B764, 0x257179,
    0x29366F, 0x3B5DC9, 0x41A6F6, 0x73EFF7, 0xF4F4F4, 0x94B0C2, 0x566C86, 0x333C57,
];
const PAL_GAMEBOY: &[u32] = &[0x0F380F, 0x306230, 0x8BAC0F, 0x9BBC0F];
const PAL_VAPOR: &[u32] = &[
    0x0B0F2B, 0x1B1F4B, 0x3B2A7A, 0x6B3FB5, 0xB14BD6, 0xFF5FD2, 0xFF8FA3, 0xFFD1A9,
    0xFFF4D6, 0x7DF9FF, 0x34D9FF, 0x1B8FFF, 0x2B4CFF, 0x00E0A4, 0xA8FF60, 0xFFFFFF,
];
pub static PIXEL_PALETTES: &[(&str, &[u32])] = &[
    ("Scene 125", &[]),
    ("PICO-8", PAL_PICO8),
    ("Sweetie 16", PAL_SWEETIE),
    ("Game Boy", PAL_GAMEBOY),
    ("Vapor Dream", PAL_VAPOR),
];

/// 4x4 ordered-dither threshold matrix (Bayer).
const BAYER4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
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
    pub render_mode: usize,
    pub pixel_palette: usize,
    pub pixel_size: usize,
    pub pixel_dither: bool,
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
            render_mode: 0,
            pixel_palette: 0,
            pixel_size: 1,
            pixel_dither: true,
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
    if p.render_mode == 1 {
        render_field_pixel(f, p, pixels, w, t, ox, oy, rw, rh);
        return;
    }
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

// ---------------------------------------------------------------------------
// Pixel-art renderer
// ---------------------------------------------------------------------------

#[inline]
fn bayer(ax: usize, ay: usize) -> f32 {
    (BAYER4[ay & 3][ax & 3] as f32 + 0.5) / 16.0
}

/// The palette selected by the render params (empty slice = auto palette).
#[inline]
fn palette(p: &RenderParams) -> &'static [u32] {
    PIXEL_PALETTES[p.pixel_palette.min(PIXEL_PALETTES.len() - 1)].1
}

/// Block size and art grid for a target rectangle, or None if it is too small.
/// Each block is a square so art pixels never stretch.
#[inline]
fn pixel_grid(p: &RenderParams, rw: usize, rh: usize) -> Option<(usize, usize, usize)> {
    let target = PIXEL_TARGET_W[p.pixel_size.min(PIXEL_TARGET_W.len() - 1)];
    let block = (rw / target).max(1);
    let (art_w, art_h) = (rw / block, rh / block);
    (art_w > 0 && art_h > 0).then_some((block, art_w, art_h))
}

/// Snap one colour to the chosen palette with ordered dithering. For the
/// auto palette the colour is quantised to 5 levels per channel (125 colours)
/// and the dither smooths banding; curated palettes use nearest-colour match.
#[inline]
fn palette_color(pal: &[u32], dither: bool, c: [f32; 3], ax: usize, ay: usize) -> u32 {
    let t = bayer(ax, ay) - 0.5;
    if pal.is_empty() {
        const LEVELS: f32 = 5.0;
        let step = 1.0 / (LEVELS - 1.0);
        let off = if dither { t * step } else { 0.0 };
        let mut out = [0.0f32; 3];
        for i in 0..3 {
            let q = ((c[i] + off) * (LEVELS - 1.0)).round() / (LEVELS - 1.0);
            out[i] = q.clamp(0.0, 1.0);
        }
        pack(out)
    } else {
        let d = if dither { t * 0.32 } else { 0.0 };
        let r = (c[0] + d).clamp(0.0, 1.0);
        let g = (c[1] + d).clamp(0.0, 1.0);
        let b = (c[2] + d).clamp(0.0, 1.0);
        let mut best = pal[0];
        let mut bd = f32::MAX;
        for &pc in pal {
            let pr = ((pc >> 16) & 0xff) as f32 / 255.0;
            let pg = ((pc >> 8) & 0xff) as f32 / 255.0;
            let pb = (pc & 0xff) as f32 / 255.0;
            let dr = r - pr;
            let dg = g - pg;
            let db = b - pb;
            // Perceptual weighting keeps luminance detail first.
            let dist = dr * dr * 0.30 + dg * dg * 0.59 + db * db * 0.11;
            if dist < bd {
                bd = dist;
                best = pc;
            }
        }
        best
    }
}

/// Fill one art pixel as a crisp block, clipped to the target rectangle.
#[inline]
#[allow(clippy::too_many_arguments)]
fn paint_block(
    pixels: &mut [u32],
    w: usize,
    ox: usize,
    oy: usize,
    rw: usize,
    rh: usize,
    block: usize,
    ax: usize,
    ay: usize,
    color: u32,
) {
    let px = ox + ax * block;
    let py0 = oy + ay * block;
    if px >= ox + rw || py0 >= oy + rh {
        return;
    }
    let bw = block.min(ox + rw - px);
    let bh = block.min(oy + rh - py0);
    for yy in 0..bh {
        let start = (py0 + yy) * w + px;
        if start + bw <= pixels.len() {
            pixels[start..start + bw].fill(color);
        }
    }
}

/// Pixel-art path for scene fields: sample one colour per art pixel on a
/// low-resolution grid, dither to the palette, then draw chunky blocks.
#[allow(clippy::too_many_arguments)]
fn render_field_pixel(
    f: Field,
    p: &RenderParams,
    pixels: &mut [u32],
    w: usize,
    t: f32,
    ox: usize,
    oy: usize,
    rw: usize,
    rh: usize,
) {
    let Some((block, art_w, art_h)) = pixel_grid(p, rw, rh) else {
        return;
    };
    let asp = art_w as f32 / art_h as f32;
    let inv_h = 1.0 / art_h as f32;
    let cm = p.color_mode.min(COLOR_MODES.len() - 1);
    let pal = palette(p);
    let parallax = p.parallax && !p.reduced_motion;
    for ay in 0..art_h {
        let y0 = (ay as f32 + 0.5) * inv_h - 0.5;
        for ax in 0..art_w {
            let x0 = (ax as f32 + 0.5) * inv_h - asp * 0.5;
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
            let shade = 0.20 + 0.88 * v;
            let c = [
                (col[0] * shade + 0.02).clamp(0.0, 1.0),
                (col[1] * shade + 0.02).clamp(0.0, 1.0),
                (col[2] * shade + 0.02).clamp(0.0, 1.0),
            ];
            let color = palette_color(pal, p.pixel_dither, c, ax, ay);
            paint_block(pixels, w, ox, oy, rw, rh, block, ax, ay, color);
        }
    }
}

/// Sample the living picture at (u, v): shimmer, light sweep, invert, tone
/// shaping and colour mode. Shared by the ASCII and pixel-art image paths.
#[allow(clippy::too_many_arguments)]
fn custom_shade(
    art: &CustomArt,
    p: &RenderParams,
    t: f32,
    mut u: f32,
    mut v: f32,
    custom_anim: bool,
    parallax: bool,
) -> (f32, [f32; 3], [f32; 3]) {
    let cm = p.color_mode.min(COLOR_MODES.len() - 1);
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
    let raw = [
        (r * scale).clamp(0.0, 1.6),
        (g * scale).clamp(0.0, 1.6),
        (b * scale).clamp(0.0, 1.6),
    ];
    let col = apply_color_mode(cm, vv, raw);
    (vv, col, raw)
}

/// Pixel-art path for user images: same low-resolution grid, palette snap and
/// block drawing, with the living-picture shimmer kept intact.
#[allow(clippy::too_many_arguments)]
fn render_custom_pixel(
    art: &CustomArt,
    p: &RenderParams,
    pixels: &mut [u32],
    w: usize,
    t: f32,
    ox: usize,
    oy: usize,
    rw: usize,
    rh: usize,
) {
    let Some((block, art_w, art_h)) = pixel_grid(p, rw, rh) else {
        return;
    };
    let pal = palette(p);
    let custom_anim = p.custom_anim && !p.reduced_motion;
    let parallax = p.parallax && !p.reduced_motion;
    for ay in 0..art_h {
        for ax in 0..art_w {
            let u = (ax as f32 + 0.5) / art_w as f32;
            let v = (ay as f32 + 0.5) / art_h as f32;
            let (vv, col, _) = custom_shade(art, p, t, u, v, custom_anim, parallax);
            let shade = 0.20 + 0.88 * vv;
            let c = [
                (col[0] * shade + 0.02).clamp(0.0, 1.0),
                (col[1] * shade + 0.02).clamp(0.0, 1.0),
                (col[2] * shade + 0.02).clamp(0.0, 1.0),
            ];
            let color = palette_color(pal, p.pixel_dither, c, ax, ay);
            paint_block(pixels, w, ox, oy, rw, rh, block, ax, ay, color);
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
    if p.render_mode == 1 {
        render_custom_pixel(art, p, pixels, w, t, ox, oy, rw, rh);
        return;
    }
    let cols = rw / CELL_W;
    let rows = rh / CELL_H;
    if cols == 0 || rows == 0 {
        return;
    }
    let ramp = ramp_bytes(p);
    let n = ramp.len();
    let custom_anim = p.custom_anim && !p.reduced_motion;
    let parallax = p.parallax && !p.reduced_motion;
    for cy in 0..rows {
        for cx in 0..cols {
            let u = (cx as f32 + 0.5) / cols as f32;
            let v = (cy as f32 + 0.5) / rows as f32;
            let (vv, col, raw) = custom_shade(art, p, t, u, v, custom_anim, parallax);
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
