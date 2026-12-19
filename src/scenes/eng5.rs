//! Energetic scenes, part 5.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

pub fn hyper_chessboard(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.03, 0.04, 0.12];
    let cx = (x * 8.0).floor();
    let cy = (y * 8.0).floor();
    let checker = ((cx + cy) as i32 % 2) as f32;
    let pulse = 0.5 + 0.5 * (t * 2.0 + cx * 0.7 + cy * 0.9).sin();
    let k = (0.25 + 0.25 * pulse) * (0.5 + 0.5 * checker);
    v += k;
    col = mix3(col, hsv(checker * 0.5 + t * 0.05, 0.8, 1.0), k.min(1.0));
    let grid = (1.0 - ((x * 8.0).fract() - 0.5).abs() * 2.0) * (1.0 - ((y * 8.0).fract() - 0.5).abs() * 2.0);
    let gl = grid.powf(4.0) * 0.4;
    v += gl;
    col = mix3(col, [0.8, 0.9, 1.0], (gl * 0.6).min(1.0));
    (v.min(1.0), col)
}

pub fn molten_core(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt();
    let n = fbm2(x * 4.0 + t * 0.3, y * 4.0 - t * 0.2, 5);
    let core = glow(r, 0.15) * 1.0;
    let flow = smoothstep(0.4, 0.75, n) * smoothstep(0.9, 0.2, r) * 0.7;
    let mut v = (0.10 + core * 0.8 + flow).min(1.0);
    let mut col = mix3([0.12, 0.04, 0.02], [1.0, 0.4, 0.1], (flow * 0.9).min(1.0));
    let mut col = mix3(col, [1.0, 0.9, 0.5], (core * 0.8).min(1.0));
    let sp = (x * 60.0 + y * 40.0 + t * 2.0).sin().abs().powf(12.0) * smoothstep(0.2, 0.0, r) * 0.3;
    let mut v = (v + sp).min(1.0);
    let mut col = mix3(col, [1.0, 1.0, 0.8], sp.min(1.0));
    (v, col)
}

pub fn star_forge(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.04, 0.05, 0.14];
    let r = (x * x + y * y).sqrt();
    let core = glow(r, 0.1) * 0.9;
    v += core;
    col = mix3(col, [1.0, 0.9, 0.6], (core * 0.8).min(1.0));
    let ring = glow((r - 0.35).abs(), 0.03) * (0.5 + 0.5 * (t * 2.0).sin().abs()) * 0.6;
    v += ring;
    col = mix3(col, [0.6, 0.8, 1.0], (ring * 0.7).min(1.0));
    let sparks = motes(x, y, t, 16.0, 7) * 0.4;
    v = (v + sparks * 0.3).min(1.0);
    col = mix3(col, [1.0, 0.85, 0.4], (sparks * 0.4).min(1.0));
    let st = star_dust(x, y, t, 28.0, 3) * (1.0 - smoothstep(0.0, 0.9, r)) * 0.5;
    v = (v + st).min(1.0);
    col = mix3(col, [0.8, 0.85, 1.0], (st * 0.5).min(1.0));
    (v, col)
}

pub fn black_hole(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt().max(1e-4);
    let ang = y.atan2(x);
    let spin = ang - t * 0.8;
    let disk = glow((r - 0.4).abs(), 0.09) * (0.5 + 0.5 * (spin * 6.0).sin().abs()) * 0.7;
    let mut v = (0.06 + disk * (1.0 - smoothstep(0.0, 0.12, r)) + 0.05 * (1.0 - smoothstep(0.0, 0.12, r))).min(1.0);
    let mut col = mix3([0.02, 0.02, 0.06], [0.95, 0.6, 0.2], (disk * 0.9).min(1.0));
    let st = stars(x, y, t, 26.0, 21) * smoothstep(0.15, 0.9, r) * 0.7;
    let mut v = (v + st).min(1.0);
    let mut col = mix3(col, [0.8, 0.85, 1.0], (st * 0.6).min(1.0));
    let photon = glow((r - 0.16).abs(), 0.015) * (0.6 + 0.4 * (spin * 12.0).sin().abs()) * 0.5;
    let mut v = (v + photon).min(1.0);
    let mut col = mix3(col, [1.0, 0.9, 0.7], (photon * 0.7).min(1.0));
    let lens = smoothstep(0.12, 0.35, r) * (1.0 - smoothstep(0.35, 0.7, r)) * (0.3 + 0.7 * (spin * 8.0).sin().abs()) * 0.25;
    let mut v = (v + lens).min(1.0);
    let mut col = mix3(col, [0.7, 0.75, 1.0], (lens * 0.5).min(1.0));
    let m = motes(x, y, t, 16.0, 13) * smoothstep(0.12, 0.9, r) * 0.3;
    let mut v = (v + m * 0.15).min(1.0);
    let mut col = mix3(col, [0.6, 0.7, 1.0], (m * 0.2).min(1.0));
    (v, col)
}

pub fn digital_tide(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.03, 0.06, 0.14];
    let wave = (y * 20.0 - t * 2.5 + (x * 6.0).sin() * 1.2).sin() * 0.5 + 0.5;
    let wave = wave.powf(3.0);
    v += wave * 0.5 * (1.0 - (x.abs() * 0.8).min(1.0));
    col = mix3(col, [0.2, 0.6, 1.0], (wave * 0.6).min(1.0));
    let grid = ((x * 16.0).sin().abs() * (y * 16.0).sin().abs()).powf(6.0) * 0.2;
    v += grid;
    col = mix3(col, [0.4, 0.8, 1.0], grid.min(1.0));
    let data = (x * 40.0 + t * 3.0).sin().abs().powf(12.0) * 0.3 * (0.5 + 0.5 * wave);
    v += data;
    col = mix3(col, [0.7, 1.0, 0.9], data.min(1.0));
    let st = star_dust(x, y, t, 24.0, 5) * 0.2;
    v = (v + st).min(1.0);
    col = mix3(col, [0.5, 0.7, 1.0], (st * 0.4).min(1.0));
    (v.min(1.0), col)
}
