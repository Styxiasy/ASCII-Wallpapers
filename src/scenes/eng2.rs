//! Energetic scenes, part 2.

use crate::mathx::*;
use crate::scenes::{motes, rain_layer, star_dust, stars, Out};

pub fn fireworks_finale(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.04;
    let mut col = [0.02, 0.02, 0.08];
    // moon light source
    let md = ((x + 0.6).powi(2) + (y + 0.35).powi(2)).sqrt();
    let moon = glow(md, 0.12) * 0.35;
    let moon_halo = glow(md, 0.3) * 0.15;
    v = (v + moon + moon_halo).min(1.0);
    col = mix3(col, [0.85, 0.9, 1.0], (moon * 1.1).min(1.0));
    let st = stars(x, y, t, 18.0, 41) * 0.4 * (0.5 - y).max(0.0) * 2.0;
    v += st;
    col = mix3(col, [0.7, 0.8, 1.0], st.min(1.0));
    let dust = star_dust(x, y, t, 28.0, 3) * 0.25 * (0.5 - y).max(0.0) * 2.0;
    v += dust;
    col = mix3(col, [0.6, 0.7, 1.0], (dust * 0.4).min(1.0));
    for i in 0..7 {
        let fi = i as f32;
        let h = hash2i(i, 11);
        let cx = -0.75 + h * 1.5;
        let cy = -0.35 + hash2i(i, 23) * 0.45;
        let phase = (t * (0.28 + h * 0.12) + fi * 0.9).fract();
        let r = phase * 0.65;
        let dx = x - cx;
        let dy = y - cy;
        let rr = (dx * dx + dy * dy).sqrt();
        let ring = glow((rr - r).abs(), 0.025 + 0.01 * (1.0 - phase)) * (1.0 - phase) * 1.2;
        if ring > 0.0 {
            v += ring;
            let c = pal(fi / 7.0 + phase * 0.3, [0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [1.0, 1.0, 1.0], [0.00, 0.25, 0.50]);
            col = mix3(col, c, ring.min(1.0));
        }
        if phase < 0.35 {
            let flash = glow(rr, 0.12 * (1.0 - phase)) * (0.5 - phase) * 2.0;
            if flash > 0.0 {
                v += flash;
                col = mix3(col, [1.0, 0.95, 0.8], flash.min(1.0));
            }
        }
    }
    if y > 0.45 {
        v = v * 0.3 + 0.06;
        col = mix3(col, [0.04, 0.04, 0.08], 0.7);
    }
    let smoke = smoothstep(0.3, 0.5, y) * fbm2(x * 4.0 + t * 0.3, y * 6.0, 3) * 0.5 + 0.5;
    let smoke = smoke * 0.12 * (1.0 - smoothstep(0.3, 0.5, y));
    v += smoke;
    col = mix3(col, [0.3, 0.3, 0.35], smoke.min(1.0));
    // spark trails
    let sp = motes(x, y, t * 1.2, 10.0, 21) * 0.15 * (0.5 - y).max(0.0);
    v = (v + sp * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.8, 0.4], (sp * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn storm_front(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.04, 0.06, 0.14];
    let cloud = fbm2(x * 2.6 + t * 0.05, y * 3.0 + 2.0, 4) * 0.5 + 0.5;
    v = (v + smoothstep(0.45, 0.8, cloud) * 0.45).min(1.0);
    col = mix3(col, [0.28, 0.32, 0.42], (cloud * 0.6).min(1.0));
    let bolt_phase = (t * 0.5).fract();
    if bolt_phase < 0.10 {
        let flash = (1.0 - bolt_phase / 0.10) * 0.8;
        v += flash * 0.4;
        col = mix3(col, [1.0, 1.0, 1.0], flash.min(1.0));
    }
    let mut bx = 0.2f32;
    let mut by = -0.5f32;
    let mut prev = (bx, by);
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i, 29);
        bx += (h - 0.5) * 0.35;
        by += 0.12;
        if prev.1 <= y && y < by {
            let frac = (y - prev.1) / (by - prev.1);
            let lx = prev.0 + (bx - prev.0) * frac;
            let d = (x - lx).abs();
            let k = glow(d, 0.020) * (0.5 + 0.5 * (t * 2.0 + fi).sin().abs());
            if k > 0.0 {
                v += k;
                col = mix3(col, [0.9, 0.95, 1.0], k.min(1.0));
            }
        }
        prev = (bx, by);
    }
    for i in 0..3 {
        let (k, _) = rain_layer(x, y, t, 20.0 + i as f32 * 11.0, 0.25, 3.0 + i as f32, 400 + i, 0.7);
        if k > 0.0 {
            v += k * 0.5;
            col = mix3(col, [0.6, 0.7, 0.85], (k * 0.5).min(1.0));
        }
    }
    if y > 0.35 {
        let wy = y - 0.35;
        let refl = glow(x - 0.2, 0.3) * (1.0 - wy * 2.0).max(0.0) * 0.2 * (1.0 - bolt_phase.min(0.1) / 0.1);
        v += refl;
        col = mix3(col, [0.9, 0.95, 1.0], (refl * 0.6).min(1.0));
    }
    let cloud2 = fbm2(x * 5.0 + t * 0.08, y * 4.0 + 1.0, 3) * 0.5 + 0.5;
    let cloudpatch = smoothstep(0.5, 0.75, cloud2) * 0.15 * smoothstep(0.5, -0.2, y);
    v += cloudpatch;
    col = mix3(col, [0.35, 0.4, 0.5], (cloudpatch * 0.6).min(1.0));
    // wind debris
    let wd = motes(x, y, t * 1.5, 8.0, 23) * 0.12 * (1.0 - y.abs());
    v = (v + wd * 0.2).min(1.0);
    col = mix3(col, [0.5, 0.6, 0.7], (wd * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn volcano_pulse(x: f32, y: f32, t: f32) -> Out {
    let n = fbm2(x * 3.2 + t * 0.3, y * 3.2 - t * 0.25, 5);
    let cracks = smoothstep(0.55, 0.78, n);
    let gloww = smoothstep(0.62, 0.85, n);
    let pulse = 0.85 + 0.15 * (t * 1.4 + x * 3.0 + y * 2.0).sin();
    let v = (0.12 + cracks * 0.6 + gloww * 0.5 * pulse).min(1.0);
    let col = mix3([0.10, 0.04, 0.02], [0.95, 0.28, 0.05], (cracks * 0.9).min(1.0));
    let col = mix3(col, [1.0, 0.85, 0.35], (gloww * pulse * 0.9).min(1.0));
    let n2 = fbm2(x * 8.0 - t * 0.5, y * 8.0 + t * 0.3, 4);
    let veins = smoothstep(0.60, 0.78, n2) * (1.0 - gloww) * 0.4;
    let mut v = (v + veins).min(1.0);
    let mut col = mix3(col, [1.0, 0.5, 0.15], (veins * 0.8).min(1.0));
    for i in 0..14 {
        let fi = i as f32;
        let h = hash2i(i, 7);
        let px = -0.9 + h * 1.8;
        let ph = (t * (0.4 + h * 0.3) + fi * 0.5).fract();
        let py = -0.3 + ph * 1.2;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let k = glow(d, 0.014) * (1.0 - ph) * 0.7;
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [1.0, 0.85, 0.4], k.min(1.0));
        }
    }
    let crust = smoothstep(0.3, 0.5, n) * (1.0 - smoothstep(0.55, 0.62, n)) * 0.25;
    v = (v + crust * 0.3).min(1.0);
    col = mix3(col, [0.25, 0.12, 0.06], (crust * 0.5).min(1.0));
    // distant mountain silhouette
    let mountain = if y > 0.25 { 0.1 + 0.08 * (x * 4.0).sin().abs() } else { 0.0 };
    if mountain > 0.0 {
        v = v * 0.6 + 0.05;
        col = mix3(col, [0.08, 0.04, 0.03], 0.6);
    }
    // ash
    let ash = motes(x, y, t * 0.3, 18.0, 29) * 0.15 * (0.5 - y).max(0.0);
    v = (v + ash * 0.2).min(1.0);
    col = mix3(col, [0.3, 0.25, 0.2], (ash * 0.3).min(1.0));
    (v, col)
}

pub fn thunder_run(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.04, 0.05, 0.12];
    let streaks = ((x * 30.0 - t * 6.0).sin() * 0.5 + 0.5).powf(4.0) * 0.4;
    v += streaks;
    col = mix3(col, [0.9, 0.95, 1.0], streaks.min(1.0));
    let bolt = (t * 0.7).fract();
    if bolt < 0.15 {
        let flash = (1.0 - bolt / 0.15) * 0.7;
        v += flash * 0.5;
        col = mix3(col, [1.0, 1.0, 1.0], flash.min(1.0));
    }
    // road lines
    let road = glow(y - 0.2, 0.02) * 0.3;
    v += road;
    col = mix3(col, [0.8, 0.7, 0.3], road.min(1.0));
    let lane = ((x * 8.0 - t * 4.0).sin() * 0.5 + 0.5).powf(8.0) * road * 0.5;
    v += lane;
    col = mix3(col, [1.0, 0.9, 0.5], lane.min(1.0));
    let st = star_dust(x, y, t, 22.0, 9) * (0.3 - y).max(0.0) * 3.0;
    v = (v + st * 0.3).min(1.0);
    col = mix3(col, [0.7, 0.8, 1.0], (st * 0.4).min(1.0));
    // rain spray
    let rs = motes(x, y, t * 1.8, 12.0, 31) * 0.1 * (0.5 - y).max(0.0);
    v = (v + rs * 0.2).min(1.0);
    col = mix3(col, [0.8, 0.9, 1.0], (rs * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn speed_tunnel(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt().max(1e-4);
    let ang = y.atan2(x);
    let depth = 1.0 - r.min(1.0);
    let rings = ((depth * 18.0 - t * 2.6).sin() * 0.5 + 0.5).powf(2.0);
    let spokes = (ang * 8.0 + t * 0.7).sin().abs().powf(6.0);
    let grid = rings * 0.6 + spokes * 0.4;
    let tunnel = smoothstep(0.15, 0.0, r) * 0.3;
    let mut v = (0.05 + grid * (0.3 + 0.7 * depth) + tunnel).min(1.0);
    let mut col = mix3([0.02, 0.03, 0.12], [0.0, 0.85, 1.0], (grid * 0.8).min(1.0));
    col = mix3(col, [1.0, 0.2, 0.8], (spokes * depth * 0.6).min(1.0));
    let core = glow(r, 0.12) * 0.4 * (0.7 + 0.3 * (t * 3.0).sin().abs());
    v = (v + core).min(1.0);
    col = mix3(col, [1.0, 0.4, 1.0], (core * 0.7).min(1.0));
    let streak = ((ang * 20.0 + depth * 40.0 - t * 6.0).sin() * 0.5 + 0.5).powf(8.0) * depth * 0.35;
    v = (v + streak).min(1.0);
    col = mix3(col, [0.6, 1.0, 1.0], (streak * 0.8).min(1.0));
    let dust = star_dust(x, y, t, 30.0, 5) * 0.25 * depth;
    v = (v + dust).min(1.0);
    col = mix3(col, [0.4, 0.8, 1.0], (dust * 0.4).min(1.0));
    // energy sparks
    let es = motes(x, y, t * 2.0, 14.0, 37) * 0.15 * depth;
    v = (v + es * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.6, 1.0], (es * 0.35).min(1.0));
    (v, col)
}

pub fn equalizer_wall(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.03, 0.04, 0.12];
    // stage haze
    let haze = fbm2(x * 2.4 + t * 0.04, y * 3.0, 4) * 0.5 + 0.5;
    v = (v + smoothstep(0.45, 0.82, haze) * 0.16).min(1.0);
    col = mix3(col, [0.10, 0.06, 0.20], (haze * 0.5).min(1.0));
    // overhead truss
    let truss_top = -0.47f32;
    if y > truss_top && y < truss_top + 0.055 {
        let bar = (y - truss_top) < 0.012 || (y - truss_top) > 0.043;
        let diag = ((x * 28.0 + (y - truss_top) * 45.0).sin().abs() < 0.28)
            || ((x * 28.0 - (y - truss_top) * 45.0).sin().abs() < 0.28);
        if bar || diag {
            v = 0.22 + 0.10 * (y - truss_top) * 10.0;
            col = [0.22, 0.22, 0.30];
        }
    }
    // spotlights hanging from the truss
    for i in 0..6 {
        let fi = i as f32;
        let lx = -0.75 + fi * 0.30;
        let swing = (t * (0.6 + fi * 0.13) + fi * 1.4).sin() * 0.35;
        let lr = ((x - lx).powi(2) + (y - truss_top - 0.06).powi(2)).sqrt();
        if lr < 0.030 {
            v = 0.30;
            col = [0.14, 0.14, 0.20];
            if lr < 0.014 {
                v = 0.75;
                col = hsv(fi / 6.0 + t * 0.1, 0.55, 1.0);
            }
        }
        // beam cone sweeping down from each lamp
        if y > truss_top + 0.06 {
            let spread = 0.035 + (y - truss_top - 0.06) * 0.55;
            let bcx = lx + (y - truss_top - 0.06) * swing;
            let bd = (x - bcx).abs() / spread;
            let bk = (1.0 - bd.min(1.0)).powf(1.6) * (1.0 - smoothstep(0.1, 0.55, y)) * 0.32;
            v = (v + bk * 0.8).min(1.0);
            col = mix3(col, hsv(fi / 6.0 + t * 0.1, 0.6, 1.0), (bk * 1.2).min(1.0));
        }
    }
    // speaker stacks on both sides with pulsing cones
    for side in 0..2 {
        let fs = side as f32;
        let scx = if side == 0 { -0.82 } else { 0.82 };
        let sx = (x - scx).abs();
        if sx < 0.155 && y > -0.36 && y < 0.40 {
            let cab_y = ((y + 0.36) / 0.19).floor();
            let cy = (y + 0.36) - cab_y * 0.19;
            let cab = cab_y >= 0.0 && cab_y < 4.0 && sx < 0.145 && cy > 0.012 && cy < 0.178;
            if cab {
                v = 0.08;
                col = [0.06, 0.06, 0.11];
                // speaker cone
                let cone_x = (x - scx) / 0.10;
                let cone_y = (cy - 0.095) / 0.070;
                let cd = (cone_x * cone_x + cone_y * cone_y).sqrt();
                if cd < 1.0 {
                    let bass = 0.5 + 0.5 * (t * 5.5 + fs * 1.7 + cab_y * 0.6).sin().abs();
                    let rings = (cd * 9.0 - bass * 3.0).sin().abs().powf(1.5);
                    v = 0.10 + (1.0 - cd) * (0.25 + 0.35 * bass) + rings * 0.15;
                    col = mix3([0.10, 0.09, 0.16], hsv(0.72 + 0.2 * bass, 0.65, 1.0), (1.0 - cd) * 0.8);
                    if cd < 0.28 {
                        v = 0.16 + 0.22 * bass;
                        col = [0.08, 0.07, 0.12];
                    }
                }
                // corner LEDs
                if (sx > 0.125 || cy < 0.030 || cy > 0.160) && ((x * 65.0) as i32 + cab_y as i32) % 2 == 0 {
                    v = 0.45;
                    col = hsv(0.55 + 0.3 * fs, 0.7, 1.0);
                }
            }
        }
    }
    let bars = 24;
    let bw = 2.0 / bars as f32;
    let bi = ((x + 1.0) / bw).floor() as i32;
    let _bx = (bi as f32 + 0.5) * bw - 1.0;
    let h = (hash2i(bi, 1) * 0.6 + 0.4)
        * (0.4 + 0.6 * (t * (1.5 + hash2i(bi, 2) * 2.0) + bi as f32 * 0.7).sin().abs());
    let bar_top = -0.5 + h * 0.9;
    if x.abs() < 0.60 && y > bar_top {
        let frac = (y - bar_top) / (0.5 - bar_top + 1e-4);
        let k = (1.0 - frac).max(0.0) * 0.9;
        v += k;
        col = mix3(col, hsv(bi as f32 / bars as f32, 0.9, 1.0), k.min(1.0));
        // peak cap
        if y < bar_top + 0.02 {
            v += 0.3;
            col = mix3(col, [1.0, 1.0, 1.0], 0.6);
        }
    }
    // reflection
    let refl = if x.abs() < 0.60 && y < bar_top {
        let rr = (y - (bar_top - 0.1)).abs();
        glow(rr, 0.05) * 0.2 * (1.0 - (bar_top - y).abs() * 2.0).max(0.0)
    } else {
        0.0
    };
    v += refl;
    col = mix3(col, hsv(bi as f32 / bars as f32, 0.6, 1.0), (refl * 0.5).min(1.0));
    // grid lines
    let grid = ((x * 12.0).sin().abs() * (y * 12.0).sin().abs()).powf(8.0) * 0.15;
    v += grid;
    col = mix3(col, [0.3, 0.4, 0.6], grid.min(1.0));
    // lasers cutting across the crowd
    for i in 0..2 {
        let fi = i as f32;
        let ly = -0.05
            + 0.22 * (x * 0.9 + fi * 2.2 + t * (0.9 + fi * 0.2)).sin() * (y + 0.5) * 1.8;
        let lk = glow((y - ly).abs(), 0.012) * 0.35 * smoothstep(-0.35, -0.1, y);
        v = (v + lk).min(1.0);
        col = mix3(col, hsv(0.55 + fi * 0.22, 0.8, 1.0), (lk * 0.8).min(1.0));
    }
    // crowd silhouettes along the bottom
    for i in 0..18 {
        let fi = i as f32;
        let hx = -0.98 + fi * 0.115 + 0.03 * hash2i(i, 401);
        let bounce = 0.020 * (t * (2.4 + hash2i(i, 409) * 1.8) + fi * 1.1).sin().abs();
        let hy = 0.42 + 0.03 * hash2i(i, 419) - bounce;
        let head = ((x - hx).powi(2) + ((y - hy) * 1.15).powi(2)).sqrt() < 0.028;
        let shoulders = (y - hy - 0.05).abs() < 0.06 && (x - hx).abs() < 0.050 && y > hy + 0.015;
        let arm = ((x - hx - 0.038).abs() < 0.009 && (y - hy + 0.050).abs() < 0.052)
            || ((x - hx + 0.038).abs() < 0.009 && (y - hy + 0.042).abs() < 0.046);
        if head || shoulders || arm {
            v = 0.05;
            col = [0.045, 0.035, 0.085];
            if head && (y - hy) < -0.004 && (x - hx).abs() < 0.009 {
                v = 0.13;
                col = hsv(0.72, 0.5, 0.7);
            }
        }
    }
    // bass ripples, smoke and confetti
    let br = motes(x, y, t * 0.8, 6.0, 41) * 0.12 * (-y).max(0.0);
    v = (v + br * 0.2).min(1.0);
    col = mix3(col, [0.8, 0.3, 1.0], (br * 0.3).min(1.0));
    let conf = motes(x, y, t * 1.4, 14.0, 43) * 0.18;
    v = (v + conf * 0.25).min(1.0);
    col = mix3(col, hsv((x * 0.6 + y * 0.4 + t * 0.2).fract(), 0.8, 1.0), (conf * 0.5).min(1.0));
    (v.min(1.0), col)
}
