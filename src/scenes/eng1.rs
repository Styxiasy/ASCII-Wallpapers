//! Energetic scenes, part 1.

use crate::mathx::*;
use crate::scenes::{motes, rain_layer, star_dust, Out};

pub fn synth_grid(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.02, 0.03, 0.12];
    let gx = (x * 18.0 + t * 0.6).sin().abs();
    let gy = (y * 18.0 - t * 0.4).sin().abs();
    let grid = gx.min(gy);
    let line = 1.0 - smoothstep(0.0, 0.06, grid);
    v += line * 0.6;
    col = mix3(col, [0.0, 0.9, 1.0], line.min(1.0));
    // pulsing nodes at intersections
    let node = (gx * gy).powf(0.5);
    let pulse = 0.5 + 0.5 * (t * 2.0 + x * 6.0 + y * 6.0).sin();
    let nk = smoothstep(0.85, 1.0, node) * pulse * 0.5;
    v += nk;
    col = mix3(col, [1.0, 0.3, 0.9], nk.min(1.0));
    let core = glow((x * x + y * y).sqrt(), 0.15) * 0.4 * (0.6 + 0.4 * (t * 1.5).sin().abs());
    v += core;
    col = mix3(col, [1.0, 0.9, 0.5], (core * 0.6).min(1.0));
    let st = star_dust(x, y, t, 24.0, 3) * 0.25;
    v = (v + st).min(1.0);
    col = mix3(col, [0.5, 0.7, 1.0], (st * 0.4).min(1.0));
    // data pulses
    let dp = (x * 40.0 + t * 2.0).sin().abs().powf(8.0) * 0.15;
    v = (v + dp).min(1.0);
    col = mix3(col, [0.9, 0.4, 1.0], (dp * 0.6).min(1.0));
    (v.min(1.0), col)
}

pub fn warp_drive(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.04, 0.06, 0.16];
    let n = 40.0f32;
    let sx = x * n + t * 4.0 * (1.0 + y.abs() * 2.0);
    let line = 1.0 - (sx - sx.floor() - 0.5).abs() * 2.0;
    let line = line.powf(3.0);
    let fade = 1.0 - (y.abs() * 1.6).min(1.0);
    let streak = line * fade * (0.4 + 0.6 * (sx * 0.1).sin().abs());
    v += streak * 0.8;
    col = mix3(col, [0.7, 0.85, 1.0], streak.min(1.0));
    let n2 = 12.0f32;
    let sx2 = x * n2 + t * 7.0 * (1.0 + y.abs() * 1.5);
    let line2 = (1.0 - (sx2 - sx2.floor() - 0.5).abs() * 2.0).powf(4.0);
    let streak2 = line2 * fade * 0.5;
    v += streak2;
    col = mix3(col, [0.9, 0.95, 1.0], (streak2 * 0.7).min(1.0));
    let core = glow(y.abs(), 0.06) * 0.6 * (0.7 + 0.3 * (t * 2.0).sin().abs());
    v += core;
    col = mix3(col, [1.0, 1.0, 0.9], (core * 0.7).min(1.0));
    let st = star_dust(x, y, t, 20.0, 11) * fade * 0.4;
    v = (v + st).min(1.0);
    col = mix3(col, [0.6, 0.7, 1.0], (st * 0.4).min(1.0));
    let vig = smoothstep(0.5, 0.95, (x * x + y * y).sqrt()) * 0.3;
    v = (v * (1.0 - vig) + vig * 0.05).min(1.0);
    // warp particles
    let wp = motes(x, y, t * 1.5, 12.0, 13) * 0.2 * (1.0 - y.abs());
    v = (v + wp * 0.2).min(1.0);
    col = mix3(col, [0.8, 0.9, 1.0], (wp * 0.3).min(1.0));
    (v, col)
}

pub fn neon_rain(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.03, 0.02, 0.10];
    for i in 0..4 {
        let (k, _) = rain_layer(x, y, t, 16.0 + i as f32 * 9.0, 0.18, 2.5 + i as f32 * 0.8, 200 + i, 0.55);
        let k = k * (0.7 - i as f32 * 0.12).max(0.2);
        if k > 0.0 {
            v += k;
            col = mix3(col, hsv(0.78 + i as f32 * 0.06, 0.9, 1.0), k.min(1.0));
        }
    }
    let ground = 0.40f32;
    if y > ground {
        let wy = y - ground;
        let refl = (0.3 + 0.7 * (x * 9.0 + t * 0.6).sin().abs()) * (1.0 - wy * 1.8).max(0.0) * 0.35;
        v += refl;
        col = mix3(col, hsv(0.78, 0.9, 1.0), refl.min(1.0));
        let rip = ((wy * 50.0 - t * 3.0).sin() * 0.5 + 0.5).powf(6.0) * (1.0 - wy * 1.8).max(0.0) * 0.15;
        v += rip;
        col = mix3(col, [0.8, 0.6, 1.0], rip.min(1.0));
    }
    for i in 0..6 {
        let fi = i as f32;
        let h = hash2i(i, 44);
        let bx = -0.8 + h * 1.6;
        let by = -0.35 + hash2i(i, 66) * 0.3;
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let k = glow(d, 0.06) * 0.15 * (0.6 + 0.4 * (t * 0.8 + fi).sin().abs());
        if k > 0.0 {
            v += k;
            col = mix3(col, hsv(0.6 + hash2i(i, 9) * 0.4, 0.7, 1.0), k.min(1.0));
        }
    }
    // neon reflections
    let nr = glow(y - 0.35, 0.15) * 0.15 * (0.5 + 0.5 * (x * 18.0 + t).sin().abs());
    v = (v + nr).min(1.0);
    col = mix3(col, hsv(0.8, 0.9, 1.0), (nr * 0.6).min(1.0));
    (v.min(1.0), col)
}

pub fn cyber_circuit(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.02, 0.04, 0.12];
    let n = fbm2(x * 6.0 + t * 0.3, y * 6.0 - t * 0.2, 4);
    let trace = smoothstep(0.45, 0.65, n) * 0.6;
    v += trace;
    col = mix3(col, [0.0, 0.9, 1.0], (trace * 0.8).min(1.0));
    let node = (x * 12.0).sin().abs().powf(16.0) * (y * 12.0).sin().abs().powf(16.0);
    let pulse = 0.5 + 0.5 * (t * 2.5 + x * 4.0 + y * 4.0).sin();
    let nk = node * pulse * 0.6;
    v += nk;
    col = mix3(col, [1.0, 0.4, 1.0], nk.min(1.0));
    let data = (x * 40.0 + t * 3.0).sin().abs().powf(12.0) * trace * 0.4;
    v += data;
    col = mix3(col, [0.8, 1.0, 0.9], (data * 0.6).min(1.0));
    let st = star_dust(x, y, t, 28.0, 5) * 0.2;
    v = (v + st).min(1.0);
    col = mix3(col, [0.4, 0.7, 1.0], (st * 0.4).min(1.0));
    // data streams
    let ds = (x * 20.0 - t * 4.0).sin().abs().powf(6.0) * 0.12 * (1.0 - (y).abs());
    v = (v + ds).min(1.0);
    col = mix3(col, [0.2, 1.0, 0.6], (ds * 0.6).min(1.0));
    (v, col)
}

pub fn laser_horizon(x: f32, y: f32, t: f32) -> Out {
    let horizon = 0.05f32;
    let mut v;
    let mut col;
    if y < horizon {
        let sky = mix3([0.05, 0.02, 0.15], [0.25, 0.1, 0.4], (y + 0.5) / (horizon + 0.5));
        v = 0.12 + sky[0] * 0.3;
        col = sky;
        let star = star_dust(x, y, t, 26.0, 7) * (0.3 - y).max(0.0) * 3.0;
        v = (v + star * 0.4).min(1.0);
        col = mix3(col, [0.8, 0.85, 1.0], (star * 0.5).min(1.0));
    } else {
        let wy = y - horizon;
        let grid = ((x * 12.0).sin().abs() * (wy * 8.0).sin().abs()).powf(2.0);
        v = 0.10 + grid * 0.4 * (1.0 - wy * 1.5).max(0.0);
        col = mix3([0.05, 0.02, 0.12], [0.6, 0.2, 0.9], (grid * 0.7).min(1.0));
        let laser = glow((wy - (t * 0.5).fract() * 0.6).abs(), 0.02) * 0.8 * (1.0 - wy * 1.5).max(0.0);
        v += laser;
        col = mix3(col, [1.0, 0.2, 0.6], laser.min(1.0));
    }
    // multiple laser beams scanning
    for i in 0..3 {
        let fi = i as f32;
        let beam_y = horizon + 0.05 + fi * 0.12 + 0.04 * (t * (0.3 + fi * 0.1)).sin();
        let beam = glow((y - beam_y).abs(), 0.015) * (0.5 + 0.5 * (x * 6.0 + t * 1.5 + fi).sin().abs()) * 0.5;
        if beam > 0.0 {
            v = (v + beam).min(1.0);
            col = mix3(col, hsv(0.8 + fi * 0.05, 0.9, 1.0), beam.min(1.0));
        }
    }
    // horizon glow
    let hg = glow(y - horizon, 0.08) * 0.2 * (0.5 + 0.5 * (t * 0.6).sin().abs());
    v = (v + hg).min(1.0);
    col = mix3(col, [1.0, 0.4, 0.8], (hg * 0.6).min(1.0));
    (v, col)
}

pub fn arcade_rush(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.02, 0.02, 0.10];
    let blocks = ((x * 16.0).floor() + (y * 16.0).floor() * 31.0) % 7.0;
    let pulse = 0.5 + 0.5 * (t * 3.0 + blocks).sin();
    let cell = 0.2 + 0.3 * (blocks / 7.0);
    let k = cell * pulse * 0.5;
    v += k;
    col = mix3(col, hsv(blocks / 7.0, 0.9, 1.0), k.min(1.0));
    // moving scan line
    let scan = glow((y - ((t * 0.8).fract() * 2.0 - 1.0)).abs(), 0.03) * 0.6;
    v += scan;
    col = mix3(col, [1.0, 1.0, 0.9], (scan * 0.5).min(1.0));
    // pixel stars
    let px = (x * 32.0).floor();
    let py = (y * 32.0).floor();
    let h = hash2i(px as i32, py as i32);
    if h > 0.92 {
        let blink = (t * 4.0 + h * 10.0).sin().abs();
        let k = blink * 0.4;
        v += k;
        col = mix3(col, [1.0, 1.0, 1.0], k.min(1.0));
    }
    // power-ups
    let pu = motes(x, y, t * 0.7, 4.0, 17) * 0.15;
    v = (v + pu * 0.3).min(1.0);
    col = mix3(col, [1.0, 1.0, 0.3], (pu * 0.5).min(1.0));
    (v.min(1.0), col)
}
