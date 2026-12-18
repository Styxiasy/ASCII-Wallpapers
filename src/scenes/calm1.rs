//! Calm scenes, part 1.

use crate::mathx::*;
use crate::scenes::{stars, Out};

pub fn aurora_veil(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.0;
    let mut col = [0.02, 0.04, 0.10];
    for i in 0..4 {
        let fi = i as f32;
        let base = -0.30 + fi * 0.11 + 0.06 * (x * 1.8 + t * 0.22 + fi * 1.9).sin();
        let width = 0.085 + 0.035 * (x * 2.7 - t * 0.33 + fi * 1.3).sin();
        let arr = (x * 2.3 + (y * 3.2 + t * 0.5 + fi).sin() * 1.4 + fi * 2.1 + t * 0.3).sin() * 0.5 + 0.5;
        let band = (1.0 - ((y - base).abs() / width)).max(0.0);
        let curtain = 0.55 + 0.45 * (x * 38.0 + (y * 9.0 + t * 1.1).sin() * 2.2).sin().abs();
        let k = arr.powf(2.5) * band.powf(0.8) * curtain * (0.72 + 0.28 * (t * 0.45 + fi).sin());
        let c = hsv(0.40 + fi * 0.085 + 0.04 * (x + t * 0.08).sin(), 0.72, 1.0);
        v += k;
        col = mix3(col, c, (k * 1.5).min(1.0));
    }
    let st = stars(x, y, t, 20.0, 3) * (0.5 - y).max(0.0) * 2.0 * 0.9;
    v = (v + st).min(1.0);
    col = mix3(col, [0.8, 0.9, 1.0], (st * 0.7).min(1.0));
    (v, col)
}

pub fn moonlit_ocean(x: f32, y: f32, t: f32) -> Out {
    let hz = 0.03f32;
    let mx = 0.28f32;
    let my = -0.30f32;
    let md = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
    let moon = smoothstep(0.085, 0.072, md);
    let halo = glow(md, 0.38) * 0.35;
    if y < hz {
        let g = ((y + 0.5) / (hz + 0.5)).clamp(0.0, 1.0);
        let mut c = mix3([0.03, 0.06, 0.16], [0.10, 0.22, 0.36], g);
        c = mix3(c, [0.96, 0.97, 1.0], moon);
        let v = (0.08 + g * 0.16 + halo + moon * 0.95 + glow((y - hz).abs(), 0.035) * 0.25).min(1.0);
        (v, c)
    } else {
        let wy = y - hz;
        let wob = (wy * 24.0 - t * 1.6 + (x * 8.0 + t * 0.4).sin() * 0.8).sin();
        let crest = wob.max(0.0).powf(3.0);
        let column = glow((x - mx).abs() * (1.0 + wy * 2.6), 0.10 + wy * 0.22);
        let refl = column * (0.55 + 0.45 * (wob * 3.0 + t * 2.0).sin());
        let v = (0.06 + wy * 0.10 + crest * 0.42 + refl * 0.95).min(1.0);
        let c = mix3([0.03, 0.08, 0.18], [0.45, 0.65, 0.85], (crest * 0.7 + refl).min(1.0));
        (v, mix3(c, [0.95, 0.97, 1.0], refl.min(1.0) * 0.7))
    }
}

pub fn starfall_lake(x: f32, y: f32, t: f32) -> Out {
    let hz = 0.05f32;
    let mut v;
    let mut col;
    if y < hz {
        let st = stars(x, y, t, 16.0, 5);
        v = 0.05 + st;
        col = mix3([0.04, 0.06, 0.13], [0.85, 0.92, 1.0], st.min(1.0));
        // shooting star: one every 4 seconds, moving down-right
        let ph = (t * 0.25 + 0.15).fract();
        let sx = -0.75 + ph * 1.9;
        let sy = -0.42 + ph * 0.75;
        let dx = x - sx;
        let dy = y - sy;
        let along = dx * 0.93 + dy * 0.36;
        let perp = (-dx * 0.36 + dy * 0.93).abs();
        let streak = if along < 0.0 && along > -0.22 && perp < 0.014 {
            (1.0 + along / 0.22) * (1.0 - perp / 0.014) * (1.0 - ph).powf(0.5)
        } else {
            0.0
        };
        v = (v + streak).min(1.0);
        col = mix3(col, [1.0, 0.95, 0.8], streak.min(1.0));
    } else {
        let wy = y - hz;
        let sh = (wy * 60.0 - t * 2.0).sin() * 0.5 + 0.5;
        let st2 = stars(x, y, t * 0.5, 7.0, 9);
        let rip = ((x * 14.0 + t * 0.8).sin() * 0.5 + 0.5) * 0.10;
        v = (0.05 + st2 * 0.5 * (0.4 + 0.6 * sh) + rip + glow(wy, 0.03) * 0.25).min(1.0);
        col = mix3([0.03, 0.07, 0.15], [0.6, 0.8, 1.0], (st2 * 0.6 + 0.12 + rip).min(1.0));
    }
    (v, col)
}

pub fn sakura_breeze(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let bg = mix3([0.10, 0.06, 0.13], [0.24, 0.12, 0.20], g);
    let mut v = 0.07 + 0.05 * g;
    let mut col = bg;
    // soft light patches
    let patch = smoothstep(0.1, 0.7, fbm2(x * 1.5 + t * 0.03, y * 2.0, 3) * 0.5 + 0.5) * 0.12;
    v += patch;
    col = mix3(col, [0.35, 0.18, 0.26], patch * 2.0);
    for i in 0..18 {
        let fi = i as f32;
        let h = hash2i(i, 77);
        let h2 = hash2i(i, 131);
        let speed = 0.05 + h * 0.07;
        let yy = -0.55 + (fi * 0.173 + t * speed * 2.2 + h2 * 3.0).fract() * 1.15;
        let sway = (yy * 7.0 + t * (0.8 + h) + fi * 2.0).sin() * 0.07;
        let xx = -0.95 + h * 1.9 + yy * 0.35 + sway + 0.08 * (t * 0.3 + fi).sin();
        let dx = x - xx;
        let dy = y - yy;
        let px = dx * 0.92 + dy * 0.38;
        let py = -dx * 0.38 + dy * 0.92;
        let d = ((px / 0.030).powi(2) + (py / 0.015).powi(2)).sqrt();
        let p = (1.0 - d).max(0.0);
        if p > 0.0 {
            let k = p * (0.55 + 0.45 * (t * 2.0 + fi * 1.7).sin().abs());
            v += k;
            let c = mix3([1.0, 0.62, 0.78], [1.0, 0.88, 0.93], h);
            col = mix3(col, c, k.min(1.0));
        }
        let trail = glow((dx * dx + dy * dy * 4.0).sqrt(), 0.05) * 0.07;
        v += trail;
    }
    (v.min(1.0), col)
}

pub fn cloud_drift(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let sky = mix3([0.16, 0.10, 0.30], [0.95, 0.45, 0.38], g);
    let sun = glow(((x - 0.45).powi(2) + (y - 0.02).powi(2)).sqrt(), 0.42) * 0.55;
    let n = fbm2(x * 2.2 + t * 0.05, y * 3.4, 5);
    let n2 = fbm2(x * 4.5 + t * 0.09 + 4.0, y * 2.4 - t * 0.02, 4);
    let cloud = smoothstep(0.02, 0.45, n * 0.75 + n2 * 0.25 + (0.5 - y) * 0.25);
    let rim = smoothstep(0.15, 0.6, n + n2 * 0.3) * (1.0 - smoothstep(0.35, 0.8, n));
    let v = (0.12 + sun * 0.5 + cloud * 0.62 + rim * 0.25).min(1.0);
    let mut col = mix3(sky, [1.0, 0.82, 0.72], (cloud * 0.55 + sun * 0.6).min(1.0));
    col = mix3(col, [0.55, 0.38, 0.62], (1.0 - cloud) * (1.0 - g) * 0.4);
    (v, col)
}

pub fn zen_garden(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.10;
    let mut col = [0.16, 0.15, 0.13];
    let r1 = ((x + 0.45).powi(2) + (y - 0.12).powi(2)).sqrt();
    let r2 = ((x - 0.55).powi(2) + (y + 0.18).powi(2)).sqrt();
    let rip = ((r1 * 46.0 - t * 0.7).sin() * 0.5 + 0.5) * 0.30 + ((r2 * 40.0 + t * 0.6).sin() * 0.5 + 0.5) * 0.22;
    v += rip * (0.55 + 0.45 * noise2(x * 3.0, y * 3.0));
    col = mix3(col, [0.62, 0.56, 0.44], (rip * 0.8).min(1.0));
    for (rx, ry, rr, tone) in [
        (-0.45f32, 0.12f32, 0.115f32, 0.30f32),
        (0.55f32, -0.18f32, 0.15f32, 0.24f32),
    ] {
        let d = (((x - rx) * 1.15).powi(2) + ((y - ry) * 1.5).powi(2)).sqrt();
        if d < rr {
            let shade = 0.22 + 0.35 * smoothstep(-0.08, 0.06, -(y - ry)) + 0.10 * noise2(x * 24.0, y * 24.0);
            v = (0.12 + shade * (1.0 - (d / rr).powf(3.0))).min(1.0);
            col = mix3([0.10, 0.11, 0.12], [0.42, 0.44, 0.46], (tone + shade * 0.6).min(1.0));
        }
        let ring = glow((d - rr * 1.02).abs(), 0.018 + rr * 0.05);
        if ring > 0.0 {
            v = (v + ring * 0.28).min(1.0);
            col = mix3(col, [0.25, 0.55, 0.28], (ring * 0.8).min(1.0));
        }
    }
    let mote = stars(x, y, t * 0.4, 8.0, 21) * 0.35;
    v = (v + mote).min(1.0);
    col = mix3(col, [1.0, 0.93, 0.72], mote.min(1.0));
    (v, col)
}
