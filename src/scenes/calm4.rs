//! Calm scenes, part 4.

use crate::mathx::*;
use crate::scenes::{stars, rain_layer};

pub fn ripple_mandala(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y * 1.35).sqrt();
    let ang = y.atan2(x);
    let petals = 0.5 + 0.5 * (ang * 8.0 + t * 0.25 + (r * 12.0 - t * 0.6).sin() * 0.8).sin();
    let rings = ((r * 62.0 - t * 2.3).sin() * 0.5 + 0.5).powf(2.0);
    let rings2 = ((r * 31.0 + t * 1.1).sin() * 0.5 + 0.5).powf(4.0);
    let fade = 1.0 - smoothstep(0.25, 0.8, r);
    let k = (rings * (0.45 + 0.55 * petals) + rings2 * 0.6) * fade;
    let v = (0.05 + k * 0.9).min(1.0);
    let col = pal(
        r * 0.9 - t * 0.03 + petals * 0.35,
        [0.55, 0.5, 0.5],
        [0.4, 0.4, 0.38],
        [1.0, 1.0, 1.0],
        [0.08, 0.42, 0.7],
    );
    (v, col)
}

pub fn butterfly_garden(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.07;
    let mut col = mix3([0.03, 0.08, 0.05], [0.10, 0.20, 0.10], clamp01(y + 0.5));
    for i in 0..7 {
        let fi = i as f32;
        let bx = hash2i(i, 4) * 1.8 - 0.9 + 0.08 * (t * 0.2 + fi).sin();
        let by = hash2i(i, 8) * 0.9 - 0.45;
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let k = glow(d, 0.22) * 0.16;
        v += k;
        col = mix3(col, hsv(0.25 + hash2i(i, 2) * 0.35, 0.6, 1.0), k.min(1.0));
    }
    for i in 0..6 {
        let fi = i as f32;
        let h = hash2i(i, 51);
        let h2 = hash2i(i, 88);
        let px = -0.75 + h * 1.5 + 0.28 * (t * (0.23 + h2 * 0.2) + fi * 1.9).sin();
        let py = -0.3 + h2 * 0.6 + 0.16 * (t * (0.31 + h * 0.25) + fi * 2.6).cos();
        let dx = x - px;
        let dy = y - py;
        let flap = (t * (7.0 + h * 3.0) + fi).sin().abs() * 0.75 + 0.25;
        let wx = dx.abs() / (0.045 * (0.35 + 0.65 * flap));
        let wy = (dy - dx.abs() * 0.25) / 0.035;
        let d = (wx * wx + wy * wy).sqrt();
        let wing = (1.0 - d).max(0.0);
        let body = glow((dx * dx + dy * dy).sqrt(), 0.008) * 0.9;
        let k = (wing * 0.95 + body * 0.5) * (0.55 + 0.45 * flap);
        if k > 0.0 {
            v += k;
            let c = hsv(0.05 + h * 0.8, 0.72, 1.0);
            col = mix3(col, mix3([0.15, 0.12, 0.1], c, clamp01(wing * 1.5)), k.min(1.0));
        }
    }
    (v.min(1.0), col)
}

pub fn deep_jellyfish(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.04;
    let mut col = [0.02, 0.03, 0.09];
    let st = stars(x, y, t * 0.3, 10.0, 44) * 0.35;
    v += st;
    col = mix3(col, [0.5, 0.7, 1.0], st.min(1.0));
    for i in 0..2 {
        let fi = i as f32;
        let cx = if i == 0 { -0.34f32 } else { 0.42f32 };
        let cy = -0.08 + fi * 0.16 + 0.10 * (t * 0.32 + fi * 2.0).sin();
        let pulse = 0.5 + 0.5 * (t * 1.6 + fi * 1.5).sin();
        let dx = x - cx;
        let dy = y - cy;
        let bw = 0.15 + 0.035 * pulse;
        let bh = 0.11 - 0.02 * pulse;
        let bell = if dy < 0.02 {
            1.0 - ((dx / bw).powi(2) + (dy / bh).powi(2))
        } else {
            -1.0
        };
        if bell > 0.0 {
            let rim = smoothstep(0.0, 0.35, -bell + 0.6);
            let k = (bell.sqrt() * 0.85 + rim * 0.25) * (0.55 + 0.45 * pulse);
            v += k;
            col = mix3(col, [0.60, 0.55, 1.0], k.min(1.0));
        }
        for j in 0..7 {
            let fj = j as f32;
            if dy > 0.0 && dy < 0.42 {
                let tx = cx - bw * 0.8
                    + fj * (bw * 1.6 / 6.0)
                    + 0.035 * (dy * 14.0 + t * 1.6 + fj * 1.3 + fi).sin() * 1.0;
                let d = (x - tx).abs();
                let fade = (1.0 - dy / 0.42).max(0.0);
                let k = glow(d, 0.016) * fade * 0.7;
                v += k;
                col = mix3(col, [0.62, 0.50, 0.95], k.min(1.0));
            }
        }
    }
    (v.min(1.0), col)
}

pub fn floating_islands(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let g = clamp01(y + 0.5);
    let mut v = (0.12 + 0.12 * (1.0 - g)).min(1.0);
    let mut col = mix3([0.30, 0.42, 0.62], [0.92, 0.68, 0.52], g * 0.8);
    let cl = smoothstep(0.05, 0.5, fbm2(x * 1.9 + t * 0.04, y * 4.0 + 3.0, 4) + 0.3) * 0.35;
    v += cl;
    col = mix3(col, [1.0, 0.92, 0.86], (cl * 0.6).min(1.0));
    for i in 0..4 {
        let fi = i as f32;
        let h = hash2i(i, 17);
        let cx = -0.72 + fi * 0.48 + 0.05 * (t * 0.1 + fi * 1.3).sin();
        let cy = -0.24 + h * 0.34 + 0.03 * (t * 0.25 + fi * 2.0).sin();
        let w = 0.22 - fi * 0.03;
        let dx = (x - cx) / w;
        let top = cy + 0.03 * (x * 30.0 + fi).sin() - dx * dx * 0.10;
        if dx.abs() < 1.0 && y > top && y < top + 0.10 + 0.16 * (1.0 - dx * dx).max(0.0) {
            let taper = (1.0 - dx.abs()).max(0.0) * (1.0 - (y - top) / 0.35).max(0.0);
            let grass = smoothstep(0.028, 0.0, y - top);
            v = (0.14 + taper * 0.45 + grass * 0.30).min(1.0);
            col = mix3([0.22, 0.18, 0.14], [0.35, 0.62, 0.30], grass);
        }
        let wfall_x = cx + w * 0.55;
        if (x - wfall_x).abs() < 0.02 && y > cy + 0.03 && y < cy + 0.48 {
            let ph = fract((y - cy) * 40.0 - t * 6.0);
            let k = (1.0 - (x - wfall_x).abs() / 0.02)
                * (0.35 + 0.35 * (ph * 3.0).sin().abs())
                * (1.0 - (y - cy) / 0.5).max(0.0);
            v += k * 0.6;
            col = mix3(col, [0.7, 0.9, 1.0], k.min(1.0));
        }
    }
    (v.min(1.0), col)
}

pub fn twilight_tide(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = 0.06f32;
    let g = clamp01(y + 0.5);
    if y < hz {
        let sky = mix3([0.18, 0.08, 0.28], [1.0, 0.45, 0.25], g / (hz + 0.5));
        let sd = ((x * x) * 1.4 + (y - hz + 0.06).powi(2)).sqrt();
        let sun = smoothstep(0.15, 0.12, sd) * 0.95 + glow(sd, 0.5) * 0.35;
        let v = (0.14 + sun * 0.75).min(1.0);
        let col = mix3(sky, [1.0, 0.80, 0.42], sun.min(1.0) * 0.85);
        (v, col)
    } else {
        let wy = y - hz;
        let wave = (wy * 30.0 - t * 2.2 + (x * 7.0 + t * 0.5).sin() * 1.3).sin() * 0.5 + 0.5;
        let crest = wave.powf(5.0);
        let refl = glow(x.abs() * (0.8 + wy * 2.5), 0.15 + wy * 0.25) * (0.5 + 0.5 * (wy * 55.0 + t * 3.0).sin());
        let v = (0.07 + crest * 0.42 * (1.0 - wy) + refl * 0.9).min(1.0);
        let col = mix3([0.10, 0.08, 0.24], [1.0, 0.62, 0.34], (crest * 0.6 + refl).min(1.0));
        (v, col)
    }
}

pub fn rain_forest(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.06;
    let mut col = [0.03, 0.07, 0.06];
    let mist = smoothstep(0.0, 0.6, fbm2(x * 1.6 + t * 0.03, y * 3.0 + 2.0, 3) + 0.3) * 0.22;
    v += mist;
    col = mix3(col, [0.45, 0.58, 0.52], (mist * 2.0).min(1.0));
    for i in 0..3 {
        let fi = i as f32;
        let edge = -0.38 + fi * 0.12 + 0.14 * fbm2(x * (2.0 + fi) + fi * 4.0 + t * 0.04, fi * 3.0, 3);
        if y < edge + 0.06 * (x * 30.0).sin() {
            v = 0.06 + 0.08 * (1.0 + y);
            col = mix3([0.02, 0.10, 0.05], [0.10, 0.26, 0.10], fi * 0.4);
        }
    }
    for i in 0..3 {
        let (k, _) = rain_layer(x, y, t, 18.0 + i as f32 * 11.0, 0.22, 2.2 + i as f32 * 1.3, 100 + i, 0.72);
        let k = k * (0.55 - i as f32 * 0.12).max(0.15);
        if k > 0.0 {
            v += k * 0.85;
            col = mix3(col, [0.62, 0.78, 0.86], k.min(1.0));
        }
    }
    (v.min(1.0), col)
}
