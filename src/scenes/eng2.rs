//! Energetic scenes, part 2.

use crate::mathx::*;
use crate::scenes::{stars, rain_layer};

pub fn fireworks_finale(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 18.0, 3) * 0.5 * (1.0 - smoothstep(0.15, 0.35, y));
    let mut v = 0.05 + st;
    let mut col = mix3([0.03, 0.04, 0.12], [0.7, 0.8, 1.0], st.min(1.0));
    let hz = 0.32f32;
    for i in 0..6 {
        let fi = i as f32;
        let cyc = fract(t * 0.22 + fi * 0.37 + hash2i(i, 5) * 0.5);
        let age = cyc * 1.6;
        let sx = -0.78 + hash2i(i, 2) * 1.56;
        let sy = -0.30 + hash2i(i, 3) * 0.32;
        let hue = hash2i(i, 7);
        let fade = 1.0 - smoothstep(0.5, 1.0, cyc);
        let rad = 0.02 + age * 0.26;
        let dx = x - sx;
        let dy = y - sy;
        let r = (dx * dx + dy * dy).sqrt();
        if cyc < 0.12 {
            let ry = sy + 0.30 * (cyc / 0.12);
            let k = glow((x - sx).abs().max((y - ry).abs() * 0.2), 0.02) * 0.8;
            if k > 0.0 {
                v += k;
                col = mix3(col, [1.0, 0.9, 0.7], k.min(1.0));
            }
        }
        let ring = glow((r - rad).abs(), 0.035 + age * 0.05);
        let ang = dy.atan2(dx);
        let sparks = (ang * 24.0 + fi * 2.0).sin() * 0.5 + 0.5;
        let k = ring * (0.35 + 0.65 * sparks.powf(3.0)) * (1.0 - age / 1.6).max(0.0) * fade * 1.15;
        if k > 0.0 {
            v += k;
            col = mix3(col, hsv(hue + age * 0.15, 0.75, 1.0), k.min(1.0));
        }
        let flash = glow(((x - sx).powi(2) + (y - sy).powi(2)).sqrt(), 0.25) * (1.0 - smoothstep(0.0, 0.2, cyc)) * 0.8;
        if flash > 0.0 {
            v += flash;
            col = mix3(col, [1.0, 0.95, 0.85], flash.min(1.0));
        }
    }
    if y > hz {
        let wy = (y - hz) / 0.18;
        v *= 0.55 + 0.25 * (wy * 9.0 + t * 2.0).sin().abs();
        col = mix3(col, [0.10, 0.20, 0.45], 0.45);
    }
    (v.min(1.0), col)
}

pub fn storm_front(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.05, 0.06, 0.10];
    let n = fbm2(x * 1.6 + t * 0.15, y * 2.0 + 4.0, 5) * 0.5 + 0.5;
    v += n * 0.30;
    col = mix3(col, [0.28, 0.32, 0.42], n * 0.8);
    if y > 0.30 {
        v = 0.04 + n * 0.10;
        col = [0.04, 0.05, 0.07];
    }
    let period = 3.2f32;
    let strike = (t / period).floor();
    let ph = (t / period).fract();
    let flick = if ph < 0.22 {
        ((1.0 - ph / 0.22) * (0.55 + 0.45 * (t * 47.0).sin().abs())).max(0.0)
    } else {
        0.0
    };
    if flick > 0.0 {
        let seed = (strike as i32) * 17;
        let bx0 = (hash2i(seed, 3) - 0.5) * 1.2;
        let steps = 7.0f32;
        for s in 0..7 {
            let fs = s as f32;
            let ya = -0.5 + fs / steps;
            let yb = -0.5 + (fs + 1.0) / steps;
            let xa = bx0 + (hash2i(seed + s, 11) - 0.5) * 0.45;
            let xb = bx0 + (hash2i(seed + s + 1, 11) - 0.5) * 0.45;
            if y >= ya && y <= yb {
                let tt = (y - ya) / (yb - ya);
                let lx = xa + (xb - xa) * tt;
                let d = (x - lx).abs();
                let bolt = glow(d, 0.045) * 1.2 + glow(d, 0.014) * 1.0;
                v += bolt * flick;
                col = mix3(col, [0.85, 0.9, 1.0], (bolt * flick).min(1.0));
            }
        }
        v += flick * 0.20 * glow(y - 0.30, 0.2);
    }
    for i in 0..2 {
        let (k, _) = rain_layer(x, y, t, 20.0 + i as f32 * 12.0, 0.42, 3.4 + i as f32, 300 + i, 0.78);
        v += k * 0.45;
        col = mix3(col, [0.55, 0.65, 0.85], (k * 0.5).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn volcano_pulse(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.06;
    let mut col = [0.05, 0.02, 0.06];
    let n = fbm2(x * 2.0 + t * 0.08, y * 2.0 - t * 0.15, 4) * 0.5 + 0.5;
    v += n * 0.16;
    col = mix3(col, [0.35, 0.10, 0.06], n * 0.7);
    let cone_h = 0.34f32;
    let base = 0.42f32;
    let top = base - cone_h;
    if y > top && y < 0.5 {
        let halfw = ((y - top) / cone_h).clamp(0.0, 1.0) * 0.55 + 0.03;
        if x.abs() < halfw {
            let shade = 0.20
                + 0.25 * noise2(x * 40.0, y * 30.0)
                + 0.25 * (1.0 - ((y - top) / cone_h)).clamp(0.0, 1.0);
            v = (0.12 + shade * 0.5).min(1.0);
            col = mix3([0.12, 0.08, 0.08], [0.36, 0.22, 0.16], shade.min(1.0));
            let vein = ((x * 26.0 + (y * 16.0 + t * 0.6).sin() * 2.0).sin() * 0.5 + 0.5).powf(10.0)
                * smoothstep(top, top + 0.16, y);
            v = (v + vein * 0.65).min(1.0);
            col = mix3(col, [1.0, 0.5, 0.12], (vein * 0.95).min(1.0));
        }
    }
    let cg = glow((x * x + (y - top).powi(2)).sqrt(), 0.16) * (0.5 + 0.5 * (t * 1.4).sin());
    v = (v + cg * 0.7).min(1.0);
    col = mix3(col, [1.0, 0.45, 0.12], cg.min(1.0));
    for i in 0..18 {
        let h = hash2i(i, 23);
        let h2 = hash2i(i, 41);
        let ph = fract(t * (0.35 + h * 0.25) + h2);
        let ex = (h - 0.5) * 0.55 * ph * 1.4;
        let ey = top - (0.55 + 0.3 * h) * ph + 0.62 * ph * ph;
        let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
        let k = (glow(d, 0.035) + glow(d, 0.12) * 0.2) * (1.0 - ph * 0.7);
        if k > 0.0 {
            v += k;
            col = mix3(col, mix3([1.0, 0.55, 0.12], [1.0, 0.9, 0.5], h), k.min(1.0));
        }
    }
    (v.min(1.0), col)
}

pub fn thunder_run(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = 0.10f32;
    let mut v = 0.05;
    let mut col = [0.04, 0.05, 0.10];
    let storm = fbm2(x * 2.0 + t * 0.2, y * 2.5, 4) * 0.5 + 0.5;
    if y < hz {
        v += storm * 0.28;
        col = mix3(col, [0.24, 0.28, 0.40], storm * 0.8);
    } else {
        let wy = (y - hz).max(0.001);
        let z = 0.10 / wy + t * 1.3;
        let lanes = x / wy * 0.4;
        let stripe = ((lanes + z).fract() * 2.0 - 1.0).abs();
        let road = smoothstep(0.2, 0.0, stripe) * clamp01(wy * 3.5);
        v = 0.08 + road * 0.42 + storm * 0.10;
        col = mix3([0.06, 0.05, 0.14], [0.35, 0.75, 1.0], road);
    }
    let period = 2.4f32;
    let strike = (t / period).floor();
    let ph = (t / period).fract();
    if ph < 0.18 {
        let flick = (1.0 - ph / 0.18) * (0.6 + 0.4 * (t * 53.0).sin().abs());
        let seed = strike as i32 * 13 + 5;
        let bx = (hash2i(seed, 9) - 0.5) * 1.1;
        let jag = bx + (hash2i((y * 9.0).floor() as i32 + seed, 3) - 0.5) * 0.22;
        let d = (x - jag).abs();
        let bolt = glow(d, 0.05) + glow(d, 0.016);
        v += bolt * flick * 1.1 + flick * 0.16;
        col = mix3(col, [0.85, 0.92, 1.0], (bolt * flick).min(1.0));
    }
    for i in 0..2 {
        let (k, _) = rain_layer(x, y, t, 24.0 + i as f32 * 10.0, 0.5, 4.2 + i as f32 * 1.5, 400 + i, 0.8);
        v += k * 0.42;
        col = mix3(col, [0.6, 0.72, 0.95], (k * 0.5).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn speed_tunnel(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    let seg = 6.0f32;
    let sa = (ang / TAU) * seg + t * 0.3;
    let segf = sa - sa.floor();
    let hexr = r * (1.0 + 0.16 * (sa * TAU).cos());
    let phase2 = hexr * 6.0 - t * 2.8;
    let ring2 = phase2.fract();
    let idx2 = phase2.floor() as i32;
    let ed = ring2.min(1.0 - ring2);
    let edge = glow(ed, 0.10);
    let spoke = glow(segf.min(1.0 - segf), 0.08) * 0.6;
    let core = glow(r, 0.07) * 0.9;
    let hue = 0.55 + 0.35 * (idx2 as f32 * 0.17).sin() + 0.06 * t;
    let k = (edge * 0.8 + spoke * (0.4 + 0.3 * (idx2 as f32 * 0.5).sin().abs()) + core).min(1.0);
    let v = (0.05 + k * 0.95).min(1.0);
    let col = mix3(hsv(hue, 0.78, 1.0), [1.0, 1.0, 1.0], (core * 0.9).min(1.0));
    (v, col)
}

pub fn equalizer_wall(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let ground = 0.30f32;
    let nb = 26.0f32;
    let bx = (x + 0.95) / 1.9 * nb;
    let ix = bx.floor() as i32;
    let fx = bx - ix as f32;
    let h = hash2i(ix, 9);
    let beat = 0.5 + 0.5 * (t * 1.6 + ix as f32 * 0.37).sin();
    let h2 = 0.5 + 0.5 * (t * (0.9 + h * 1.4) + h * 12.0).sin();
    let amp = (0.16 + 0.70 * (0.55 * beat + 0.45 * h2) * (0.5 + 0.5 * h) + 0.12 * beat * beat).min(0.86);
    let mut v = 0.05;
    let mut col = [0.04, 0.04, 0.10];
    if (fx - 0.5).abs() < 0.36 {
        let top = ground - amp;
        if y > top && y < ground {
            let ly = (ground - y) / 0.86;
            let seg = fract(ly * 14.0);
            let gap = if seg > 0.85 { 0.45 } else { 1.0 };
            let peak = smoothstep(0.03, 0.0, (y - top).abs());
            let k = (0.35 + 0.55 * (1.0 - ly) + peak * 0.4) * gap;
            v = (0.10 + k * 0.85).min(1.0);
            col = hsv(0.55 - ly * 0.45 + ix as f32 * 0.01, 0.85, 1.0);
        }
        if y > ground && y < ground + 0.16 {
            let ly = (y - ground) / 0.16;
            let refl = if ly < amp / 0.86 * 0.8 { (1.0 - ly) * 0.28 } else { 0.0 };
            v = 0.05 + refl;
            col = hsv(0.55 - ly * 0.4, 0.8, 1.0);
        }
    }
    (v.min(1.0), col)
}
