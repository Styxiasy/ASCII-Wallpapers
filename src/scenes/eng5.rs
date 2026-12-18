//! Energetic scenes, part 5.

use crate::mathx::*;
use crate::scenes::stars;

pub fn hyper_chessboard(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = -0.04f32;
    if y < hz {
        let g = clamp01((y + 0.5) / (hz + 0.5));
        let st = stars(x, y, t, 20.0, 23) * (1.0 - g) * 0.6;
        let hg = glow(y - hz, 0.14);
        let v = (0.06 + g * 0.25 + st + hg * 0.5).min(1.0);
        let col = mix3([0.12, 0.03, 0.28], [1.0, 0.25, 0.75], (g * 0.8 + hg * 0.5).min(1.0));
        (v, mix3(col, [0.9, 0.95, 1.0], st.min(1.0)))
    } else {
        let wy = (y - hz).max(0.001);
        let z = 0.10 / wy + t * 1.8;
        let gx = x / wy * 0.5;
        let ix = gx.floor() as i32;
        let iz = z.floor() as i32;
        let chk = (ix + iz) % 2 == 0;
        let fx = (gx - ix as f32 - 0.5).abs();
        let fz = (z - iz as f32 - 0.5).abs();
        let edge = ((0.5 - fx.min(fz)) * 12.0).clamp(0.0, 1.0);
        let fade = clamp01(wy * 3.2) * (0.35 + 0.65 * clamp01(1.0 - wy * 1.6));
        if chk {
            let v = (0.10 + 0.50 * fade + edge * 0.25).min(1.0);
            (v, mix3([0.10, 0.20, 0.55], [0.55, 0.95, 1.0], (edge * 0.6 + fade * 0.4).min(1.0)))
        } else {
            ((0.04 + 0.08 * fade).min(1.0), [0.10, 0.04, 0.22])
        }
    }
}

pub fn molten_core(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let wx = fbm2(x * 1.8 + t * 0.10, y * 1.8 - t * 0.08, 4) * 0.8;
    let wy = fbm2(x * 1.8 - 3.0, y * 1.8 + t * 0.09, 3) * 0.8;
    let n = fbm2(x * 2.6 + wx * 1.4 + t * 0.15, y * 2.6 + wy * 1.4 - t * 0.10, 5) * 0.5 + 0.5;
    let cracks = (n * 2.0 - 1.0).abs();
    let crust = smoothstep(0.10, 0.42, cracks);
    let hot = 1.0 - crust;
    let r = (x * x + y * y * 1.4).sqrt();
    let core = glow(r, 0.75) * 0.5;
    let k = (hot * 0.95 + core * 0.4 + n * 0.25 * hot).clamp(0.0, 1.0);
    let v = (0.06 + k * 0.9).min(1.0);
    let col = mix3(
        [0.16, 0.04, 0.02],
        mix3([1.0, 0.28, 0.04], [1.0, 0.92, 0.55], clamp01(k * 1.2 - 0.25)),
        clamp01(k * 1.4),
    );
    (v, col)
}

pub fn star_forge(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    let mut v = 0.04;
    let mut col = [0.04, 0.04, 0.12];
    let pulses = 0.6 + 0.4 * (t * 2.6).sin();
    for i in 0..6 {
        let fi = i as f32;
        let rot = t * (0.35 + fi * 0.07) + fi * 1.1;
        let rays = 6.0 + fi * 2.0;
        let ray = ((ang * rays + rot).sin() * 0.5 + 0.5).powf(4.0);
        let len = 0.22 + 0.16 * (fi * 0.37 + 0.2).sin().abs() + 0.05 * pulses;
        let fall = (1.0 - r / len).max(0.0);
        let k = ray * fall * 0.8 * (0.6 + 0.4 * (t * 1.5 + fi).sin().abs());
        let c = hsv(0.58 + fi * 0.055 + 0.05 * (t * 0.2).sin(), 0.75, 1.0);
        v += k;
        col = mix3(col, c, (k * 1.4).min(1.0));
    }
    let core = glow(r, 0.12) * (0.6 + 0.4 * pulses) * 1.2;
    v += core;
    col = mix3(col, [1.0, 0.97, 0.9], core.min(1.0));
    let sp = stars(x, y, t * 1.5, 30.0, 61) * 0.5;
    v += sp;
    col = mix3(col, [0.85, 0.9, 1.0], sp.min(1.0));
    (v.min(1.0), col)
}

pub fn black_hole(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    let st = stars(x, y, t * 0.4, 20.0, 71) * 0.45;
    let hole = smoothstep(0.095, 0.125, r);
    let mut v = (0.04 + st) * hole;
    let mut col = mix3([0.03, 0.04, 0.10], [0.75, 0.85, 1.0], st.min(1.0));
    let spiral = (ang * 2.0 + r * 16.0 - t * 2.2).sin() * 0.5 + 0.5;
    let disc = glow((r - 0.26).abs(), 0.20) * (0.35 + 0.65 * spiral.powf(2.0));
    let k = disc * hole * 1.3;
    let hot = clamp01(1.3 - r * 2.6);
    let c = mix3([1.0, 0.40, 0.10], [0.75, 0.88, 1.0], hot);
    v = (v + k).min(1.0);
    col = mix3(col, c, k.min(1.0));
    let ring = glow((r - 0.115).abs(), 0.014) * 0.9;
    v = (v + ring).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], ring.min(1.0));
    (v, col)
}

pub fn digital_tide(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.04;
    let mut col = [0.02, 0.04, 0.10];
    v += 0.08 * clamp01(y + 0.5);
    for i in 0..7 {
        let fi = i as f32;
        let y0 = -0.30
            + fi * 0.11
            + 0.10 * (x * (1.2 + fi * 0.12) + t * (0.9 + fi * 0.12) + fi * 1.3).sin();
        let step_x = (x * 28.0).floor() / 28.0;
        let ystep = -0.30
            + fi * 0.11
            + 0.10 * (step_x * (1.2 + fi * 0.12) + t * (0.9 + fi * 0.12) + fi * 1.3).sin();
        let d = (y - y0).abs();
        let d2 = (y - ystep).abs();
        let line = (glow(d, 0.02) * 0.55 + glow(d2, 0.016) * 0.55) * (0.6 + 0.4 * (t * 1.4 + fi).sin().abs());
        let c = hsv(0.50 + fi * 0.035 + 0.05 * (x + t * 0.2).sin(), 0.85, 1.0);
        v += line;
        col = mix3(col, c, (line * 1.4).min(1.0));
    }
    (v.min(1.0), col)
}
