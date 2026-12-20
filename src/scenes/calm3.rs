//! Calm scenes, part 3.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints};

pub fn misty_mountains(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich misty mountains: sunrise, layered ridges, mist, birds, pines, lake.
    let g = (y + 0.5).clamp(0.0, 1.0);
    let mut v = 0.10 + 0.22 * (1.0 - g);
    let mut col = mix3([0.55, 0.62, 0.74], [0.98, 0.72, 0.55], g * 0.85);

    // sun with rays
    let sun = glow(((x - 0.3).powi(2) + (y + 0.25).powi(2)).sqrt(), 0.5) * 0.4;
    let sun_halo = glow(((x - 0.3).powi(2) + (y + 0.25).powi(2)).sqrt(), 0.85) * 0.18;
    let rays = glow(((x - 0.3).powi(2) + (y + 0.25).powi(2)).sqrt(), 1.0)
        * 0.12
        * ((y + 0.25).atan2(x - 0.3) * 12.0 + t * 0.4).sin().abs().powf(6.0);
    v = (v + sun + sun_halo * 0.6 + rays).min(1.0);
    col = mix3(col, [1.0, 0.86, 0.66], (sun * 0.6).min(1.0));
    col = mix3(col, [1.0, 0.9, 0.75], (sun_halo * 0.5).min(1.0));
    col = mix3(col, [1.0, 0.88, 0.7], (rays * 1.5).min(1.0));

    // layered ridges
    for i in 0..4 {
        let fi = i as f32;
        let ridge = -0.20
            + fi * 0.12
            + 0.11 * fbm2(x * (1.2 + fi * 0.35) + fi * 3.0 + t * 0.01, fi * 7.0, 4)
            + 0.04 * (x * (3.5 + fi) + fi * 2.0 + t * 0.03).sin();
        if y > ridge {
            let depth = clamp01((y - ridge) / 0.4);
            let tone = 0.38 - fi * 0.06;
            let tex = (0.10 * fbm2(x * 14.0 + fi * 5.0, y * 14.0, 3)).max(0.0);
            let rv = tone * (0.55 - 0.3 * depth) + tex * 0.35 + 0.10 * (1.0 - depth);
            v = rv;
            col = mix3([0.26, 0.32, 0.42], [0.60, 0.62, 0.68], ((1.0 - depth) * (0.9 - fi * 0.15)).max(0.0));
            col = mix3(col, [0.98, 0.78, 0.62], sun * 0.5 * (1.0 - depth));
            let mist = glow(y - ridge - 0.12, 0.07) * 0.22;
            v = (v + mist * 0.5).min(1.0);
            col = mix3(col, [0.85, 0.88, 0.92], mist.min(1.0));
            if fi >= 3.0 && y < ridge + 0.03 && y > ridge - 0.01 {
                v = (v + 0.15).min(1.0);
                col = mix3(col, [0.95, 0.97, 1.0], 0.6);
            }
        }
    }

    // mist layer
    let mist = smoothstep(0.05, 0.6, fbm2(x * 2.2 + t * 0.06, y * 5.0 + 9.0, 3) + 0.25)
        * smoothstep(-0.15, 0.2, y)
        * 0.28;
    v = v * (1.0 - mist) + mist * 0.75;
    col = mix3(col, [0.86, 0.88, 0.92], mist);

    // birds
    for i in 0..5 {
        let fi = i as f32;
        let bx = -0.8 + fi * 0.4 + 0.12 * (t * 0.08 + fi).sin();
        let by = -0.38 + 0.04 * fi + 0.02 * (t * 0.12 + fi * 2.0).sin();
        let dx = x - bx;
        let dy = y - by;
        let bird = glow((dx.abs() - 0.003).max(0.0), 0.015) * glow(dy.abs(), 0.010) * 0.6;
        if bird > 0.0 {
            v = (v + bird * 0.2).min(1.0);
            col = mix3(col, [0.18, 0.20, 0.28], bird.min(1.0));
        }
    }

    // pine tree silhouette
    let pine_base = -0.05 + 0.15 * (x * 2.0).sin();
    if y > pine_base && y < pine_base + 0.12 && (x * 6.0).sin().abs() > 0.5 {
        v = v * 0.4 + 0.05;
        col = mix3(col, [0.08, 0.12, 0.10], 0.7);
    }

    // lake reflection
    let lr = water_glints(x, y, t, 0.0, 0.6, 71) * smoothstep(0.1, 0.5, y) * 0.15;
    v = (v + lr).min(1.0);
    col = mix3(col, [0.7, 0.8, 0.95], (lr * 0.5).min(1.0));

    (v.min(1.0), col)
}

pub fn willow_lake(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let hz = 0.10f32;
    let mut v = 0.08;
    let mut col = mix3([0.06, 0.12, 0.12], [0.30, 0.42, 0.32], clamp01(y + 0.5));
    // moon in upper sky
    let md = ((x + 0.55).powi(2) + (y + 0.32).powi(2)).sqrt();
    let moon = smoothstep(0.07, 0.055, md) + glow(md, 0.25) * 0.3;
    if y < hz {
        v += moon;
        col = mix3(col, [0.95, 0.97, 1.0], moon.min(1.0));
        let st = star_dust(x, y, t, 24.0, 7) * (0.5 - y).max(0.0) * 2.0;
        v = (v + st * 0.4).min(1.0);
        col = mix3(col, [0.7, 0.85, 1.0], (st * 0.5).min(1.0));
        let n = 16.0f32;
        let sx = (x + 0.9) / 1.8 * n;
        let ix = sx.floor() as i32;
        let depth = (y + 0.5).clamp(0.0, 1.0);
        for dcol in 0..2 {
            let c = ix - dcol + 1;
            let h = hash2i(c, 3);
            if h < 0.30 {
                continue;
            }
            let base_x = (c as f32 + 0.5 + 0.3 * (hash2i(c, 9) - 0.5)) / n * 1.8 - 0.9;
            let len = 0.35 + 0.35 * hash2i(c, 11);
            if depth < len + 0.06 {
                let sway = 0.09 * depth * (t * 0.7 + h * 6.0 + base_x * 2.0).sin();
                let sxw = base_x + sway;
                let d = (x - sxw).abs();
                let fade = 1.0 - smoothstep(len * 0.55, len, depth);
                let k = glow(d, 0.020) * (0.45 + 0.55 * fade) * 0.9;
                v += k;
                col = mix3(col, hsv(0.27 + 0.06 * h, 0.55, 1.0), k.min(1.0));
                let tick = if fract(depth * 38.0 + h * 9.0) < 0.18 { 1.0 } else { 0.0 };
                let leaf = tick * glow(d, 0.035) * 0.35;
                v += leaf;
            }
        }
        // fireflies
        for i in 0..8 {
            let fi = i as f32;
            let h = hash2i(i, 41);
            let h2 = hash2i(i, 67);
            let fx = -0.85 + h * 1.7 + 0.12 * (t * (0.2 + h2 * 0.3) + fi).sin();
            let fy = -0.35 + h2 * 0.6 + 0.08 * (t * (0.3 + h) + fi * 2.0).cos();
            let d = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
            let blink = ((t * (1.1 + h * 1.6) + fi * 1.7).sin() * 0.5 + 0.5).powf(4.0);
            let k = (glow(d, 0.03) + glow(d, 0.10) * 0.2) * blink;
            if k > 0.0 {
                v += k;
                col = mix3(col, [0.85, 1.0, 0.4], k.min(1.0));
            }
        }
    } else {
        let wy = y - hz;
        let rip = ((wy * 70.0 - t * 2.0 + (x * 5.0 + t * 0.3).sin()).sin() * 0.5 + 0.5).powf(3.0) * 0.28;
        let refl = glow(x.abs(), 0.6) * 0.18;
        let gl = water_glints(x, wy, t, 0.0, 0.5, 11) * (1.0 - wy * 1.3).max(0.0) * 0.4;
        v = (0.08 + rip * (0.4 + 0.6 * (1.0 - wy)) + refl + gl).min(1.0);
        col = mix3([0.03, 0.08, 0.08], [0.25, 0.48, 0.35], (rip + refl + gl).min(1.0));
        // water lilies
        let wl = star_dust(x, wy, t * 0.2, 8.0, 73) * 0.15 * (1.0 - wy * 1.2).max(0.0);
        v = (v + wl).min(1.0);
        col = mix3(col, [0.9, 0.7, 0.9], (wl * 0.4).min(1.0));
        // foreground mist
        let mist = smoothstep(0.15, 0.0, wy) * (fbm2(x * 5.0 + t * 0.05, wy * 10.0, 3) * 0.5 + 0.5) * 0.12;
        v = (v + mist * 0.4).min(1.0);
        col = mix3(col, [0.7, 0.85, 0.75], (mist * 0.5).min(1.0));
    }
    // moon halo reinforcement
    let mh = glow(md, 0.45) * 0.18;
    v = (v + mh).min(1.0);
    col = mix3(col, [0.7, 0.8, 0.95], (mh * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn pastel_waves(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let sky = clamp01((y + 0.5) / 0.85);
    let mut v = 0.07 + 0.10 * (1.0 - sky);
    let mut col = mix3([0.08, 0.10, 0.24], [0.36, 0.26, 0.46], (1.0 - sky).powf(0.8));
    // low sun with a warm halo
    let sx = 0.42f32;
    let sy = -0.27f32;
    let sd = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
    let sun = smoothstep(0.085, 0.068, sd);
    let halo = glow(sd, 0.42) * 0.38;
    v = (v + sun * 0.75 + halo).min(1.0);
    col = mix3(col, [1.0, 0.86, 0.62], (sun * 0.9 + halo * 0.55).min(1.0));
    // thin pastel clouds
    let cn = fbm2(x * 3.0 + t * 0.03, y * 6.0 + 1.0, 4) * 0.5 + 0.5;
    let cl = smoothstep(0.55, 0.82, cn)
        * (1.0 - smoothstep(0.02, 0.24, y))
        * (0.35 + 0.65 * smoothstep(-0.45, -0.1, y));
    v = (v + cl * 0.22).min(1.0);
    col = mix3(col, [0.96, 0.78, 0.78], (cl * 0.55).min(1.0));
    for i in 0..8 {
        let fi = i as f32;
        let y0 = -0.42
            + fi * 0.085
            + 0.075 * (x * (1.1 + fi * 0.07) + t * (0.35 + fi * 0.045) + fi * 0.9).sin()
            + 0.03 * (x * 3.1 - t * 0.5 + fi * 1.7).sin();
        let d = y - y0;
        let glowk = glow(d.abs(), 0.075) * 0.75 + glow((d + 0.03).abs(), 0.02) * 0.5;
        let c = pal(
            fi * 0.115 + x * 0.12 + t * 0.03,
            [0.62, 0.60, 0.68],
            [0.36, 0.34, 0.33],
            [1.0, 1.0, 1.0],
            [0.10, 0.38, 0.68],
        );
        v += glowk * 0.8;
        col = mix3(col, c, (glowk * 1.4).min(1.0));
        // crest sparkles
        let sp = if glowk > 0.3 && (x * 24.0 + fi * 5.0).sin().abs() > 0.9 {
            glowk * 0.35 * (0.5 + 0.5 * (t * 2.0 + fi * 3.0).sin().abs())
        } else {
            0.0
        };
        v += sp;
        col = mix3(col, [1.0, 0.95, 1.0], sp.min(1.0));
    }
    let gl = water_glints(x, y, t, 0.0, 0.8, 19) * 0.3;
    v = (v + gl).min(1.0);
    col = mix3(col, [0.95, 0.9, 1.0], (gl * 0.5).min(1.0));
    // white foam patches on wave crests
    let foam = (fbm2(x * 7.0 + t * 0.2, y * 18.0 - t * 0.8, 3) * 0.5 + 0.5).powf(2.0);
    let crest = (y * 30.0 - t * 2.2 + (x * 5.0).sin() * 1.3).sin().abs().powf(8.0);
    let fk = foam * crest * 0.25;
    v = (v + fk).min(1.0);
    col = mix3(col, [1.0, 0.96, 0.98], fk.min(1.0));
    // bubbles
    let bb = motes(x, y, t * 0.8, 14.0, 79) * 0.15;
    v = (v + bb * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (bb * 0.3).min(1.0));
    // small sailboat silhouette riding the waves
    let bx = 0.36 + 0.05 * (t * 0.12).sin();
    let by = 0.04 + 0.02 * (t * 0.5 + bx * 3.0).sin();
    let hull = (x - bx).abs() < 0.055 && (y - by).abs() < 0.018 && (y - by) > -0.015;
    let mast = (x - bx).abs() < 0.006 && y < by && y > by - 0.105;
    let sail = (x - bx) > 0.008
        && (x - bx) < 0.075
        && y < by - 0.012
        && y > by - 0.085 + (x - bx) * 0.90;
    if hull || mast || sail {
        v = 0.08;
        col = mix3([0.10, 0.07, 0.12], [0.35, 0.22, 0.25], if sail { 0.35 } else { 0.0 });
    }
    let boat_refl = glow((x - bx).abs() * 2.0 + ((y - by - 0.035) * 3.0).abs(), 0.08) * 0.12;
    v = (v + boat_refl).min(1.0);
    // distant birds
    for i in 0..3 {
        let fi = i as f32;
        let bx2 = -0.5 + fi * 0.22 + 0.06 * (t * 0.1 + fi).sin();
        let by2 = -0.34 + fi * 0.035 + 0.02 * (t * 0.3 + fi).sin();
        let dx = x - bx2;
        let dy = y - by2;
        if dx.abs() < 0.05 && dy.abs() < 0.03 {
            let wing = (dx.abs() * 35.0 - dy * 18.0).abs();
            let k = glow(dx.abs() * 0.8 + dy.abs() * 1.6, 0.018) * (1.0 - (wing * 2.0).min(1.0));
            if k > 0.05 {
                v = (v + k * 0.35).min(1.0);
                col = mix3(col, [0.16, 0.12, 0.18], (k * 0.7).min(1.0));
            }
        }
    }
    (v.min(1.0), col)
}

pub fn lantern_sky(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich lantern festival: deep night sky, moon, mountain ridge, a lake with
    // reflections, rising lanterns, fireflies and foreground reeds.
    // ---- Layer 1: deep night sky with stars and milky way ----
    let above = (1.0 - smoothstep(-0.05, 0.25, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 20.0, 61) * above * 0.8;
    let dust = star_dust(x, y, t * 0.7, 34.0, 13) * above * 0.5;
    let band = (x * 0.55 + y * 0.95 + 0.13).abs();
    let mw = (1.0 - smoothstep(0.0, 0.24, band)).powf(1.6)
        * (fbm2(x * 3.0 + t * 0.01, y * 3.4 + 4.0, 4) * 0.5 + 0.5).powf(2.0)
        * above
        * 0.25;
    let mut v = 0.05 + st * 0.7 + dust * 0.4 + mw * 0.3;
    let mut col = mix3([0.03, 0.04, 0.12], [0.75, 0.85, 1.0], (st * 0.85).min(1.0));
    col = mix3(col, [0.72, 0.80, 1.0], (dust * 0.55).min(1.0));
    col = mix3(col, [0.48, 0.40, 0.78], (mw * 0.55).min(1.0));

    // moon and halo
    let mx = 0.0f32;
    let my = -0.30f32;
    let md = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
    let moon = smoothstep(0.075, 0.058, md);
    let halo = glow(md, 0.42) * 0.35 * (0.7 + 0.3 * (t * 0.3).sin());
    let rays = glow(md, 0.6) * 0.12 * ((y - my).atan2(x - mx) * 9.0 + t * 0.4).sin().abs().powf(8.0);
    v = (v + moon * 0.9 + halo + rays).min(1.0);
    col = mix3(col, [1.0, 0.97, 0.86], (moon * 0.95 + halo * 0.5).min(1.0));
    col = mix3(col, [1.0, 0.95, 0.8], (rays * 0.8).min(1.0));

    // ---- Layer 2: mountain ridge + trees + rising lanterns ----
    let hill = 0.26 + 0.06 * (x * 2.3 + t * 0.05).sin() + 0.03 * (x * 5.0 - t * 0.08).sin();
    if y > hill {
        v = 0.06;
        col = [0.03, 0.05, 0.08];
        // distant tree silhouette on ridge
        if (x * 14.0).sin().abs() > 0.55 {
            v = 0.08;
            col = [0.02, 0.03, 0.06];
        }
    }
    // ridge rim light from moon
    let rim = glow(y - hill, 0.025) * smoothstep(-0.4, 0.4, -x) * 0.3;
    if y > hill - 0.02 && y < hill + 0.04 {
        v = (v + rim).min(1.0);
        col = mix3(col, [0.6, 0.7, 0.95], (rim * 0.7).min(1.0));
    }

    // rising lanterns
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i, 71);
        let h2 = hash2i(i, 97);
        let rise = y + 0.55 - ((fi * 0.137 + t * (0.035 + h * 0.03)) % 1.0) * 1.1;
        let lx = -0.9 + h * 1.8 + 0.05 * (t * 0.4 + fi * 2.0).sin() - rise * 0.15;
        let d = ((x - lx).powi(2) + (rise * 1.25).powi(2)).sqrt();
        let flick = 0.75 + 0.25 * (t * (2.0 + h * 3.0) + fi).sin();
        let k = (glow(d, 0.10) * 0.95 + glow(d, 0.30) * 0.25) * flick * (0.45 + 0.55 * h2.min(1.0));
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [1.0, 0.62, 0.22], (k * 1.3).min(1.0));
        }
        // lantern trail
        if rise > 0.0 && rise < 0.6 {
            let trail = glow((x - lx).abs(), 0.012) * (0.3 + 0.3 * rise) * flick * 0.4;
            if trail > 0.0 {
                v = (v + trail).min(1.0);
                col = mix3(col, [1.0, 0.7, 0.35], (trail * 0.6).min(1.0));
            }
        }
    }

    // ---- Layer 3: lake with reflections + fireflies + foreground reeds ----
    if y > 0.30 {
        let wy = y - 0.30;
        let wob = (wy * 38.0 - t * 1.6 + (x * 7.0 + t * 0.4).sin() * 0.8).sin();
        let crest = wob.max(0.0).powf(3.0);
        let column = glow(x.abs() * (1.0 + wy * 2.4), 0.12 + wy * 0.28);
        let refl = column * (0.5 + 0.5 * (wob * 3.0 + t * 2.0).sin());
        let glints = water_glints(x, wy, t, 0.0, 0.45, 11) * (1.0 - wy * 1.4).max(0.0) * 0.6;
        let foam = (wy * 14.0 - t * 1.0).sin().max(0.0).powf(6.0) * glow(wy, 0.05) * 0.3;
        let lv = (0.05 + wy * 0.08 + crest * 0.25 + refl * 0.8 + glints + foam).min(1.0);
        let lc = mix3([0.04, 0.06, 0.12], [0.55, 0.62, 0.85], (crest * 0.5 + refl).min(1.0));
        let lc = mix3(lc, [1.0, 0.75, 0.4], (refl * 0.7 + glints * 0.5).min(1.0));
        let lc = mix3(lc, [0.95, 0.9, 0.85], (glints + foam).min(1.0) * 0.6);
        v = lv;
        col = lc;
        // mist over water
        let mist = smoothstep(0.0, 0.12, wy) * (fbm2(x * 4.0 + t * 0.06, wy * 8.0, 3) * 0.5 + 0.5) * 0.12;
        v = (v + mist).min(1.0);
        col = mix3(col, [0.8, 0.75, 0.85], (mist * 0.6).min(1.0));
    }

    // fireflies over the water
    let ff = motes(x, y, t * 0.8, 11.0, 47) * smoothstep(0.2, 0.4, y) * (1.0 - smoothstep(0.45, 0.55, y)) * 0.6;
    if ff > 0.0 {
        let k = ff * 0.35;
        v = (v + k).min(1.0);
        col = mix3(col, [0.85, 1.0, 0.55], (k * 0.8).min(1.0));
    }

    // foreground reeds
    let reed = if y > 0.42 {
        let cols = 40.0f32;
        let cx = (x * cols).floor() as i32;
        let h = hash2i(cx, 11);
        if h > 0.5 {
            let bx = (cx as f32 + 0.5) / cols;
            let top = 0.42 + h * 0.08 + 0.04 * (t * 0.4 + cx as f32).sin();
            if y > top && (x - bx).abs() < 0.012 {
                0.6 + 0.2 * (t * 1.2 + cx as f32).sin().abs()
            } else {
                0.0
            }
        } else {
            0.0
        }
    } else {
        0.0
    };
    if reed > 0.0 {
        v = v * 0.4 + reed * 0.3;
        col = mix3(col, [0.12, 0.22, 0.12], 0.7);
    }

    (v.min(1.0), col)
}

pub fn firefly_meadow(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich firefly meadow: starry sky, moon, rolling hills, grass blades,
    // fireflies (multi-scale blink), dewdrops, fog and foreground flowers.
    let above = (1.0 - smoothstep(-0.05, 0.2, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 22.0, 77) * above * 0.6;
    let dust = star_dust(x, y, t, 34.0, 9) * above * 0.4;
    let mut v = 0.05 + st * 0.55 + dust * 0.3;
    let mut col = mix3([0.03, 0.05, 0.11], [0.70, 0.80, 1.0], st.min(1.0));
    col = mix3(col, [0.6, 0.7, 1.0], (dust * 0.4).min(1.0));

    // moon upper right with halo
    let mm_r = ((x - 0.7).powi(2) + (y + 0.35).powi(2)).sqrt();
    let moon = smoothstep(0.07, 0.055, mm_r);
    let moon_halo = glow(mm_r, 0.32) * 0.4 * (0.7 + 0.3 * (t * 0.4).sin());
    let moon_rays = glow(mm_r, 0.55) * 0.12 * ((y + 0.35).atan2(x - 0.7) * 8.0 + t * 0.3).sin().abs().powf(6.0);
    v = (v + (moon + moon_halo + moon_rays) * above).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], ((moon + moon_halo) * 0.7).min(1.0));
    col = mix3(col, [0.95, 0.98, 1.0], (moon_rays * 0.6).min(1.0));

    // rolling hills (two layers for depth)
    let hill = 0.18 + 0.05 * (x * 1.9 + t * 0.06).sin() + 0.025 * (x * 5.2).sin();
    let hill2 = 0.26 + 0.04 * (x * 2.3 + t * 0.04).sin() + 0.02 * (x * 7.0).sin();
    if y > hill {
        let depth = clamp01((y - hill) / 0.35);
        v = 0.05 + 0.06 * (1.0 - depth);
        col = mix3([0.03, 0.08, 0.04], [0.08, 0.18, 0.08], depth);
        // grass blades
        let gx = x * 55.0 + 0.9 * (t * 0.6 + y * 20.0).sin() * (y - hill);
        if (gx - gx.floor() - 0.5).abs() < 0.16 {
            v = (v + 0.10 * (1.0 - depth * 0.5)).min(1.0);
            col = mix3(col, [0.12, 0.30, 0.12], 0.6);
        }
        // dewdrop sparkles
        let dew = (x * 40.0 + y * 60.0 + t * 0.5).sin().abs().powf(12.0) * (1.0 - depth) * 0.25;
        v = (v + dew).min(1.0);
        col = mix3(col, [0.85, 1.0, 0.6], dew.min(1.0));
    }
    if y > hill2 && y < 0.5 {
        let depth = clamp01((y - hill2) / 0.2);
        v = (v * 0.85 + 0.04 * (1.0 - depth)).min(1.0);
        col = mix3(col, [0.05, 0.12, 0.06], 0.4);
    }

    // fireflies (multi-scale blink)
    for i in 0..14 {
        let fi = i as f32;
        let h = hash2i(i, 13);
        let h2 = hash2i(i, 29);
        let fx = -0.9 + h * 1.8 + 0.16 * (t * (0.25 + h2 * 0.3) + fi).sin();
        let fy = hill - 0.05 + h2 * 0.5 + 0.07 * (t * (0.4 + h) + fi * 2.1).cos();
        let d = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
        let blink = ((t * (0.9 + h * 1.4) + fi * 1.7).sin() * 0.5 + 0.5).powf(5.0);
        let k = (glow(d, 0.035) + glow(d, 0.14) * 0.25) * blink;
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.80, 1.0, 0.35], k.min(1.0));
        }
    }
    // tiny distant fireflies
    let ff2 = motes(x, y, t * 1.2, 22.0, 131) * (0.4 - y).max(0.0) * 2.0 * 0.3;
    v = (v + ff2 * 0.2).min(1.0);
    col = mix3(col, [0.9, 1.0, 0.5], (ff2 * 0.3).min(1.0));

    // distant tree silhouette
    let tree = if y > 0.30 && (x * 8.0 + 0.5).sin().abs() > 0.7 {
        0.15
    } else {
        0.0
    };
    if tree > 0.0 {
        v = v * 0.6 + 0.04;
        col = mix3(col, [0.05, 0.10, 0.06], 0.5);
    }

    // distant fog
    let fog = smoothstep(0.2, 0.6, fbm2(x * 2.0, y * 3.0 + t * 0.05, 3)) * 0.15 * (0.5 - y).max(0.0);
    v = (v + fog).min(1.0);
    col = mix3(col, [0.7, 0.8, 0.9], (fog * 0.5).min(1.0));

    // foreground flowers
    let fl = motes(x, y, t * 0.5, 16.0, 149) * smoothstep(0.25, 0.45, y) * 0.4;
    if fl > 0.0 {
        let k = fl * 0.3;
        v = (v + k).min(1.0);
        col = mix3(col, [1.0, 0.7, 0.85], (k * 0.7).min(1.0));
    }

    (v.min(1.0), col)
}

pub fn glacier_light(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let sky = clamp01((y + 0.5) / 0.78);
    let mut v = 0.07 + 0.10 * sky;
    let mut col = mix3([0.02, 0.05, 0.14], [0.10, 0.20, 0.34], sky);
    // moon light source
    let md = ((x - 0.5).powi(2) + (y + 0.30).powi(2)).sqrt();
    let moon = glow(md, 0.09) * 0.55;
    let moon_halo = glow(md, 0.28) * 0.2;
    v = (v + moon + moon_halo).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (moon * 1.1).min(1.0));
    // stars above the glacier
    let st = stars(x, y, t, 20.0, 33) * (0.34 - y).max(0.0) * 2.2;
    v = (v + st * 0.55).min(1.0);
    col = mix3(col, [0.85, 0.92, 1.0], (st * 0.7).min(1.0));
    // aurora curtains
    for i in 0..3 {
        let fi = i as f32;
        let base = -0.27 + fi * 0.09 + 0.06 * (x * 1.8 + t * 0.22 + fi * 1.9).sin();
        let width = 0.085 + 0.035 * (x * 2.7 - t * 0.3 + fi * 1.3).sin();
        let band = (1.0 - ((y - base).abs() / width)).max(0.0);
        let curtain = 0.55 + 0.45 * (x * 34.0 + (y * 8.0 + t * 1.1).sin() * 2.0).sin().abs();
        let k = band.powf(0.8) * curtain * (0.55 + 0.45 * (t * 0.4 + fi).sin()) * 0.55;
        v = (v + k).min(1.0);
        col = mix3(col, hsv(0.42 + fi * 0.09, 0.65, 1.0), (k * 0.9).min(1.0));
    }
    // ice ridge field
    let a = t * 0.02;
    let n = fbm2(x * 2.4 + a, y * 3.0 - a * 0.5, 5);
    let ridge = (1.0 - (n * 2.0).abs()).max(0.0).powf(4.0);
    let sweep = glow(((x * 0.55 + y) - ((t * 0.16).rem_euclid(2.4) - 1.2)).abs(), 0.42);
    let facets = noise2(x * 9.0 + 3.0, y * 9.0) * 0.5 + 0.5;
    let cracks = (fbm2(x * 7.0 + 4.0, y * 7.0 - t * 0.03, 4) * 2.0 - 1.0).abs();
    let crack_line = (1.0 - smoothstep(0.0, 0.08, cracks)) * ridge * 0.5;
    let snow_glint = (x * 60.0 + y * 40.0 + t * 1.2).sin().abs().powf(10.0) * ridge * 0.3;
    let ice = star_dust(x, y, t * 0.3, 20.0, 83) * ridge * 0.18;
    let ridge_v = ridge * 0.48
        + facets * 0.14
        + ridge * sweep * 0.62
        + crack_line * 0.35
        + snow_glint
        + ice;
    let ridge_c = mix3(
        [0.10, 0.28, 0.48],
        [0.78, 0.96, 1.0],
        (ridge * 0.75 + sweep * ridge * 0.8 + snow_glint * 0.6).min(1.0),
    );
    let ridge_c = mix3(ridge_c, [0.05, 0.15, 0.30], (crack_line * 0.6).min(1.0));
    v = (v + ridge_v * 0.75).min(1.0);
    col = mix3(col, ridge_c, (ridge * 0.85 + snow_glint * 0.5).min(1.0));
    // frozen lake at the bottom
    if y > 0.27 {
        let wy = y - 0.27;
        let ice_glint = water_glints(x, wy, t, 0.0, 0.7, 23) * (1.0 - wy * 2.0).max(0.0) * 0.8;
        let refl = glow(x.abs(), 0.75) * 0.18 * (0.5 + 0.5 * (x * 12.0 + t * 0.6).sin().abs());
        let lake_cracks = (1.0
            - smoothstep(0.0, 0.05, (fbm2(x * 9.0, wy * 9.0 + t * 0.02, 3) * 2.0 - 1.0).abs()))
            * 0.35;
        let mut lv = (0.10 + wy * 0.08 + refl + ice_glint * 0.55 + lake_cracks * 0.3).min(1.0);
        let mut lc = mix3(
            [0.04, 0.12, 0.22],
            [0.45, 0.78, 0.90],
            (refl + ice_glint + lake_cracks).min(1.0),
        );
        lc = mix3(lc, [0.88, 0.97, 1.0], (ice_glint * 0.7).min(1.0));
        for i in 0..5 {
            let fi = i as f32;
            let h = hash2i(i, 41);
            let fx = -0.7 + h * 1.4 + 0.05 * (t * 0.1 + fi).sin();
            let fy = 0.34 + hash2i(i, 53) * 0.12;
            let d = ((x - fx).powi(2) + (y - fy).powi(2) * 3.0).sqrt();
            if d < 0.055 {
                lv = 0.28 + 0.18 * noise2(x * 30.0, y * 30.0);
                lc = mix3([0.35, 0.58, 0.75], [0.88, 0.97, 1.0], 1.0 - d / 0.055);
            }
        }
        v = lv;
        col = lc;
    }
    // snow crystals and drifting flakes
    let snow = motes(x, y, t * 0.35, 22.0, 331) * 0.5 + star_dust(x, y, t * 0.5, 46.0, 337) * 0.3;
    v = (v + snow * 0.35).min(1.0);
    col = mix3(col, [0.95, 0.98, 1.0], (snow * 0.6).min(1.0));
    // foreground ice sparkle
    let isp = motes(x, y, t * 0.6, 30.0, 419) * (0.4 - y).max(0.0) * 0.3;
    v = (v + isp * 0.2).min(1.0);
    col = mix3(col, [0.85, 0.95, 1.0], (isp * 0.3).min(1.0));
    (v.min(1.0), col)
}
