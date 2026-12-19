//! Calm scenes, part 5.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, water_glints};

pub fn crystal_cave(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.03, 0.04, 0.10];
    let shimmer = 0.5 + 0.5 * (t * 0.8 + x * 6.0).sin();
    let n = 9.0f32;
    let sx = (x + 1.0) / 2.0 * n;
    let ix = sx.floor() as i32;
    for dc in -1..=1 {
        let c = ix + dc;
        let h = hash2i(c, 5);
        let cx = (c as f32 + 0.5) / n * 2.0 - 1.0 + 0.05 * (hash2i(c, 8) - 0.5);
        let w_top = 0.045 + 0.035 * h;
        let len_top = 0.10 + 0.26 * h;
        let dx = (x - cx).abs();
        if dx < w_top {
            let top_tip = -0.5 + len_top * (1.0 - dx / w_top) * (0.75 + 0.25 * (t * 0.3 + c as f32).sin());
            if y < top_tip {
                v = 0.10 + shimmer * 0.15;
                col = mix3([0.18, 0.30, 0.55], [0.55, 0.85, 1.0], dx / w_top);
            }
            let h2 = hash2i(c, 19);
            let bot_tip = 0.5 - (0.08 + 0.22 * h2) * (1.0 - dx / w_top);
            if y > bot_tip {
                v = 0.12 + shimmer * 0.15;
                col = mix3([0.22, 0.26, 0.50], [0.62, 0.85, 1.0], dx / w_top);
            }
        }
        let gy = -0.5 + len_top + 0.02;
        let k = glow(((x - cx).powi(2) + (y - gy).powi(2)).sqrt(), 0.05) * 0.45 * shimmer;
        if k > 0.0 {
            v += k;
            col = mix3(col, [0.55, 0.9, 1.0], k.min(1.0));
        }
        // inner crystal glow veins
        let vein = glow(((x - cx).powi(2) + (y - 0.0).powi(2)).sqrt(), 0.018) * (0.3 + 0.7 * (t * 1.5 + c as f32).sin().abs()) * 0.4;
        if vein > 0.0 {
            v += vein;
            col = mix3(col, [0.8, 0.95, 1.0], vein.min(1.0));
        }
    }
    // water pool at bottom reflecting crystals
    if y > 0.30 {
        let wy = y - 0.30;
        let refl = (0.5 + 0.5 * (x * 24.0 + t * 1.2).sin()) * 0.2 * (1.0 - wy * 2.0).max(0.0);
        let shimmer2 = (wy * 60.0 - t * 2.0).sin().abs().powf(4.0) * 0.15;
        v = (0.08 + refl + shimmer2).min(1.0);
        col = mix3([0.08, 0.12, 0.25], [0.5, 0.7, 1.0], (refl + shimmer2).min(1.0));
    }
    // glowing dust
    let m = motes(x, y, t, 16.0, 9) * 0.35;
    v = (v + m * 0.25).min(1.0);
    col = mix3(col, [0.7, 0.85, 1.0], (m * 0.3).min(1.0));
    // bats
    let bt = star_dust(x, y, t * 0.8, 5.0, 111) * 0.12 * (0.3 - y).max(0.0);
    v = (v + bt * 0.2).min(1.0);
    col = mix3(col, [0.1, 0.1, 0.15], (bt * 0.4).min(1.0));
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
    v += moon;
    col = mix3(col, [0.95, 0.97, 1.0], moon.min(1.0));
    // far skyline silhouette behind
    let far = if y > -0.05 && y < 0.05 {
        let h = fbm2(x * 4.0 + 3.0, 0.0, 2) * 0.5 + 0.5;
        if y > 0.02 - h * 0.12 { 0.12 } else { 0.0 }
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
    (v.min(1.0), col)
}

pub fn campfire_glow(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let st = stars(x, y, t, 22.0, 91) * 0.6 * (1.0 - smoothstep(-0.15, 0.2, y));
    let dust = star_dust(x, y, t, 30.0, 7) * 0.3 * (1.0 - smoothstep(-0.15, 0.2, y));
    let mut v = 0.05 + st + dust;
    let mut col = mix3([0.03, 0.04, 0.10], [0.7, 0.8, 1.0], st.min(1.0));
    col = mix3(col, [0.6, 0.7, 1.0], (dust * 0.5).min(1.0));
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
    let shimmer_g = smoothstep(ground, ground + 0.15, y) * (x * 30.0 + t * 4.0).sin().abs() * 0.08 * (1.0 - (y - ground) * 4.0).max(0.0);
    v += shimmer_g;
    col = mix3(col, [0.6, 0.4, 0.2], (shimmer_g * 0.6).min(1.0));
    // background trees silhouette
    let trees = if y > 0.05 && (x * 7.0).sin().abs() > 0.75 { 0.2 } else { 0.0 };
    if trees > 0.0 {
        v = v * 0.5 + 0.03;
        col = mix3(col, [0.04, 0.06, 0.04], 0.5);
    }
    // owl eyes
    let oe = star_dust(x, y, t * 0.3, 2.0, 113) * 0.08 * (0.4 - y).max(0.0);
    v = (v + oe * 0.3).min(1.0);
    col = mix3(col, [1.0, 0.8, 0.2], (oe * 0.5).min(1.0));
    (v.min(1.0), col)
}

pub fn clockwork(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.05;
    let mut col = [0.05, 0.05, 0.08];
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
            let spoke = if (ang * 4.0 + t * spd * 0.9).sin().abs() > 0.75 { 1.0 } else { 0.0 };
            let hole = if r < gr * 0.78 && r > gr * 0.34 && spoke < 0.5 { 0.10 } else { rim };
            let k = 0.22 + 0.45 * hole * (0.55 + 0.45 * brass);
            v = (0.08 + k).min(1.0);
            col = mix3([0.32, 0.22, 0.08], [0.98, 0.78, 0.38], (k * 1.1).min(1.0));
            // rivets around the rim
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
        // concentric inner ring
        let inner_ring = glow((r - gr * 0.55).abs(), 0.012) * 0.4;
        if inner_ring > 0.0 {
            v = (v + inner_ring).min(1.0);
            col = mix3(col, [0.85, 0.65, 0.3], inner_ring.min(1.0));
        }
    }
    // dust motes
    let m = motes(x, y, t, 14.0, 3) * 0.25;
    v = (v + m * 0.15).min(1.0);
    col = mix3(col, [0.9, 0.8, 0.5], (m * 0.2).min(1.0));
    // sparks from gears
    let sp = star_dust(x, y, t * 1.2, 12.0, 117) * 0.1;
    v = (v + sp * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.6], (sp * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn koi_pond(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.07;
    let mut col = [0.03, 0.09, 0.12];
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
                    let vein = if ((x - lx) * 80.0).sin().abs() < 0.15 { 0.15 } else { 0.0 };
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
            col = mix3([1.0, 0.42, 0.12], [1.0, 0.95, 0.88], clamp01(perp * 30.0 + hash2i(i, 5) * 0.4));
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
