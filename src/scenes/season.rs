//! Seasonal showpiece: a waterfall valley that slowly moves from winter to spring.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints, Out};

fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let t = ((wx * vx + wy * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
    ((px - (ax + vx * t)).powi(2) + (py - (ay + vy * t)).powi(2)).sqrt()
}

pub fn winter_spring_falls(x: f32, y: f32, t: f32) -> Out {
    // 0 = deep winter, 1 = full spring. The cycle is slow and continuous.
    let phase = 0.5 + 0.5 * (t * 0.28 + 4.2).sin();
    let spring = smoothstep(0.32, 0.68, phase);
    let winter = 1.0 - spring;

    // ---- Sky: cold night in winter, warm dawn in spring ----
    let sky = clamp01((y + 0.5) / 0.78);
    let winter_sky = mix3([0.015, 0.030, 0.090], [0.20, 0.32, 0.46], sky);
    let spring_sky = mix3([0.10, 0.26, 0.36], [0.86, 0.64, 0.48], sky);
    let mut col = mix3(winter_sky, spring_sky, spring);
    let mut v = 0.07 + 0.10 * sky;

    // Moon in winter / sun in spring.
    let ox = 0.52f32;
    let oy = -0.29f32;
    let od = ((x - ox).powi(2) + (y - oy).powi(2)).sqrt();
    let orb = smoothstep(0.075, 0.060, od);
    let orb_halo = glow(od, 0.30) * (0.18 + 0.20 * spring);
    let orb_col = mix3([0.92, 0.96, 1.0], [1.0, 0.86, 0.55], spring);
    v = (v + orb * (0.65 + 0.25 * spring) + orb_halo).min(1.0);
    col = mix3(col, orb_col, (orb * 0.95 + orb_halo * 0.5).min(1.0));

    // Winter stars and dust.
    let above = (1.0 - smoothstep(-0.05, 0.20, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 26.0, 301) * above * (0.25 + 0.75 * winter);
    let dust = star_dust(x, y, t * 0.8, 44.0, 19) * above * winter;
    v = (v + st * 0.80 + dust * 0.25).min(1.0);
    col = mix3(col, [0.88, 0.93, 1.0], (st * 0.85).min(1.0));
    col = mix3(col, [0.72, 0.80, 1.0], (dust * 0.45).min(1.0));

    // Soft clouds (slate in winter, peach in spring).
    let cloud = fbm2(x * 3.0 + t * 0.02, y * 6.5 + 1.7, 4) * 0.5 + 0.5;
    let cloud_band = smoothstep(-0.15, 0.05, y) * (1.0 - smoothstep(0.18, 0.32, y));
    let cl = smoothstep(0.52, 0.78, cloud) * cloud_band;
    let cl_col = mix3([0.60, 0.68, 0.80], [0.95, 0.78, 0.72], spring);
    v = (v + cl * (0.16 + 0.08 * spring)).min(1.0);
    col = mix3(col, cl_col, (cl * 0.55).min(1.0));

    // A few spring birds crossing the sky.
    if spring > 0.15 && y > -0.34 && y < 0.04 {
        for i in 0..3 {
            let fi = i as f32;
            let bx = (-0.4 + t * 0.035 + fi * 0.31).rem_euclid(1.6) - 0.8;
            let by = -0.25 + fi * 0.055 + 0.015 * (t * 0.6 + fi).sin();
            let dx = x - bx;
            let dy = y - by;
            if dx.abs() < 0.06 && dy.abs() < 0.035 {
                let wing = (dx.abs() * 32.0 - dy * 16.0).abs();
                let k = glow(dx.abs() * 0.9 + dy.abs() * 1.8, 0.022)
                    * (1.0 - (wing * 2.2).min(1.0))
                    * spring;
                if k > 0.05 {
                    v = (v + k * 0.40).min(1.0);
                    col = mix3(col, [0.10, 0.12, 0.16], (k * 0.7).min(1.0));
                }
            }
        }
    }

    // ---- Far mountains ----
    let m1 = 0.02
        + 0.055 * (x * 2.7 + 0.6).sin()
        + 0.030 * (x * 6.0 + 1.3).sin()
        + 0.015 * (x * 13.0).sin();
    if y > m1 {
        let depth = (y - m1).clamp(0.0, 0.30);
        let snowline = 0.028 + 0.018 * noise2(x * 9.0, 3.0);
        let cap = (1.0 - smoothstep(snowline * 0.6, snowline * 1.8, depth)) * winter;
        let base = mix3([0.12, 0.16, 0.24], [0.20, 0.34, 0.28], spring);
        let mut mc = mix3(base, [0.86, 0.91, 0.96], cap * 0.9);
        let tex = noise2(x * 26.0 + t * 0.02, y * 20.0) * 0.12;
        let mv = (0.14 + 0.12 * depth + tex).max(0.0);
        mc = mix3(mc, [0.78, 0.84, 0.90], cap * 0.5);
        v = mv;
        col = mc;
    }

    // ---- Cliff and rock face ----
    let cliff_x0 = -0.44f32;
    let cliff_x1 = 0.38f32;
    let cliff_top = -0.20 + 0.025 * (x * 5.0 + 0.4).sin() + 0.020 * noise2(x * 10.0, 5.0);
    let pool_y = 0.24f32;
    if x > cliff_x0 && x < cliff_x1 && y > cliff_top && y < pool_y {
        let n = fbm2(x * 9.0 + 1.0, y * 7.0 + 4.0, 4) * 0.5 + 0.5;
        let ledge = smoothstep(0.55, 0.72, n);
        let crack = noise2(x * 34.0, y * 9.0) * 0.5 + 0.5;
        let mut cv = (0.12 + 0.10 * (1.0 - (y - cliff_top).min(0.4)) + 0.10 * crack).min(1.0);
        let mut cc = mix3([0.10, 0.12, 0.17], [0.20, 0.22, 0.28], n);
        let snow = (1.0 - smoothstep(0.0, 0.035, y - cliff_top)) * winter
            + ledge * 0.25 * winter;
        cc = mix3(cc, [0.86, 0.91, 0.96], (snow * 0.85).min(1.0));
        cv = (cv + snow * 0.35).min(1.0);
        let moss = ledge * spring * (0.5 + 0.5 * noise2(x * 28.0, y * 28.0));
        cc = mix3(cc, [0.16, 0.32, 0.16], (moss * 0.75).min(1.0));
        cv = (cv + moss * 0.15).min(1.0);
        if (y - cliff_top).abs() < 0.012 {
            cv = (cv + 0.15).min(1.0);
            cc = mix3(cc, [0.70, 0.78, 0.82], 0.3);
        }
        v = cv;
        col = cc;
    }

    // ---- Waterfall: layered vertical streaks, foam and mist ----
    let wf_cx = -0.04f32 + 0.012 * (t * 0.4).sin();
    let wf_top = cliff_top + 0.01;
    let wf_depth = (y - wf_top) / (pool_y - wf_top);
    if wf_depth > -0.02 && wf_depth < 1.04 {
        let d = wf_depth.clamp(0.0, 1.0);
        let half_w = 0.070 + 0.045 * d;
        let dx = (x - wf_cx).abs();
        let edge_wobble = 0.010 * (y * 30.0 + t * 2.0).sin();
        if dx < half_w + edge_wobble {
            let col_id = ((x + 1.0) / 2.0 * 120.0).floor() as i32;
            let h0 = hash2i(col_id, 311);
            let h1 = hash2i(col_id + 7, 317);
            let fall1 = fract(y * 14.0 - t * (2.2 + 1.4 * h0) + h0 * 5.0);
            let fall2 = fract(y * 26.0 - t * (3.4 + 1.8 * h1) + h1 * 3.0);
            let streak = (1.0 - (fall1 * 2.2).min(1.0)).max(0.0).powf(2.0)
                + (1.0 - (fall2 * 2.8).min(1.0)).max(0.0).powf(3.0) * 0.6;
            let edge = 1.0 - smoothstep(half_w * 0.72, half_w, dx);
            let core = glow(dx, half_w * 1.1) * 0.35;
            let wv = (0.28
                + 0.42 * (h0 * 0.5 + 0.5)
                + streak * 0.55 * (0.55 + 0.45 * h0)
                + core)
                * (0.55 + 0.45 * edge);
            let water_col = mix3(
                [0.62, 0.84, 1.0],
                [0.38, 0.88, 0.80],
                spring,
            );
            let wc = mix3(
                water_col,
                [0.96, 0.99, 1.0],
                (streak * 0.55 + core * 0.6).min(1.0),
            );
            let lip = 1.0 - smoothstep(0.0, 0.025, y - wf_top);
            let out_v = (wv + lip * 0.25).min(1.0);
            let out_c = mix3(wc, [0.92, 0.96, 1.0], lip * 0.4);
            let edge_blend = smoothstep(half_w, half_w * 0.82, dx);
            v = v * (1.0 - edge_blend) + out_v * edge_blend;
            col = mix3(col, out_c, edge_blend);
        }
    }

    // Base foam, spray and rising mist.
    let base_y = pool_y - 0.005;
    let bdx = x - wf_cx;
    let bdy = y - base_y;
    let br = (bdx * bdx + bdy * bdy * 2.0).sqrt();
    if br < 0.34 {
        let sp = noise2(x * 40.0, y * 30.0 + t * 6.0);
        let foam = glow(br, 0.16) * (0.40 + 0.60 * sp);
        let mist = glow(br, 0.30)
            * smoothstep(pool_y, pool_y - 0.18, y)
            * (0.25 + 0.35 * noise2(x * 12.0 + t * 0.4, y * 10.0 - t * 0.8));
        let k = (foam * 0.65 + mist * 0.40).min(1.0);
        if k > 0.01 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.95, 0.99, 1.0], (k * 0.80).min(1.0));
        }
    }

    // ---- Pool, banks, ice, lily pads and flowers ----
    let water_y = pool_y + 0.008 * (x * 5.0 + t * 0.1).sin();
    let bank = 0.38 + 0.10 * smoothstep(pool_y, 0.5, y);
    if y > water_y && x.abs() < bank {
        let wy = y - water_y;
        let wob = (wy * 32.0 - t * 2.2 + (x * 9.0 + t * 0.8).sin() * 0.8).sin();
        let ripple = wob.max(0.0).powf(3.0);
        let column = glow((x - wf_cx).abs() * (1.0 + wy * 1.8), 0.12 + wy * 0.30);
        let refl = column * (0.55 + 0.45 * (wob * 3.0 + t * 2.4).sin());
        let glints = water_glints(x, wy, t, wf_cx, 0.20, 7) * (1.0 - wy * 1.2).max(0.0);
        let water_base = mix3([0.04, 0.10, 0.18], [0.06, 0.22, 0.22], spring);
        let mut wv = (0.08
            + wy * 0.10
            + ripple * (0.18 + 0.08 * spring)
            + refl * 0.85
            + glints * 0.50)
            .min(1.0);
        let mut wc = mix3(water_base, [0.55, 0.82, 0.92], (refl + glints).min(1.0) * 0.8);
        wc = mix3(wc, [0.85, 0.96, 1.0], ripple * 0.35);
        let ice = winter
            * smoothstep(bank - 0.10, bank, x.abs())
            * smoothstep(0.0, 0.05, wy);
        wc = mix3(wc, [0.82, 0.90, 0.96], (ice * 0.80).min(1.0));
        wv = (wv + ice * 0.25).min(1.0);
        if spring > 0.25 && wy > 0.04 {
            let pads = [
                (-0.26f32, 0.34f32),
                (-0.18f32, 0.40f32),
                (0.24f32, 0.32f32),
                (0.30f32, 0.39f32),
                (0.12f32, 0.44f32),
                (-0.34f32, 0.45f32),
            ];
            for (i, &(lx, ly)) in pads.iter().enumerate() {
                let r = ((x - lx).powi(2) + ((y - ly) * 1.6).powi(2)).sqrt();
                if r < 0.030 + 0.004 * (t * 0.4 + i as f32).sin() {
                    wv = 0.22 + 0.10 * (x * 70.0).sin().abs();
                    wc = mix3([0.10, 0.30, 0.16], [0.24, 0.52, 0.22], r / 0.034);
                    wc = mix3(wc, [1.0, 0.90, 0.95], spring * 0.55);
                    if i % 2 == 0 {
                        let fr = ((x - lx).powi(2) + ((y - ly + 0.015) * 1.6).powi(2)).sqrt();
                        if fr < 0.010 {
                            wc = [1.0, 0.88, 0.94];
                            wv = 0.75;
                        }
                    }
                }
            }
        }
        v = wv;
        col = wc;
    } else if y > pool_y {
        let bank_t = clamp01((y - pool_y) / (0.5 - pool_y));
        let n = fbm2(x * 8.0 + t * 0.03, y * 10.0, 4) * 0.5 + 0.5;
        let tex = noise2(x * 55.0, y * 35.0 + t * 0.5);
        let mut bv = (0.12 + 0.14 * n + 0.10 * bank_t + 0.05 * tex).min(1.0);
        let mut bc = mix3([0.72, 0.78, 0.86], [0.16, 0.32, 0.16], spring);
        bc = mix3(
            bc,
            mix3([0.86, 0.92, 0.97], [0.10, 0.24, 0.12], spring),
            n * 0.5,
        );
        if spring > 0.45 {
            let fl = hash2i((x * 240.0) as i32, (y * 240.0) as i32);
            if fl > 0.982 {
                bc = mix3(
                    [1.0, 0.55, 0.72],
                    [1.0, 0.92, 0.50],
                    hash2i((x * 90.0) as i32, 7),
                );
                bv = 0.85;
            }
        }
        v = bv;
        col = bc;
    }

    // ---- Two framing trees: cherry blossoms in spring, snowy branches in winter ----
    let trees = [(-0.64f32, 0.34f32, 1.00f32), (0.66f32, 0.31f32, 0.88f32)];
    for (ti, &(tx, ty, sc)) in trees.iter().enumerate() {
        let mut wood = seg_dist(x, y, tx, ty, tx + 0.01, ty - 0.36 * sc);
        let mut wood_k = glow(wood.min(1.0), 0.022 * sc);
        for bi in 0..6 {
            let bf = bi as f32;
            let ang = -1.15 + bf * 0.42;
            let by0 = ty - (0.17 + bf * 0.028) * sc;
            let len = (0.13 + 0.05 * hash2i(bi, ti as i32 + 11)) * sc;
            let bx1 = tx + ang.cos() * len;
            let by1 = by0 + ang.sin() * len * 0.85;
            wood = seg_dist(x, y, tx, by0, bx1, by1);
            wood_k = wood_k.max(glow(wood, 0.011 * sc));
            if wood_k > 0.0 {
                let k = wood_k.min(1.0);
                let trunk_col = mix3([0.10, 0.08, 0.08], [0.18, 0.12, 0.09], spring);
                v = v * (1.0 - k * 0.85) + 0.12 * k;
                col = mix3(col, trunk_col, (k * 0.9).min(1.0));
            }
        }
        let k = wood_k.min(1.0);
        if k > 0.0 {
            let trunk_col = mix3([0.10, 0.08, 0.08], [0.18, 0.12, 0.09], spring);
            v = v * (1.0 - k * 0.85) + 0.12 * k;
            col = mix3(col, trunk_col, (k * 0.9).min(1.0));
            let snow_branch = glow(wood, 0.035 * sc) * winter * 0.40;
            if snow_branch > 0.0 {
                v = (v + snow_branch * 0.4).min(1.0);
                col = mix3(col, [0.86, 0.92, 0.97], (snow_branch * 0.6).min(1.0));
            }
        }
        let ccx = tx + 0.02;
        let ccy = ty - 0.32 * sc;
        let dx = (x - ccx) / (0.15 * sc);
        let dy = (y - ccy) / (0.14 * sc);
        let can_r = (dx * dx + dy * dy).sqrt();
        if can_r < 1.25 {
            let blob = fbm2(
                x * 13.0 + ti as f32 * 4.0 + t * 0.02,
                y * 13.0 + t * 0.03,
                4,
            ) * 0.5
                + 0.5;
            if spring > 0.20 {
                let dense = (1.0 - smoothstep(0.55, 1.05, can_r))
                    * smoothstep(0.35, 0.62, blob)
                    * spring;
                if dense > 0.03 {
                    let blossom = mix3(
                        [0.96, 0.58, 0.72],
                        [1.0, 0.88, 0.92],
                        hash2i((x * 120.0) as i32, ti as i32),
                    );
                    v = v * (1.0 - dense * 0.80) + (0.50 + 0.28 * blob) * dense;
                    col = mix3(col, blossom, (dense * 0.9).min(1.0));
                }
            }
            let snow_canopy = (1.0 - smoothstep(0.45, 1.02, can_r))
                * smoothstep(0.52, 0.74, blob)
                * (winter + 0.15 * spring);
            if snow_canopy > 0.03 {
                v = v * (1.0 - snow_canopy * 0.55) + 0.52 * snow_canopy;
                col = mix3(col, [0.88, 0.93, 0.98], (snow_canopy * 0.75).min(1.0));
            }
        }
    }

    // ---- Small cabin on the cliff top ----
    let cab_x0 = 0.18f32;
    let cab_w = 0.12f32;
    let cab_top = -0.255f32;
    let cab_base = -0.195f32;
    if x > cab_x0 - 0.01 && x < cab_x0 + cab_w + 0.01 && y > cab_top - 0.045 && y < cab_base {
        let cxh = cab_x0 + cab_w * 0.5;
        if y < cab_top {
            let q = (cab_top - y) / 0.045;
            if (x - cxh).abs() < cab_w * 0.5 * (1.0 - q) {
                v = 0.20 + 0.08 * winter;
                col = mix3([0.16, 0.11, 0.09], [0.86, 0.92, 0.97], winter * 0.72);
            }
        } else {
            v = 0.16;
            col = mix3([0.15, 0.10, 0.08], [0.20, 0.14, 0.10], spring);
            let win = (x - (cxh - 0.020)).abs() < 0.012 && (y - (cab_top + 0.028)).abs() < 0.014;
            let win2 = (x - (cxh + 0.020)).abs() < 0.012 && (y - (cab_top + 0.028)).abs() < 0.014;
            if win || win2 {
                v = 0.72 + 0.12 * (t * 2.0 + x * 10.0).sin().abs();
                col = [1.0, 0.78, 0.38];
            }
        }
        // chimney and smoke
        let chim = (x - (cab_x0 + cab_w * 0.78)).abs() < 0.006 && y < cab_top && y > cab_top - 0.075;
        if chim {
            v = 0.32;
            col = [0.28, 0.22, 0.20];
        }
        let smoke = glow(((x - (cab_x0 + cab_w * 0.78)) * 9.0).powi(2) + (y + cab_top + 0.10).powi(2), 0.06)
            * smoothstep(0.3, 0.7, fbm2(x * 9.0 + t * 0.2, y * 9.0 - t * 0.5, 3) * 0.5 + 0.5);
        if smoke > 0.02 {
            v = (v + smoke * 0.25).min(1.0);
            col = mix3(col, [0.78, 0.80, 0.86], (smoke * 0.5).min(1.0));
        }
    }

    // ---- Seasonal particles and foreground life ----
    let snow_fall = motes(x, y, t * 0.35, 24.0, 331) * winter;
    let snow_fine = star_dust(x, y, t * 0.5, 48.0, 337) * winter * 0.40;
    if snow_fall + snow_fine > 0.01 {
        let k = (snow_fall * 0.45 + snow_fine * 0.25).min(1.0);
        v = (v + k).min(1.0);
        col = mix3(col, [0.95, 0.98, 1.0], (k * 0.8).min(1.0));
    }
    let petals = motes(x, y, t * 0.55, 18.0, 347)
        * spring
        * (0.35 + 0.65 * smoothstep(-0.05, 0.28, y));
    if petals > 0.01 {
        let k = (petals * 0.50).min(1.0);
        v = (v + k).min(1.0);
        col = mix3(col, [1.0, 0.72, 0.84], (k * 0.8).min(1.0));
    }
    // Fireflies in spring over the banks.
    let ff = motes(x, y, t * 0.7, 12.0, 353)
        * spring
        * smoothstep(0.20, 0.28, y)
        * (1.0 - smoothstep(0.42, 0.50, y));
    if ff > 0.01 {
        let k = (ff * 0.30).min(1.0);
        v = (v + k).min(1.0);
        col = mix3(col, [0.85, 1.0, 0.55], (k * 0.8).min(1.0));
    }

    (v.min(1.0), col)
}
