//! Calm scenes, part 2.

use crate::mathx::*;
use crate::scenes::{stars, Out};

pub fn snowfall(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let mut v = 0.10 + 0.10 * g;
    let mut col = mix3([0.05, 0.08, 0.16], [0.12, 0.18, 0.30], g);
    for layer in 0..3 {
        let fl = layer as f32;
        let scale = 5.0 + fl * 4.0;
        let speed = 0.35 + fl * 0.30;
        let gx = (x + 0.25 * (y * 3.0 + t * 0.2 + fl)) * scale;
        let gy = y * scale * 0.9 - t * speed * scale * 0.22;
        let ix = gx.floor() as i32;
        let iy = gy.floor() as i32;
        let h = hash2i(ix + layer * 31, iy + layer * 17);
        if h > 0.62 {
            let px = ix as f32 + hash2i(ix, iy + 5);
            let py = iy as f32 + hash2i(ix + 3, iy);
            let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
            let flick = 0.65 + 0.35 * (t * (1.0 + h * 2.0) + h * 17.0).sin();
            let k = star_point(d, 0.12 + 0.16 * h) * flick * (0.45 + 0.25 * fl);
            if k > 0.0 {
                v += k;
                col = mix3(col, [0.82, 0.90, 1.0], k.min(1.0));
            }
        }
    }
    let floor_ = smoothstep(0.28, 0.5, y + 0.02 * (x * 9.0 + t * 0.3).sin());
    v = (v + floor_ * 0.18).min(1.0);
    col = mix3(col, [0.35, 0.42, 0.55], floor_ * 0.5);
    (v, col)
}

pub fn nebula_bloom(x: f32, y: f32, t: f32) -> Out {
    let a = t * 0.03;
    let rx = x * a.cos() - y * a.sin();
    let ry = x * a.sin() + y * a.cos();
    let r = (rx * rx + ry * ry).sqrt();
    let w1 = fbm2(rx * 1.8 + 2.0, ry * 1.8 + t * 0.02, 5);
    let w2 = fbm2(rx * 2.6 - t * 0.03, ry * 2.6 + 5.0, 4);
    let n = (w1 * 0.7 + w2 * 0.3 + 0.15).max(0.0);
    let bloom = smoothstep(0.0, 0.75, n) * (1.0 - smoothstep(0.15, 0.95, r) * 0.75);
    let core = glow(r, 0.35) * 0.5;
    let hue = 0.62 + 0.25 * w2 + 0.10 * (rx * 1.5 + t * 0.05);
    let c1 = hsv(hue, 0.72, 1.0);
    let c2 = hsv(hue + 0.35, 0.85, 1.0);
    let col = mix3(c2, c1, clamp01(w1 + 0.4));
    let st = stars(rx, ry, t, 26.0, 13);
    let v = (0.04 + bloom * 0.62 + core * (0.5 + 0.5 * n) + st * 0.9).min(1.0);
    let col = mix3(col, [0.95, 0.97, 1.0], (st * 0.9).min(1.0));
    (v, col)
}

pub fn silk_ribbons(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.04;
    let mut col = [0.03, 0.03, 0.07];
    for i in 0..6 {
        let fi = i as f32;
        let y0 = -0.30
            + fi * 0.115
            + 0.09 * (x * 1.7 + t * 0.33 + fi * 1.3).sin()
            + 0.035 * (x * 4.2 - t * 0.5 + fi).sin();
        let thick = 0.020 + 0.016 * (x * 3.0 + t * 0.4 + fi).sin().abs();
        let d = (y - y0).abs();
        let k = glow(d, thick * 3.2) * 0.85 + glow(d, thick) * 0.6;
        let c = pal(
            fi / 6.0 + x * 0.25 + t * 0.04,
            [0.55, 0.5, 0.55],
            [0.45, 0.4, 0.45],
            [1.0, 1.0, 1.0],
            [0.05, 0.30, 0.62],
        );
        v += k * (0.55 + 0.45 * (x * 2.0 - t * 0.3 + fi).sin().abs());
        col = mix3(col, c, (k * 1.2).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn bioluminescent_bay(x: f32, y: f32, t: f32) -> Out {
    let hz = -0.05f32;
    let mut v;
    let mut col;
    if y < hz {
        let st = stars(x, y, t, 18.0, 41) * 0.5;
        v = 0.05 + st;
        col = mix3([0.02, 0.05, 0.10], [0.7, 0.85, 1.0], st.min(1.0));
    } else {
        let wy = y - hz;
        v = 0.09 + 0.06 * (1.0 - wy);
        col = [0.02, 0.05, 0.10];
        for i in 0..7 {
            let fi = i as f32;
            let h = hash2i(i, 9);
            let cx = (h * 1.8 - 0.9) + 0.35 * (t * 0.13 + fi * 1.7).sin();
            let cy = hz + 0.06 + h * 0.35 + 0.05 * (t * 0.21 + fi * 2.3).cos();
            let d = ((x - cx).powi(2) + ((y - cy) * 1.7).powi(2)).sqrt();
            let k = glow(d, 0.11 + 0.07 * h) * (0.55 + 0.45 * (t * 0.9 + fi * 1.9).sin());
            if k > 0.0 {
                v += k * 0.8;
                col = mix3(col, [0.18, 0.95, 0.82], k.min(1.0));
            }
        }
        let arc = ((x * 9.0 + t * 0.5).sin() * (y * 26.0 - t * 1.3).sin()).max(0.0).powf(4.0);
        v += arc * 0.30;
        col = mix3(col, [0.20, 0.75, 0.70], (arc * 0.8).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn golden_dunes(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let sky = mix3([0.35, 0.16, 0.10], [0.98, 0.70, 0.35], g);
    let sun_d = ((x + 0.38).powi(2) + (y + 0.16).powi(2)).sqrt();
    let sun = smoothstep(0.10, 0.085, sun_d) + glow(sun_d, 0.42) * 0.45;
    let mut v = (0.14 + sun * 0.75).min(1.0);
    let mut col = mix3(sky, [1.0, 0.86, 0.55], (sun * 0.85).min(1.0));
    for i in 0..3 {
        let fi = i as f32;
        let ridge = 0.10
            + fi * 0.13
            + 0.07 * (x * (1.6 + fi * 0.5) + t * 0.12 * (1.0 + fi) + fi * 2.1).sin()
            + 0.035 * (x * (4.0 + fi) - t * 0.2 + fi).sin();
        if y > ridge {
            let depth = ((y - ridge) / (0.55 - fi * 0.1)).clamp(0.0, 1.0);
            let sand = 0.22 + 0.30 * (1.0 - depth) + 0.12 * noise2(x * 16.0 + t * 0.2, y * 40.0);
            v = (0.16 + sand * (0.9 - fi * 0.16)).min(1.0);
            col = mix3([0.55, 0.30, 0.16], [0.98, 0.72, 0.36], ((1.0 - depth) * (0.85 - fi * 0.2)).max(0.0));
            let hi = glow(y - ridge, 0.028) * 0.5;
            v = (v + hi * 0.25).min(1.0);
            col = mix3(col, [1.0, 0.92, 0.70], (hi * 0.6).min(1.0));
        }
    }
    let ws = ((x * 6.0 + y * 22.0 - t * 1.6).sin() * 0.5 + 0.5).powf(12.0) * smoothstep(0.0, 0.3, y) * 0.22;
    v = (v + ws).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.8], ws.min(1.0));
    (v, col)
}

pub fn rain_on_glass(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.07;
    let mut col = [0.04, 0.06, 0.12];
    for i in 0..9 {
        let fi = i as f32;
        let h = hash2i(i, 5);
        let h2 = hash2i(i, 23);
        let bx = h * 1.8 - 0.9;
        let by = h2 * 0.8 - 0.35 + 0.02 * (t * 0.2 + fi).sin();
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let c = hsv(0.5 + h2 * 0.4, 0.6, 1.0);
        let k = glow(d, 0.16 + 0.08 * h) * 0.22;
        v += k;
        col = mix3(col, c, k.min(1.0));
    }
    let scale = 11.0f32;
    let ix = (x * scale).floor() as i32;
    let iy = ((y + 0.5) * scale * 1.15).floor() as i32;
    for dy in 0..2 {
        let cy = iy - dy;
        let h = hash2i(ix + 3, cy + 17);
        if h < 0.55 {
            continue;
        }
        let px = (ix as f32 + 0.25 + 0.5 * hash2i(ix, cy)) / scale;
        let frac = hash2i(ix, cy + 5);
        let mut dy0 = -0.5 + (cy as f32 + frac) / (scale * 1.15);
        let trickle = if h > 0.86 {
            (t * (0.06 + 0.05 * h) + h * 9.0).fract()
        } else {
            0.0
        };
        dy0 += trickle * 0.12;
        let dx = x - px;
        let ddy = y - dy0;
        let lens = (1.0 - (dx * dx * 1500.0 + ddy * ddy * 4800.0)).max(0.0).powf(0.6);
        let tail_len = 0.14 * trickle.max(0.02);
        let tail = if trickle > 0.0 && dx.abs() < 0.0065 && ddy < 0.0 && ddy > -tail_len {
            (1.0 + ddy / tail_len) * (1.0 - dx.abs() / 0.0065) * 0.35
        } else {
            0.0
        };
        let k = lens * 0.9 + tail;
        if k > 0.0 {
            v += k;
            col = mix3(col, [0.72, 0.88, 1.0], (k.min(1.0)) * 0.8);
        }
    }
    (v.min(1.0), col)
}
