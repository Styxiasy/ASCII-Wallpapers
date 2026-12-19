//! Energetic scenes, part 5.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

pub fn hyper_chessboard(x: f32, y: f32, t: f32) -> Out {
    let horizon = -0.10f32;
    let mut v = 0.06;
    let mut col = [0.03, 0.03, 0.10];
    if y < horizon + 0.015 {
        let sky = clamp01((y + 0.5) / (horizon + 0.5));
        col = mix3([0.03, 0.02, 0.10], [0.18, 0.05, 0.28], sky);
        v = 0.08 + 0.10 * sky;
        let st = stars(x, y, t, 22.0, 81);
        let dust = star_dust(x, y, t, 36.0, 7) * 0.5;
        v = (v + st * 0.75 + dust * 0.30).min(1.0);
        col = mix3(col, [0.85, 0.90, 1.0], (st * 0.8).min(1.0));
        // glowing moon / portal
        let rd = ((x - 0.50).powi(2) + (y + 0.30).powi(2)).sqrt();
        let moon = smoothstep(0.070, 0.058, rd);
        let halo = glow(rd, 0.25) * (0.35 + 0.20 * (t * 0.5).sin().abs());
        v = (v + moon * 0.75 + halo * 0.5).min(1.0);
        col = mix3(col, [1.0, 0.90, 0.70], (moon * 0.9 + halo * 0.5).min(1.0));
        // distant neon towers on the horizon
        for i in 0..9 {
            let fi = i as f32;
            let bx = -0.9 + fi * 0.21;
            let bh = 0.06 + 0.12 * hash2i(i, 13);
            if x > bx && x < bx + 0.13 && y > horizon - bh && y < horizon {
                v = 0.10;
                col = mix3([0.06, 0.03, 0.14], [0.20, 0.08, 0.32], hash2i(i, 17));
                let wx = (x - bx) * 55.0;
                let wy = (y - (horizon - bh)) * 55.0;
                if wx.fract() > 0.25
                    && wx.fract() < 0.75
                    && wy.fract() > 0.3
                    && wy.fract() < 0.7
                    && hash2i(wx.floor() as i32 + i as i32 * 11, wy.floor() as i32) > 0.55
                {
                    v = 0.55;
                    col = hsv(0.78 + 0.12 * hash2i(i, 19), 0.7, 1.0);
                }
            }
        }
        let hg = glow((y - horizon).abs(), 0.07) * 0.40;
        v = (v + hg).min(1.0);
        col = mix3(col, [1.0, 0.30, 0.90], (hg * 0.7).min(1.0));
    } else {
        // perspective checker floor moving toward the viewer
        let wy = (y - horizon).max(0.001);
        let persp = 0.16 / (wy + 0.10);
        let wx = x * persp;
        let wz = persp * 1.6 - t * 0.8;
        let ix = wx.floor() as i32;
        let iz = wz.floor() as i32;
        let checker = ((ix + iz) & 1) as f32;
        let pulse = 0.5 + 0.5 * (t * 2.2 + ix as f32 * 0.4 + iz as f32 * 0.7).sin();
        let tile = if checker > 0.5 { 0.14 + 0.13 * pulse } else { 0.04 };
        let fx = (wx - wx.floor() - 0.5).abs() * 2.0;
        let fz = (wz - wz.floor() - 0.5).abs() * 2.0;
        let edge = (1.0 - smoothstep(0.82, 0.98, fx.max(fz))) * (0.22 + 0.22 * pulse);
        let fade = 1.0 - smoothstep(0.0, 0.5, wy) * 0.55;
        v = (0.05 + (tile + edge * 0.45) * fade).min(1.0);
        col = mix3(
            [0.05, 0.02, 0.12],
            hsv(0.72 + checker * 0.15 + t * 0.03, 0.85, 1.0),
            (tile * 1.2 + edge).min(1.0),
        );
        col = mix3(col, [1.0, 0.35, 0.90], (edge * 0.7).min(1.0));
        let hg = glow(y - horizon, 0.06) * 0.45;
        v = (v + hg).min(1.0);
        col = mix3(col, [1.0, 0.30, 0.90], (hg * 0.7).min(1.0));
    }
    // floating chess pieces
    let pieces = [
        (-0.58f32, 0.20f32, 0.90f32, 0i32),
        (-0.30f32, 0.30f32, 1.15f32, 1),
        (0.08f32, 0.15f32, 0.95f32, 2),
        (0.38f32, 0.28f32, 1.20f32, 3),
        (0.64f32, 0.40f32, 1.00f32, 0),
    ];
    for (pi, &(px, py, sc, kind)) in pieces.iter().enumerate() {
        let hover = 0.012 * (t * 1.4 + pi as f32 * 1.7).sin();
        let dx = (x - px) / sc;
        let dy = (y - py + hover) / sc;
        let body = match kind {
            0 => {
                let stem = dx.abs() < (0.030 - 0.012 * (dy + 0.02).clamp(0.0, 1.0))
                    && dy > -0.10
                    && dy < 0.10;
                let head = (dx * dx + (dy + 0.14).powi(2)).sqrt() < 0.048;
                let basep = dy > 0.08 && dy < 0.13 && dx.abs() < 0.065;
                stem || head || basep
            }
            1 => {
                let tower = dx.abs() < 0.050 && dy > -0.12 && dy < 0.12;
                let top = dy > -0.17 && dy < -0.11 && dx.abs() < 0.060 && (dx * 85.0).sin() > -0.2;
                let basep = dy > 0.11 && dy < 0.15 && dx.abs() < 0.070;
                tower || top || basep
            }
            2 => {
                let head = dx > -0.03
                    && dx < 0.055
                    && dy > -0.19
                    && dy < 0.02
                    && (dx * 60.0 - dy * 35.0).sin() > -0.45;
                let neck = dx.abs() < 0.040 && dy >= 0.0 && dy < 0.13;
                let basep = dy > 0.12 && dy < 0.16 && dx.abs() < 0.070;
                head || neck || basep
            }
            _ => {
                let cross = (dx.abs() < 0.013 && dy > -0.23 && dy < -0.13)
                    || (dx.abs() < 0.038 && dy > -0.195 && dy < -0.170);
                let crown = (dx * dx + (dy + 0.10).powi(2)).sqrt() < 0.055;
                let frame = dx.abs() < 0.045 && dy > -0.08 && dy < 0.13;
                let basep = dy > 0.12 && dy < 0.16 && dx.abs() < 0.075;
                cross || crown || frame || basep
            }
        };
        if body {
            let glow_p = 0.30 + 0.30 * (t * 2.0 + pi as f32).sin().abs();
            v = 0.55 + 0.25 * glow_p;
            col = hsv(0.78 + pi as f32 * 0.05, 0.55, 1.0);
            let refd = ((x - px).powi(2) * 0.6 + (y - py - 0.18 * sc).powi(2) * 3.0).sqrt();
            let refl = glow(refd, 0.10) * 0.12;
            v = (v + refl).min(1.0);
        }
    }
    // light particles
    let dp = motes(x, y, t * 1.1, 16.0, 17) * 0.20;
    v = (v + dp * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.85, 0.5], (dp * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn molten_core(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    // dark volcanic sky with ash clouds
    let ash = fbm2(x * 2.6 + t * 0.05, y * 3.0 + 2.0, 4) * 0.5 + 0.5;
    let mut v = 0.07 + ash * 0.10 * (1.0 - smoothstep(0.0, 0.5, r));
    let mut col = mix3([0.04, 0.02, 0.03], [0.18, 0.08, 0.06], ash);
    // core, lava flows and rivers
    let n = fbm2(x * 4.0 + t * 0.3, y * 4.0 - t * 0.2, 5);
    let core = glow(r, 0.24) * 1.0;
    let halo = glow(r, 0.55) * 0.45;
    let flow = smoothstep(0.30, 0.62, n) * smoothstep(0.9, 0.2, r) * 0.85;
    let river = (ang * 5.0 + 0.8 * (r * 12.0 - t * 1.4).sin() + t * 0.4)
        .sin()
        .abs()
        .powf(6.0)
        * (1.0 - smoothstep(0.95, 0.10, r))
        * smoothstep(0.14, 0.35, r)
        * 0.55;
    // cracked basalt crust around the core
    let crust_n = fbm2(x * 8.0 - t * 0.1, y * 8.0 + t * 0.12, 4);
    let crack = (1.0 - (crust_n.abs() * 6.0).min(1.0)) * smoothstep(0.22, 0.45, r) * 0.45;
    let rock = smoothstep(0.10, 0.42, crust_n) * smoothstep(0.26, 0.5, r) * 0.35;
    if rock > 0.01 {
        v = v * (1.0 - rock * 0.55) + (0.08 + 0.10 * ash) * rock;
        col = mix3(col, [0.11, 0.08, 0.08], rock * 0.9);
    }
    let heat = (core * 0.8 + halo + flow + river + crack * 0.7).min(1.0);
    v = (v + heat * 1.0).min(1.0);
    col = mix3(col, [0.85, 0.22, 0.05], (halo * 0.8).min(1.0));
    col = mix3(
        col,
        [0.95, 0.28, 0.05],
        (flow * 0.9 + river * 0.85 + crack * 0.75).min(1.0),
    );
    col = mix3(col, [1.0, 0.88, 0.45], (core * 0.95).min(1.0));
    // white-hot sparks at the centre
    let sp = (x * 60.0 + y * 40.0 + t * 2.0).sin().abs().powf(12.0) * smoothstep(0.2, 0.0, r) * 0.3;
    v = (v + sp).min(1.0);
    col = mix3(col, [1.0, 1.0, 0.8], sp.min(1.0));
    // rising embers
    for i in 0..10 {
        let fi = i as f32;
        let h = hash2i(i, 83);
        let h2 = hash2i(i, 89);
        let ph = (t * (0.35 + h * 0.45) + fi * 0.27).fract();
        let ex = -0.65 + h * 1.3 + 0.08 * (t * 0.8 + fi).sin() * ph;
        let ey = 0.35 - ph * 0.85;
        let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
        let k = glow(d, 0.016) * (1.0 - ph) * 1.2 * (0.6 + 0.4 * h2);
        if k > 0.01 {
            v = (v + k).min(1.0);
            col = mix3(col, [1.0, 0.62, 0.22], k.min(1.0));
        }
    }
    // lava bubbles
    let lb = motes(x, y, t * 0.8, 8.0, 83) * 0.1 * smoothstep(0.3, 0.0, r);
    let v = (v + lb * 0.2).min(1.0);
    let col = mix3(col, [1.0, 0.6, 0.2], (lb * 0.3).min(1.0));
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
    // forge sparks
    let fs = motes(x, y, t * 1.5, 12.0, 87) * 0.15 * (0.5 - r).max(0.0);
    v = (v + fs * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.8, 0.4], (fs * 0.35).min(1.0));
    (v, col)
}

pub fn black_hole(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt().max(1e-4);
    let ang = y.atan2(x);
    let spin = ang - t * 0.8;
    let disk = glow((r - 0.4).abs(), 0.09) * (0.5 + 0.5 * (spin * 6.0).sin().abs()) * 0.7;
    let v = (0.06 + disk * (1.0 - smoothstep(0.0, 0.12, r)) + 0.05 * (1.0 - smoothstep(0.0, 0.12, r))).min(1.0);
    let col = mix3([0.02, 0.02, 0.06], [0.95, 0.6, 0.2], (disk * 0.9).min(1.0));
    let st = stars(x, y, t, 26.0, 21) * smoothstep(0.15, 0.9, r) * 0.7;
    let v = (v + st).min(1.0);
    let col = mix3(col, [0.8, 0.85, 1.0], (st * 0.6).min(1.0));
    let photon = glow((r - 0.16).abs(), 0.015) * (0.6 + 0.4 * (spin * 12.0).sin().abs()) * 0.5;
    let v = (v + photon).min(1.0);
    let col = mix3(col, [1.0, 0.9, 0.7], (photon * 0.7).min(1.0));
    let lens = smoothstep(0.12, 0.35, r) * (1.0 - smoothstep(0.35, 0.7, r)) * (0.3 + 0.7 * (spin * 8.0).sin().abs()) * 0.25;
    let v = (v + lens).min(1.0);
    let col = mix3(col, [0.7, 0.75, 1.0], (lens * 0.5).min(1.0));
    let m = motes(x, y, t, 16.0, 13) * smoothstep(0.12, 0.9, r) * 0.3;
    let v = (v + m * 0.15).min(1.0);
    let col = mix3(col, [0.6, 0.7, 1.0], (m * 0.2).min(1.0));
    // accretion sparks
    let asp = star_dust(x, y, t * 0.6, 12.0, 91) * smoothstep(0.2, 0.6, r) * 0.1;
    let vv = (v + asp * 0.2).min(1.0);
    let cc = mix3(col, [1.0, 0.7, 0.3], (asp * 0.3).min(1.0));
    (vv, cc)
}

pub fn digital_tide(x: f32, y: f32, t: f32) -> Out {
    let horizon = -0.04f32;
    let mut v = 0.06;
    let mut col = [0.03, 0.05, 0.14];
    if y < horizon + 0.01 {
        let sky = clamp01((y + 0.5) / (horizon + 0.5));
        col = mix3([0.02, 0.03, 0.10], [0.08, 0.20, 0.36], sky);
        v = 0.07 + 0.10 * sky;
        let st = stars(x, y, t, 22.0, 5);
        let dust = star_dust(x, y, t, 36.0, 11) * 0.5;
        v = (v + st * 0.70 + dust * 0.30).min(1.0);
        col = mix3(col, [0.80, 0.90, 1.0], (st * 0.8).min(1.0));
        // ringed digital sun / moon
        let md = ((x - 0.45).powi(2) + (y + 0.27).powi(2)).sqrt();
        let orb = smoothstep(0.085, 0.070, md);
        let halo = glow(md, 0.30) * 0.35;
        let ring = glow(
            (((x - 0.45).powi(2) + ((y + 0.27) * 3.2).powi(2)).sqrt() - 0.15).abs(),
            0.022,
        ) * 0.5;
        v = (v + orb * 0.8 + halo + ring * 0.6).min(1.0);
        col = mix3(col, [0.95, 0.98, 1.0], (orb * 0.9).min(1.0));
        col = mix3(col, [0.40, 0.90, 1.0], (ring * 0.8).min(1.0));
        // clouds
        let cln = fbm2(x * 3.0 + t * 0.02, y * 7.0 + 1.0, 4) * 0.5 + 0.5;
        let cl = smoothstep(0.55, 0.80, cln) * (1.0 - smoothstep(horizon - 0.16, horizon, y));
        v = (v + cl * 0.15).min(1.0);
        col = mix3(col, [0.20, 0.40, 0.55], (cl * 0.55).min(1.0));
        // far circuit towers along the horizon
        for i in 0..10 {
            let fi = i as f32;
            let bx = -0.92 + fi * 0.19;
            let bh = 0.05 + 0.13 * hash2i(i, 111);
            if x > bx && x < bx + 0.12 && y > horizon - bh && y < horizon {
                v = 0.10;
                col = [0.03, 0.07, 0.14];
                let wx = (x - bx) * 65.0;
                let wy = (y - (horizon - bh)) * 65.0;
                if wx.fract() > 0.25
                    && wx.fract() < 0.75
                    && wy.fract() > 0.3
                    && wy.fract() < 0.7
                    && hash2i(wx.floor() as i32 + i as i32 * 13, wy.floor() as i32) > 0.50
                {
                    v = 0.45;
                    col = mix3(
                        [0.30, 0.90, 1.0],
                        [0.65, 1.0, 0.90],
                        hash2i(i, 113),
                    );
                }
            }
        }
        let hg = glow((y - horizon).abs(), 0.07) * 0.35;
        v = (v + hg).min(1.0);
        col = mix3(col, [0.30, 0.75, 1.0], (hg * 0.6).min(1.0));
    } else {
        let wy = y - horizon;
        let depth = clamp01(wy / 0.54);
        let wave = (y * 20.0 - t * 2.5 + (x * 6.0).sin() * 1.2).sin() * 0.5 + 0.5;
        let wave = wave.powf(3.0);
        v = 0.07 + 0.10 * (1.0 - depth);
        col = mix3([0.03, 0.08, 0.17], [0.02, 0.04, 0.10], depth);
        let wave_k = wave * (1.0 - (x.abs() * 0.75).min(1.0)) * (1.0 - depth * 0.35);
        // glowing circuit grid on the water
        let grid_x = (x * (14.0 + depth * 6.0)).sin().abs().powf(12.0);
        let grid_y = (wy * (26.0 - depth * 8.0) - t * 2.0 + (x * 5.0).sin() * 0.8)
            .sin()
            .abs()
            .powf(10.0);
        let gk = (grid_x + grid_y).min(1.0) * 0.22 * (0.4 + 0.6 * wave) * (1.0 - depth * 0.3);
        v = (v + wave_k * 0.50 + gk).min(1.0);
        col = mix3(col, [0.20, 0.62, 1.0], (wave_k * 0.8).min(1.0));
        col = mix3(col, [0.40, 0.85, 1.0], (gk * 0.8).min(1.0));
        // foam on crests
        let foam = (y * 40.0 - t * 3.0 + (x * 7.0).sin() * 1.4).sin().abs().powf(14.0)
            * wave
            * (1.0 - depth * 0.4)
            * 0.55;
        v = (v + foam).min(1.0);
        col = mix3(col, [0.90, 1.0, 1.0], (foam * 0.9).min(1.0));
        // reflection column from the sun / moon
        let refl = glow((x - 0.45).abs() * (1.0 + wy * 1.6), 0.12 + wy * 0.3)
            * (0.5 + 0.5 * (wy * 30.0 - t * 2.0).sin().abs())
            * (1.0 - depth * 0.3);
        v = (v + refl * 0.45).min(1.0);
        col = mix3(col, [0.75, 0.92, 1.0], (refl * 0.6).min(1.0));
        let gl = water_glints(x, wy, t, 0.45, 0.55, 5) * 0.45;
        v = (v + gl).min(1.0);
        col = mix3(col, [0.80, 1.0, 1.0], (gl * 0.6).min(1.0));
        // data fish / schools
        let fish = motes(x, y, t * 1.0, 10.0, 93) * 0.18 * (1.0 - depth * 0.5);
        v = (v + fish * 0.25).min(1.0);
        col = mix3(col, [0.35, 1.0, 0.80], (fish * 0.4).min(1.0));
        // floating data bits
        let db = motes(x, y, t * 1.2, 16.0, 97) * 0.12;
        v = (v + db * 0.2).min(1.0);
        col = mix3(col, [0.4, 1.0, 0.8], (db * 0.3).min(1.0));
    }
    (v.min(1.0), col)
}
