//! Energetic scenes, part 3.

use crate::mathx::*;
use crate::scenes::{stars, rain_layer};

pub fn plasma_storm(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let wx = fbm2(x * 1.5 + t * 0.15, y * 1.5 - t * 0.1, 3) * 0.9;
    let wy = fbm2(x * 1.5 - 4.0 + t * 0.1, y * 1.5 + 3.0 + t * 0.12, 3) * 0.9;
    let px = x * 2.2 + wx + t * 0.2;
    let py = y * 2.2 + wy;
    let v1 = (px * 1.7 + t * 0.8).sin();
    let v2 = (py * 1.4 - t * 0.6).sin();
    let v3 = ((px + py) * 1.1 + t * 0.5).sin();
    let v4 = ((px - py) * 0.9 - t * 0.7).sin();
    let k = ((v1 + v2 + v3 + v4) * 0.125 + 0.5).clamp(0.0, 1.0);
    let col = pal(k + t * 0.05, [0.5, 0.45, 0.55], [0.5, 0.45, 0.45], [1.0, 1.0, 1.0], [0.0, 0.25, 0.55]);
    (0.06 + k * 0.92, col)
}

pub fn starlane_runner(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = 0.16f32;
    if y < hz {
        let r = (x * x + (y - 0.05) * (y - 0.05)).sqrt();
        let ang = (y - 0.05).atan2(x);
        let seg = 46.0f32;
        let ap = (ang / TAU + 0.5) * seg;
        let ia = ap.floor() as i32;
        let h = hash2i(ia, 3);
        let fr = ap - ia as f32;
        let ph = fract(r * 2.4 - t * (0.9 + h * 1.2));
        let k = if h > 0.35 && ph < 0.30 {
            (1.0 - ph / 0.30).powf(1.5) * glow((fr - 0.5).abs(), 0.4)
        } else {
            0.0
        };
        let core = glow(r, 0.05) * 0.7;
        let v = (0.04 + k * 0.95 + core).min(1.0);
        let col = mix3(hsv(0.55 + h * 0.25, 0.6, 1.0), [1.0, 1.0, 1.0], (core * 1.2).min(1.0));
        (v, col)
    } else {
        let wy = (y - hz).max(0.001);
        let z = 0.10 / wy + t * 2.2;
        let lx = x / wy * 0.5;
        let lanes = (lx.abs() * 1.2 - 0.5).abs();
        let lane_line = smoothstep(0.10, 0.0, lanes);
        let dash = if fract(z * 2.0) > 0.5 { 1.0 } else { 0.0 };
        let k = ((lane_line * (0.4 + 0.6 * dash) + glow(wy, 0.04) * 0.6).min(1.0)) * clamp01(wy * 3.0);
        (0.05 + k * 0.85, mix3([0.1, 0.3, 0.9], [0.5, 0.95, 1.0], k))
    }
}

pub fn matrix_rain(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let cols = 34.0f32;
    let gx = (x + 0.95) / 1.9 * cols;
    let ix = gx.floor() as i32;
    let fx = gx - ix as f32;
    let h = hash2i(ix, 13);
    let speed = 0.35 + 0.9 * h;
    let phase = y * 10.0 - t * speed * 4.0 + h * 17.0;
    let head = phase.rem_euclid(13.0);
    let mut v = 0.035;
    let mut col = [0.02, 0.09, 0.05];
    if (fx - 0.5).abs() < 0.30 {
        let trail_len = 3.0 + 5.0 * hash2i(ix, 29);
        if head < trail_len {
            let fade = 1.0 - head / trail_len;
            let cell = ((y * 60.0 - t * speed * 24.0) * 0.7).floor();
            let glyph = hash3i(ix, cell as i32, (t * 1.5) as i32);
            if glyph > 0.22 {
                let k = fade.powf(1.6);
                v += k * 0.85;
                col = if head < 0.55 {
                    [0.80, 1.0, 0.85]
                } else {
                    mix3([0.05, 0.55, 0.25], [0.35, 1.0, 0.55], fade)
                };
            }
        }
    }
    (v.min(1.0), col)
}

pub fn pulse_rings(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let mut v = 0.04;
    let mut col = [0.04, 0.03, 0.10];
    for i in 0..4 {
        let fi = i as f32;
        let ph = fract(t + fi * 0.25);
        let rad = ph * 0.95;
        let ring = glow((r - rad).abs(), 0.035 + 0.05 * (1.0 - ph));
        let k = ring * (1.0 - ph).powf(1.5) * 1.1;
        let c = hsv(0.55 + fi * 0.12 + t * 0.05, 0.85, 1.0);
        v += k;
        col = mix3(col, c, (k * 1.3).min(1.0));
    }
    let core = glow(r, 0.08) * (0.55 + 0.45 * (t * std::f32::consts::TAU).sin());
    v = (v + core * 0.9).min(1.0);
    col = mix3(col, [1.0, 0.6, 0.95], core.min(1.0));
    (v, col)
}

pub fn dragon_fire(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.04;
    let mut col = [0.05, 0.02, 0.03];
    let sc = (fbm2(x * 5.0, y * 5.0, 3) * 0.5 + 0.5) * 0.10;
    v += sc;
    col = mix3(col, [0.25, 0.05, 0.05], (sc * 2.0).min(1.0));
    let along = (x + 0.9) / 1.8;
    if along > 0.0 && along < 1.0 {
        let cone = 0.05 + along * 0.34;
        let n = fbm2(x * 5.0 - t * 2.6, y * 6.0 + 2.0, 4) * 0.5 + 0.5;
        let n2 = noise2(x * 14.0 - t * 5.0, y * 14.0 - t * 2.0);
        let turb = ((y + 0.02 * (t * 3.0).sin()) / cone).abs().powf(1.8);
        let k = ((1.0 - turb) * (n * 1.2 + n2 * 0.25) * (1.0 - along * 0.55)).clamp(0.0, 1.15);
        if k > 0.02 {
            v = (0.08 + k * 0.95).min(1.0);
            col = mix3([0.95, 0.18, 0.04], [1.0, 0.92, 0.55], clamp01(k * 1.25 - along * 0.35));
        }
    }
    for i in 0..10 {
        let fi = i as f32;
        let h = hash2i(i, 57);
        let ph = fract(t * (0.7 + h * 0.6) + fi * 0.31);
        let ex = -0.9 + ph * 1.9;
        let ey = -0.10 + (h - 0.5) * 0.5 + 0.10 * ph * (h - 0.5);
        let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
        let k = glow(d, 0.022) * (1.0 - ph);
        if k > 0.0 {
            v += k;
            col = mix3(col, [1.0, 0.7, 0.3], k.min(1.0));
        }
    }
    (v.min(1.0), col)
}

pub fn comet_storm(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 20.0, 5) * 0.6;
    let mut v = 0.04 + st;
    let mut col = mix3([0.04, 0.05, 0.12], [0.75, 0.85, 1.0], st.min(1.0));
    for i in 0..7 {
        let h = hash2i(i, 31);
        let h2 = hash2i(i, 47);
        let spd = 0.22 + h * 0.28;
        let ph = fract(t * spd + h2);
        let sx = -1.05 + ph * 2.3;
        let sy = -0.55 + h * 0.9 + sx * 0.25;
        let dx = x - sx;
        let dy = y - sy;
        let along = dx * 0.97 + dy * 0.24;
        let perp = (-dx * 0.24 + dy * 0.97).abs();
        let tail = 0.26 + 0.12 * h;
        let mut k = 0.0;
        if along <= 0.0 && along > -tail {
            let f = 1.0 + along / tail;
            k = glow(perp, 0.012 + 0.020 * f) * f * 0.95;
        }
        let head = glow((dx * dx + dy * dy).sqrt(), 0.035);
        let k = (k + head * 1.05) * (0.5 + 0.5 * h) * 1.2;
        if k > 0.0 {
            v = (v * 0.6 + k + 0.1).min(1.0);
            col = mix3(col, hsv(0.52 + h2 * 0.35, 0.65, 1.0), k.min(1.0));
        }
    }
    let _ = rain_layer;
    (v.min(1.0), col)
}
