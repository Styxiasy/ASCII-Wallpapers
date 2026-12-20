//! Calm scenes, part 1.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

pub fn aurora_veil(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.0;
    let mut col = [0.02, 0.04, 0.10];
    // moon light source
    let md = ((x - 0.55).powi(2) + (y + 0.32).powi(2)).sqrt();
    let moon = glow(md, 0.09) * 0.6;
    let moon_halo = glow(md, 0.28) * 0.25;
    v += moon + moon_halo;
    col = mix3(col, [0.9, 0.95, 1.0], (moon * 1.2).min(1.0));
    col = mix3(col, [0.4, 0.5, 0.7], (moon_halo * 0.5).min(1.0));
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
    let wisp =
        smoothstep(0.4, 0.7, fbm2(x * 2.6 + t * 0.025, y * 4.0 + 3.0, 4) * 0.5 + 0.5) * smoothstep(0.0, 0.35, -y) * 0.35;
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
        let col = mix3(
            mix3(c, [0.95, 0.97, 1.0], refl.min(1.0) * 0.7),
            [0.95, 0.98, 1.0],
            (glints + foam).min(1.0) * 0.7,
        );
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
        // moon
        let moon = glow(((x - 0.55).powi(2) + (y + 0.30).powi(2)).sqrt(), 0.10) * 0.7;
        let moon_halo = glow(((x - 0.55).powi(2) + (y + 0.30).powi(2)).sqrt(), 0.22) * 0.25;
        v = (v + moon + moon_halo).min(1.0);
        col = mix3(col, [0.95, 0.97, 1.0], (moon * 1.2).min(1.0));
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
        col = mix3(
            [0.03, 0.07, 0.15],
            [0.6, 0.8, 1.0],
            (st2 * 0.6 + 0.12 + rip + glints * 0.6).min(1.0),
        );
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
    // sun glow
    let sun = glow(((x - 0.62).powi(2) + (y + 0.30).powi(2)).sqrt(), 0.35) * 0.25 * (0.7 + 0.3 * (t * 0.3).sin());
    let sun_halo = glow(((x - 0.62).powi(2) + (y + 0.30).powi(2)).sqrt(), 0.6) * 0.12;
    v += sun + sun_halo;
    col = mix3(col, [1.0, 0.9, 0.7], (sun * 1.2).min(1.0));
    col = mix3(col, [1.0, 0.8, 0.6], (sun_halo * 0.6).min(1.0));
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
    for layer in 0..2 {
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
    // far hills
    let hill = if y > 0.25 {
        let h = 0.28 + 0.06 * (x * 3.0).sin() + 0.03 * (x * 7.0 + 1.0).sin();
        if y > h {
            0.12
        } else {
            0.0
        }
    } else {
        0.0
    };
    if hill > 0.0 {
        v = v * 0.6 + hill;
        col = mix3(col, [0.25, 0.2, 0.18], 0.7);
    }
    // grass
    let gr = (0.5 + 0.5 * (x * 60.0 + y * 4.0).sin()) * smoothstep(0.6, 1.0, (y + 0.5) * 0.5);
    v = (v + gr * 0.05).min(1.0);
    col = mix3(col, [0.2, 0.35, 0.15], gr * 0.15);
    (v.min(1.0), col)
}

pub fn cloud_drift(x: f32, y: f32, t: f32) -> Out {
    let hz = 0.27f32;
    let sx = 0.30f32;
    let sy = 0.04f32;
    let mut v;
    let mut col;
    if y < hz {
        // dawn sky gradient: deep indigo overhead to warm peach at the horizon
        let g = clamp01((y + 0.5) / (hz + 0.5));
        col = mix3([0.07, 0.07, 0.24], [0.42, 0.24, 0.52], smoothstep(0.0, 0.68, g));
        col = mix3(col, [1.0, 0.58, 0.42], smoothstep(0.55, 1.0, g));
        v = 0.07 + 0.13 * g;
        // first stars fading into dawn
        let st = stars(x, y, t, 22.0, 3) * smoothstep(-0.08, -0.44, y) * 0.8;
        v = (v + st * 0.5).min(1.0);
        col = mix3(col, [0.88, 0.90, 1.0], (st * 0.7).min(1.0));
        let dust = star_dust(x, y, t, 34.0, 9) * smoothstep(-0.05, -0.45, y) * 0.6;
        v = (v + dust * 0.35).min(1.0);
        col = mix3(col, [1.0, 0.85, 0.85], (dust * 0.45).min(1.0));

        // sun, halo and soft rays
        let sd = ((x - sx).powi(2) + ((y - sy) * 1.12).powi(2)).sqrt();
        let halo = glow(sd, 0.46) * 0.55;
        let ray_ang = (y - sy).atan2(x - sx);
        let rays = (ray_ang * 11.0 + t * 0.18).sin().abs().powf(9.0) * glow(sd, 0.85) * smoothstep(0.06, 0.12, sd) * 0.5;

        // high wispy cirrus
        let n3 = fbm2(x * 3.2 - t * 0.035, y * 7.0 + 2.0, 3) * 0.5 + 0.5;
        let cirrus = smoothstep(0.60, 0.86, n3) * smoothstep(0.08, 0.38, g) * smoothstep(0.95, 0.72, g);

        // cumulus bank lit from the sun side
        let n = fbm2(x * 2.0 + t * 0.045, y * 3.6 + 1.0, 5);
        let n2 = fbm2(x * 4.6 + t * 0.07 + 3.0, y * 2.8 - t * 0.02 + 5.0, 4);
        let dens = n * 0.72 + n2 * 0.28;
        let bank = smoothstep(-0.06, 0.42, dens + (g - 0.58) * 0.20) * smoothstep(0.99, 0.80, g);
        let sunside = glow(sd, 0.62);
        let edge = smoothstep(0.02, 0.20, dens) * smoothstep(0.60, 0.26, dens)
            + smoothstep(0.10, 0.34, dens) * (1.0 - smoothstep(0.34, 0.78, dens)) * 0.35;
        let cloud = (bank * (0.50 + 0.50 * sunside) + edge * bank * 0.28 * (0.35 + 0.65 * sunside)).min(1.0);
        let cloud_c = mix3(
            [0.32, 0.26, 0.50],
            [1.0, 0.83, 0.72],
            clamp01(sunside * 0.9 + edge * 0.45),
        );

        v = (v + halo * 0.45 + rays * 0.30 + cirrus * 0.24 + cloud * 0.62).min(1.0);
        col = mix3(col, [1.0, 0.60, 0.46], (halo * 0.65).min(1.0));
        col = mix3(col, [1.0, 0.95, 0.72], (rays * 1.1).min(1.0));
        col = mix3(col, [0.98, 0.86, 0.86], (cirrus * 0.55).min(1.0));
        col = mix3(col, cloud_c, (cloud * 0.92).min(1.0));
        col = mix3(
            col,
            [1.0, 0.93, 0.84],
            (edge * bank * 0.55 * (0.3 + 0.7 * sunside)).min(1.0),
        );

        // sun disc in front of the clouds
        let disc = smoothstep(0.080, 0.064, sd) * (1.0 - bank * 0.45);
        v = (v + disc * 0.9).min(1.0);
        col = mix3(col, [1.0, 0.96, 0.82], disc.min(1.0));

        // flock of birds in V formation
        let flock_x = -0.92 + (t * 0.022 * 1.6).rem_euclid(1.6);
        let flock_y = -0.26 + 0.03 * (t * 0.35).sin();
        for i in 0..7 {
            let fi = i as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let rank = (fi * 0.5).floor();
            let bx = flock_x + rank * 0.042 + 0.010 * (t * 1.6 + fi * 1.3).sin();
            let by = flock_y + side * rank * 0.020 + 0.006 * (t * 1.9 + fi).cos();
            let dx = x - bx;
            let dy = y - by;
            let flap = 0.009 * (t * 2.4 + fi * 1.1).sin();
            let wing = glow((dy + flap - dx.abs() * 0.42).abs(), 0.008) * smoothstep(0.034, 0.012, dx.abs());
            if wing > 0.0 {
                v = (v + wing * 0.55).min(1.0);
                col = mix3(col, [0.14, 0.11, 0.20], wing.min(1.0));
            }
        }

        // drifting hot-air balloons
        for (bx0, by0, hue, rr) in [
            (-0.56f32, -0.17f32, 0.96f32, 0.046f32),
            (0.68f32, -0.13f32, 0.52f32, 0.034f32),
        ] {
            let drift = 0.035 * (t * 0.06 + hue * 5.0).sin();
            let bx = bx0 + drift;
            let by = by0 + 0.012 * (t * 0.22 + hue * 3.0).sin();
            let dx = x - bx;
            let dy = y - by;
            let d = ((dx / (rr * 0.92)).powi(2) + ((dy + rr * 0.15) / rr).powi(2)).sqrt();
            if d < 1.0 {
                let panel = ((dx / rr) * 3.2).sin().abs();
                let shade = 0.62 + 0.30 * (1.0 - (dy + rr) / (2.0 * rr));
                v = (v * 0.25 + shade).min(1.0);
                let c = mix3(hsv(hue, 0.72, 1.0), [1.0, 0.92, 0.78], panel * 0.55);
                col = mix3(col, c, 0.95);
            } else {
                let bdy = dy - rr * 1.38;
                let bd = ((dx / (rr * 0.34)).powi(2) + (bdy / (rr * 0.30)).powi(2)).sqrt();
                if bd < 1.0 {
                    v = 0.42;
                    col = [0.34, 0.22, 0.18];
                }
            }
        }

        // layered mountain ridges with sunrise rim light
        let rf =
            hz - 0.045 - 0.050 * (noise2(x * 2.2 + 3.0, 0.0) * 0.5 + 0.5) - 0.018 * (noise2(x * 6.5, 1.5) * 0.5 + 0.5);
        if y > rf {
            let depth = clamp01((y - rf) / 0.10);
            v = 0.14 + 0.03 * depth;
            col = mix3([0.38, 0.26, 0.48], [0.26, 0.18, 0.38], depth);
            let rim = smoothstep(0.0, 0.10, depth) * smoothstep(0.30, 0.10, depth);
            v = (v + rim * 0.30 * (0.4 + 0.6 * sunside)).min(1.0);
            col = mix3(col, [1.0, 0.72, 0.58], (rim * 0.6).min(1.0));
        }
        let rn = hz - 0.012 - 0.034 * (noise2(x * 3.1 + 7.0, 2.0) * 0.5 + 0.5);
        if y > rn {
            let depth = clamp01((y - rn) / 0.05);
            let trees = 0.5 + 0.5 * (x * 150.0 + noise2(x * 20.0, 4.0) * 6.0).sin();
            v = 0.09 + 0.05 * depth + trees * 0.05;
            col = mix3([0.16, 0.12, 0.28], [0.09, 0.08, 0.18], depth);
            let rim = smoothstep(0.0, 0.12, depth) * smoothstep(0.35, 0.12, depth);
            v = (v + rim * 0.22 * sunside).min(1.0);
            col = mix3(col, [0.85, 0.55, 0.55], (rim * 0.5).min(1.0));
        }
    } else {
        // calm lake catching the sunrise
        let wy = y - hz;
        let g2 = clamp01(wy / (0.5 - hz));
        let wob = (wy * 46.0 - t * 1.4 + (x * 9.0 + t * 0.3).sin() * 0.9).sin();
        let crest = wob.max(0.0).powf(3.0);
        let column = glow((x - sx).abs() * (1.0 + wy * 3.0), 0.10 + wy * 0.28);
        let refl = column * (0.55 + 0.45 * (wob * 3.0 + t * 2.0).sin());
        let glints = water_glints(x, wy, t, sx, 0.16, 5) * (1.0 - wy * 2.4).max(0.0) * 0.75;
        let foam = (wy * 16.0 - t * 1.1).sin().max(0.0).powf(6.0) * glow(wy, 0.05) * 0.35;
        v = (0.07 + 0.10 * g2 + crest * 0.30 + refl * 0.95 + glints * 0.8 + foam).min(1.0);
        col = mix3([0.07, 0.09, 0.25], [0.28, 0.28, 0.52], g2);
        col = mix3(col, [0.42, 0.58, 0.82], (crest * 0.55).min(1.0));
        col = mix3(col, [1.0, 0.72, 0.55], (refl * 0.85).min(1.0));
        col = mix3(col, [1.0, 0.95, 0.85], ((glints + foam) * 0.8).min(1.0));
        // shore mist
        let mist = smoothstep(0.13, 0.0, wy) * (fbm2(x * 4.0 + t * 0.06, wy * 8.0, 3) * 0.5 + 0.5);
        v = (v + mist * 0.10).min(1.0);
        col = mix3(col, [0.85, 0.72, 0.78], (mist * 0.6).min(1.0));
        // little sailboat and its reflection
        let bx = -0.50 + 0.015 * (t * 0.05).sin();
        let by = hz + 0.105 + 0.006 * (t * 1.1).sin();
        let dx = x - bx;
        let dy = y - by;
        let sail = dy < 0.0 && dy > -0.058 && dx > 0.003 && dx < 0.040 * (1.0 + dy / 0.058);
        let jib = dy < 0.0 && dy > -0.046 && dx < -0.003 && dx > -0.026 * (1.0 + dy / 0.046);
        let mast = dx.abs() < 0.0028 && dy > -0.064 && dy < 0.004;
        let hull = dy >= 0.0 && dy < 0.016 && dx.abs() < 0.050 * (1.0 - ((dy - 0.008) / 0.016).powi(2));
        if sail || jib || mast {
            v = 0.88;
            col = if mast { [0.18, 0.14, 0.24] } else { [0.98, 0.90, 0.80] };
        } else if hull {
            v = 0.30;
            col = [0.16, 0.12, 0.24];
        } else {
            let rdy = -dy - 0.016;
            let rhull = rdy >= 0.0 && rdy < 0.02 && dx.abs() < 0.046 * (1.0 - ((rdy - 0.008) / 0.02).powi(2));
            if rhull {
                let sh = 0.55 + 0.45 * (dy * 120.0 + t * 2.0).sin().abs();
                v = (v * 0.5 + 0.22 * sh).min(1.0);
                col = mix3(col, [0.35, 0.28, 0.42], 0.7);
            }
        }
        // warm drifting pollen over the water
        let m = motes(x, y, t * 0.7, 12.0, 7) * smoothstep(hz, 0.42, y) * 0.8;
        v = (v + m * 0.55).min(1.0);
        col = mix3(col, [1.0, 0.90, 0.70], (m * 0.8).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn zen_garden(x: f32, y: f32, t: f32) -> Out {
    // Rich zen garden: soft sky, sun, rake patterns, stones with moss,
    // ripples, falling leaves, motes and a gentle water glint.
    let mut v = 0.08;
    let mut col = [0.18, 0.17, 0.14];

    // sky gradient with sun
    let sky = clamp01((y + 0.5) / 0.6);
    let skycol = mix3([0.30, 0.38, 0.55], [0.78, 0.72, 0.60], sky);
    if y < 0.1 {
        v = 0.06 + 0.10 * sky;
        col = skycol;
    }
    let sun = glow(((x + 0.65).powi(2) + (y + 0.32).powi(2)).sqrt(), 0.5) * 0.25 * (0.7 + 0.3 * (t * 0.3).sin());
    v = (v + sun).min(1.0);
    col = mix3(col, [1.0, 0.92, 0.65], (sun * 1.2).min(1.0));
    let rays = glow(((x + 0.65).powi(2) + (y + 0.32).powi(2)).sqrt(), 0.85)
        * 0.10
        * ((y + 0.32).atan2(x + 0.65) * 10.0 + t * 0.4).sin().abs().powf(6.0);
    v = (v + rays).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (rays * 0.8).min(1.0));

    // sand rake pattern
    let rake = ((x * 52.0 + y * 4.0 - t * 0.15).sin() * 0.5 + 0.5).powf(3.0) * 0.12;
    v = (v + rake).min(1.0);
    col = mix3(col, [0.42, 0.40, 0.34], rake.min(1.0));

    // concentric ripples from stones
    let r1 = ((x + 0.45).powi(2) + (y - 0.12).powi(2)).sqrt();
    let r2 = ((x - 0.55).powi(2) + (y + 0.18).powi(2)).sqrt();
    let rip = ((r1 * 46.0 - t * 0.7).sin() * 0.5 + 0.5) * 0.30 + ((r2 * 40.0 + t * 0.6).sin() * 0.5 + 0.5) * 0.22;
    let rip = rip * (0.55 + 0.45 * noise2(x * 3.0, y * 3.0));
    v = (v + rip * 0.5).min(1.0);
    col = mix3(col, [0.62, 0.56, 0.44], (rip * 0.8).min(1.0));

    // stones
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
            let kk = (0.12 + shade * (1.0 - (d / rr).powf(3.0))).min(1.0);
            v = (v * 0.5 + kk).min(1.0);
            col = mix3([0.10, 0.11, 0.12], [0.42, 0.44, 0.46], (tone + shade * 0.6).min(1.0));
            let moss = if y < ry - 0.02 {
                0.18 + 0.12 * noise2(x * 30.0, y * 30.0)
            } else {
                0.0
            };
            col = mix3(col, [0.22, 0.36, 0.18], (moss * (1.0 - d / rr)).min(1.0));
        }
        let ring = glow((d - rr * 1.02).abs(), 0.018 + rr * 0.05);
        if ring > 0.0 {
            v = (v + ring * 0.28).min(1.0);
            col = mix3(col, [0.25, 0.55, 0.28], (ring * 0.8).min(1.0));
        }
    }

    // falling leaves
    for i in 0..6 {
        let fi = i as f32;
        let h = hash2i(i, 21);
        let lx = -0.9 + h * 1.8 + 0.12 * (t * 0.15 + fi * 1.7).sin();
        let ly = -0.5 + 0.2 * (t * (0.08 + h * 0.05) + fi * 2.3).fract() * 1.0;
        let dx = x - lx;
        let dy = y - ly;
        let leaf = glow((dx * dx * 1.4 + dy * dy * 0.6).sqrt(), 0.025) * 0.5;
        if leaf > 0.0 {
            v = (v + leaf).min(1.0);
            col = mix3(col, [0.7, 0.75, 0.35], leaf.min(1.0));
        }
    }

    // motes / dust
    let mot = motes(x, y, t * 0.5, 12.0, 7) * 0.4;
    v = (v + mot * 0.25).min(1.0);
    col = mix3(col, [0.9, 0.9, 0.6], (mot * 0.3).min(1.0));

    // koi ripples
    let kr = water_glints(x, y, t * 0.8, 0.0, 0.3, 61) * 0.3;
    v = (v + kr * 0.15).min(1.0);
    col = mix3(col, [1.0, 0.6, 0.3], (kr * 0.3).min(1.0));

    // moss sparkle
    let ms = star_dust(x, y, t * 0.3, 28.0, 67) * 0.2;
    v = (v + ms * 0.1).min(1.0);
    col = mix3(col, [0.2, 0.4, 0.15], (ms * 0.25).min(1.0));

    (v.min(1.0), col)
}
