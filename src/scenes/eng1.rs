//! Energetic scenes, part 1.

use crate::mathx::*;
use crate::scenes::{stars, rain_layer};

pub fn synth_grid(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = 0.04f32;
    if y < hz {
        let g = clamp01((y + 0.5) / (hz + 0.5));
        let mut v = 0.08 + 0.30 * g;
        let mut col = mix3([0.05, 0.02, 0.16], [0.65, 0.10, 0.45], g);
        let sd = ((x * 0.8).powi(2) + (y - (hz - 0.10)).powi(2)).sqrt();
        let mut sun = smoothstep(0.21, 0.195, sd);
        let stripe_phase = (y - hz + 0.31) / 0.42;
        if stripe_phase > 0.45 && fract(stripe_phase * 20.0 - t * 0.4) < 0.38 + stripe_phase * 0.3 {
            sun = 0.0;
        }
        v += sun * 0.85;
        col = mix3(col, mix3([1.0, 0.25, 0.6], [1.0, 0.85, 0.25], clamp01(g * 1.2)), sun.min(1.0));
        let st = stars(x, y, t, 22.0, 17) * (1.0 - g) * 0.7;
        v += st;
        col = mix3(col, [0.9, 0.9, 1.0], st.min(1.0));
        (v.min(1.0), col)
    } else {
        let wy = (y - hz).max(0.0008);
        let gx = x / wy * 0.45;
        let gz = 0.15 / wy - t * 2.0;
        let lx = (gx - gx.round()).abs();
        let lz = (gz - gz.round()).abs();
        let line = (glow(lx, 0.035) + glow(lz, 0.035)).min(1.0);
        let fade = clamp01(1.0 - wy * 1.6);
        let horizon_glow = glow(wy, 0.05);
        let v = (0.06 + line * (0.35 + 0.6 * fade) + horizon_glow * 0.5).min(1.0);
        let col = mix3([0.10, 0.05, 0.30], [0.15, 0.95, 1.0], clamp01(line * 0.8 + 0.1));
        (v, mix3(col, [1.0, 0.4, 0.85], horizon_glow.min(1.0) * 0.7))
    }
}

pub fn warp_drive(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    let seg = 40.0f32;
    let ap = (ang / TAU + 0.5) * seg;
    let ia = ap.floor() as i32;
    let h = hash2i(ia, 5);
    let fr = ap - ia as f32;
    let radial = fract(r * 3.0 - t * (1.2 + h * 1.6));
    let streak = if radial < 0.22 && h > 0.35 {
        (1.0 - radial / 0.22) * (0.5 + 0.5 * (t * 2.0 + h * 12.0).sin()).abs()
    } else {
        0.0
    };
    let width = glow((fr - 0.5).abs(), 0.35);
    let k = streak * width * clamp01(r * 2.2);
    let core = glow(r, 0.16) * (0.6 + 0.4 * (t * 4.0).sin());
    let v = (0.03 + k * 0.95 + core * 0.8).min(1.0);
    let col = mix3(mix3([0.25, 0.55, 1.0], [1.0, 0.45, 0.85], h), [1.0, 1.0, 1.0], (core * 0.8).min(1.0));
    (v, col)
}

pub fn neon_rain(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let ground = 0.28f32;
    let mut v = 0.05;
    let mut col = [0.05, 0.04, 0.12];
    if y < ground {
        let b = (x * 5.0 + 0.3).sin() * 0.5 + 0.5;
        if y > ground - 0.10 - 0.22 * b {
            v = 0.08;
            col = [0.10, 0.05, 0.18];
        }
    } else {
        let wy = (y - ground) / 0.22;
        let streaks = ((wy * 9.0 - t * 1.3).sin() * 0.5 + 0.5).powf(3.0);
        let neon = 0.5 + 0.5 * (x * 14.0 + t * 1.5).sin();
        v = (0.10 + streaks * 0.28 + glow(x.abs(), 0.5) * neon * 0.25).min(1.0);
        col = mix3([0.06, 0.10, 0.30], [1.0, 0.25, 0.75], clamp01(streaks * 0.7 + neon * 0.5));
    }
    for i in 0..3 {
        let (k, h) = rain_layer(x, y, t, 22.0 + i as f32 * 9.0, 0.16, 4.0 + i as f32 * 1.8, 200 + i, 0.70);
        let k = k * (0.55 - i as f32 * 0.12);
        if k > 0.0 {
            v += k * 0.8;
            col = mix3(col, mix3([0.45, 0.85, 1.0], [1.0, 0.5, 0.9], h), k.min(1.0));
        }
    }
    (v.min(1.0), col)
}

pub fn cyber_circuit(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.02, 0.07, 0.08];
    let yb = y * 12.0;
    let iy = yb.floor() as i32;
    let fy = yb - iy as f32;
    let seg = (x * 5.0).floor() as i32;
    let h = hash2i(iy, seg);
    if h > 0.40 && (fy - 0.5).abs() < 0.06 {
        let pulse = (fract(x * 2.0 - t * (0.5 + h) * 1.2 + h * 5.0) * 7.0).min(1.0);
        let p = pulse.powf(3.0);
        let k = 0.18 + p * 0.75;
        v = k.min(1.0);
        col = mix3([0.05, 0.42, 0.32], [0.55, 1.0, 0.85], p);
    }
    let xb = x * 16.0;
    let ix = xb.floor() as i32;
    let fx = xb - ix as f32;
    let segy = (y * 6.0).floor() as i32;
    let h2 = hash2i(ix, segy + 50);
    if h2 > 0.45 && (fx - 0.5).abs() < 0.07 {
        let pulse = (fract(y * 2.0 - t * (0.5 + h2) * 1.1 + h2 * 3.0) * 6.0).min(1.0);
        let p = pulse.powf(3.0);
        let k = 0.16 + p * 0.7;
        if k > v {
            v = k.min(1.0);
            col = mix3([0.05, 0.36, 0.36], [0.65, 0.95, 1.0], p);
        }
    }
    (v, col)
}

pub fn laser_horizon(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05 + 0.08 * (1.0 - (y + 0.5));
    let mut col = [0.04, 0.03, 0.10];
    for i in 0..7 {
        let fi = i as f32;
        let cy = -0.36 + fi * 0.12 + 0.07 * (t * (0.6 + fi * 0.13) + fi * 1.7).sin();
        let tilt = 0.15 * (t * (0.25 + fi * 0.07) + fi).sin() + 0.8 * (fi - 3.0) * 0.15;
        let ly = cy + x * tilt * 0.35;
        let d = (y - ly).abs();
        let beam = glow(d, 0.030) * 0.8 + glow(d, 0.011) * 0.9;
        let pulse = 0.6 + 0.4 * (x * 4.0 - t * (2.0 + fi) + fi).sin().abs();
        let k = beam * pulse;
        let c = hsv(0.78 + fi * 0.05 + 0.08 * (t * 0.2).sin(), 0.85, 1.0);
        v += k * 0.9;
        col = mix3(col, c, (k * 1.4).min(1.0));
    }
    let hz = glow((y - 0.30).abs(), 0.02) * (0.5 + 0.5 * (x * 30.0 + t * 4.0).sin().abs());
    v += hz * 0.6;
    col = mix3(col, [1.0, 0.9, 0.9], hz.min(1.0));
    (v.min(1.0), col)
}

pub fn arcade_rush(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = -0.10f32;
    if y < hz {
        let st = stars(x, y, t * 2.0, 20.0, 7) * 0.7;
        let v = (0.08 + st + glow(y - hz, 0.18) * 0.35).min(1.0);
        (v, mix3([0.10, 0.05, 0.25], [0.55, 0.95, 1.0], st.min(1.0)))
    } else {
        let wy = (y - hz).max(0.001);
        let z = 0.10 / wy + t * 0.7;
        let lane = x / wy * 0.42;
        let zi = z.floor();
        let checker = ((lane * 2.0).floor() + zi) as i32 % 2 == 0;
        let mut v: f32 = if checker { 0.26 } else { 0.10 };
        let mut col: [f32; 3] = if checker { [0.18, 0.12, 0.42] } else { [0.05, 0.04, 0.16] };
        let blocks = [-0.6f32, 0.55, 0.0, -0.25];
        for i in 0..4 {
            let fi = i as f32;
            let bz = (fi * 2.1 + t * 1.6) % 6.0;
            let dzz = z - bz;
            let dxx = lane - blocks[i] * 2.0;
            if dzz.abs() < 0.45 && dxx.abs() < 0.55 {
                v = 0.75;
                col = hsv(0.05 + fi * 0.2, 0.8, 1.0);
            }
        }
        let sl = ((lane * 7.0).fract() - 0.5).abs() < 0.04 && fract(z * 3.0) < 0.5;
        if sl {
            v += 0.25;
            col = mix3(col, [0.7, 0.95, 1.0], 0.5);
        }
        let fade = clamp01(wy * 3.0);
        ((v.min(1.0)) * (0.35 + 0.65 * fade) + 0.05, col)
    }
}
