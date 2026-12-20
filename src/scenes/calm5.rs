//! Calm scenes, part 5.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints};

pub fn crystal_cave(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich crystal cavern: deep cavern backdrop, stalactites/stalagmites,
    // glowing crystals, underground river, light shafts, motes and bats.
    // ---- Layer 1: deep cavern backdrop ----
    let st = stars(x, y, t * 0.3, 12.0, 44) * 0.25 * (0.4 - y).max(0.0) * 2.0;
    let dust = star_dust(x, y, t, 24.0, 5) * 0.3;
    let mut v = 0.03 + st * 0.4 + dust * 0.25;
    let mut col = [0.02, 0.03, 0.10];
    col = mix3(col, [0.5, 0.7, 1.0], (st * 0.5).min(1.0));
    col = mix3(col, [0.4, 0.6, 1.0], (dust * 0.4).min(1.0));

    // light shafts from above (crevices)
    let shaft = (x * 0.5 + y * 0.2).sin().abs().powf(6.0)
        * smoothstep(0.5, -0.5, y)
        * 0.18
        * (0.7 + 0.3 * (t * 0.3).sin());
    v = (v + shaft).min(1.0);
    col = mix3(col, [0.55, 0.75, 1.0], (shaft * 1.4).min(1.0));

    // ---- Layer 2: crystal formations (stalactites top, stalagmites bottom) ----
    let shimmer = 0.5 + 0.5 * (t * 0.8 + x * 6.0).sin();
    let n = 11.0f32;
    let sx = (x + 1.0) / 2.0 * n;
    let ix = sx.floor() as i32;
    for dc in -1..=1 {
        let c = ix + dc;
        let h = hash2i(c, 5);
        let cx = (c as f32 + 0.5) / n * 2.0 - 1.0 + 0.05 * (hash2i(c, 8) - 0.5);
        let w_top = 0.040 + 0.030 * h;
        let len_top = 0.12 + 0.28 * h;
        let dx = (x - cx).abs();
        if dx < w_top {
            let top_tip = -0.5 + len_top * (1.0 - dx / w_top) * (0.75 + 0.25 * (t * 0.3 + c as f32).sin());
            if y < top_tip {
                v = (v * 0.6 + 0.12 + shimmer * 0.18).min(1.0);
                col = mix3(col, [0.18, 0.30, 0.55], 0.5);
                col = mix3(col, [0.55, 0.85, 1.0], (dx / w_top * 0.6 + shimmer * 0.3).min(1.0));
            }
            let h2 = hash2i(c, 19);
            let bot_tip = 0.5 - (0.10 + 0.24 * h2) * (1.0 - dx / w_top);
            if y > bot_tip {
                v = (v * 0.6 + 0.14 + shimmer * 0.18).min(1.0);
                col = mix3(col, [0.22, 0.26, 0.50], 0.5);
                col = mix3(col, [0.62, 0.85, 1.0], (dx / w_top * 0.6 + shimmer * 0.3).min(1.0));
            }
        }
        // crystal tips glow
        let gy = -0.5 + len_top + 0.02;
        let tip = glow(((x - cx).powi(2) + (y - gy).powi(2)).sqrt(), 0.055) * 0.5 * (0.5 + 0.5 * shimmer);
        if tip > 0.0 {
            v = (v + tip).min(1.0);
            col = mix3(col, [0.7, 0.95, 1.0], tip.min(1.0));
        }
        let gy2 = 0.5 - (0.10 + 0.24 * hash2i(c, 19)) + 0.02;
        let tip2 = glow(((x - cx).powi(2) + (y - gy2).powi(2)).sqrt(), 0.05) * 0.45 * (0.5 + 0.5 * shimmer);
        if tip2 > 0.0 {
            v = (v + tip2).min(1.0);
            col = mix3(col, [0.6, 0.9, 1.0], tip2.min(1.0));
        }
        // inner crystal glow veins
        let vein = glow(((x - cx).powi(2) + (y - 0.0).powi(2)).sqrt(), 0.018) * (0.3 + 0.7 * (t * 1.5 + c as f32).sin().abs()) * 0.4;
        if vein > 0.0 {
            v = (v + vein).min(1.0);
            col = mix3(col, [0.8, 0.95, 1.0], vein.min(1.0));
        }
    }

    // ---- Layer 3: underground river + reflections + foreground ----
    if y > 0.28 {
        let wy = y - 0.28;
        let wob = (wy * 32.0 - t * 1.6 + (x * 7.0 + t * 0.4).sin() * 0.7).sin();
        let crest = wob.max(0.0).powf(3.0);
        let refl = (0.5 + 0.5 * (x * 24.0 + t * 1.2).sin()) * 0.25 * (1.0 - wy * 2.0).max(0.0);
        let shimmer2 = (wy * 60.0 - t * 2.0).sin().abs().powf(4.0) * 0.18;
        let glints = water_glints(x, wy, t, 0.0, 0.6, 23) * (1.0 - wy * 1.4).max(0.0) * 0.5;
        let lv = (0.08 + refl + shimmer2 + crest * 0.2 + glints).min(1.0);
        let lc = mix3([0.06, 0.10, 0.22], [0.45, 0.65, 0.95], (refl + shimmer2 + glints).min(1.0));
        v = lv;
        col = lc;
        // mist rising from river
        let mist = glow(wy, 0.15) * 0.2 * (fbm2(x * 5.0 + t * 0.2, wy * 8.0, 3) * 0.5 + 0.5);
        v = (v + mist).min(1.0);
        col = mix3(col, [0.7, 0.85, 1.0], (mist * 0.5).min(1.0));
    }

    // glowing dust motes throughout cavern
    let m = motes(x, y, t * 0.6, 18.0, 9) * 0.4;
    v = (v + m * 0.3).min(1.0);
    col = mix3(col, [0.7, 0.85, 1.0], (m * 0.35).min(1.0));

    // bats in upper region
    let bt = star_dust(x, y, t * 0.8, 5.0, 111) * 0.12 * (0.3 - y).max(0.0) * 2.0;
    v = (v + bt * 0.2).min(1.0);
    col = mix3(col, [0.12, 0.12, 0.18], (bt * 0.4).min(1.0));

    (v.min(1.0), col)
}

pub fn midnight_city(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 16.0, 81);
    let dust = star_dust(x, y, t, 28.0, 5) * 0.4;
    let mut v = 0.06 + st * 0.6 + dust * 0.3;
    let mut col = mix3([0.03, 0.05, 0.14], [0.75, 0.85, 1.0], st.min(1.0));
    col = mix3(col, [0.6, 0.7, 1.0], (dust * 0.4).min(1.0));
    let md = ((x + 0.55).powi(2) + (y + 0.34).powi(2)).sqrt();
    let moon = smoothstep(0.07, 0.06, md) + glow(md, 0.3) * 0.3;
    let moon_halo = glow(md, 0.55) * 0.2;
    v += moon + moon_halo;
    col = mix3(col, [0.95, 0.97, 1.0], moon.min(1.0));
    col = mix3(col, [0.6, 0.7, 0.9], (moon_halo * 0.6).min(1.0));
    // far skyline silhouette behind
    let far = if y > -0.05 && y < 0.05 {
        let h = fbm2(x * 4.0 + 3.0, 0.0, 2) * 0.5 + 0.5;
        if y > 0.02 - h * 0.12 {
            0.12
        } else {
            0.0
        }
    } else {
        0.0
    };
    if far > 0.0 {
        v = v * 0.7 + far;
        col = mix3(col, [0.06, 0.08, 0.18], 0.6);
    }
    for i in 0..12 {
        let fi = i as f32;
        let bx = -0.92 + fi * 0.17;
        let bw = 0.12 + 0.10 * hash2i(i, 3);
        let bh = 0.20 + 0.34 * hash2i(i, 4);
        if x > bx && x < bx + bw {
            let top = 0.5 - bh;
            if y > top {
                v = 0.10;
                col = mix3([0.05, 0.07, 0.14], [0.09, 0.12, 0.22], hash2i(i, 5));
                let wx = (x - bx) / bw * 6.0;
                let wy = (y - top) * 42.0;
                let fx = wx - wx.floor();
                let fy = wy - wy.floor();
                let wix = wx.floor() as i32 + i as i32 * 31;
                let wiy = wy.floor() as i32 + 7;
                let lit = hash2i(wix, wiy);
                let flick = hash3i(wix, wiy, (t * 0.5) as i32);
                if fx > 0.22 && fx < 0.78 && fy > 0.25 && fy < 0.72 && lit > 0.42 && flick > 0.08 {
                    v = 0.55 + 0.35 * hash2i(wx.floor() as i32, i as i32);
                    let warm = hash2i(wy.floor() as i32, i as i32 + 9);
                    col = mix3([1.0, 0.78, 0.40], [0.55, 0.85, 1.0], warm);
                }
                // antenna beacon on tall buildings
                if bh > 0.45 && (x - (bx + bw * 0.5)).abs() < 0.008 && y < top + 0.04 {
                    let blink = ((t * (1.5 + hash2i(i, 9)) + i as f32).sin() * 0.5 + 0.5).powf(6.0);
                    v = (v + blink * 0.8).min(1.0);
                    col = mix3(col, [1.0, 0.2, 0.2], blink.min(1.0));
                }
            }
        }
    }
    // searchlight beams sweeping the sky
    for i in 0..3 {
        let fi = i as f32;
        let ang = t * (0.15 + fi * 0.07) + fi * 1.2;
        let beam_x = ang.sin() * 0.6;
        let d = (x - beam_x).abs() + (y + 0.3).abs() * 0.4;
        let k = glow(d, 0.18) * 0.25 * (0.5 + 0.5 * (t * 0.8 + fi).sin().abs()) * smoothstep(0.2, -0.4, y);
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.9, 0.95, 1.0], k.min(1.0));
        }
    }
    // streetlights
    let sl = glow(x - 0.3, 0.15) * 0.12 * smoothstep(0.0, 0.4, y);
    v = (v + sl).min(1.0);
    col = mix3(col, [1.0, 0.85, 0.5], (sl * 0.6).min(1.0));
    // light fog
    let fog = smoothstep(0.0, 0.4, y) * fbm2(x * 3.0 + t * 0.05, y * 6.0, 3) * 0.5 + 0.5;
    let fog = fog * 0.12 * smoothstep(-0.2, 0.4, y);
    v = (v + fog * 0.3).min(1.0);
    col = mix3(col, [0.5, 0.6, 0.8], (fog * 0.4).min(1.0));
    // rain drizzle
    let rd = motes(x, y, t * 1.5, 24.0, 123) * smoothstep(-0.5, 0.2, y) * 0.15;
    v = (v + rd * 0.2).min(1.0);
    col = mix3(col, [0.7, 0.8, 1.0], (rd * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn campfire_glow(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 22.0, 91) * 0.6 * (1.0 - smoothstep(-0.15, 0.2, y));
    let dust = star_dust(x, y, t, 30.0, 7) * 0.3 * (1.0 - smoothstep(-0.15, 0.2, y));
    let mut v = 0.05 + st + dust;
    let mut col = mix3([0.03, 0.04, 0.10], [0.7, 0.8, 1.0], st.min(1.0));
    col = mix3(col, [0.6, 0.7, 1.0], (dust * 0.5).min(1.0));
    // moon light source
    let md = ((x + 0.6).powi(2) + (y + 0.32).powi(2)).sqrt();
    let moon = glow(md, 0.10) * 0.4;
    let moon_halo = glow(md, 0.28) * 0.15;
    v = (v + moon + moon_halo).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (moon * 1.1).min(1.0));
    let ground = 0.30f32;
    if y > ground {
        v = 0.05;
        col = [0.05, 0.03, 0.03];
    }
    // stone ring around fire
    let stone_r = ((x).powi(2) + (y - 0.32).powi(2)).sqrt();
    if stone_r > 0.26 && stone_r < 0.34 && y > 0.28 {
        let stone = 0.25 + 0.15 * noise2(x * 30.0, y * 30.0);
        v = (v * 0.4 + stone).min(1.0);
        col = mix3(col, [0.35, 0.30, 0.25], stone.min(1.0));
    }
    if (y - 0.315).abs() < 0.02 && x.abs() < 0.26 {
        v = 0.20 + 0.08 * (x * 50.0).sin().abs();
        col = [0.36, 0.20, 0.09];
    }
    let fy = (0.3 - y) / 0.62;
    if fy > 0.0 && fy < 1.0 {
        let width = 0.20 * (1.0 - fy).powf(0.8) + 0.015;
        let n = fbm2(x * 7.0 + 2.0, y * 6.0 - t * 2.6, 4) * 0.5 + 0.5;
        let n2 = noise2(x * 16.0, y * 16.0 - t * 4.0);
        let shape = (1.0 - (x / width).abs().powf(1.6)).max(0.0);
        let k = (shape * (n * 1.25 + n2 * 0.25) * (1.0 - fy * 0.55)).clamp(0.0, 1.2);
        if k > 0.02 {
            v = (0.10 + k * 0.95).min(1.0);
            col = mix3([1.0, 0.25, 0.05], [1.0, 0.92, 0.55], clamp01(k * 1.3 - fy * 0.3));
        }
    }
    for i in 0..18 {
        let fi = i as f32;
        let h = hash2i(i, 33);
        let ph = (t * (0.35 + h * 0.5) + fi * 0.41).fract();
        let ex = (h - 0.5) * 0.24 + 0.10 * (t * 1.6 + fi * 2.2).sin() * ph;
        let ey = 0.28 - ph * (0.5 + h * 0.4);
        let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
        let k = glow(d, 0.022) * (1.0 - ph) * 1.2;
        if k > 0.0 {
            v += k;
            col = mix3(col, [1.0, 0.65, 0.25], k.min(1.0));
        }
    }
    // heat shimmer on ground
    let shimmer_g = smoothstep(ground, ground + 0.15, y)
        * (x * 30.0 + t * 4.0).sin().abs()
        * 0.08
        * (1.0 - (y - ground) * 4.0).max(0.0);
    v += shimmer_g;
    col = mix3(col, [0.6, 0.4, 0.2], (shimmer_g * 0.6).min(1.0));
    // background trees silhouette
    let trees = if y > 0.05 && (x * 7.0).sin().abs() > 0.75 {
        0.2
    } else {
        0.0
    };
    if trees > 0.0 {
        v = v * 0.5 + 0.03;
        col = mix3(col, [0.04, 0.06, 0.04], 0.5);
    }
    // owl eyes
    let oe = star_dust(x, y, t * 0.3, 2.0, 113) * 0.08 * (0.4 - y).max(0.0);
    v = (v + oe * 0.3).min(1.0);
    col = mix3(col, [1.0, 0.8, 0.2], (oe * 0.5).min(1.0));
    // foreground fireflies
    let ff = motes(x, y, t * 0.6, 12.0, 149) * (0.4 - y).max(0.0) * 0.3;
    v = (v + ff * 0.2).min(1.0);
    col = mix3(col, [0.9, 1.0, 0.5], (ff * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn clockwork(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich clockwork orrery: deep space backdrop, layered gear field with a
    // central lamp, orbiting planets, steam motes and foreground sparks.
    // ---- Layer 1: deep space backdrop with nebula ----
    let st = stars(x, y, t, 26.0, 81) * (0.5 - y).max(0.0) * 2.0;
    let dust = star_dust(x, y, t * 0.6, 40.0, 13) * 0.45;
    let neb = fbm2(x * 1.4 + t * 0.015, y * 1.4 + 5.0, 4) * 0.5 + 0.5;
    let neb_glow = smoothstep(0.5, 0.8, neb) * 0.16;
    let mut v = 0.04 + st * 0.7 + dust * 0.35 + neb_glow;
    let mut col = mix3([0.04, 0.04, 0.10], [0.78, 0.85, 1.0], (st * 0.8).min(1.0));
    col = mix3(col, [0.30, 0.45, 0.85], (dust * 0.5).min(1.0));
    col = mix3(col, [0.35, 0.20, 0.60], (neb_glow * 1.5).min(1.0));

    // ---- Layer 2: gear field (midground) ----
    let gears = [
        (-0.42f32, -0.04f32, 0.26f32, 0.35f32, 12.0f32),
        (0.10f32, 0.10f32, 0.20f32, -0.55f32, 10.0f32),
        (0.48f32, -0.16f32, 0.17f32, 0.7f32, 9.0f32),
        (-0.05f32, -0.26f32, 0.13f32, -0.9f32, 8.0f32),
        (0.72f32, 0.18f32, 0.14f32, -0.4f32, 7.0f32),
        (-0.70f32, 0.20f32, 0.12f32, 0.6f32, 6.0f32),
    ];
    for (gx, gy, gr, spd, teeth) in gears {
        let dx = x - gx;
        let dy = y - gy;
        let r = (dx * dx + dy * dy).sqrt();
        let ang = dy.atan2(dx);
        let tooth = 0.035 * ((ang * teeth + t * spd * 0.9).sin() * 0.5 + 0.5);
        let outer = gr + tooth;
        if r < outer && r > gr * 0.20 {
            let brass = 0.5 + 0.5 * ((r * 85.0).sin() * 0.5 + 0.5);
            let rim = smoothstep(gr * 0.72, gr * 0.80, r);
            let spoke = if (ang * 4.0 + t * spd * 0.9).sin().abs() > 0.75 {
                1.0
            } else {
                0.0
            };
            let hole = if r < gr * 0.78 && r > gr * 0.34 && spoke < 0.5 {
                0.10
            } else {
                rim
            };
            let k = 0.22 + 0.45 * hole * (0.55 + 0.45 * brass);
            v = (v * 0.35 + 0.10 + k).min(1.0);
            col = mix3(col, [0.32, 0.22, 0.08], (1.0 - k).min(1.0) * 0.4);
            col = mix3(col, [0.98, 0.78, 0.38], (k * 1.1).min(1.0));
            if (ang * 12.0).sin().abs() > 0.95 && r > gr * 0.78 {
                v = (v + 0.15).min(1.0);
                col = mix3(col, [1.0, 0.9, 0.6], 0.5);
            }
        }
        let hub = glow(r, gr * 0.16) * 0.6;
        if hub > 0.0 {
            v = (v + hub).min(1.0);
            col = mix3(col, [1.0, 0.9, 0.6], hub.min(1.0));
        }
        let inner_ring = glow((r - gr * 0.55).abs(), 0.012) * 0.4;
        if inner_ring > 0.0 {
            v = (v + inner_ring).min(1.0);
            col = mix3(col, [0.85, 0.65, 0.3], inner_ring.min(1.0));
        }
    }

    // ---- Layer 3: central lamp (light source) + orbiting planets ----
    let lamp_r = ((x).powi(2) + (y + 0.05).powi(2)).sqrt();
    let lamp = glow(lamp_r, 0.10) * (0.9 + 0.1 * (t * 2.0).sin().abs()) * 1.2;
    let lamp_halo = glow(lamp_r, 0.34) * 0.5;
    v = (v + lamp + lamp_halo).min(1.0);
    col = mix3(col, [1.0, 0.92, 0.62], (lamp * 0.9).min(1.0));
    col = mix3(col, [0.95, 0.80, 0.5], (lamp_halo * 0.6).min(1.0));

    // orbiting planets
    for i in 0..4 {
        let fi = i as f32;
        let rad = 0.42 + fi * 0.11;
        let spd = 0.35 - fi * 0.06;
        let ang = t * spd + fi * 1.7;
        let px = ang.cos() * rad;
        let py = ang.sin() * rad * 0.55;
        let pr = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let planet = glow(pr, 0.022 + 0.012 * fi) * (0.7 + 0.3 * fi);
        let ring = glow((pr - (0.05 + 0.02 * fi)).abs(), 0.006) * 0.4;
        v = (v + planet * 0.9 + ring).min(1.0);
        let pc = hsv(0.10 + fi * 0.18, 0.6, 1.0);
        col = mix3(col, pc, (planet * 1.0).min(1.0));
        col = mix3(col, [0.95, 0.85, 0.6], (ring * 0.6).min(1.0));
    }

    // ---- Foreground particles: motes + sparks ----
    let mot = motes(x, y, t * 0.5, 12.0, 7) * 0.4;
    v = (v + mot * 0.25).min(1.0);
    col = mix3(col, [0.95, 0.85, 0.55], (mot * 0.3).min(1.0));

    let sp = star_dust(x, y, t * 1.2, 12.0, 117) * 0.12;
    v = (v + sp * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.6], (sp * 0.4).min(1.0));

    // steam wisps
    let steam = fbm2(x * 6.0 + t * 0.3, y * 8.0 - t * 0.6, 3) * 0.5 + 0.5;
    let sm = smoothstep(0.6, 0.85, steam) * smoothstep(0.4, 0.0, y.abs()) * 0.12;
    v = (v + sm).min(1.0);
    col = mix3(col, [0.75, 0.78, 0.85], (sm * 0.6).min(1.0));

    (v.min(1.0), col)
}

pub fn koi_pond(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.07;
    let mut col = [0.03, 0.09, 0.12];
    // sun light source
    let sun = glow(((x - 0.4).powi(2) + (y + 0.35).powi(2)).sqrt(), 0.4) * 0.25 * (0.7 + 0.3 * (t * 0.3).sin());
    let sun_halo = glow(((x - 0.4).powi(2) + (y + 0.35).powi(2)).sqrt(), 0.7) * 0.12;
    v = (v + sun + sun_halo).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.7], (sun * 1.1).min(1.0));
    col = mix3(col, [0.9, 0.85, 0.6], (sun_halo * 0.5).min(1.0));
    let caust = (fbm2(x * 4.0 + t * 0.10, y * 4.0 - t * 0.08, 4) * 0.5 + 0.5).powf(3.0);
    v += caust * 0.20;
    col = mix3(col, [0.20, 0.55, 0.55], (caust * 0.6).min(1.0));
    // water glints
    let gl = water_glints(x, y, t, 0.0, 0.8, 23) * 0.35;
    v = (v + gl).min(1.0);
    col = mix3(col, [0.6, 0.9, 0.85], (gl * 0.5).min(1.0));
    // lily pads with flowers
    let pads = [
        (-0.62f32, -0.30f32),
        (0.58f32, 0.28f32),
        (-0.20f32, 0.36f32),
        (0.30f32, -0.36f32),
        (0.05f32, 0.05f32),
        (-0.40f32, 0.15f32),
    ];
    for (i, (lx, ly)) in pads.iter().enumerate() {
        let fi = i as f32;
        let r = (((x - lx) * 1.0).powi(2) + ((y - ly) * 1.5).powi(2)).sqrt();
        if r < 0.075 + 0.01 * (t * 0.3 + fi).sin() {
            let notch = ((y - ly).atan2(x - lx) - 0.5 + t * 0.05).sin() > 0.93 && r > 0.02;
            if !notch {
                v = 0.16 + 0.25 * (0.5 + 0.5 * (x * 60.0 + fi).sin());
                col = mix3([0.10, 0.30, 0.14], [0.30, 0.58, 0.24], r / 0.08);
                // leaf veins
                if (x - lx).abs() < 0.04 && (y - ly).abs() < 0.04 {
                    let vein = if ((x - lx) * 80.0).sin().abs() < 0.15 {
                        0.15
                    } else {
                        0.0
                    };
                    col = mix3(col, [0.05, 0.20, 0.10], vein);
                }
            }
        }
        // flower on some pads
        if i % 2 == 0 {
            let fr = (((x - lx) * 1.0).powi(2) + ((y - (ly - 0.02)) * 1.5).powi(2)).sqrt();
            if fr < 0.022 {
                v = (v + 0.4).min(1.0);
                col = mix3(col, [1.0, 0.9, 0.95], (1.0 - fr / 0.022).min(1.0));
            }
        }
    }
    for i in 0..5 {
        let fi = i as f32;
        let rad = 0.24 + fi * 0.10;
        let spd = 0.50 - fi * 0.11;
        let dir = if i == 1 || i == 3 { -1.0f32 } else { 1.0f32 };
        let ang = t * spd * dir + fi * 2.1;
        let fx = ang.cos() * rad * 1.5;
        let fy = ang.sin() * rad * 0.85;
        let hx = -ang.sin() * spd * dir * 1.5;
        let hy = ang.cos() * spd * dir * 0.85;
        let hl = (hx * hx + hy * hy).sqrt().max(0.001);
        let ux = hx / hl;
        let uy = hy / hl;
        let dx = x - fx;
        let dy = y - fy;
        let along = dx * ux + dy * uy;
        let perp = (-dx * uy + dy * ux).abs();
        let taper = (1.0 - along * 4.0).max(0.25);
        let body = (1.0 - (along / 0.07).powi(2) - (perp / (0.018 * taper)).powi(2)).max(0.0);
        if body > 0.0 {
            let k = (body.sqrt() * 0.9 + 0.15) * 0.85;
            v = (v * 0.4 + k * 0.9).min(1.0);
            col = mix3(
                [1.0, 0.42, 0.12],
                [1.0, 0.95, 0.88],
                clamp01(perp * 30.0 + hash2i(i, 5) * 0.4),
            );
            // tail fins
            if along < -0.04 {
                let fin = glow(perp, 0.025) * 0.3;
                v += fin;
                col = mix3(col, [1.0, 0.6, 0.3], fin.min(1.0));
            }
        }
        let rr = ((dx * dx + dy * dy).sqrt() * 55.0 - t * 2.5).sin() * 0.5 + 0.5;
        let ring = glow(((dx * dx + dy * dy).sqrt() - 0.10).abs(), 0.025) * rr * 0.25;
        if ring > 0.0 {
            v += ring;
            col = mix3(col, [0.55, 0.85, 0.85], ring.min(1.0));
        }
    }
    // rising bubbles
    for i in 0..8 {
        let fi = i as f32;
        let h = hash2i(i, 88);
        let bx = -0.8 + h * 1.6;
        let ph = (t * (0.25 + h * 0.1) + fi * 0.3).fract();
        let by = 0.5 - ph * 1.0;
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let k = glow(d, 0.010) * (1.0 - ph * 0.5);
        if k > 0.0 {
            v += k * 0.3;
            col = mix3(col, [0.7, 0.9, 0.95], k.min(1.0));
        }
    }
    // dragonflies
    let df = motes(x, y, t * 1.1, 6.0, 121) * 0.12 * (-y).max(0.0);
    v = (v + df * 0.2).min(1.0);
    col = mix3(col, [0.4, 0.8, 1.0], (df * 0.3).min(1.0));
    (v.min(1.0), col)
}

fn segment_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let t = ((wx * vx + wy * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
    ((px - (ax + vx * t)).powi(2) + (py - (ay + vy * t)).powi(2)).sqrt()
}

/// Dreamcore twilight field: a sparkler in front of a quiet suburb, with
/// fireworks, power lines, grass blades and fireflies.
pub fn dreamcore_sparkler(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let sky = clamp01((y + 0.5) / 0.70);
    let mut col = mix3([0.012, 0.016, 0.065], [0.055, 0.080, 0.20], smoothstep(0.0, 0.55, sky));
    col = mix3(col, [0.28, 0.18, 0.40], smoothstep(0.55, 0.88, sky) * 0.65);
    col = mix3(col, [0.82, 0.42, 0.34], smoothstep(0.88, 1.0, sky) * 0.55);
    let mut v = 0.07 + 0.11 * sky;

    // Stars, fine dust and a diagonal Milky Way band.
    let above = (1.0 - smoothstep(-0.04, 0.20, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 24.0, 131) * above;
    let dust = star_dust(x, y, t * 0.8, 42.0, 17) * above;
    v += st * 0.85 + dust * 0.35;
    col = mix3(col, [0.88, 0.93, 1.0], (st * 0.85).min(1.0));
    col = mix3(col, [0.72, 0.80, 1.0], (dust * 0.55).min(1.0));
    let band = (x * 0.55 + y * 0.95 + 0.13).abs();
    let mw = (1.0 - smoothstep(0.0, 0.26, band)).powf(1.7)
        * (fbm2(x * 3.0 + t * 0.012, y * 3.4 + 4.0, 4) * 0.5 + 0.5).powf(2.0)
        * above;
    v += mw * 0.30;
    col = mix3(col, [0.48, 0.40, 0.78], (mw * 0.55).min(1.0));

    // Thin clouds near the horizon.
    let cloud = fbm2(x * 3.4 + t * 0.02, y * 7.0 + 1.3, 4) * 0.5 + 0.5;
    let cloud_band = smoothstep(0.025, 0.16, y) * (1.0 - smoothstep(0.18, 0.34, y));
    let cl = smoothstep(0.52, 0.78, cloud) * cloud_band;
    v = (v + cl * 0.20).min(1.0);
    col = mix3(col, [0.60, 0.46, 0.66], (cl * 0.55).min(1.0));

    // Crescent moon in the upper left.
    let mx = -0.64f32;
    let my = -0.33f32;
    let md = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
    let cut = ((x - mx - 0.026).powi(2) + (y - my + 0.010).powi(2)).sqrt();
    let moon = smoothstep(0.064, 0.050, md) * smoothstep(0.040, 0.056, cut);
    let halo = glow(md, 0.25) * 0.22;
    v = (v + moon * 0.9 + halo).min(1.0);
    col = mix3(col, [1.0, 0.96, 0.84], (moon * 0.95 + halo * 0.5).min(1.0));

    // Three firework bursts, each with radial trails and falling embers.
    let bursts = [
        (0.44f32, -0.24f32, 0.00f32),
        (-0.36f32, -0.14f32, 0.37f32),
        (0.72f32, -0.02f32, 0.71f32),
    ];
    for (i, &(cx, cy, ph0)) in bursts.iter().enumerate() {
        let fi = i as f32;
        let age = (t * 0.50 + ph0).fract();
        if age > 0.82 {
            continue;
        }
        let expand = (age / 0.55).min(1.0);
        let fade = (1.0 - age).max(0.0).powf(1.5);
        let dx = x - cx;
        let dy = y - cy;
        let rr = (dx * dx + dy * dy).sqrt();
        if rr < 0.34 {
            let ang = dy.atan2(dx);
            let a = if ang < 0.0 { ang + TAU } else { ang };
            let rays = 26.0f32;
            let cell = a / TAU * rays;
            let ray_i = cell.floor() as i32;
            let frac = cell - ray_i as f32;
            let rh = hash2i(ray_i + i as i32 * 53, 19 + i as i32 * 3);
            let rh2 = hash2i(ray_i + i as i32 * 29, 43);
            let rmax = expand * (0.20 + 0.10 * rh);
            let perp = (frac - 0.5).abs() / rays * TAU * rr;
            let ang_k = glow(perp, 0.012 + 0.008 * rh);
            let c = pal(
                fi / 3.0 + age * 0.6,
                [0.55, 0.45, 0.55],
                [0.45, 0.45, 0.45],
                [1.0, 1.0, 1.0],
                [0.10, 0.35 + fi * 0.08, 0.65],
            );
            if rr > 0.015 && rr < rmax && rh > 0.16 {
                let rad = (1.0 - rr / rmax).powf(1.3);
                let tip = glow((rr - rmax).abs(), 0.014) * ang_k * fade * 0.8;
                let k = (ang_k * rad * (0.55 + 0.45 * rh2) * fade + tip).min(1.0);
                if k > 0.0 {
                    v = (v + k * 1.05).min(1.0);
                    col = mix3(col, c, k * 0.9);
                }
            }
            let flash = glow(rr, 0.10) * (1.0 - age * 2.4).max(0.0) * 1.4;
            if flash > 0.0 {
                v = (v + flash).min(1.0);
                col = mix3(col, [1.0, 0.95, 0.75], flash.min(1.0));
            }
            if age > 0.28 {
                for j in 0..6 {
                    let hj = hash2i(j + i as i32 * 17, 37);
                    let aa = hj * TAU + fi * 1.1;
                    let dist = (0.18 + 0.10 * hash2i(j, 61)) * (1.0 + (age - 0.28) * 0.35);
                    let ex = cx + aa.cos() * dist;
                    let ey = cy + aa.sin() * dist + (age - 0.28) * 0.22;
                    let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
                    let k = glow(d, 0.012) * fade;
                    if k > 0.0 {
                        v = (v + k).min(1.0);
                        col = mix3(col, [1.0, 0.85, 0.55], k.min(1.0));
                    }
                }
            }
        }
    }

    // Power lines and poles across the sky.
    for wi in 0..3 {
        let base = 0.055 + wi as f32 * 0.018;
        let sag = 0.026 * (1.0 - (x / 0.86).powi(2)).max(0.0);
        let wy = base + sag;
        let line = glow((y - wy).abs(), 0.0032);
        if line > 0.0 {
            v = v * (1.0 - line * 0.45) + 0.03 * line;
            col = mix3(col, [0.035, 0.035, 0.055], (line * 0.7).min(1.0));
        }
    }
    for px in [-0.82f32, 0.86f32] {
        let pole = ((x - px).abs() < 0.007 && y > 0.02 && y < 0.31)
            || ((y - 0.075).abs() < 0.006 && (x - px).abs() < 0.045);
        if pole {
            v = 0.035;
            col = [0.030, 0.030, 0.045];
        }
    }

    // Dark treeline behind the houses.
    let ground = 0.22f32;
    let ridge = ground - 0.015 * (x * 5.0 + 0.7).sin() - 0.010 * (x * 11.0 + 0.3).sin();
    let tree_h = 0.035 + 0.065 * noise2(x * 8.0 + 2.0, 3.0) + 0.025 * noise2(x * 23.0, 9.0);
    if y > ridge - tree_h {
        let tree = smoothstep(ridge - tree_h, ridge - tree_h + 0.012, y);
        v = v * (1.0 - 0.88 * tree) + 0.03;
        col = mix3(col, [0.025, 0.040, 0.050], tree * 0.9);
    }

    // Houses with pitched roofs and warm windows.
    let base_y = 0.26f32;
    let houses = [
        (-0.72f32, 0.18f32, 0.13f32),
        (-0.46f32, 0.15f32, 0.17f32),
        (0.18f32, 0.20f32, 0.14f32),
        (0.46f32, 0.16f32, 0.16f32),
        (0.70f32, 0.14f32, 0.12f32),
    ];
    for (i, &(hx, hw, hh)) in houses.iter().enumerate() {
        let top = base_y - hh;
        let roof_h = hw * 0.42;
        let cxh = hx + hw * 0.5;
        let half = hw * 0.5 + 0.018;
        if x >= hx && x <= hx + hw && y >= top && y <= base_y + 0.015 {
            v = 0.045;
            col = [0.035, 0.045, 0.070];
            let nwin = 3i32;
            let wx = (x - hx) / hw * nwin as f32;
            let wxi = wx.floor() as i32;
            let wfx = wx - wxi as f32;
            let wy = (y - (top + 0.012)) * 72.0;
            let wyi = wy.floor() as i32;
            let wfy = wy - wyi as f32;
            let lit_h = hash2i(wxi + i as i32 * 17, wyi + 13);
            let flick = 0.75 + 0.25 * (t * (0.6 + lit_h) + lit_h * 20.0).sin();
            if wxi >= 0
                && wxi < nwin
                && wfx > 0.28
                && wfx < 0.72
                && wfy > 0.30
                && wfy < 0.70
                && wyi < 2
                && lit_h > 0.34
            {
                v = (0.38 + 0.35 * lit_h) * flick;
                col = mix3(
                    [1.0, 0.72, 0.34],
                    [1.0, 0.90, 0.62],
                    hash2i(wxi + 3, i as i32 + 11),
                );
            }
        }
        if x >= hx - 0.015 && x <= hx + hw + 0.015 && y >= top - roof_h && y <= top {
            let q = (top - y) / roof_h;
            if (x - cxh).abs() <= half * (1.0 - q) {
                v = 0.055;
                col = [0.045, 0.035, 0.060];
                let edge = (half * (1.0 - q) - (x - cxh).abs()).abs();
                if edge < 0.008 {
                    v = 0.22;
                    col = [0.28, 0.24, 0.36];
                }
            }
        }
    }

    // Ground and grass blades.
    let gy = ground + 0.010 * (x * 3.0).sin();
    if y > gy {
        let depth = clamp01((y - gy) / (0.5 - gy));
        let n = fbm2(x * 7.0 + t * 0.03, y * 12.0, 4) * 0.5 + 0.5;
        let mut gv = 0.10 + 0.07 * depth + 0.10 * n * (0.4 + 0.6 * depth);
        let mut gc = mix3([0.030, 0.055, 0.060], [0.045, 0.090, 0.075], depth);
        gc = mix3(gc, [0.10, 0.16, 0.10], n * 0.55);
        let cols = 96.0f32;
        let sx = (x + 1.0) * 0.5 * cols;
        let ci = sx.floor() as i32;
        for dc in -1..=1 {
            let c = ci + dc;
            let h = hash2i(c, 71);
            let bx = ((c as f32 + 0.5 + (hash2i(c, 79) - 0.5) * 0.5) / cols) * 2.0 - 1.0;
            let top = gy + (0.5 - gy) * (0.20 + 0.65 * h) * (0.35 + 0.65 * depth);
            if y > top {
                let sway = 0.006 * (t * (0.6 + h) + c as f32 * 0.7).sin()
                    * ((y - top) / 0.25).clamp(0.0, 1.0);
                let d = (x - bx - sway).abs();
                let w = 0.0035 + 0.0025 * h;
                let k = glow(d, w) * (0.55 + 0.45 * (t * (0.5 + h * 1.5) + c as f32).sin().abs());
                if k > 0.0 {
                    gv = (gv + k * 0.35).min(1.0);
                    gc = mix3(gc, [0.20, 0.34, 0.20], (k * 0.55).min(1.0));
                }
            }
        }
        v = gv;
        col = gc;
    }

    // Sparkler: stick, hand, core, radial rays and flying sparks.
    let tipx = -0.06 + 0.008 * (t * 1.6).sin();
    let tipy = 0.01 + 0.006 * (t * 1.2).cos();
    let dstick = segment_dist(x, y, -0.30, 0.52, tipx, tipy);
    let stick = glow(dstick, 0.0055);
    if stick > 0.0 {
        v = v * (1.0 - stick * 0.8) + 0.20 * stick;
        col = mix3(col, [0.55, 0.52, 0.46], (stick * 0.8).min(1.0));
    }
    let hand = glow(((x + 0.29).powi(2) + (y - 0.47).powi(2)).sqrt(), 0.055);
    if hand > 0.0 {
        v = v * (1.0 - hand * 0.85) + 0.035;
        col = mix3(col, [0.03, 0.025, 0.03], hand * 0.9);
    }
    let sdx = x - tipx;
    let sdy = y - tipy;
    let sr = (sdx * sdx + sdy * sdy).sqrt();
    let core = glow(sr, 0.035) * 1.4;
    let shalo = glow(sr, 0.18) * 0.35;
    if core + shalo > 0.0 {
        let k = (core + shalo).min(1.0);
        v = (v + k).min(1.0);
        col = mix3(col, [1.0, 0.92, 0.70], k.min(1.0));
    }
    if sr > 0.35 {
        return (v.min(1.0), col);
    }
    if sr > 0.004 && sr < 0.23 {
        let ang = sdy.atan2(sdx);
        let a = if ang < 0.0 { ang + TAU } else { ang };
        let rays = 30.0f32;
        let cell = a / TAU * rays;
        let ri = cell.floor() as i32;
        let frac = cell - ri as f32;
        let rh = hash2i(ri, 211);
        let rh2 = hash2i(ri + 17, 223);
        let len = 0.07 + 0.14 * rh;
        let perp = (frac - 0.5).abs() / rays * TAU * sr;
        let angk = glow(perp, 0.012 + 0.004 * rh);
        let rad = (1.0 - sr / len).max(0.0).powf(1.4);
        let flick = 0.55 + 0.45 * (t * (6.0 + rh * 9.0) + rh2 * 13.0).sin().abs();
        let k = angk * rad * flick;
        if k > 0.0 {
            v = (v + k * 1.1).min(1.0);
            col = mix3(col, [1.0, 0.86 + 0.10 * rh2, 0.55], k.min(1.0));
        }
    }
    for i in 0..26 {
        let fi = i as f32;
        let h = hash2i(i, 241);
        let h2 = hash2i(i, 251);
        let ph = (t * (0.9 + h * 0.9) + h2).fract();
        let a = h * TAU + t * 1.1;
        let dist = 0.02 + ph * (0.10 + 0.16 * h2);
        let ex = tipx + a.cos() * dist;
        let ey = tipy + a.sin() * dist * 0.8 + ph * ph * 0.18;
        let d = ((x - ex).powi(2) + (y - ey).powi(2)).sqrt();
        let k = glow(d, 0.012) * (1.0 - ph) * 1.3;
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [1.0, 0.80, 0.42], k.min(1.0));
        }
        let _ = fi;
    }

    // Smoke wisp above the sparkler.
    let smoke = fbm2(
        x * 8.0 + (y + t * 0.04).sin() * 0.4,
        y * 10.0 - t * 0.5,
        3,
    ) * 0.5
        + 0.5;
    let sm = smoothstep(0.55, 0.8, smoke)
        * smoothstep(0.04, -0.06, y - tipy)
        * (1.0 - smoothstep(0.06, 0.16, (x - tipx).abs() + (y - tipy).abs() * 0.4))
        * 0.25;
    if sm > 0.0 {
        v = (v + sm).min(1.0);
        col = mix3(col, [0.55, 0.52, 0.60], (sm * 0.5).min(1.0));
    }

    // Fireflies over the grass.
    let ff = motes(x, y, t * 0.7, 11.0, 141)
        * smoothstep(0.14, 0.22, y)
        * (1.0 - smoothstep(0.34, 0.48, y));
    if ff > 0.0 {
        let k = ff * 0.35;
        v = (v + k).min(1.0);
        col = mix3(col, [0.85, 1.0, 0.55], (k * 0.8).min(1.0));
    }
    (v.min(1.0), col)
}
