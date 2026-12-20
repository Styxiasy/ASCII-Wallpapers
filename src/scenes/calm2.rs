//! Calm scenes, part 2.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

pub fn snowfall(x: f32, y: f32, t: f32) -> Out {
    // Rich aurora snow valley: aurora sky, layered snowfall, pine forest,
    // frozen lake with reflections, village lights and foreground drift.
    // ---- Layer 1: night sky with aurora and stars ----
    let above = (1.0 - smoothstep(-0.05, 0.2, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 24.0, 3) * above * 0.7;
    let dust = star_dust(x, y, t * 0.6, 36.0, 9) * above * 0.45;
    // aurora curtains
    let mut aur = 0.0;
    let mut aur_col = [0.0; 3];
    for i in 0..3 {
        let fi = i as f32;
        let base = -0.30 + fi * 0.09 + 0.06 * (x * 1.8 + t * 0.22 + fi * 1.9).sin();
        let width = 0.085 + 0.035 * (x * 2.7 - t * 0.33 + fi * 1.3).sin();
        let band = (1.0 - ((y - base).abs() / width)).max(0.0);
        let curtain = 0.55 + 0.45 * (x * 38.0 + (y * 9.0 + t * 1.1).sin() * 2.2).sin().abs();
        let k = band.powf(0.8) * curtain * (0.6 + 0.4 * (t * 0.45 + fi).sin()) * 0.5;
        aur += k;
        aur_col = mix3(aur_col, hsv(0.40 + fi * 0.085, 0.72, 1.0), (k * 1.2).min(1.0));
    }
    aur = aur * above;
    let g = (y + 0.5).clamp(0.0, 1.0);
    let mut v = 0.06 + 0.10 * g + st * 0.6 + dust * 0.35 + aur * 0.7;
    let mut col = mix3([0.04, 0.06, 0.14], [0.10, 0.16, 0.28], g);
    col = mix3(col, [0.82, 0.90, 1.0], (st * 0.7).min(1.0));
    col = mix3(col, [0.7, 0.85, 1.0], (dust * 0.45).min(1.0));
    col = mix3(col, aur_col, (aur * 0.8).min(1.0));

    // ---- Layer 2: snowfall (multi-scale) ----
    for layer in 0..4 {
        let fl = layer as f32;
        let scale = 5.0 + fl * 3.5;
        let speed = 0.35 + fl * 0.30;
        let gx = (x + 0.25 * (y * 3.0 + t * 0.2 + fl)) * scale;
        let gy = y * scale * 0.9 - t * speed * scale * 0.22;
        let ix = gx.floor() as i32;
        let iy = gy.floor() as i32;
        let h = hash2i(ix + layer * 31, iy + layer * 17);
        if h > 0.62 {
            let px = ix as f32 + hash2i(ix, iy + 5);
            let py = iy as f32 + hash2i(ix + 3, iy);
            let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
            let flick = 0.65 + 0.35 * (t * (1.0 + h * 2.0) + h * 17.0).sin();
            let k = star_point(d, 0.12 + 0.16 * h) * flick * (0.45 + 0.25 * fl);
            if k > 0.0 {
                v = (v + k).min(1.0);
                col = mix3(col, [0.85, 0.92, 1.0], k.min(1.0));
            }
        }
    }
    // a few large near flakes
    for i in 0..6 {
        let fi = i as f32;
        let h = hash2i(i, 91);
        let gx = x * 4.0 + 0.5 * (t * 0.3 + fi).sin();
        let gy = y * 4.0 - t * 0.5 - fi * 0.7;
        let ix = gx.floor() as i32;
        let iy = gy.floor() as i32;
        let px = ix as f32 + hash2i(ix, iy + 3);
        let py = iy as f32 + hash2i(ix + 2, iy);
        let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
        let k = star_point(d, 0.22 + 0.12 * h) * 0.7 * (0.5 + 0.5 * (t * 1.2 + fi).sin().abs());
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.95, 0.98, 1.0], k.min(1.0));
        }
    }
    // ice crystals sparkle
    let crystal = (x * 60.0 + y * 40.0 - t * 4.0).sin().abs().powf(10.0) * (0.5 - y).max(0.0) * 2.0 * 0.25;
    v = (v + crystal).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (crystal * 0.7).min(1.0));

    // ---- Layer 3: ground, pine forest, frozen lake, village lights ----
    let floor_ = smoothstep(0.28, 0.5, y + 0.02 * (x * 9.0 + t * 0.3).sin());
    v = (v * (1.0 - floor_ * 0.6) + floor_ * 0.18).min(1.0);
    col = mix3(col, [0.30, 0.38, 0.50], floor_ * 0.5);

    // pine silhouette with snow caps
    let tree_line = 0.30 + 0.04 * (x * 6.0).sin();
    if y > tree_line {
        v = v * 0.5 + 0.06;
        col = mix3(col, [0.06, 0.10, 0.16], 0.7);
        let peak = (x * 11.0).sin().abs();
        if y < tree_line + 0.04 * peak + 0.02 && peak > 0.6 {
            v = (v + 0.18).min(1.0);
            col = mix3(col, [0.85, 0.92, 1.0], 0.6);
        }
    }

    // frozen lake in lower half with reflections
    if y > 0.32 {
        let wy = y - 0.32;
        let wob = (wy * 40.0 - t * 1.8 + (x * 8.0 + t * 0.3).sin() * 0.7).sin();
        let crest = wob.max(0.0).powf(4.0);
        let glints = water_glints(x, wy, t, 0.0, 0.5, 23) * (1.0 - wy * 1.3).max(0.0) * 0.5;
        let refl = glow(x.abs(), 0.6) * 0.15 * (0.5 + 0.5 * (x * 12.0 + t * 0.6).sin().abs());
        let ice = smoothstep(0.0, 0.15, wy) * 0.25;
        let lv = (0.07 + wy * 0.06 + crest * 0.2 + glints + refl + ice).min(1.0);
        let lc = mix3([0.05, 0.10, 0.18], [0.45, 0.62, 0.78], (crest * 0.5 + refl + glints).min(1.0));
        let lc = mix3(lc, [0.85, 0.92, 0.98], (ice * 0.7).min(1.0));
        v = lv;
        col = lc;
    }

    // village lights on the horizon
    let vl = star_dust(x, y, t * 0.1, 10.0, 71) * 0.15 * smoothstep(0.2, 0.45, y);
    v = (v + vl).min(1.0);
    col = mix3(col, [1.0, 0.85, 0.5], (vl * 0.6).min(1.0));

    // foreground drifting snow motes
    let fm = motes(x, y, t * 0.4, 14.0, 53) * smoothstep(0.15, 0.45, y) * 0.5;
    v = (v + fm * 0.25).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (fm * 0.35).min(1.0));

    (v.min(1.0), col)
}

pub fn nebula_bloom(x: f32, y: f32, t: f32) -> Out {
    let a = t * 0.03;
    let rx = x * a.cos() - y * a.sin();
    let ry = x * a.sin() + y * a.cos();
    let r = (rx * rx + ry * ry).sqrt();
    let w1 = fbm2(rx * 1.8 + 2.0, ry * 1.8 + t * 0.02, 5);
    let w2 = fbm2(rx * 2.6 - t * 0.03, ry * 2.6 + 5.0, 4);
    let _w3 = fbm2(rx * 4.0 + 7.0, ry * 4.0 - t * 0.04, 3) * 0.5 + 0.5;
    let n = (w1 * 0.7 + w2 * 0.3 + 0.15).max(0.0);
    let bloom = smoothstep(0.0, 0.75, n) * (1.0 - smoothstep(0.15, 0.95, r) * 0.75);
    let core = glow(r, 0.35) * 0.5;
    let fil = (1.0 - (fbm2(rx * 6.0 + 1.0, ry * 6.0 - t * 0.05, 4) * 2.0).abs()).max(0.0).powf(4.0) * 0.35;
    let hue = 0.62 + 0.25 * w2 + 0.10 * (rx * 1.5 + t * 0.05);
    let c1 = hsv(hue, 0.72, 1.0);
    let c2 = hsv(hue + 0.35, 0.85, 1.0);
    let col = mix3(c2, c1, clamp01(w1 + 0.4));
    let st = stars(rx, ry, t, 26.0, 13);
    let dust = star_dust(rx, ry, t, 40.0, 21) * 0.6;
    let v = (0.04 + bloom * 0.62 + core * (0.5 + 0.5 * n) + fil + st * 0.9 + dust * 0.4).min(1.0);
    let col = mix3(mix3(col, [0.95, 0.97, 1.0], (st * 0.9).min(1.0)), [0.85, 0.75, 1.0], (fil * 0.6).min(1.0));
    // motes
    let m = motes(rx, ry, t, 12.0, 31) * 0.3;
    let v = (v + m * 0.15).min(1.0);
    let col = mix3(col, [0.9, 0.85, 1.0], (m * 0.2).min(1.0));
    // star clusters
    let sc = stars(rx, ry, t * 0.5, 30.0, 73) * 0.4;
    let v = (v + sc * 0.2).min(1.0);
    let col = mix3(col, [0.95, 0.9, 1.0], (sc * 0.3).min(1.0));
    // ringed planet drifting through the nebula
    let px = 0.46 + 0.04 * (t * 0.04).sin();
    let py = -0.22f32;
    let pdx = x - px;
    let pdy = y - py;
    let pr = (pdx * pdx + pdy * pdy).sqrt();
    let planet = smoothstep(0.090, 0.078, pr);
    let bands = 0.5 + 0.5 * (pdy * 85.0 + 0.6 * noise2(pdx * 20.0, pdy * 20.0)).sin();
    let pcol = mix3([0.30, 0.24, 0.55], [0.95, 0.72, 0.52], bands);
    let ring_r = ((pdx).powi(2) + (pdy * 3.8).powi(2)).sqrt();
    let ring = glow((ring_r - 0.16).abs(), 0.025) * (0.55 + 0.45 * (pdx * 30.0 + t).sin().abs());
    let ring_front = if pdy < 0.0 { ring } else { ring * 0.35 };
    let mut out_v = (v + ring_front * 0.45 + planet * (0.35 + 0.25 * bands)).min(1.0);
    let mut out_c = mix3(col, [1.0, 0.86, 0.72], (ring_front * 0.8).min(1.0));
    out_c = mix3(out_c, pcol, (planet * 0.95).min(1.0));
    // tiny moon beside the planet
    let mdx = x - (px + 0.13);
    let mdy = y - (py + 0.08);
    let moon = glow((mdx * mdx + mdy * mdy).sqrt(), 0.022) * 0.8;
    out_v = (out_v + moon).min(1.0);
    out_c = mix3(out_c, [0.9, 0.92, 1.0], moon.min(1.0));
    // shooting stars / comets
    for i in 0..3 {
        let fi = i as f32;
        let ph = (t * 0.12 + fi * 0.31).fract();
        let sx = 0.8 - ph * 1.5;
        let sy = -0.42 + ph * 0.35;
        let dx = x - sx;
        let dy = y - sy;
        let along = dx * 0.85 + dy * 0.52;
        let perp = (-dx * 0.52 + dy * 0.85).abs();
        let streak = if along > 0.0 && along < 0.22 && perp < 0.010 {
            (1.0 - along / 0.22) * (1.0 - perp / 0.010) * (1.0 - ph).max(0.0)
        } else {
            0.0
        };
        if streak > 0.01 {
            out_v = (out_v + streak * 0.9).min(1.0);
            out_c = mix3(out_c, [1.0, 0.95, 0.85], streak.min(1.0));
        }
    }
    (out_v, out_c)
}

pub fn silk_ribbons(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.04;
    let mut col = [0.03, 0.03, 0.07];
    for i in 0..5 {
        let fi = i as f32;
        let y0 = -0.30
            + fi * 0.085
            + 0.09 * (x * 1.7 + t * 0.33 + fi * 1.3).sin()
            + 0.035 * (x * 4.2 - t * 0.5 + fi).sin();
        let thick = 0.020 + 0.016 * (x * 3.0 + t * 0.4 + fi).sin().abs();
        let d = (y - y0).abs();
        let k = glow(d, thick * 3.2) * 0.85 + glow(d, thick) * 0.6;
        let sheen = glow((y - (y0 - thick * 0.4)).abs(), thick * 0.6) * 0.35;
        let c = pal(
            fi / 9.0 + x * 0.25 + t * 0.04,
            [0.55, 0.5, 0.55],
            [0.45, 0.4, 0.45],
            [1.0, 1.0, 1.0],
            [0.05, 0.30, 0.62],
        );
        v += k * (0.55 + 0.45 * (x * 2.0 - t * 0.3 + fi).sin().abs()) + sheen * 0.4;
        col = mix3(col, c, (k * 1.2).min(1.0));
        let sp = if (x * 28.0 + fi * 3.0).sin().abs() > 0.92 && d < thick * 1.5 {
            (1.0 - d / (thick * 1.5)) * 0.4 * (0.5 + 0.5 * (t * 2.5 + fi * 4.0).sin().abs())
        } else {
            0.0
        };
        v += sp;
        col = mix3(col, [1.0, 0.95, 1.0], sp.min(1.0));
    }
    let m = motes(x, y, t, 12.0, 7) * 0.35;
    v = (v + m * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.85, 1.0], (m * 0.25).min(1.0));
    // soft backdrop glow
    let back = glow(y.abs(), 0.4) * 0.12 * (0.6 + 0.4 * (x * 3.0 + t * 0.2).sin().abs());
    v = (v + back).min(1.0);
    col = mix3(col, [0.5, 0.4, 0.8], (back * 0.5).min(1.0));
    // dust motes
    let dm = motes(x, y, t * 0.6, 16.0, 79) * 0.2;
    v = (v + dm * 0.15).min(1.0);
    col = mix3(col, [0.9, 0.85, 1.0], (dm * 0.2).min(1.0));
    // crescent moon in the upper right
    let mx = 0.58f32;
    let my = -0.31f32;
    let md = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
    let cut = ((x - mx - 0.024).powi(2) + (y - my + 0.010).powi(2)).sqrt();
    let moon = smoothstep(0.062, 0.048, md) * smoothstep(0.038, 0.054, cut);
    let halo = glow(md, 0.24) * 0.22;
    v = (v + moon * 0.8 + halo).min(1.0);
    col = mix3(col, [1.0, 0.96, 0.86], (moon * 0.9 + halo * 0.5).min(1.0));
    // drifting cloud wisps
    let cn = fbm2(x * 2.6 + t * 0.025, y * 5.0 + 1.0, 4) * 0.5 + 0.5;
    let cloud = smoothstep(0.55, 0.82, cn) * (1.0 - smoothstep(0.18, 0.42, y.abs())) * 0.22;
    v = (v + cloud).min(1.0);
    col = mix3(col, [0.52, 0.45, 0.78], (cloud * 1.3).min(1.0));
    // floating paper lanterns
    for i in 0..8 {
        let fi = i as f32;
        let h = hash2i(i, 131);
        let h2 = hash2i(i, 137);
        let lx = -0.8 + h * 1.6 + 0.06 * (t * 0.25 + fi * 1.7).sin();
        let ly = 0.40 - ((t * (0.016 + h * 0.02) + fi * 0.23 + h2 * 0.4) % 1.0) * 0.9;
        let d = ((x - lx).powi(2) + (y - ly).powi(2) * 1.2).sqrt();
        let flick = 0.78 + 0.22 * (t * (1.8 + h * 2.5) + fi).sin().abs();
        let k = (glow(d, 0.036) * 0.9 + glow(d, 0.11) * 0.25) * flick;
        if k > 0.03 {
            v = (v + k * 0.7).min(1.0);
            col = mix3(col, [1.0, 0.66, 0.28], (k * 1.2).min(1.0));
        }
    }
    // falling petals and fireflies
    let petals = motes(x, y, t * 0.55, 15.0, 149) * (0.5 + 0.5 * smoothstep(-0.15, 0.25, y));
    if petals > 0.02 {
        let k = petals * 0.35;
        v = (v + k).min(1.0);
        col = mix3(col, [1.0, 0.74, 0.86], (k * 0.8).min(1.0));
    }
    let ff = motes(x, y, t * 0.8, 10.0, 157) * 0.25;
    if ff > 0.02 {
        let k = ff * 0.3;
        v = (v + k).min(1.0);
        col = mix3(col, [0.9, 1.0, 0.6], (k * 0.7).min(1.0));
    }
    // star field behind the ribbons
    let st = stars(x, y, t, 24.0, 23) * (0.6 - y).max(0.0) * 1.2;
    v = (v + st * 0.3).min(1.0);
    col = mix3(col, [0.85, 0.9, 1.0], (st * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn bioluminescent_bay(x: f32, y: f32, t: f32) -> Out {
    // Rich bioluminescent bay: night sky, mangrove silhouette, glowing bay
    // water, plankton, fish, rising bubbles and foreground reeds.
    let hz = -0.05f32;
    let mut v;
    let mut col;
    if y < hz {
        let st = stars(x, y, t, 20.0, 41) * (0.5 - y).max(0.0) * 2.0 * 0.6;
        let dust = star_dust(x, y, t, 34.0, 5) * (0.5 - y).max(0.0) * 2.0 * 0.5;
        let mw = (fbm2(x * 2.0 + t * 0.02, y * 4.0 + 2.0, 3) * 0.5 + 0.5) * (0.3 - y).max(0.0) * 0.15;
        v = 0.04 + st + dust + mw;
        col = mix3([0.02, 0.05, 0.10], [0.7, 0.85, 1.0], (st + dust).min(1.0));
        col = mix3(col, [0.4, 0.5, 0.85], (mw * 2.0).min(1.0));
    } else {
        let wy = y - hz;
        let depth = (wy / 0.55).clamp(0.0, 1.0);
        v = 0.08 + 0.05 * (1.0 - depth);
        col = [0.02, 0.05, 0.10];
        // glowing plankton blobs (multi-scale)
        for i in 0..14 {
            let fi = i as f32;
            let h = hash2i(i, 9);
            let h2 = hash2i(i, 17);
            let cx = (h * 1.8 - 0.9) + 0.35 * (t * (0.13 + h2 * 0.05) + fi * 1.7).sin();
            let cy = hz + 0.06 + h * 0.35 + 0.05 * (t * (0.21 + h * 0.07) + fi * 2.3).cos();
            let d = ((x - cx).powi(2) + ((y - cy) * 1.7).powi(2)).sqrt();
            let pulse = 0.55 + 0.45 * (t * (0.9 + h * 0.6) + fi * 1.9).sin();
            let k = glow(d, 0.11 + 0.07 * h) * pulse;
            if k > 0.0 {
                v = (v + k * 0.85).min(1.0);
                col = mix3(col, [0.18, 0.95, 0.82], k.min(1.0));
            }
        }
        // bioluminescent arcs / waves
        let arc = ((x * 9.0 + t * 0.5).sin() * (y * 26.0 - t * 1.3).sin()).max(0.0).powf(4.0);
        v = (v + arc * 0.32).min(1.0);
        col = mix3(col, [0.20, 0.75, 0.70], (arc * 0.8).min(1.0));
        let arc2 = ((x * 5.0 - t * 0.3).cos() * (y * 18.0 + t * 0.8).sin()).max(0.0).powf(5.0) * 0.18;
        v = (v + arc2).min(1.0);
        col = mix3(col, [0.30, 0.9, 0.75], (arc2 * 0.7).min(1.0));
        // water surface glints
        let gl = water_glints(x, wy, t, 0.0, 0.6, 31) * (1.0 - wy * 1.2).max(0.0) * 0.5;
        v = (v + gl).min(1.0);
        col = mix3(col, [0.4, 1.0, 0.85], (gl * 0.7).min(1.0));
        // wave crests
        let crest = ((wy * 26.0 - t * 1.8).sin() * 0.5 + 0.5).powf(6.0) * 0.25;
        v = (v + crest).min(1.0);
        col = mix3(col, [0.5, 0.9, 0.85], crest.min(1.0));
        // distant mangrove silhouette
        let mang = if y > 0.38 { 0.15 + 0.1 * (x * 8.0).sin().abs() } else { 0.0 };
        if mang > 0.0 {
            v = v * 0.5 + 0.04;
            col = mix3(col, [0.02, 0.10, 0.08], mang.min(1.0));
        }
        // fish (motes)
        let fish = motes(x, y, t * 0.9, 8.0, 83) * 0.15 * (1.0 - (y - hz).abs() * 0.5);
        v = (v + fish * 0.2).min(1.0);
        col = mix3(col, [0.3, 0.9, 0.8], (fish * 0.3).min(1.0));
        // rising bubbles
        for i in 0..10 {
            let fi = i as f32;
            let h = hash2i(i, 77);
            let bx = -0.9 + h * 1.8;
            let ph = (t * (0.2 + h * 0.15) + fi * 0.4).fract();
            let by = 0.5 - ph * 1.0;
            let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
            let k = glow(d, 0.012) * (1.0 - ph * 0.6);
            if k > 0.0 {
                v = (v + k * 0.4).min(1.0);
                col = mix3(col, [0.7, 0.95, 0.9], k.min(1.0));
            }
        }
    }
    (v.min(1.0), col)
}

pub fn golden_dunes(x: f32, y: f32, t: f32) -> Out {
    let g = (y + 0.5).clamp(0.0, 1.0);
    let sky = mix3([0.35, 0.16, 0.10], [0.98, 0.70, 0.35], g);
    let sun_d = ((x + 0.38).powi(2) + (y + 0.16).powi(2)).sqrt();
    let sun = smoothstep(0.10, 0.085, sun_d) + glow(sun_d, 0.42) * 0.45;
    let halo = glow(sun_d, 0.75) * 0.22 * (0.7 + 0.3 * (t * 0.5).sin());
    let mut v = (0.14 + sun * 0.75 + halo).min(1.0);
    let mut col = mix3(sky, [1.0, 0.86, 0.55], (sun * 0.85).min(1.0));
    col = mix3(col, [1.0, 0.75, 0.4], (halo * 0.6).min(1.0));
    for i in 0..5 {
        let fi = i as f32;
        let ridge = 0.10
            + fi * 0.09
            + 0.07 * (x * (1.6 + fi * 0.5) + t * 0.12 * (1.0 + fi) + fi * 2.1).sin()
            + 0.035 * (x * (4.0 + fi) - t * 0.2 + fi).sin();
        if y > ridge {
            let depth = ((y - ridge) / (0.55 - fi * 0.08)).clamp(0.0, 1.0);
            let sand = 0.22 + 0.30 * (1.0 - depth) + 0.12 * noise2(x * 16.0 + t * 0.2, y * 40.0);
            let ripples = ((x * 38.0 + y * 12.0 - t * 0.4).sin() * 0.5 + 0.5).powf(4.0) * (1.0 - depth) * 0.18;
            v = (0.16 + sand * (0.9 - fi * 0.14) + ripples).min(1.0);
            col = mix3([0.55, 0.30, 0.16], [0.98, 0.72, 0.36], ((1.0 - depth) * (0.85 - fi * 0.2)).max(0.0));
            let hi = glow(y - ridge, 0.028) * 0.5;
            v = (v + hi * 0.25).min(1.0);
            col = mix3(col, [1.0, 0.92, 0.70], (hi * 0.6).min(1.0));
        }
    }
    let ws = ((x * 6.0 + y * 22.0 - t * 1.6).sin() * 0.5 + 0.5).powf(12.0) * smoothstep(0.0, 0.3, y) * 0.22;
    v = (v + ws).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.8], ws.min(1.0));
    for i in 0..4 {
        let fi = i as f32;
        let bx = -0.7 + fi * 0.45 + 0.1 * (t * 0.05 + fi).sin();
        let by = -0.42 + 0.04 * (fi * 0.6);
        let dx = x - bx;
        let dy = y - by;
        let bird = glow((dx.abs() - 0.004).max(0.0), 0.016) * glow(dy.abs(), 0.010) * 0.6;
        if bird > 0.0 {
            v = (v + bird * 0.25).min(1.0);
            col = mix3(col, [0.12, 0.10, 0.14], bird.min(1.0));
        }
    }
    // distant oasis shimmer
    let oasis = smoothstep(0.2, 0.4, (x * 1.5 + t * 0.1).sin().abs()) * smoothstep(0.4, 0.55, y) * 0.12;
    v = (v + oasis).min(1.0);
    col = mix3(col, [0.3, 0.5, 0.4], (oasis * 0.6).min(1.0));
    // heat shimmer
    let hs = (x * 40.0 + t * 1.2).sin() * (y * 20.0 - t * 0.5).cos() * 0.05 * smoothstep(0.0, 0.4, y);
    v = (v + hs.abs()).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (hs.abs() * 2.0).min(1.0));
    // foreground sand sparkles
    let sp = motes(x, y, t * 0.9, 24.0, 313) * smoothstep(0.0, 0.4, y) * 0.25;
    v = (v + sp * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.75], (sp * 0.35).min(1.0));
    (v, col)
}

pub fn rain_on_glass(x: f32, y: f32, t: f32) -> Out {
    // Rich rain on glass: bokeh city lights, layered raindrops, mist, condensation
    // and a foreground streak sheet.
    let mut v = 0.0;
    let mut col = [0.04, 0.05, 0.08];
    // distant city bokeh through the glass
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i, 41);
        let cx = -0.8 + h * 1.6 + 0.08 * (t * 0.05 + fi).sin();
        let cy = -0.6 + hash2i(i, 9) * 1.0 + 0.06 * (t * 0.07 + fi * 1.3).cos();
        let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        let k = glow(d, 0.05 + 0.06 * h) * (0.5 + 0.5 * (t * 0.6 + fi * 2.1).sin().abs());
        if k > 0.0 {
            v = (v + k * 0.35).min(1.0);
            let idx = i % 5;
            let c = match idx {
                0 => [1.0, 0.85, 0.55],
                1 => [1.0, 0.45, 0.55],
                2 => [0.55, 0.85, 1.0],
                3 => [0.7, 0.95, 0.85],
                _ => [0.95, 0.95, 1.0],
            };
            col = mix3(col, c, (k * 0.5).min(1.0));
        }
    }
    // glass surface sheen
    let sheen = smoothstep(0.0, 0.3, (x * 8.0 + y * 6.0 - t * 0.4).sin().abs()) * 0.12;
    v = (v + sheen).min(1.0);
    col = mix3(col, [0.6, 0.7, 0.85], sheen.min(1.0));
    // raindrop layers (multi-scale)
    for layer in 0..3 {
        let fl = layer as f32;
        let sc = 8.0 + fl * 6.0;
        let sp = 0.5 + fl * 0.35;
        let gx = x * sc + fl * 0.37;
        let gy = y * sc * 1.2 - t * sp * sc * 0.15;
        let ix = gx.floor() as i32;
        let iy = gy.floor() as i32;
        let h = hash2i(ix + layer * 13, iy + layer * 7);
        if h > 0.55 {
            let px = ix as f32 + hash2i(ix, iy + 5);
            let py = iy as f32 + hash2i(ix + 3, iy);
            let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
            let k = star_point(d, 0.18 + 0.12 * h) * (0.6 + 0.4 * (t * 1.1 + h * 3.0).sin().abs());
            if k > 0.0 {
                v = (v + k * (0.5 + 0.2 * fl)).min(1.0);
                col = mix3(col, [0.85, 0.92, 1.0], k.min(1.0));
            }
        }
    }
    // streaking drops
    let streak = (x * 60.0 + y * 30.0 - t * 8.0).sin().abs().powf(14.0) * (0.4 - y).max(0.0) * 1.5;
    v = (v + streak).min(1.0);
    col = mix3(col, [0.8, 0.88, 1.0], (streak * 0.6).min(1.0));
    // condensation on glass
    let cond = star_dust(x, y, t * 0.1, 50.0, 61) * 0.4 * smoothstep(-0.5, 0.4, y);
    v = (v + cond * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (cond * 0.3).min(1.0));
    // mist at the bottom
    let mist = smoothstep(0.2, 0.5, y) * (0.15 + 0.05 * (x * 6.0 + t * 0.3).sin().abs());
    v = (v + mist).min(1.0);
    col = mix3(col, [0.6, 0.65, 0.75], (mist * 0.4).min(1.0));
    // foreground sheet of water (streaks)
    let sheet = smoothstep(0.5, 0.9, y) * 0.08 * (1.0 + 0.5 * (x * 3.0 - t * 0.8).sin());
    v = (v + sheet.abs()).min(1.0);
    col = mix3(col, [0.7, 0.75, 0.85], (sheet.abs() * 0.5).min(1.0));
    (v.min(1.0), col)
}
