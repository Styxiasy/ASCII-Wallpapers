//! Energetic scenes, part 4.

use crate::mathx::*;
use crate::scenes::{stars, rain_layer};

pub fn robo_factory(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.04, 0.05, 0.08];
    let belt_y = 0.26f32;
    let on_belt = (y - belt_y).abs() < 0.045;
    if y > belt_y {
        if on_belt {
            let stripe = (x * 22.0 + t * 3.2).sin() * 0.5 + 0.5;
            v = (v + (0.18 + 0.35 * stripe) * 0.6).min(1.0);
            col = mix3([0.10, 0.12, 0.16], [0.85, 0.62, 0.15], stripe * 0.6);
        } else {
            let k = 0.07 + 0.06 * (x * 7.0).sin().abs();
            v = (v + k * 0.6).min(1.0);
        }
    }
    for i in 0..3 {
        let fi = i as f32;
        let ax = -0.6 + fi * 0.6;
        let ph = fract(t * 1.1 + fi * 0.33);
        let stamp = ((ph * 2.0).min(2.0 - ph * 2.0)).clamp(0.0, 1.0);
        let arm_top = -0.42f32;
        let arm_bot = -0.08 + stamp * 0.30;
        if (x - ax).abs() < 0.045 && y > arm_top && y < arm_bot {
            v = 0.20 + 0.30 * (0.5 + 0.5 * ((x - ax) / 0.045).sin());
            col = [0.55, 0.60, 0.68];
            if y > arm_bot - 0.035 {
                v = 0.75;
                col = [1.0, 0.85, 0.4];
            }
        }
        if stamp > 0.92 {
            let d = ((x - ax).powi(2) + (y - 0.22).powi(2)).sqrt();
            let k = glow(d, 0.10) * (0.5 + 0.5 * (t * 40.0 + fi).sin().abs());
            if k > 0.0 {
                v += k;
                col = mix3(col, [1.0, 0.85, 0.45], k.min(1.0));
            }
        }
        let gl = glow((((x - ax) * 2.2).powi(2) + ((y + 0.26) * 2.2).powi(2)).sqrt(), 0.22) * 0.28;
        v = (v + gl).min(1.0);
        col = mix3(col, [0.3, 0.5, 0.9], gl.min(1.0));
    }
    (v.min(1.0), col)
}

pub fn jump_gate(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 18.0, 29) * 0.5;
    let mut v = 0.04 + st * 0.8;
    let mut col = mix3([0.03, 0.04, 0.12], [0.75, 0.85, 1.0], st.min(1.0));
    let ex = x / 0.42;
    let ey = (y - 0.02) / 0.46;
    let r = (ex * ex + ey * ey).sqrt();
    let ang = ey.atan2(ex);
    let ring = glow((r - 1.0).abs(), 0.10);
    let pulse = 0.7 + 0.3 * (t * 2.4).sin();
    let swirl = (ang * 3.0 + r * 4.5 - t * 2.2).sin() * 0.5 + 0.5;
    let inner = if r < 0.95 {
        (0.12 + swirl.powf(2.0) * 0.65) * (1.0 - r * 0.55)
    } else {
        0.0
    };
    let k = ring * pulse + inner;
    v = (v * 0.5 + k).min(1.0);
    let c = hsv(0.56 + swirl * 0.18 + 0.04 * (t * 0.3).sin(), 0.8, 1.0);
    col = mix3(col, c, k.min(1.0));
    let sp = ((ang * 16.0 + t * 3.0).sin() * 0.5 + 0.5).powf(6.0) * glow((r - 1.0).abs(), 0.14);
    v = (v + sp * 0.5).min(1.0);
    col = mix3(col, [1.0, 0.9, 1.0], sp.min(1.0));
    (v, col)
}

pub fn skyline_traffic(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 22.0, 53) * 0.5;
    let mut v = 0.05 + st * 0.5;
    let mut col = mix3([0.04, 0.04, 0.13], [0.75, 0.8, 1.0], st.min(1.0));
    let hz = 0.16f32;
    for i in 0..9 {
        let fi = i as f32;
        let bx = -0.95 + fi * 0.23;
        let bw = 0.14 + 0.09 * hash2i(i, 2);
        let bh = 0.16 + 0.26 * hash2i(i, 4);
        if x > bx && x < bx + bw && y > hz - bh && y < hz {
            v = 0.10;
            col = [0.06, 0.07, 0.14];
            let wx = (x - bx) / bw * 4.0;
            let wy = (y - (hz - bh)) * 32.0;
            if fract(wx) > 0.25
                && fract(wx) < 0.75
                && fract(wy) > 0.3
                && fract(wy) < 0.7
                && hash3i(wx.floor() as i32 + i as i32 * 9, wy.floor() as i32, 1) > 0.5
            {
                v = 0.55;
                col = [1.0, 0.8, 0.45];
            }
        }
    }
    if y > hz && y < hz + 0.24 {
        let ly = (y - hz) / 0.24;
        v = 0.08 + ly * 0.06;
        col = [0.06, 0.08, 0.14];
        for i in 0..7 {
            let fi = i as f32;
            let fast = i % 2 == 0;
            let spd = if fast {
                0.8 + hash2i(i, 6) * 0.5
            } else {
                -(0.7 + hash2i(i, 6) * 0.5)
            };
            let ph = fract(t * spd + fi * 0.27);
            let cx = -1.05 + ph * 2.2;
            let lane = fract(fi * 0.618 + 0.1);
            let cy = hz + 0.04 + lane * 0.16;
            let d = (x - cx).abs() * 0.35 + (y - cy).abs() * 6.0;
            let trail = glow(d, 0.35) * 0.9;
            if trail > 0.0 {
                v = (v + trail).min(1.0);
                col = mix3(
                    col,
                    if fast { [1.0, 0.25, 0.25] } else { [1.0, 0.95, 0.6] },
                    trail.min(1.0),
                );
            }
        }
    }
    (v.min(1.0), col)
}

pub fn lightning_field(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.04, 0.05, 0.10];
    let ground = 0.30f32;
    if y < ground {
        let storm = fbm2(x * 1.8 + t * 0.12, y * 2.2, 4) * 0.5 + 0.5;
        v += storm * 0.24;
        col = mix3(col, [0.22, 0.26, 0.38], storm * 0.8);
    } else {
        v = 0.05 + 0.05 * fbm2(x * 12.0, y * 12.0, 2).abs();
        col = [0.05, 0.07, 0.08];
    }
    for i in 0..3 {
        let fi = i as f32;
        let period = 2.0 + fi * 0.7;
        let cyc = (t + fi * 1.1) / period;
        let ph = cyc.fract();
        if ph < 0.16 {
            let flick = (1.0 - ph / 0.16) * (0.55 + 0.45 * (t * 61.0 + fi).sin().abs());
            let seed = cyc.floor() as i32 * 7 + i * 31;
            let gx = (hash2i(seed, 5) - 0.5) * 1.4;
            let jag = gx + (hash2i((y * 10.0).floor() as i32 + seed, 2) - 0.5) * 0.28;
            let d = (x - jag).abs();
            let bolt = if y < ground { glow(d, 0.045) + glow(d, 0.013) } else { 0.0 };
            v += bolt * flick * 1.1 + flick * 0.12;
            col = mix3(col, [0.8, 0.9, 1.0], (bolt * flick).min(1.0));
            let hitx = gx + (hash2i((ground * 10.0).floor() as i32 + seed, 2) - 0.5) * 0.28;
            let hit = glow(((x - hitx).powi(2) + (y - ground).powi(2)).sqrt(), 0.22) * flick;
            v += hit;
            col = mix3(col, [0.75, 0.88, 1.0], (hit * 0.8).min(1.0));
        }
    }
    for i in 0..2 {
        let (k, _) = rain_layer(x, y, t, 22.0 + i as f32 * 10.0, 0.30, 4.5 + i as f32, 500 + i, 0.8);
        v += k * 0.35;
        col = mix3(col, [0.6, 0.7, 0.92], (k * 0.4).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn prism_rave(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x) + t * 0.35;
    let seg = 10.0f32;
    let a = (ang / TAU * seg) + 10.0;
    let idx = a.floor();
    let fa = a - idx;
    let mir = if (idx as i32) % 2 == 0 { fa } else { 1.0 - fa };
    let beam = glow((mir - 0.5).abs(), 0.42) * clamp01(r * 1.6);
    let pulse = 0.6 + 0.4 * (t * 2.2 + idx * 0.7).sin().abs();
    let rings = ((r * 22.0 - t * 3.0).sin() * 0.5 + 0.5).powf(4.0);
    let core = glow(r, 0.10);
    let k = (beam * pulse * 0.9 + rings * beam * 0.6 + core * 0.8).min(1.0);
    let hue = (idx / seg) * 0.9 + r * 0.3 + t * 0.15;
    let v = (0.05 + k * 0.95).min(1.0);
    (v, mix3(hsv(hue, 0.85, 1.0), [1.0, 1.0, 1.0], core.min(1.0)))
}

pub fn rocket_launch(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 22.0, 11) * 0.7;
    let mut v = 0.05 + st;
    let mut col = mix3([0.03, 0.04, 0.12], [0.75, 0.85, 1.0], st.min(1.0));
    let shake = 0.012 * (t * 30.0).sin();
    let rx = shake * 0.4;
    let ry = -0.05 + shake;
    let n = fbm2(x * 3.0 + t * 0.6, y * 3.0 - t * 2.2, 4) * 0.5 + 0.5;
    let smoke = smoothstep(0.10, 0.5, n + (y - 0.10) * 0.9) * smoothstep(-0.05, 0.35, y);
    v = (v + smoke * 0.45).min(1.0);
    col = mix3(col, [0.75, 0.72, 0.78], smoke * 0.75);
    let dx = x - rx;
    let dy = y - ry;
    let body = if dy > -0.16 && dy < 0.02 {
        0.028 * (1.0 - (dy + 0.16) / 0.18 * 0.35)
    } else {
        0.0
    };
    if body > 0.0 && dx.abs() < body {
        v = 0.72;
        col = [0.88, 0.90, 0.95];
        let win = glow((dx * dx + (dy + 0.075).powi(2)).sqrt(), 0.022);
        if win > 0.0 {
            col = mix3(col, [0.4, 0.8, 1.0], win.min(1.0));
            v = 0.9;
        }
    }
    let fin = dy > -0.03 && dy < 0.02 && dx.abs() < 0.030 + (dy + 0.03) * 1.2 && dx.abs() > 0.028;
    if fin {
        v = 0.55;
        col = [0.85, 0.25, 0.2];
    }
    let flame_len = 0.30 + 0.05 * (t * 22.0).sin() + 0.04 * noise2(t * 9.0, 1.0);
    let fw = 0.055 * (1.0 - (dy - 0.02) / (flame_len + 0.02)) + 0.01;
    if dy > 0.02 && dy < 0.02 + flame_len && dx.abs() < fw {
        let n2 = fbm2(x * 14.0, y * 9.0 - t * 6.0, 3) * 0.5 + 0.5;
        let k = ((1.0 - (dy - 0.02) / flame_len).max(0.0) * n2 * 1.3).min(1.0);
        v = (0.2 + k * 0.8).min(1.0);
        col = mix3([1.0, 0.3, 0.05], [1.0, 0.95, 0.7], k);
    }
    let glow_f = glow(((x - rx).powi(2) + (y - ry - 0.12).powi(2)).sqrt(), 0.35) * 0.45;
    v = (v + glow_f).min(1.0);
    col = mix3(col, [1.0, 0.55, 0.2], (glow_f * 0.7).min(1.0));
    (v, col)
}
