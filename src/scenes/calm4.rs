//! Calm scenes, part 4.

use crate::mathx::*;
use crate::scenes::{motes, rain_layer, star_dust, stars, water_glints};

pub fn ripple_mandala(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich mandala garden: deep starfield backdrop, rotating petal rings,
    // a glowing central core, orbiting motes and a foreground shimmer.
    let r = (x * x + y * y * 1.35).sqrt();
    let ang = y.atan2(x);

    // ---- Layer 1: deep starfield backdrop with a soft nebula glow ----
    let above = (1.0 - smoothstep(-0.1, 0.3, y)).clamp(0.0, 1.0);
    let st = stars(x, y, t, 22.0, 91) * above * 0.7;
    let dust = star_dust(x, y, t * 0.7, 38.0, 17) * above * 0.5;
    let neb = fbm2(x * 1.6 + t * 0.02, y * 1.6 + 3.0, 4) * 0.5 + 0.5;
    let neb_glow = smoothstep(0.55, 0.82, neb) * (1.0 - smoothstep(0.0, 0.9, r)) * 0.18;
    let mut v = 0.05 + st * 0.6 + dust * 0.35 + neb_glow;
    let mut col = mix3([0.03, 0.04, 0.12], [0.55, 0.62, 0.95], (st + dust * 0.6).min(1.0));
    col = mix3(col, [0.45, 0.30, 0.75], (neb_glow * 2.0).min(1.0));

    // ---- Layer 2: rotating mandala rings (multi-scale motion) ----
    let petals = 0.5 + 0.5 * (ang * 8.0 + t * 0.25 + (r * 12.0 - t * 0.6).sin() * 0.8).sin();
    let rings = ((r * 62.0 - t * 2.3).sin() * 0.5 + 0.5).powf(2.0);
    let rings2 = ((r * 31.0 + t * 1.1).sin() * 0.5 + 0.5).powf(4.0);
    let rings3 = ((r * 15.0 - t * 0.9).sin() * 0.5 + 0.5).powf(6.0);
    let fade = 1.0 - smoothstep(0.25, 0.8, r);
    let k = (rings * (0.45 + 0.55 * petals) + rings2 * 0.6 + rings3 * 0.35) * fade;
    v = (v + k * 0.85).min(1.0);
    let ring_col = pal(
        r * 0.9 - t * 0.03 + petals * 0.35,
        [0.55, 0.5, 0.5],
        [0.4, 0.4, 0.38],
        [1.0, 1.0, 1.0],
        [0.08, 0.42, 0.7],
    );
    col = mix3(col, ring_col, (k * 1.1).min(1.0));

    // inner star polygon
    let star = ((ang * 6.0 + t * 0.4).sin().abs().powf(8.0)) * smoothstep(0.15, 0.0, r) * 0.4;
    v = (v + star).min(1.0);
    col = mix3(col, [1.0, 0.95, 1.0], (star * 1.2).min(1.0));

    // sparkle dots on ring intersections
    let sp = if (r * 120.0).fract() < 0.04 && (ang * 16.0).sin().abs() > 0.9 {
        0.35 * (0.5 + 0.5 * (t * 2.0 + r * 30.0).sin().abs())
    } else {
        0.0
    };
    v = (v + sp * fade).min(1.0);
    col = mix3(col, [1.0, 0.98, 1.0], (sp * fade * 0.8).min(1.0));

    // ---- Layer 3: glowing central core (light source) ----
    let core = glow(r, 0.12) * (0.85 + 0.15 * (t * 1.7).sin().abs()) * 1.3;
    let halo = glow(r, 0.34) * 0.45 * (0.7 + 0.3 * (t * 0.6).sin());
    v = (v + core + halo).min(1.0);
    col = mix3(col, [1.0, 0.92, 0.62], (core * 0.9).min(1.0));
    col = mix3(col, [0.95, 0.85, 1.0], (halo * 0.6).min(1.0));

    // ---- Foreground particles: orbiting motes + ripple sparks ----
    let mot = motes(x, y, t * 0.6, 16.0, 41) * (1.0 - smoothstep(0.0, 0.75, r)) * 0.6;
    v = (v + mot * 0.35).min(1.0);
    col = mix3(col, [0.95, 1.0, 0.7], (mot * 0.45).min(1.0));

    let rsp = star_dust(x, y, t * 0.6, 24.0, 91) * 0.15 * fade;
    v = (v + rsp * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (rsp * 0.3).min(1.0));

    // slow rotating light sweep
    let sweep_ang = (t * 0.4).rem_euclid(TAU);
    let a = ang - sweep_ang;
    let beam = glow((a.sin().abs() * r).abs(), 0.06) * smoothstep(0.0, 0.4, r) * 0.18 * (0.6 + 0.4 * (t * 0.8).sin().abs());
    v = (v + beam).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.8], (beam * 0.7).min(1.0));

    (v.min(1.0), col)
}

pub fn butterfly_garden(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich butterfly garden: sunlit sky, meadow flowers, butterflies with
    // flapping wings, bokeh light, pollen and foreground grass.
    let g = clamp01(y + 0.5);
    let mut v = 0.07 + 0.05 * (1.0 - g);
    let mut col = mix3([0.12, 0.22, 0.45], [0.45, 0.70, 0.95], g);

    // sun and rays
    let sd = ((x - 0.5).powi(2) + (y + 0.35).powi(2)).sqrt();
    let sun = smoothstep(0.10, 0.08, sd);
    let halo = glow(sd, 0.45) * 0.4 * (0.7 + 0.3 * (t * 0.5).sin());
    let rays = glow(sd, 0.7) * 0.15 * ((y + 0.35).atan2(x - 0.5) * 12.0 + t * 0.3).sin().abs().powf(7.0);
    v = (v + sun * 0.8 + halo + rays).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.75], (sun * 0.9 + halo * 0.5).min(1.0));
    col = mix3(col, [1.0, 0.92, 0.6], (rays * 0.7).min(1.0));

    // soft clouds
    let cn = fbm2(x * 2.6 + t * 0.03, y * 5.0 + 1.0, 4) * 0.5 + 0.5;
    let cl = smoothstep(0.55, 0.82, cn) * smoothstep(0.0, 0.3, -y) * 0.25;
    v = (v + cl).min(1.0);
    col = mix3(col, [0.98, 0.96, 1.0], (cl * 0.6).min(1.0));

    // meadow ground
    let ground = 0.15 + 0.05 * (x * 3.0).sin();
    if y > ground {
        let depth = clamp01((y - ground) / (0.5 - ground));
        v = 0.12 + 0.10 * (1.0 - depth);
        col = mix3([0.12, 0.30, 0.12], [0.22, 0.42, 0.18], depth);
        // grass blades
        let gb = (x * 80.0 + y * 10.0 + t * 0.6).sin().abs().powf(6.0) * (1.0 - depth) * 0.2;
        v = (v + gb).min(1.0);
        col = mix3(col, [0.25, 0.55, 0.2], (gb * 0.6).min(1.0));
    }

    // meadow flowers (daisy-like) in lower half
    for i in 0..8 {
        let fi = i as f32;
        let h = hash2i(i, 77);
        let h2 = hash2i(i, 99);
        let fx = -0.9 + h * 1.8;
        let fy = 0.18 + h2 * 0.28 + 0.02 * (t * 0.2 + fi).sin();
        let d = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
        if d < 0.07 {
            let petal = if d < 0.028 {
                0.85
            } else {
                0.30 * (1.0 - (d - 0.028) / 0.042)
            };
            v = (v + petal * 0.5).min(1.0);
            col = mix3(col, hsv(0.05 + h * 0.85, 0.6, 1.0), (petal * 0.6).min(1.0));
            // flower center
            if d < 0.012 {
                v = (v + 0.3).min(1.0);
                col = mix3(col, [1.0, 0.85, 0.3], 0.7);
            }
        }
    }

    // butterflies with flapping wings (multi-scale)
    for i in 0..7 {
        let fi = i as f32;
        let h = hash2i(i, 51);
        let h2 = hash2i(i, 88);
        let px = -0.8 + h * 1.6 + 0.30 * (t * (0.25 + h2 * 0.2) + fi * 1.9).sin();
        let py = -0.15 + h2 * 0.5 + 0.18 * (t * (0.33 + h * 0.25) + fi * 2.6).cos();
        let dx = x - px;
        let dy = y - py;
        let flap = (t * (7.0 + h * 3.0) + fi).sin().abs() * 0.75 + 0.25;
        let wx = dx.abs() / (0.048 * (0.35 + 0.65 * flap));
        let wy = (dy - dx.abs() * 0.25) / 0.038;
        let dd = (wx * wx + wy * wy).sqrt();
        let wing = (1.0 - dd).max(0.0);
        let body = glow((dx * dx + dy * dy).sqrt(), 0.009) * 0.9;
        let k = (wing * 0.95 + body * 0.5) * (0.55 + 0.45 * flap);
        if k > 0.0 {
            v = (v + k).min(1.0);
            let c = hsv(0.05 + h * 0.8, 0.72, 1.0);
            col = mix3(col, mix3([0.15, 0.12, 0.1], c, clamp01(wing * 1.5)), k.min(1.0));
            if wing > 0.5 && (dx * 40.0).sin().abs() > 0.85 {
                col = mix3(col, [1.0, 1.0, 0.9], 0.3);
            }
        }
    }

    // drifting bokeh light
    let m = motes(x, y, t, 9.0, 21) * 0.35 * (0.6 + 0.4 * g);
    v = (v + m * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.7], (m * 0.3).min(1.0));

    // pollen
    let pl = motes(x, y, t * 0.7, 18.0, 97) * 0.15;
    v = (v + pl * 0.15).min(1.0);
    col = mix3(col, [1.0, 0.95, 0.6], (pl * 0.2).min(1.0));

    // foreground grass tufts
    let gt = (x * 140.0 + t * 0.5).sin().abs().powf(10.0) * smoothstep(0.3, 0.5, g) * 0.15;
    v = (v + gt).min(1.0);
    col = mix3(col, [0.15, 0.4, 0.15], (gt * 0.5).min(1.0));

    (v.min(1.0), col)
}

pub fn deep_jellyfish(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let mut v = 0.04;
    let mut col = [0.02, 0.03, 0.09];
    let st = stars(x, y, t * 0.3, 10.0, 44) * 0.35;
    v += st;
    col = mix3(col, [0.5, 0.7, 1.0], st.min(1.0));
    let dust = star_dust(x, y, t, 20.0, 5) * 0.3;
    v += dust;
    col = mix3(col, [0.4, 0.6, 1.0], (dust * 0.5).min(1.0));
    // light shafts from above
    let shaft =
        (x * 0.5 + y * 0.2).sin().abs().powf(6.0) * smoothstep(0.5, -0.5, y) * 0.12 * (0.7 + 0.3 * (t * 0.3).sin());
    v += shaft;
    col = mix3(col, [0.4, 0.6, 0.9], (shaft * 1.5).min(1.0));
    for i in 0..3 {
        let fi = i as f32;
        let cx = -0.45 + fi * 0.42;
        let cy = -0.08 + fi * 0.16 + 0.10 * (t * 0.32 + fi * 2.0).sin();
        let pulse = 0.5 + 0.5 * (t * 1.6 + fi * 1.5).sin();
        let dx = x - cx;
        let dy = y - cy;
        let bw = 0.15 + 0.035 * pulse;
        let bh = 0.11 - 0.02 * pulse;
        let bell = if dy < 0.02 {
            1.0 - ((dx / bw).powi(2) + (dy / bh).powi(2))
        } else {
            -1.0
        };
        if bell > 0.0 {
            let rim = smoothstep(0.0, 0.35, -bell + 0.6);
            let k = (bell.sqrt() * 0.85 + rim * 0.25) * (0.55 + 0.45 * pulse);
            v += k;
            col = mix3(col, [0.60, 0.55, 1.0], k.min(1.0));
        }
        for j in 0..9 {
            let fj = j as f32;
            if dy > 0.0 && dy < 0.42 {
                let tx = cx - bw * 0.8 + fj * (bw * 1.6 / 8.0) + 0.035 * (dy * 14.0 + t * 1.6 + fj * 1.3 + fi).sin() * 1.0;
                let d = (x - tx).abs();
                let fade = (1.0 - dy / 0.42).max(0.0);
                let k = glow(d, 0.016) * fade * 0.7;
                v += k;
                col = mix3(col, [0.62, 0.50, 0.95], k.min(1.0));
                // glowing bulbs along tentacles
                if (dy * 20.0 + fj).fract() < 0.08 {
                    let b = glow(d, 0.028) * fade * 0.5;
                    v += b;
                    col = mix3(col, [0.85, 0.75, 1.0], b.min(1.0));
                }
            }
        }
    }
    // rising bubbles
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i, 77);
        let bx = -0.9 + h * 1.8;
        let ph = (t * (0.2 + h * 0.15) + fi * 0.4).fract();
        let by = 0.5 - ph * 1.0;
        let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
        let k = glow(d, 0.012) * (1.0 - ph * 0.6);
        if k > 0.0 {
            v += k * 0.4;
            col = mix3(col, [0.7, 0.85, 1.0], k.min(1.0));
        }
    }
    // bioluminescent particles
    let bp = motes(x, y, t * 0.5, 16.0, 101) * 0.2;
    v = (v + bp * 0.15).min(1.0);
    col = mix3(col, [0.4, 0.8, 1.0], (bp * 0.25).min(1.0));
    // caustics on the seafloor
    let caust = ((x * 12.0 + t * 0.8).sin() * (y * 8.0 + 1.0).cos()).abs().powf(4.0) * smoothstep(0.25, 0.45, y) * 0.18;
    v = (v + caust).min(1.0);
    col = mix3(col, [0.35, 0.6, 0.95], caust.min(1.0));
    (v.min(1.0), col)
}

pub fn floating_islands(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    let g = clamp01(y + 0.5);
    let mut v = (0.12 + 0.12 * (1.0 - g)).min(1.0);
    let mut col = mix3([0.30, 0.42, 0.62], [0.92, 0.68, 0.52], g * 0.8);
    let cl = smoothstep(0.05, 0.5, fbm2(x * 1.9 + t * 0.04, y * 4.0 + 3.0, 4) + 0.3) * 0.35;
    v += cl;
    col = mix3(col, [1.0, 0.92, 0.86], (cl * 0.6).min(1.0));
    // sun light source
    let sun = glow(((x - 0.3).powi(2) + (y + 0.35).powi(2)).sqrt(), 0.45) * 0.3 * (0.7 + 0.3 * (t * 0.2).sin());
    let sun_halo = glow(((x - 0.3).powi(2) + (y + 0.35).powi(2)).sqrt(), 0.75) * 0.15;
    v = (v + sun + sun_halo).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (sun * 1.1).min(1.0));
    col = mix3(col, [0.9, 0.8, 0.6], (sun_halo * 0.5).min(1.0));
    // sea of clouds below
    let sea = smoothstep(0.1, 0.6, fbm2(x * 2.4 + t * 0.03, y * 3.0 + 8.0, 4) + 0.25) * smoothstep(0.15, 0.45, y) * 0.25;
    v += sea;
    col = mix3(col, [0.85, 0.9, 1.0], (sea * 0.6).min(1.0));
    for i in 0..6 {
        let fi = i as f32;
        let h = hash2i(i, 17);
        let cx = -0.78 + fi * 0.30 + 0.05 * (t * 0.1 + fi * 1.3).sin();
        let cy = -0.28 + h * 0.30 + 0.03 * (t * 0.25 + fi * 2.0).sin();
        let w = 0.18 - fi * 0.02;
        let dx = (x - cx) / w;
        let top = cy + 0.03 * (x * 30.0 + fi).sin() - dx * dx * 0.10;
        if dx.abs() < 1.0 && y > top && y < top + 0.10 + 0.16 * (1.0 - dx * dx).max(0.0) {
            let taper = (1.0 - dx.abs()).max(0.0) * (1.0 - (y - top) / 0.35).max(0.0);
            let grass = smoothstep(0.028, 0.0, y - top);
            v = (0.14 + taper * 0.45 + grass * 0.30).min(1.0);
            col = mix3([0.22, 0.18, 0.14], [0.35, 0.62, 0.30], grass);
            // trees on island
            if grass > 0.5 && (x * 40.0 + fi).sin().abs() > 0.7 && y < top + 0.02 {
                v += 0.15;
                col = mix3(col, [0.15, 0.35, 0.18], 0.6);
            }
        }
        let wfall_x = cx + w * 0.55;
        if (x - wfall_x).abs() < 0.02 && y > cy + 0.03 && y < cy + 0.48 {
            let ph = fract((y - cy) * 40.0 - t * 6.0);
            let k = (1.0 - (x - wfall_x).abs() / 0.02)
                * (0.35 + 0.35 * (ph * 3.0).sin().abs())
                * (1.0 - (y - cy) / 0.5).max(0.0);
            v += k * 0.6;
            col = mix3(col, [0.7, 0.9, 1.0], k.min(1.0));
            // mist at waterfall base
            if y > cy + 0.40 {
                let mist = glow(y - (cy + 0.42), 0.08) * 0.3;
                v += mist;
                col = mix3(col, [0.85, 0.92, 1.0], mist.min(1.0));
            }
        }
    }
    // drifting clouds between islands
    let m = motes(x, y, t, 8.0, 3) * 0.25 * (0.5 - y).max(0.0) * 2.0;
    v = (v + m * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.95, 1.0], (m * 0.3).min(1.0));
    // birds
    let bd = star_dust(x, y, t * 0.6, 6.0, 103) * 0.1 * (-y).max(0.0);
    v = (v + bd * 0.2).min(1.0);
    col = mix3(col, [0.15, 0.12, 0.18], (bd * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn twilight_tide(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich twilight tide: sunset sky with clouds, sun, star dust, tidal water
    // with waves, reflections, a sailboat and bioluminescent motes.
    let hz = 0.06f32;
    let g = clamp01(y + 0.5);
    if y < hz {
        let sky = mix3([0.18, 0.08, 0.28], [1.0, 0.45, 0.25], g / (hz + 0.5));
        let sky = mix3(sky, [0.35, 0.15, 0.40], smoothstep(0.0, 0.5, g) * 0.4);
        let sd = ((x * x) * 1.4 + (y - hz + 0.06).powi(2)).sqrt();
        let sun = smoothstep(0.15, 0.12, sd) * 0.95 + glow(sd, 0.5) * 0.35;
        let sun_halo = glow(sd, 0.75) * 0.25 * (0.7 + 0.3 * (t * 0.4).sin());
        let rays = glow(sd, 0.9) * 0.12 * ((y - hz + 0.06).atan2(x) * 10.0 + t * 0.5).sin().abs().powf(8.0);
        // cloud streaks
        let clouds =
            smoothstep(0.4, 0.75, fbm2(x * 3.0 + t * 0.04, y * 6.0 + 2.0, 3) * 0.5 + 0.5) * 0.25 * smoothstep(hz, -0.4, y);
        let clouds2 =
            smoothstep(0.5, 0.8, fbm2(x * 5.0 - t * 0.03, y * 8.0 + 4.0, 3) * 0.5 + 0.5) * 0.12 * smoothstep(hz, -0.3, y);
        let st = star_dust(x, y, t, 26.0, 11) * (0.2 - y).max(0.0) * 5.0 * 0.4;
        let v = (0.14 + sun * 0.75 + sun_halo + rays + clouds + clouds2 + st * 0.3).min(1.0);
        let col = mix3(sky, [1.0, 0.80, 0.42], sun.min(1.0) * 0.85);
        let col = mix3(col, [0.95, 0.9, 0.7], (sun_halo * 0.6).min(1.0));
        let col = mix3(col, [1.0, 0.85, 0.6], (rays * 0.6).min(1.0));
        let col = mix3(col, [0.6, 0.4, 0.7], (clouds * 0.6).min(1.0));
        let col = mix3(col, [0.7, 0.5, 0.8], (clouds2 * 0.5).min(1.0));
        let col = mix3(col, [0.8, 0.85, 1.0], (st * 0.3).min(1.0));
        // moonbeams
        let mb = glow(x - 0.2, 0.3) * (0.5 - y).max(0.0) * 0.2;
        let vv = (v + mb).min(1.0);
        let cc = mix3(col, [1.0, 0.9, 0.7], (mb * 0.5).min(1.0));
        (vv, cc)
    } else {
        let wy = y - hz;
        let wave = (wy * 30.0 - t * 2.2 + (x * 7.0 + t * 0.5).sin() * 1.3).sin() * 0.5 + 0.5;
        let crest = wave.powf(5.0);
        let refl = glow(x.abs() * (0.8 + wy * 2.5), 0.15 + wy * 0.25) * (0.5 + 0.5 * (wy * 55.0 + t * 3.0).sin());
        let gl = water_glints(x, wy, t, 0.0, 0.6, 13) * (1.0 - wy * 1.3).max(0.0) * 0.5;
        let wave2 = (wy * 18.0 - t * 1.4 + (x * 4.0).sin() * 0.9).sin() * 0.5 + 0.5;
        let crest2 = wave2.powf(7.0) * 0.15;
        let mut v = (0.07 + crest * 0.42 * (1.0 - wy) + crest2 + refl * 0.9 + gl).min(1.0);
        let col = mix3([0.10, 0.08, 0.24], [1.0, 0.62, 0.34], (crest * 0.6 + refl).min(1.0));
        let col = mix3(col, [0.95, 0.75, 0.5], (gl * 0.6).min(1.0));
        let mut col = mix3(col, [1.0, 0.85, 0.6], (crest2 * 0.6).min(1.0));
        // distant sailboat silhouette on horizon
        let boat_x = -0.4 + 0.15 * (t * 0.05).sin();
        if wy < 0.05 && (x - boat_x).abs() < 0.06 {
            let mast = if (x - boat_x).abs() < 0.008 && wy < 0.04 {
                1.0
            } else {
                0.0
            };
            let sail = if x > boat_x && x < boat_x + 0.05 && wy < 0.04 - (x - boat_x) * 0.8 {
                0.6
            } else {
                0.0
            };
            let k = ((mast + sail) as f32).min(1.0f32);
            if k > 0.0 {
                v = v * 0.4 + 0.2 * k;
                col = [0.05, 0.04, 0.12];
            }
        }
        // bioluminescence
        let bl = motes(x, y, t * 0.4, 10.0, 107) * (1.0 - (y - hz).abs()) * 0.15;
        v = (v + bl * 0.2).min(1.0);
        col = mix3(col, [0.3, 0.9, 0.7], (bl * 0.3).min(1.0));
        // foreground foam patches
        let foam = (wy * 20.0 + t * 1.5).sin().abs().powf(12.0) * glow(wy, 0.06) * 0.2;
        v = (v + foam).min(1.0);
        col = mix3(col, [1.0, 0.95, 0.85], (foam * 0.5).min(1.0));
        (v, col)
    }
}

pub fn rain_forest(x: f32, y: f32, t: f32) -> (f32, [f32; 3]) {
    // Rich rain forest: layered canopy, tree trunks, mist, rain, puddles,
    // fireflies, canopy insects and foreground ferns.
    let mut v = 0.05;
    let mut col = [0.02, 0.06, 0.05];

    // mist
    let mist = smoothstep(0.0, 0.6, fbm2(x * 1.6 + t * 0.03, y * 3.0 + 2.0, 3) + 0.3) * 0.22;
    v = (v + mist).min(1.0);
    col = mix3(col, [0.45, 0.58, 0.52], (mist * 2.0).min(1.0));

    // canopy layers (depth)
    for i in 0..3 {
        let fi = i as f32;
        let edge = -0.38 + fi * 0.12 + 0.14 * fbm2(x * (2.0 + fi) + fi * 4.0 + t * 0.04, fi * 3.0, 3);
        if y < edge + 0.06 * (x * 30.0).sin() {
            v = 0.05 + 0.08 * (1.0 + y) + 0.05 * fi;
            col = mix3([0.02, 0.10, 0.05], [0.10, 0.26, 0.10], fi * 0.4 + 0.3);
        }
    }
    let canopy = smoothstep(-0.5, -0.1, y) * (0.5 + 0.5 * fbm2(x * 6.0 + t * 0.05, y * 4.0, 4)) * 0.18;
    v = (v + canopy).min(1.0);
    col = mix3(col, [0.15, 0.32, 0.12], (canopy * 1.5).min(1.0));

    // canopy light shafts
    let shaft =
        (x * 0.8 + y * 0.3).sin().abs().powf(8.0) * smoothstep(-0.5, -0.1, y) * 0.12 * (0.7 + 0.3 * (t * 0.4).sin());
    v = (v + shaft).min(1.0);
    col = mix3(col, [0.85, 0.95, 0.6], (shaft * 1.2).min(1.0));

    // tree trunks
    for i in 0..4 {
        let fi = i as f32;
        let tx = -0.7 + fi * 0.45 + 0.03 * (fi * 1.3).sin();
        let trunk = if (x - tx).abs() < 0.025 && y < 0.25 {
            0.6 + 0.2 * noise2(x * 20.0, y * 20.0)
        } else {
            0.0
        };
        if trunk > 0.0 {
            v = (v * 0.5 + trunk * 0.4).min(1.0);
            col = mix3(col, [0.12, 0.08, 0.05], trunk.min(1.0));
        }
        // hanging vines
        let vine = if (x - (tx + 0.04)).abs() < 0.008 && y > -0.2 && y < 0.25 {
            0.3 + 0.1 * noise2(x * 40.0, y * 40.0)
        } else {
            0.0
        };
        if vine > 0.0 {
            v = (v + vine * 0.3).min(1.0);
            col = mix3(col, [0.18, 0.30, 0.12], vine.min(1.0));
        }
    }

    // rain layers
    for i in 0..2 {
        let (k, _) = rain_layer(x, y, t, 18.0 + i as f32 * 11.0, 0.22, 2.2 + i as f32 * 1.3, 100 + i, 0.72);
        let k = k * (0.55 - i as f32 * 0.12).max(0.15);
        if k > 0.0 {
            v = (v + k * 0.85).min(1.0);
            col = mix3(col, [0.62, 0.78, 0.86], k.min(1.0));
        }
    }

    // puddle ripples at bottom
    let puddle = smoothstep(0.35, 0.5, y) * ((x * 14.0 + t * 0.6).sin() * 0.5 + 0.5).powf(4.0) * 0.15;
    v = (v + puddle).min(1.0);
    col = mix3(col, [0.5, 0.7, 0.75], (puddle * 0.8).min(1.0));

    // fireflies
    for i in 0..5 {
        let fi = i as f32;
        let h = hash2i(i, 55);
        let fx = -0.8 + h * 1.6 + 0.1 * (t * 0.2 + fi).sin();
        let fy = -0.2 + hash2i(i, 77) * 0.5 + 0.06 * (t * 0.3 + fi * 2.0).cos();
        let d = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
        let blink = ((t * (1.0 + h * 1.2) + fi * 1.5).sin() * 0.5 + 0.5).powf(5.0);
        let k = (glow(d, 0.03) + glow(d, 0.09) * 0.2) * blink;
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.85, 1.0, 0.4], k.min(1.0));
        }
    }

    // canopy insects
    let ci = motes(x, y, t * 0.9, 12.0, 109) * (-y).max(0.0) * 0.15;
    v = (v + ci * 0.2).min(1.0);
    col = mix3(col, [0.7, 0.9, 0.4], (ci * 0.3).min(1.0));

    // foreground ferns
    let fern = (x * 18.0 + y * 6.0 + t * 0.2).sin().abs().powf(10.0) * smoothstep(0.2, 0.45, y) * 0.12;
    v = (v + fern).min(1.0);
    col = mix3(col, [0.2, 0.45, 0.2], (fern * 0.5).min(1.0));

    (v.min(1.0), col)
}
