//! Calm scenes, part 1.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

pub fn aurora_veil(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.0;
    let mut col = [0.02, 0.04, 0.10];
    for i in 0..3 {
        let fi = i as f32;
        let base = -0.30 + fi * 0.09 + 0.06 * (x * 1.8 + t * 0.22 + fi * 1.9).sin();
        let width = 0.085 + 0.035 * (x * 2.7 - t * 0.33 + fi * 1.3).sin();
        let arr = (x * 2.3 + (y * 3.2 + t * 0.5 + fi).sin() * 1.4 + fi * 2.1 + t * 0.3).sin() * 0.5 + 0.5;
        let band = (1.0 - ((y - base).abs() / width)).max(0.0);
        let curtain = 0.55 + 0.45 * (x * 38.0 + (y * 9.0 + t * 1.1).sin() * 2.2).sin().abs();
        let k = arr.powf(2.5) * band.powf(0.8) * curtain * (0.72 + 0.28 * (t * 0.45 + fi).sin());
        let c = hsv(0.40 + fi * 0.085 + 0.04 * (x + t * 0.08).sin(), 0.72, 1.0);
        v += k;
        col = mix3(col, c, (k * 1.5).min(1.0));
        let pillar = (x * 90.0 + fi * 3.0).sin().abs().powf(6.0) * band * 0.35;
        v += pillar;
        col = mix3(col, [0.85, 0.95, 1.0], (pillar * 0.6).min(1.0));
    }
    let st = stars(x, y, t, 20.0, 3) * (0.5 - y).max(0.0) * 2.0 * 0.9;
    v = (v + st).min(1.0);
    col = mix3(col, [0.8, 0.9, 1.0], (st * 0.7).min(1.0));
    let dust = star_dust(x, y, t, 34.0, 9) * (0.4 - y).max(0.0) * 2.5;
    v = (v + dust * 0.4).min(1.0);
    col = mix3(col, [0.7, 0.85, 1.0], (dust * 0.5).min(1.0));
    let ridge = 0.42 + 0.05 * (x * 2.4 + t * 0.05).sin() + 0.02 * (x * 7.0).sin();
    if y > ridge {
        v = v * 0.35 + 0.06;
        col = mix3(col, [0.04, 0.06, 0.12], 0.8);
        let rim = glow(y - ridge, 0.03) * 0.45;
        v = (v + rim).min(1.0);
        col = mix3(col, [0.45, 0.75, 1.0], (rim * 0.7).min(1.0));
    }
    let m = motes(x, y, t, 14.0, 5) * (0.3 - y).max(0.0) * 3.0;
    v = (v + m * 0.3).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (m * 0.4).min(1.0));
    // aurora sparkles
    let sp = star_dust(x, y, t * 1.3, 46.0, 19) * (0.2 - y).max(0.0) * 4.0;
    v = (v + sp * 0.25).min(1.0);
    col = mix3(col, [0.95, 1.0, 0.9], (sp * 0.35).min(1.0));
    // distant snow
    let sn = motes(x, y, t * 0.6, 22.0, 29) * (0.5 - y).max(0.0) * 1.8;
    v = (v + sn * 0.15).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (sn * 0.2).min(1.0));
    (v, col)
}

pub fn moonlit_ocean(x: f32, y: f32, t: f32) -> Out {
    let hz = 0.03f32;
    let mx = 0.28f32;
    let my = -0.30f32;
    let md = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
    let moon = smoothstep(0.085, 0.072, md);
    let halo = glow(md, 0.38) * 0.35;
    let wisp = smoothstep(0.4, 0.7, fbm2(x * 2.6 + t * 0.025, y * 4.0 + 3.0, 4) * 0.5 + 0.5)
        * smoothstep(0.0, 0.35, -y) * 0.35;
    if y < hz {
        let g = ((y + 0.5) / (hz + 0.5)).clamp(0.0, 1.0);
        let mut c = mix3([0.03, 0.06, 0.16], [0.10, 0.22, 0.36], g);
        c = mix3(c, [0.96, 0.97, 1.0], moon);
        c = mix3(c, [0.25, 0.30, 0.42], wisp);
        let st = star_dust(x, y, t, 28.0, 11) * (0.6 - y).max(0.0) * 1.6;
        let v = (0.08 + g * 0.16 + halo + moon * 0.95 + glow((y - hz).abs(), 0.035) * 0.25 + st * 0.5).min(1.0);
        let col = mix3(c, [0.8, 0.9, 1.0], (st * 0.5).min(1.0));
        // plankton glow
        let pl = motes(x, y, t * 0.4, 18.0, 31) * (0.5 - y).max(0.0) * 2.0;
        let vv = (v + pl * 0.12).min(1.0);
        let cc = mix3(col, [0.3, 0.9, 0.7], (pl * 0.25).min(1.0));
        (vv, cc)
    } else {
        let wy = y - hz;
        let wob = (wy * 24.0 - t * 1.6 + (x * 8.0 + t * 0.4).sin() * 0.8).sin();
        let crest = wob.max(0.0).powf(3.0);
        let column = glow((x - mx).abs() * (1.0 + wy * 2.6), 0.10 + wy * 0.22);
        let refl = column * (0.55 + 0.45 * (wob * 3.0 + t * 2.0).sin());
        let glints = water_glints(x, wy, t, mx, 0.18, 4) * (1.0 - wy * 1.4).max(0.0) * 0.6;
        let foam = (wy * 18.0 - t * 2.4).sin().max(0.0).powf(5.0) * glow(wy, 0.06) * 0.4;
        let v = (0.06 + wy * 0.10 + crest * 0.42 + refl * 0.95 + glints + foam).min(1.0);
        let c = mix3([0.03, 0.08, 0.18], [0.45, 0.65, 0.85], (crest * 0.7 + refl).min(1.0));
        let col = mix3(mix3(c, [0.95, 0.97, 1.0], refl.min(1.0) * 0.7), [0.95, 0.98, 1.0], (glints + foam).min(1.0) * 0.7);
        // distant clouds
        let cl = star_dust(x, y, t * 0.15, 12.0, 37) * (-y).max(0.0) * 1.4;
        let vv = (v + cl * 0.1).min(1.0);
        let cc = mix3(col, [0.7, 0.8, 0.95], (cl * 0.2).min(1.0));
        (vv, cc)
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
        let ph2 = (t * 0.17 + 0.62).fract();
        let sx2 = 0.60 - ph2 * 1.5;
        let sy2 = -0.36 + ph2 * 0.55;
        let dx2 = x - sx2;
        let dy2 = y - sy2;
        let along2 = dx2 * 0.90 + dy2 * 0.44;
        let perp2 = (-dx2 * 0.44 + dy2 * 0.90).abs();
        let streak2 = if along2 < 0.0 && along2 > -0.18 && perp2 < 0.012 {
            (1.0 + along2 / 0.18) * (1.0 - perp2 / 0.012) * (1.0 - ph2).powf(0.6)
        } else {
            0.0
        };
        v = (v + streak2).min(1.0);
        col = mix3(col, [0.9, 0.95, 1.0], streak2.min(1.0));
        let dust = star_dust(x, y, t, 30.0, 17) * (0.45 - y).max(0.0) * 2.0;
        v = (v + dust * 0.45).min(1.0);
        col = mix3(col, [0.7, 0.85, 1.0], (dust * 0.5).min(1.0));
        // fireflies
        let ff = motes(x, y, t * 1.2, 12.0, 41) * (0.4 - y).max(0.0) * 2.5;
        v = (v + ff * 0.2).min(1.0);
        col = mix3(col, [0.9, 1.0, 0.6], (ff * 0.3).min(1.0));
    } else {
        let wy = y - hz;
        let sh = (wy * 60.0 - t * 2.0).sin() * 0.5 + 0.5;
        let st2 = stars(x, y, t * 0.5, 7.0, 9);
        let rip = ((x * 14.0 + t * 0.8).sin() * 0.5 + 0.5) * 0.10;
        let glints = water_glints(x, wy, t, 0.0, 0.4, 23) * (1.0 - wy * 1.2).max(0.0) * 0.5;
        let imp_ph = (t * 0.25 + 0.15).fract();
        let imp_age = imp_ph;
        let imp_x = -0.75 + imp_ph * 1.9;
        let imp_r = imp_age * 0.5;
        let rr = ((x - imp_x).powi(2) + (wy * 1.4).powi(2)).sqrt();
        let ripple = if imp_age > 0.05 && (rr - imp_r).abs() < 0.04 {
            (1.0 - (rr - imp_r).abs() / 0.04) * (1.0 - imp_age) * 0.6
        } else {
            0.0
        };
        v = (0.05 + st2 * 0.5 * (0.4 + 0.6 * sh) + rip + glow(wy, 0.03) * 0.25 + glints + ripple).min(1.0);
        col = mix3([0.03, 0.07, 0.15], [0.6, 0.8, 1.0], (st2 * 0.6 + 0.12 + rip + glints * 0.6).min(1.0));
        // mist
        let mist = fbm2(x * 4.0 + t * 0.05, wy * 6.0, 3) * 0.5 + 0.5;
        v = (v + mist * 0.08).min(1.0);
        col = mix3(col, [0.5, 0.7, 0.9], mist * 0.15);
    }
    (v, col)
}

pub fn sakura_breeze(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let bg = mix3([0.10, 0.06, 0.13], [0.24, 0.12, 0.20], g);
    let mut v = 0.07 + 0.05 * g;
    let mut col = bg;
    let patch = smoothstep(0.1, 0.7, fbm2(x * 1.5 + t * 0.03, y * 2.0, 3) * 0.5 + 0.5) * 0.12;
    v += patch;
    col = mix3(col, [0.35, 0.18, 0.26], patch * 2.0);
    let ray = glow((x - 0.55).abs() * 0.5 + (y + 0.3).abs() * 0.8, 0.6) * 0.08 * (0.7 + 0.3 * (t * 0.4).sin());
    v += ray;
    col = mix3(col, [1.0, 0.85, 0.7], (ray * 2.0).min(1.0));
    let branch_y = -0.44 + 0.10 * (x + 0.9) + 0.03 * (x * 14.0).sin();
    if x < -0.12 && (y - branch_y).abs() < 0.016 + 0.004 * (x * 6.0).sin().abs() {
        v = 0.18 + 0.08 * (x * 40.0).sin().abs();
        col = [0.22, 0.14, 0.10];
    }
    for i in 0..6 {
        let fi = i as f32;
        let bx = -0.82 + fi * 0.11;
        let by = -0.44 + 0.10 * (bx + 0.9) + 0.03 * (bx * 14.0).sin();
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let k = glow(d, 0.06 + 0.02 * fi) * 0.6;
        if k > 0.0 {
            v += k;
            col = mix3(col, [1.0, 0.62, 0.78], k.min(1.0));
        }
    }
    for layer in 0..1 {
        let fl = layer as f32;
        let count = 10usize;
        for i in 0..count {
            let fi = i as f32;
            let h = hash2i(i as i32 + layer * 100, 77);
            let h2 = hash2i(i as i32 + layer * 100, 131);
            let speed = 0.05 + h * 0.07 + fl * 0.02;
            let yy = -0.55 + (fi * 0.173 + t * speed * 2.2 + h2 * 3.0).fract() * 1.15;
            let sway = (yy * 7.0 + t * (0.8 + h) + fi * 2.0).sin() * 0.07 + fl * 0.03 * (t * 0.4 + fi).sin();
            let xx = -0.95 + h * 1.9 + yy * 0.35 + sway + 0.08 * (t * 0.3 + fi).sin();
            let dx = x - xx;
            let dy = y - yy;
            let px = dx * 0.92 + dy * 0.38;
            let py = -dx * 0.38 + dy * 0.92;
            let size = 0.030 + 0.012 * (1.0 - fl) + 0.010 * h2;
            let d = ((px / size).powi(2) + (py / (size * 0.5)).powi(2)).sqrt();
            let p = (1.0 - d).max(0.0);
            if p > 0.0 {
                let k = p * (0.55 + 0.45 * (t * 2.0 + fi * 1.7).sin().abs()) * (0.7 + 0.3 * (1.0 - fl));
                v += k;
                let c = mix3([1.0, 0.62, 0.78], [1.0, 0.88, 0.93], h);
                col = mix3(col, c, k.min(1.0));
            }
            let trail = glow((dx * dx + dy * dy * 4.0).sqrt(), 0.05) * 0.07 * (0.6 + 0.4 * fl);
            v += trail;
        }
    }
    let m = motes(x, y, t, 10.0, 13) * 0.4;
    v = (v + m * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.85, 0.9], (m * 0.3).min(1.0));
    // petal shadows
    let sh = star_dust(x, y, t * 0.2, 20.0, 43) * 0.3;
    v = (v + sh * 0.1).min(1.0);
    col = mix3(col, [0.5, 0.3, 0.4], (sh * 0.2).min(1.0));
    // grass
    let gr = (0.5 + 0.5 * (x * 60.0 + y * 4.0).sin()) * smoothstep(0.6, 1.0, (y + 0.5) * 0.5);
    v = (v + gr * 0.05).min(1.0);
    col = mix3(col, [0.2, 0.35, 0.15], gr * 0.15);
    (v.min(1.0), col)
}

pub fn cloud_drift(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let sky = mix3([0.16, 0.10, 0.30], [0.95, 0.45, 0.38], g);
    let sun = glow(((x - 0.45).powi(2) + (y - 0.02).powi(2)).sqrt(), 0.42) * 0.55;
    let ray_ang = (y - 0.02).atan2(x - 0.45);
    let ray = (ray_ang * 14.0 + t * 0.3).sin().abs().powf(8.0) * glow(((x - 0.45).powi(2) + (y - 0.02).powi(2)).sqrt(), 0.75) * 0.18;
    let n = fbm2(x * 2.2 + t * 0.05, y * 3.4, 5);
    let n2 = fbm2(x * 4.5 + t * 0.09 + 4.0, y * 2.4 - t * 0.02, 4);
    let n3 = fbm2(x * 7.0 - t * 0.04, y * 1.6 + 6.0, 3) * 0.5 + 0.5;
    let cloud = smoothstep(0.02, 0.45, n * 0.75 + n2 * 0.25 + (0.5 - y) * 0.25);
    let cirrus = smoothstep(0.55, 0.85, n3) * (0.35 + 0.25 * (y + 0.5).max(0.0));
    let rim = smoothstep(0.15, 0.6, n + n2 * 0.3) * (1.0 - smoothstep(0.35, 0.8, n));
    let mut v = (0.12 + sun * 0.5 + cloud * 0.62 + rim * 0.25 + cirrus * 0.35 + ray).min(1.0);
    let mut col = mix3(sky, [1.0, 0.82, 0.72], (cloud * 0.55 + sun * 0.6).min(1.0));
    col = mix3(col, [0.55, 0.38, 0.62], (1.0 - cloud) * (1.0 - g) * 0.4);
    col = mix3(col, [0.95, 0.9, 0.85], (cirrus * 0.5).min(1.0));
    for i in 0..5 {
        let fi = i as f32;
        let bx = -0.9 + fi * 0.4 + 0.15 * (t * 0.06 + fi * 1.3).sin();
        let by = -0.35 + 0.05 * (fi * 0.7) + 0.03 * (t * 0.1 + fi).sin();
        let flap = (t * (2.0 + fi * 0.4) + fi * 3.0).sin() * 0.012;
        let dx = x - bx;
        let dy = y - by - flap;
        let wing = glow((dx.abs() - 0.005).max(0.0), 0.018) * glow(dy.abs(), 0.012) * 0.8;
        if wing > 0.0 {
            v = (v + wing * 0.3).min(1.0);
            col = mix3(col, [0.15, 0.12, 0.18], wing.min(1.0));
        }
    }
    let ridge = 0.34 + 0.06 * (x * 1.7 + t * 0.02).sin() + 0.03 * (x * 4.3).sin();
    if y > ridge {
        v = v * 0.3 + 0.05;
        col = mix3(col, [0.12, 0.10, 0.18], 0.7);
    }
    // sunbeams
    let sb = glow(((x - 0.45).powi(2) + (y - 0.02).powi(2)).sqrt(), 0.6) * (0.5 + 0.5 * (t * 0.2).sin()) * 0.12;
    v = (v + sb).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (sb * 2.0).min(1.0));
    // birds
    let bd = motes(x, y, t * 0.8, 6.0, 51) * (-y).max(0.0) * 1.5;
    v = (v + bd * 0.2).min(1.0);
    col = mix3(col, [0.15, 0.12, 0.18], (bd * 0.4).min(1.0));
    (v, col)
}

pub fn zen_garden(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.10;
    let mut col = [0.16, 0.15, 0.13];
    let rake = ((x * 52.0 + y * 4.0 - t * 0.15).sin() * 0.5 + 0.5).powf(3.0) * 0.12;
    v += rake;
    col = mix3(col, [0.42, 0.40, 0.34], rake.min(1.0));
    let r1 = ((x + 0.45).powi(2) + (y - 0.12).powi(2)).sqrt();
    let r2 = ((x - 0.55).powi(2) + (y + 0.18).powi(2)).sqrt();
    let rip = ((r1 * 46.0 - t * 0.7).sin() * 0.5 + 0.5) * 0.30 + ((r2 * 40.0 + t * 0.6).sin() * 0.5 + 0.5) * 0.22;
    v += rip * (0.55 + 0.45 * noise2(x * 3.0, y * 3.0));
    col = mix3(col, [0.62, 0.56, 0.44], (rip * 0.8).min(1.0));
    for (rx, ry, rr, tone) in [
        (-0.45f32, 0.12f32, 0.115f32, 0.30f32),
        (0.55f32, -0.18f32, 0.15f32, 0.24f32),
        (-0.10f32, -0.32f32, 0.09f32, 0.20f32),
        (0.20f32, 0.34f32, 0.08f32, 0.18f32),
        (-0.72f32, -0.05f32, 0.07f32, 0.16f32),
    ] {
        let d = (((x - rx) * 1.15).powi(2) + ((y - ry) * 1.5).powi(2)).sqrt();
        if d < rr {
            let shade = 0.22 + 0.35 * smoothstep(-0.08, 0.06, -(y - ry)) + 0.10 * noise2(x * 24.0, y * 24.0);
            v = (0.12 + shade * (1.0 - (d / rr).powf(3.0))).min(1.0);
            col = mix3([0.10, 0.11, 0.12], [0.42, 0.44, 0.46], (tone + shade * 0.6).min(1.0));
            let moss = if y < ry - 0.02 { 0.18 + 0.12 * noise2(x * 30.0, y * 30.0) } else { 0.0 };
            col = mix3(col, [0.22, 0.36, 0.18], (moss * (1.0 - d / rr)).min(1.0));
        }
        let ring = glow((d - rr * 1.02).abs(), 0.018 + rr * 0.05);
        if ring > 0.0 {
            v = (v + ring * 0.28).min(1.0);
            col = mix3(col, [0.25, 0.55, 0.28], (ring * 0.8).min(1.0));
        }
    }
    for i in 0..4 {
        let fi = i as f32;
        let h = hash2i(i, 21);
        let lx = -0.9 + h * 1.8 + 0.12 * (t * 0.15 + fi * 1.7).sin();
        let ly = -0.5 + 0.2 * (t * (0.08 + h * 0.05) + fi * 2.3).fract() * 1.0;
        let dx = x - lx;
        let dy = y - ly;
        let leaf = glow((dx * dx * 1.4 + dy * dy * 0.6).sqrt(), 0.025) * 0.5;
        if leaf > 0.0 {
            v += leaf;
            col = mix3(col, [0.7, 0.75, 0.35], leaf.min(1.0));
        }
    }
    let mote = stars(x, y, t * 0.4, 8.0, 21) * 0.35;
    v = (v + mote).min(1.0);
    col = mix3(col, [1.0, 0.93, 0.72], mote.min(1.0));
    let sun = glow(((x + 0.7).powi(2) + (y + 0.35).powi(2)).sqrt(), 0.55) * 0.18;
    v = (v + sun).min(1.0);
    col = mix3(col, [1.0, 0.92, 0.65], (sun * 1.2).min(1.0));
    // koi ripples
    let kr = water_glints(x, y, t * 0.8, 0.0, 0.3, 61) * 0.3;
    v = (v + kr * 0.15).min(1.0);
    col = mix3(col, [1.0, 0.6, 0.3], (kr * 0.3).min(1.0));
    // moss
    let ms = star_dust(x, y, t * 0.3, 28.0, 67) * 0.2;
    v = (v + ms * 0.1).min(1.0);
    col = mix3(col, [0.2, 0.4, 0.15], (ms * 0.25).min(1.0));
    (v, col)
}
