//! Bitmap text drawing on a 32-bit pixel buffer using the 8x8 font from
//! `font8x8`. Two drawing styles are provided:
//!  * `text` draws 8x8 glyphs (dense ASCII art and small labels).
//!  * `text_ui` draws 8x16 glyphs (each font row doubled) for readable UI copy.

use font8x8::{UnicodeFonts, BASIC_FONTS};

#[inline]
pub fn glyph(ch: char) -> [u8; 8] {
    BASIC_FONTS.get(ch).unwrap_or([0; 8])
}

/// Draw 8x16 text (rows doubled vertically). Returns the x after the last glyph.
pub fn text_ui(buf: &mut [u32], w: usize, h: usize, mut x: usize, y: usize, s: &str, color: u32) -> usize {
    for ch in s.chars() {
        let g = glyph(ch);
        for (ry, bits) in g.iter().enumerate() {
            if *bits == 0 {
                continue;
            }
            draw_row_x2(buf, w, h, x, y + ry * 2, *bits, color);
            draw_row_x2(buf, w, h, x, y + ry * 2 + 1, *bits, color);
        }
        x += 8;
    }
    x
}

#[inline]
fn draw_row_x2(buf: &mut [u32], w: usize, h: usize, x: usize, y: usize, bits: u8, color: u32) {
    if x + 8 > w || y >= h {
        return;
    }
    let row = &mut buf[y * w + x..y * w + x + 8];
    for rx in 0..8 {
        if (bits >> rx) & 1 != 0 {
            row[rx] = color;
        }
    }
}

/// Draw 8x16 text clipped at `max_x`. Adds ".." when the text was cut.
pub fn text_ui_clip(buf: &mut [u32], w: usize, h: usize, x: usize, y: usize, max_x: usize, s: &str, color: u32) {
    let mut cx = x;
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if cx + 16 > max_x && chars.peek().is_some() {
            // not enough room for this glyph plus the rest: draw ".."
            if cx + 8 <= max_x {
                text_ui(buf, w, h, cx, y, ".", color);
            }
            if cx + 16 <= max_x {
                text_ui(buf, w, h, cx + 8, y, ".", color);
            }
            return;
        }
        text_ui(buf, w, h, cx, y, &ch.to_string(), color);
        cx += 8;
        if cx + 8 > max_x {
            return;
        }
    }
}

/// Width of 8x16 text in pixels.
pub fn ui_width(s: &str) -> usize {
    s.chars().count() * 8
}

/// Draw a 8x8 glyph bitmap scaled by an integer factor (used only for rare
/// decorative glyphs such as the logo mark).
#[allow(dead_code)]
pub fn draw_glyph_scaled(buf: &mut [u32], w: usize, h: usize, x: usize, y: usize, g: &[u8; 8], scale: usize, color: u32) {
    for (ry, bits) in g.iter().enumerate() {
        for rx in 0..8 {
            if (*bits >> rx) & 1 == 0 {
                continue;
            }
            let px = x + rx * scale;
            let py = y + ry * scale;
            for dy in 0..scale {
                if py + dy >= h {
                    break;
                }
                for dx in 0..scale {
                    if px + dx < w {
                        buf[(py + dy) * w + px + dx] = color;
                    }
                }
            }
        }
    }
}
