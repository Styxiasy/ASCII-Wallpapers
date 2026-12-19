//! Energetic scenes, part 1.

use crate::mathx::*;
use crate::scenes::{motes, rain_layer, star_dust, stars, Out};

pub fn synth_grid(x: f32, y: f32, t: f32) -> Out {
    let horizon = 0.02f32;
    let mut v = 0.05;
    let mut col = [0.02, 0.03, 0.12];
    if y < horizon + 0.01 {
        // synthwave sunset sky
        let sky = clamp01((y + 0.5) / (horizon + 0.5));
        col = mix3([0.04, 0.03, 0.16], [0.42, 0.10, 0.38], sky.powf(1.3));
        v = 0.07 + 0.10 * (1.0 - sky);
        let st = stars(x, y, t, 22.0, 7) * (0.0 - y).max(0.0) * 2.0;
        let dust = star_dust(x, y, t, 34.0, 9) * 0.35;
        v = (v + st * 0.65 + dust * 0.25).min(1.0);
        col = mix3(col, [0.85, 0.88, 1.0], (st * 0.8).min(1.0));
        // big striped sun on the horizon
        let sd = (x * x + (y + 0.17).powi(2)).sqrt();
        let sun = smoothstep(0.175, 0.158, sd);
        let stripes = 0.70 + 0.30 * ((y + 0.17) * 55.0).sin();
        let sun_k = sun * stripes;
        let sun_col = mix3([1.0, 0.88, 0.38], [1.0, 0.25, 0.55], clamp01((y + 0.34) / 0.30));
        let halo = glow(sd, 0.36) * 0.32;
        v = (v + sun_k * 0.85 + halo).min(1.0);
        col = mix3(col, sun_col, (sun_k * 0.95).min(1.0));
        col = mix3(col, [1.0, 0.45, 0.55], (halo * 0.7).min(1.0));
        // mountain ridge silhouette on the horizon
        let ridge_h = 0.020 + 0.045 * (noise2(x * 2.6 + 4.0, 0.0) * 0.5 + 0.5)
            + 0.015 * (noise2(x * 7.0, 3.0) * 0.5 + 0.5);
        if y > horizon - ridge_h {
            let depth_m = clamp01((y - (horizon - ridge_h)) / ridge_h.max(0.01));
            v = 0.08 + 0.05 * depth_m;
            col = mix3([0.08, 0.05, 0.22], [0.20, 0.08, 0.34], depth_m);
            // rim light from the sun
            let rim = smoothstep(0.0, 0.015, depth_m) * (1.0 - smoothstep(0.015, 0.05, depth_m));
            v = (v + rim * 0.35).min(1.0);
            col = mix3(col, [1.0, 0.40, 0.65], (rim * 0.7).min(1.0));
        }
    }
    if y > horizon - 0.005 {
        // perspective neon grid below the horizon
        let wy = (y - horizon).max(0.004);
        let persp = 0.22 / (wy + 0.10);
        let gx = (x * persp * 4.5).sin().abs();
        let gy = (persp * 5.5 - t * 2.5).sin().abs();
        let line = 1.0 - smoothstep(0.0, 0.08, gx.min(gy));
        let fade = clamp01(wy / 0.10);
        let k = line * (0.55 + 0.55 * fade);
        v = (v * (1.0 - smoothstep(0.0, 0.02, wy)) + k * 0.9).min(1.0);
        col = mix3(col, [0.0, 0.90, 1.0], k.min(1.0));
        // pulsing nodes at intersections
        let node = (gx * gy).powf(0.5);
        let pulse = 0.5 + 0.5 * (t * 2.0 + x * 6.0 + y * 6.0).sin();
        let nk = smoothstep(0.88, 1.0, node) * pulse * 0.55;
        v = (v + nk).min(1.0);
        col = mix3(col, [1.0, 0.3, 0.9], nk.min(1.0));
        // sun reflection on the grid
        let refl = glow(x.abs(), 0.16 + wy * 0.35) * (1.0 - smoothstep(0.0, 0.35, wy)) * 0.35;
        v = (v + refl).min(1.0);
        col = mix3(col, [1.0, 0.50, 0.65], (refl * 0.7).min(1.0));
    }
    // drifting data motes
    let dp = motes(x, y, t * 1.2, 16.0, 11) * 0.16;
    v = (v + dp * 0.25).min(1.0);
    col = mix3(col, [0.9, 0.55, 1.0], (dp * 0.45).min(1.0));
    (v.min(1.0), col)
}

pub fn warp_drive(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.03, 0.04, 0.14];
    // deep space wash
    let g = clamp01(y + 0.5);
    col = mix3([0.02, 0.02, 0.10], [0.07, 0.04, 0.19], g);
    v = 0.05 + 0.04 * g;
    // nebula clouds
    let nb = fbm2(x * 2.4 + t * 0.02, y * 3.0 - t * 0.015, 4) * 0.5 + 0.5;
    let neb = smoothstep(0.48, 0.82, nb) * 0.5;
    v = (v + neb * 0.22).min(1.0);
    col = mix3(col, hsv(0.68 + 0.12 * nb, 0.7, 0.85), (neb * 0.7).min(1.0));
    // distant stars
    let st = stars(x, y, t, 26.0, 7) * 0.9;
    v = (v + st * 0.55).min(1.0);
    col = mix3(col, [0.85, 0.9, 1.0], (st * 0.8).min(1.0));

    // warp tunnel streaks radiating from the vanishing point
    let cx = 0.0f32;
    let cy = -0.02f32;
    let dx = x - cx;
    let dy = (y - cy) * 1.18;
    let r = (dx * dx + dy * dy).sqrt().max(0.001);
    let ang = dy.atan2(dx);
    let spokes = 48.0f32;
    let sa = ang / TAU * spokes;
    let si = sa.floor();
    let sf = sa - si;
    let h = hash2i(si as i32, 7);
    if h > 0.22 {
        let seg = (r * 1.9 - t * (0.55 + h * 0.95) + h * 7.0).fract();
        let dash = smoothstep(0.0, 0.10, seg) * smoothstep(0.88, 0.50, seg);
        let angular = glow((sf - 0.5).abs() * 2.0, 0.40);
        let depth = smoothstep(0.07, 0.55, r);
        let k = angular * dash * depth * (0.55 + 0.55 * h) * 1.25;
        if k > 0.0 {
            v = (v + k).min(1.0);
            let c = mix3([0.35, 0.72, 1.0], [0.96, 0.98, 1.0], clamp01(r * 1.25));
            col = mix3(col, c, k.min(1.0));
        }
    }
    // tunnel wall rings rushing outward
    let ring_ph = (r * 4.2 - t * 1.9).fract();
    let ring = smoothstep(0.0, 0.05, ring_ph) * smoothstep(0.24, 0.10, ring_ph)
        * smoothstep(0.12, 0.42, r) * 0.34;
    v = (v + ring * 0.55).min(1.0);
    col = mix3(col, [0.55, 0.55, 1.0], (ring * 0.8).min(1.0));

    // warp core: bright eye, halo and lens flare
    let pulse = 0.78 + 0.22 * (t * 2.6).sin().abs();
    let cd = (dx * dx + (dy * 2.1).powi(2)).sqrt();
    let halo = glow(cd, 0.34) * 0.85 * pulse;
    let core = smoothstep(0.075, 0.030, cd);
    let orb_ring = glow((cd - 0.105).abs(), 0.016) * 0.5 * pulse;
    let fl_h = glow(dy.abs(), 0.03) * glow(dx.abs(), 0.60) * 0.55;
    let fl_v = glow(dx.abs(), 0.03) * glow(dy.abs(), 0.22) * 0.40;
    v = (v + halo * 0.75 + core * 1.1 + orb_ring + fl_h + fl_v).min(1.0);
    col = mix3(col, [0.45, 0.72, 1.0], (halo * 0.8).min(1.0));
    col = mix3(col, [0.90, 0.96, 1.0], ((fl_h + fl_v) * 1.2).min(1.0));
    col = mix3(col, [1.0, 0.98, 0.90], core.min(1.0));

    // pilot ship silhouette diving into the tunnel
    let tip = 0.29f32;
    if y > tip {
        let f = clamp01((y - tip) / (0.5 - tip));
        let halfw = 0.014 + 0.095 * f * f;
        let ax = x.abs();
        let within = smoothstep(halfw + 0.007, halfw - 0.005, ax);
        if within > 0.0 {
            let rim = smoothstep(halfw - 0.015, halfw, ax);
            v = (v * (1.0 - within * 0.72) + within * (0.10 + rim * 0.5)).min(1.0);
            col = mix3(col, [0.06, 0.07, 0.15], (within * 0.92).min(1.0));
            col = mix3(col, [0.45, 0.85, 1.0], (rim * within * 0.9).min(1.0));
        }
        // canopy
        let ck = smoothstep(0.040, 0.030, (x * x + ((y - 0.405) * 1.7).powi(2)).sqrt());
        if ck > 0.0 {
            v = (v * (1.0 - ck * 0.8) + ck * 0.72).min(1.0);
            col = mix3(col, [0.45, 0.92, 1.0], ck.min(1.0));
        }
        // twin engine glows at the wing roots
        for ex in [-0.085f32, 0.085f32] {
            let ed = ((x - ex).powi(2) + ((y - 0.455) * 2.0).powi(2)).sqrt();
            let eg = glow(ed, 0.075) * (0.7 + 0.3 * (t * 9.0 + ex * 30.0).sin().abs());
            v = (v + eg * 0.9).min(1.0);
            col = mix3(col, [0.45, 0.82, 1.0], (eg * 1.3).min(1.0));
        }
    }
    // floating warp particles
    let wp = motes(x, y, t * 1.5, 14.0, 13) * 0.25;
    v = (v + wp * 0.25).min(1.0);
    col = mix3(col, [0.8, 0.9, 1.0], (wp * 0.35).min(1.0));
    // vignette
    let vig = smoothstep(0.55, 1.05, (x * x + y * y * 0.6).sqrt()) * 0.4;
    v = (v * (1.0 - vig) + vig * 0.03).min(1.0);
    (v, col)
}

pub fn neon_rain(x: f32, y: f32, t: f32) -> Out {
    let gy = 0.30f32;
    let skyline = |sx: f32, sy: f32| -> (f32, [f32; 3]) {
        let mut bv = 0.0f32;
        let mut bc = [0.0f32; 3];
        // far towers (hazy purple)
        for i in 0..18 {
            let fi = i as f32;
            let h0 = hash2i(i, 301);
            let h1 = hash2i(i, 302);
            let xc = -0.98 + fi * 0.112;
            let hw = 0.040 + h0 * 0.012;
            let top = gy - 0.13 - h1 * 0.32;
            let dx = sx - xc;
            if dx.abs() < hw && sy > top && sy < gy + 0.004 {
                let wx = (dx + 0.1) / 0.022;
                let wy = (sy - top) / 0.027;
                let wxi = wx.floor() as i32;
                let wyi = wy.floor() as i32;
                let wh = hash2i(wxi * 7 + i * 131, wyi + 17);
                let fx = wx - wx.floor();
                let fy = wy - wy.floor();
                let inwin = (fx > 0.22 && fx < 0.78 && fy > 0.28 && fy < 0.72) as i32 as f32;
                let flick = 0.55 + 0.30 * (t * (0.5 + wh) + wh * 9.0).sin().abs();
                let lit = if wh > 0.60 { inwin * flick } else { 0.0 };
                let wc = if wh > 0.90 { hsv(0.50, 0.55, 1.0) } else if wh > 0.76 { hsv(0.89, 0.60, 1.0) } else { hsv(0.12, 0.65, 1.0) };
                bv = 0.12 + 0.05 * ((sy - top) / 0.30) + lit * 0.45;
                bc = mix3([0.10, 0.06, 0.23], wc, lit.min(1.0));
            }
        }
        // near towers (dark with neon signs)
        for i in 0..12 {
            let fi = i as f32;
            let h0 = hash2i(i, 401);
            let h1 = hash2i(i, 402);
            let xc = -1.00 + fi * 0.185;
            let hw = 0.062 + h0 * 0.022;
            let top = gy - 0.06 - h1 * 0.24;
            let dx = sx - xc;
            if dx.abs() < hw && sy > top && sy < gy + 0.006 {
                let wx = (dx + 0.1) / 0.030;
                let wy = (sy - top) / 0.036;
                let wxi = wx.floor() as i32;
                let wyi = wy.floor() as i32;
                let wh = hash2i(wxi * 5 + i * 173, wyi + 29);
                let fx = wx - wx.floor();
                let fy = wy - wy.floor();
                let inwin = (fx > 0.24 && fx < 0.76 && fy > 0.30 && fy < 0.70) as i32 as f32;
                let flick = 0.55 + 0.35 * (t * (0.4 + wh) + wh * 11.0).sin().abs();
                let lit = if wh > 0.66 { inwin * flick } else { 0.0 };
                let wc = if wh > 0.92 { hsv(0.50, 0.6, 1.0) } else if wh > 0.80 { hsv(0.88, 0.65, 1.0) } else { hsv(0.13, 0.7, 1.0) };
                bv = 0.09 + lit * 0.42;
                bc = mix3([0.05, 0.04, 0.14], wc, lit.min(1.0));
                // roof edge catching the city glow
                let roof = smoothstep(0.0, 0.004, sy - top) * smoothstep(0.020, 0.004, sy - top);
                bv = (bv + roof * 0.32).min(1.0);
                bc = mix3(bc, [0.72, 0.42, 1.0], (roof * 0.7).min(1.0));
                // rooftop antenna and red beacon
                let ax = xc + hw * 0.45;
                if h0 > 0.45 && (sx - ax).abs() < 0.004 && sy > top - 0.075 && sy <= top {
                    bv = 0.22;
                    bc = [0.16, 0.14, 0.30];
                }
                if h0 > 0.45 {
                    let bd = ((sx - ax).powi(2) + (sy - (top - 0.080)).powi(2)).sqrt();
                    let blink = 0.45 + 0.55 * (t * 3.0 + i as f32).sin().abs();
                    let bk = glow(bd, 0.014) * blink;
                    if bk > 0.0 {
                        bv = (bv + bk).min(1.0);
                        bc = mix3(bc, [1.0, 0.22, 0.22], bk.min(1.0));
                    }
                }
                // neon sign strip on the facade
                if h1 > 0.40 {
                    let sgx = xc - hw + 0.020;
                    let sgy0 = top + 0.035;
                    let sgy1 = top + 0.185;
                    let sdx = (sx - sgx).abs();
                    if sdx < 0.019 && sy > sgy0 && sy < sgy1 {
                        let bars = ((sy * 85.0 - t * (1.5 + h0 * 2.0)).sin().abs()).powf(3.0);
                        let edge = smoothstep(0.019, 0.007, sdx);
                        let sc = hsv(if h0 > 0.7 { 0.52 } else { 0.90 }, 0.75, 1.0);
                        let k = (0.35 + 0.65 * bars) * (0.55 + 0.45 * edge);
                        bv = (0.30 + k * 0.65).min(1.0);
                        bc = mix3([0.12, 0.08, 0.22], sc, k.min(1.0));
                    }
                }
            }
        }
        (bv, bc)
    };

    let mut v = 0.05f32;
    let mut col = [0.03, 0.02, 0.10];
    if y < gy {
        // stormy night sky
        let g = clamp01((y + 0.5) / (gy + 0.5));
        col = mix3([0.03, 0.025, 0.11], [0.17, 0.06, 0.28], g.powf(1.4));
        v = 0.06 + 0.10 * g;
        let st = stars(x, y, t, 20.0, 21) * smoothstep(0.05, -0.25, y) * 0.7;
        v = (v + st * 0.35).min(1.0);
        col = mix3(col, [0.80, 0.82, 1.0], (st * 0.5).min(1.0));
        let cl = fbm2(x * 2.2 + t * 0.04, y * 4.6 + 1.0, 4) * 0.5 + 0.5;
        let cloud = smoothstep(0.50, 0.85, cl) * smoothstep(-0.1, 0.25, g);
        v = (v + cloud * 0.16).min(1.0);
        col = mix3(col, [0.30, 0.12, 0.40], (cloud * 0.55).min(1.0));
        // pale moon behind the rain clouds
        let mdx = x - 0.54;
        let mdy = y + 0.26;
        let mr = (mdx * mdx + mdy * mdy).sqrt();
        let moon = smoothstep(0.060, 0.050, mr);
        let crat = fbm2(x * 18.0 + 3.0, y * 18.0 + 1.0, 2) * 0.5 + 0.5;
        let mhalo = glow(mr, 0.26) * 0.45;
        v = (v + mhalo * 0.6 + moon * (0.55 + 0.25 * crat)).min(1.0);
        col = mix3(col, [0.45, 0.35, 0.75], (mhalo * 0.7).min(1.0));
        col = mix3(col, mix3([0.70, 0.68, 0.86], [0.95, 0.92, 1.0], crat * 0.7), moon.min(1.0));
        // horizon haze
        let hglow = glow((gy - y).abs(), 0.18) * 0.30;
        v = (v + hglow * 0.7).min(1.0);
        col = mix3(col, [0.85, 0.30, 0.70], (hglow * 0.7).min(1.0));
        let (sv, sc) = skyline(x, y);
        if sv > 0.0 {
            v = sv;
            col = sc;
        }
    } else {
        // wet neon street reflecting the city
        let wy = y - gy;
        let depth = clamp01(wy / 0.20);
        col = mix3([0.035, 0.03, 0.10], [0.015, 0.02, 0.06], depth);
        v = 0.07 + 0.03 * (1.0 - depth);
        let wob = (wy * 70.0 - t * 4.0 + (x * 11.0 + t * 0.5).sin() * 1.6).sin();
        let ry = gy - wy * (0.85 + 0.5 * (1.0 - depth));
        let rx = x + (wy * 22.0 + t * 1.2).sin() * 0.012 * (0.3 + wy * 4.0);
        let (rv, rc) = skyline(rx, ry);
        let shimmer = 0.40 + 0.60 * wob.abs();
        let mirror = rv * shimmer * (1.0 - depth * 0.55) * 0.95;
        v = (v + mirror * 0.55).min(1.0);
        col = mix3(col, rc, (mirror * 0.85).min(1.0));
        let rip = wob.abs().powf(8.0) * (1.0 - depth * 0.8) * 0.30;
        v = (v + rip).min(1.0);
        col = mix3(col, [0.85, 0.45, 0.95], (rip * 0.8).min(1.0));
        // puddles with a brighter mirror
        let pd = smoothstep(0.52, 0.66, fbm2(x * 4.2 + t * 0.04, wy * 11.0 + 2.0, 3) * 0.5 + 0.5);
        v = (v + pd * mirror * 0.22).min(1.0);

        // distant taxi cab driving through the rain
        let car_x = -1.05 + ((t * 0.22) % 1.0) * 2.1;
        let cy = gy + 0.052;
        let cdx = x - car_x;
        let cdy = y - cy;
        let body = cdx.abs() < 0.105 && cdy > 0.0 && cdy < 0.040 && !(cdx.abs() > 0.092 && cdy < 0.008);
        let cabin = cdy <= 0.0 && cdy > -0.024 && cdx.abs() < 0.058 * (1.0 + cdy / 0.040);
        if body || cabin {
            let glass = cabin && cdy > -0.020 && cdx.abs() < 0.042;
            v = if glass { 0.42 } else { 0.58 };
            col = if glass { [0.20, 0.42, 0.62] } else { [0.92, 0.72, 0.20] };
        } else {
            let wheel = ((cdx - 0.060).powi(2) + (cdy - 0.040).powi(2)).sqrt() < 0.016
                || ((cdx + 0.060).powi(2) + (cdy - 0.040).powi(2)).sqrt() < 0.016;
            if wheel {
                v = 0.22;
                col = [0.05, 0.04, 0.10];
            }
        }
        let hl = glow(((x - (car_x + 0.112)).powi(2) + ((y - (cy + 0.022)) * 2.0).powi(2)).sqrt(), 0.055)
            * (0.7 + 0.3 * (t * 8.0).sin().abs());
        if hl > 0.0 {
            v = (v + hl * 0.9).min(1.0);
            col = mix3(col, [1.0, 0.95, 0.75], (hl * 1.2).min(1.0));
        }
        let rcdy = -(y - (cy + 0.085));
        let refl_car = glow(((x - car_x) * 0.65).abs(), 0.085) * glow(rcdy.abs(), 0.03) * 0.30;
        if refl_car > 0.0 {
            v = (v + refl_car).min(1.0);
            col = mix3(col, [0.95, 0.70, 0.25], (refl_car * 1.5).min(1.0));
        }
        // steam rising from a street vent
        let steam = fbm2((x - 0.36) * 4.5 - 0.5 * wy * 6.0, wy * 9.0 - t * 0.5, 3) * 0.5 + 0.5;
        let smx = glow((x - 0.36).abs(), 0.12 + wy * 0.5);
        let steam_k = smoothstep(0.42, 0.85, steam) * smx * (1.0 - depth * 0.5) * 0.35;
        v = (v + steam_k * 0.6).min(1.0);
        col = mix3(col, [0.60, 0.50, 0.75], steam_k.min(1.0));

        // pedestrian under a neon umbrella
        let px = -0.46 + 0.05 * (t * 0.22).sin();
        let py = gy + 0.115 + 0.004 * (t * 1.4).sin();
        let ux = x - px;
        let uy = y - py;
        let canopy = uy < 0.004 && uy > -0.050 && (ux / 0.072).powi(2) + ((uy + 0.008) / 0.050).powi(2) < 1.0;
        let pole = ux.abs() < 0.0028 && uy > -0.060 && uy < 0.078;
        let torso = ux.abs() < 0.016 && uy > 0.050 && uy < 0.112;
        let stride = (t * 3.2).sin() * 0.012;
        let leg1 = (ux - stride * (uy - 0.10)).abs() < 0.006 && uy > 0.110 && uy < 0.170;
        let leg2 = (ux + stride * (uy - 0.10)).abs() < 0.006 && uy > 0.110 && uy < 0.170;
        if canopy {
            let rib = ((ux / 0.072) * 4.0).sin().abs().powf(5.0);
            let edge = smoothstep(0.55, 0.90, (ux / 0.072).powi(2) + ((uy + 0.008) / 0.050).powi(2));
            v = (0.62 + 0.25 * edge + 0.10 * (t * 6.0).sin().abs()).min(1.0);
            col = mix3(hsv(0.90, 0.62, 1.0), [0.45, 0.90, 1.0], (edge * 0.7 + rib * 0.25).min(1.0));
        } else if pole || torso || leg1 || leg2 {
            v = 0.17;
            col = [0.05, 0.04, 0.11];
        } else {
            let ruy = uy - 0.195;
            if ruy < 0.004 && ruy > -0.050 && (ux / 0.072).powi(2) + ((ruy + 0.008) / 0.050).powi(2) < 1.0 {
                let rk = 0.30 * (0.5 + 0.5 * (y * 130.0 + t * 3.0).sin().abs());
                v = (v + rk).min(1.0);
                col = mix3(col, [0.90, 0.45, 0.85], rk.min(1.0));
            }
        }
    }

    // rain streaks over the whole frame
    for i in 0..5 {
        let (k, _) = rain_layer(x, y, t, 14.0 + i as f32 * 9.0, 0.18, 2.4 + i as f32 * 0.8, 200 + i, 0.62);
        let k = k * (0.95 - i as f32 * 0.12).max(0.30);
        if k > 0.0 {
            v = (v + k * 0.95).min(1.0);
            let rc = match i {
                0 => [0.55, 0.85, 1.0],
                1 => [0.95, 0.55, 1.0],
                2 => [0.55, 1.0, 0.95],
                3 => [1.0, 0.65, 0.85],
                _ => [0.90, 0.92, 1.0],
            };
            col = mix3(col, rc, (k * 0.9).min(1.0));
        }
    }
    // floating neon bokeh
    let bk = motes(x, y, t * 0.6, 10.0, 33) * 0.5;
    v = (v + bk * 0.3).min(1.0);
    col = mix3(col, hsv(0.80, 0.5, 1.0), (bk * 0.45).min(1.0));
    (v.min(1.0), col)
}
