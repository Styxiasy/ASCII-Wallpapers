//! Energetic scenes, part 3.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, Out};

pub fn plasma_storm(x: f32, y: f32, t: f32) -> Out {
    let a = t * 0.25;
    let rx = x * a.cos() - y * a.sin();
    let ry = x * a.sin() + y * a.cos();
    let n = fbm2(rx * 2.4 + t * 0.4, ry * 2.4 + 3.0, 4);
    let v = (0.10 + smoothstep(0.2, 0.8, n) * 0.7).min(1.0);
    let col = pal(n + t * 0.1, [0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [1.0, 1.0, 1.0], [0.00, 0.33, 0.67]);
    let arc = ((rx * 12.0 + ry * 4.0 - t * 3.0).sin() * 0.5 + 0.5).powf(12.0) * 0.7;
    let v = (v + arc * 0.5).min(1.0);
    let col = mix3(col, [0.9, 0.95, 1.0], arc.min(1.0));
    let arc2 = ((rx * 4.0 - ry * 12.0 + t * 2.5).sin() * 0.5 + 0.5).powf(14.0) * 0.5;
    let v = (v + arc2 * 0.4).min(1.0);
    let col = mix3(col, [1.0, 0.8, 0.95], arc2.min(1.0));
    let sp = stars(rx, ry, t, 28.0, 17) * 0.6;
    let mut v = (v + sp).min(1.0);
    let mut col = mix3(col, [1.0, 1.0, 1.0], sp.min(1.0));
    for i in 0..5 {
        let fi = i as f32;
        let h = hash2i(i, 33);
        let ox = -0.7 + h * 1.4 + 0.1 * (t * 0.3 + fi).sin();
        let oy = -0.5 + hash2i(i, 55) * 1.0 + 0.08 * (t * 0.4 + fi * 2.0).cos();
        let d = ((x - ox).powi(2) + (y - oy).powi(2)).sqrt();
        let pulse = 0.5 + 0.5 * (t * (1.5 + h * 2.0) + fi * 3.0).sin();
        let k = glow(d, 0.06) * 0.5 * pulse;
        if k > 0.0 {
            v = (v + k).min(1.0);
            col = mix3(col, hsv(0.5 + h * 0.5, 0.7, 1.0), k.min(1.0));
        }
    }
    // plasma sparks
    let ps = motes(x, y, t * 1.3, 16.0, 43) * 0.15;
    v = (v + ps * 0.2).min(1.0);
    col = mix3(col, [0.9, 0.6, 1.0], (ps * 0.3).min(1.0));
    (v, col)
}

pub fn starlane_runner(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.04, 0.06, 0.16];
    // deep-space colour wash
    let sky = clamp01((y + 0.5) / 1.0);
    col = mix3([0.03, 0.04, 0.14], [0.07, 0.05, 0.20], sky);
    v = 0.05 + 0.06 * sky;
    // nebula clouds
    let nb = fbm2(x * 2.8 + t * 0.03, y * 3.4 - t * 0.02, 4) * 0.5 + 0.5;
    let neb = smoothstep(0.45, 0.80, nb) * 0.45;
    v = (v + neb * 0.35).min(1.0);
    col = mix3(col, hsv(0.68 + 0.12 * nb + t * 0.02, 0.65, 0.9), (neb * 0.75).min(1.0));
    // ringed planet in the background
    let px = 0.56f32;
    let py = -0.29f32;
    let pdx = x - px;
    let pdy = y - py;
    let pr = (pdx * pdx + pdy * pdy).sqrt();
    let planet = smoothstep(0.090, 0.078, pr);
    let bands = 0.5 + 0.5 * (pdy * 80.0 + 0.5 * noise2(pdx * 18.0, pdy * 18.0)).sin();
    let pcol = mix3([0.20, 0.26, 0.55], [0.85, 0.70, 0.95], bands);
    let ring_r = (pdx * pdx + (pdy * 3.6).powi(2)).sqrt();
    let ring = glow((ring_r - 0.16).abs(), 0.022) * (0.55 + 0.45 * (pdx * 30.0 + t).sin().abs());
    let ring_front = if pdy < 0.0 { ring } else { ring * 0.35 };
    v = (v + ring_front * 0.40 + planet * (0.25 + 0.22 * bands) + glow(pr, 0.22) * 0.12).min(1.0);
    col = mix3(col, [1.0, 0.86, 0.72], (ring_front * 0.8).min(1.0));
    col = mix3(col, pcol, (planet * 0.92).min(1.0));
    let n = 24.0f32;
    let sx = x * n + t * 5.0 * (1.0 + (y * 2.0).abs());
    let line = (1.0 - (sx - sx.floor() - 0.5).abs() * 2.0).powf(3.0);
    let fade = 1.0 - (y.abs() * 1.4).min(1.0);
    let streak = line * fade * 0.7;
    v += streak;
    col = mix3(col, [0.6, 0.8, 1.0], streak.min(1.0));
    let core = glow(y.abs(), 0.05) * 0.5;
    v += core;
    col = mix3(col, [1.0, 1.0, 0.9], (core * 0.6).min(1.0));
    let st = star_dust(x, y, t, 28.0, 3) * fade * 0.5;
    v = (v + st).min(1.0);
    col = mix3(col, [0.5, 0.7, 1.0], (st * 0.5).min(1.0));
    // lane markers
    let lm = (x * 8.0 - t * 3.0).sin().abs().powf(8.0) * fade * 0.15;
    v = (v + lm).min(1.0);
    col = mix3(col, [1.0, 1.0, 0.6], (lm * 0.6).min(1.0));
    // small asteroids drifting in the distance
    for i in 0..5 {
        let fi = i as f32;
        let h = hash2i(i, 211);
        let ax = -0.8 + h * 1.6 + 0.04 * (t * 0.15 + fi * 1.3).sin();
        let ay = -0.36 + hash2i(i, 223) * 0.5 + 0.03 * (t * 0.2 + fi).cos();
        let ar = 0.022 + 0.020 * hash2i(i, 227);
        let d = (((x - ax) * 1.2).powi(2) + (y - ay).powi(2)).sqrt();
        if d < ar {
            let shine = 1.0 - d / ar;
            v = 0.15 + shine * 0.35 + 0.15 * noise2(x * 60.0, y * 60.0).abs();
            col = mix3([0.10, 0.10, 0.16], [0.60, 0.55, 0.62], shine);
        }
    }
    // runner ship silhouette with engine glow
    let shipx = -0.18 + 0.05 * (t * 0.22).sin();
    let shipy = 0.08 + 0.03 * (t * 0.45).sin();
    let dx = x - shipx;
    let dy = y - shipy;
    let body = (dx * 0.70).powi(2) + (dy * 1.9).powi(2) < 0.050
        || (dx > -0.22 && dx < -0.02 && dy.abs() < (dx + 0.22) * 0.14);
    let wing = dx > -0.10 && dx < 0.06 && (dy.abs() - 0.035).abs() < 0.018 + (dx + 0.10) * 0.10;
    if body || wing {
        v = 0.10;
        col = [0.16, 0.17, 0.24];
        if dx > -0.16 && dx < -0.10 && dy.abs() < 0.018 {
            v = 0.62;
            col = [0.55, 0.90, 1.0];
        }
    }
    // twin engine flames trailing to the right
    if dx > 0.0 && dx < 0.34 {
        let trail = (1.0 - dx / 0.34).powf(1.6);
        let w1 = glow((dy - 0.024).abs(), 0.018 + dx * 0.06);
        let w2 = glow((dy + 0.024).abs(), 0.018 + dx * 0.06);
        let k = (w1 + w2) * trail * (0.7 + 0.3 * (t * 9.0).sin().abs()) * 0.9;
        if k > 0.02 {
            v = (v + k).min(1.0);
            col = mix3(col, [0.45, 0.85, 1.0], (k * 0.8).min(1.0));
            col = mix3(col, [1.0, 0.92, 0.65], (k * k * 0.8).min(1.0));
        }
    }
    // dust motes streaming past
    let dm = motes(x, y, t * 1.4, 18.0, 229) * 0.22;
    v = (v + dm * 0.25).min(1.0);
    col = mix3(col, [0.7, 0.85, 1.0], (dm * 0.4).min(1.0));
    (v.min(1.0), col)
}

pub fn matrix_rain(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.02, 0.10, 0.04];
    // rainy night sky gradient
    let sky = clamp01((y + 0.5) / 1.0);
    v = 0.05 + 0.07 * (1.0 - sky);
    col = mix3([0.01, 0.06, 0.04], [0.02, 0.10, 0.09], sky);
    // faint stars above the city
    let st = stars(x, y, t, 24.0, 61) * (0.05 - y).max(0.0) * 2.0;
    v = (v + st * 0.5).min(1.0);
    col = mix3(col, [0.7, 0.9, 0.85], (st * 0.6).min(1.0));
    // dark skyline with green-lit windows and antennas
    let gi = ((x + 1.0) / 0.17).floor() as i32;
    let gx0 = -1.0 + gi as f32 * 0.17;
    let bw = 0.11 + 0.045 * hash2i(gi, 11);
    let bh = 0.10 + 0.26 * hash2i(gi, 13);
    let top = 0.52 - bh;
    if x > gx0 && x < gx0 + bw && y > top {
        v = 0.07;
        col = mix3([0.012, 0.035, 0.030], [0.035, 0.085, 0.065], hash2i(gi, 17));
        let wx = (x - gx0 - 0.012) * 85.0;
        let wy = (y - top - 0.012) * 75.0;
        if wx > 0.0
            && wy > 0.0
            && wx.fract() > 0.25
            && wx.fract() < 0.75
            && wy.fract() > 0.3
            && wy.fract() < 0.7
        {
            let lit = hash2i(wx.floor() as i32 + gi * 31, wy.floor() as i32);
            if lit > 0.35 {
                let fl = 0.65 + 0.35 * (t * 3.0 + lit * 20.0).sin().abs();
                let kk = (0.42 + 0.35 * hash2i((lit * 100.0) as i32, gi)) * fl;
                v = kk.min(1.0);
                col = mix3([0.08, 0.55, 0.25], [0.45, 1.0, 0.70], lit);
            }
        }
        if y < top + 0.012 {
            v = 0.24;
            col = [0.10, 0.42, 0.28];
        }
        let cx0 = gx0 + bw * 0.5;
        if (x - cx0).abs() < 0.004 && y < top && y > top - 0.09 {
            v = 0.16;
            col = [0.05, 0.30, 0.20];
        }
        let bd = ((x - cx0).powi(2) + (y - (top - 0.09)).powi(2)).sqrt();
        if bd < 0.014 {
            let blink = 0.6 + 0.4 * (t * 3.0 + gi as f32).sin().abs();
            v = blink;
            col = [1.0, 0.22, 0.20];
        }
    }
    let cols = 28.0f32;
    let cx = (x * cols).floor() as i32;
    let speed = 0.6 + hash2i(cx, 1) * 0.8;
    let head = (t * speed + hash2i(cx, 2) * 5.0).fract();
    let yy = (y + 0.5) + head;
    let trail = if yy.fract() < 0.15 { 1.0 - yy.fract() / 0.15 } else { 0.0 };
    let k = trail * 0.9 * (0.5 + 0.5 * hash2i(cx, 3));
    v += k;
    col = mix3(col, [0.2, 1.0, 0.4], k.min(1.0));
    // bright head
    if yy.fract() < 0.03 {
        v = (v + 0.6).min(1.0);
        col = mix3(col, [0.8, 1.0, 0.85], 0.7);
    }
    let flicker = if hash2i(cx, (y * 20.0) as i32) > 0.85 { 0.15 } else { 0.0 };
    v += flicker;
    col = mix3(col, [0.4, 1.0, 0.6], flicker.min(1.0));
    // code ghosts
    let cg = motes(x, y, t * 0.4, 10.0, 47) * 0.1;
    v = (v + cg * 0.2).min(1.0);
    col = mix3(col, [0.3, 0.8, 0.5], (cg * 0.3).min(1.0));
    // foreground skyline silhouette with lit windows and antennas
    if x > gx0 && x < gx0 + bw && y > top {
        v = 0.08;
        col = mix3([0.012, 0.035, 0.030], [0.035, 0.085, 0.065], hash2i(gi, 17));
        let wx = (x - gx0 - 0.012) * 85.0;
        let wy = (y - top - 0.012) * 75.0;
        if wx > 0.0
            && wy > 0.0
            && wx.fract() > 0.25
            && wx.fract() < 0.75
            && wy.fract() > 0.3
            && wy.fract() < 0.7
        {
            let lit = hash2i(wx.floor() as i32 + gi * 31, wy.floor() as i32);
            if lit > 0.35 {
                let fl = 0.65 + 0.35 * (t * 3.0 + lit * 20.0).sin().abs();
                let kk = (0.50 + 0.35 * hash2i((lit * 100.0) as i32, gi)) * fl;
                v = kk.min(1.0);
                col = mix3([0.10, 0.60, 0.28], [0.45, 1.0, 0.70], lit);
            }
        }
        if y < top + 0.012 {
            v = 0.26;
            col = [0.10, 0.45, 0.30];
        }
        let cx0 = gx0 + bw * 0.5;
        if (x - cx0).abs() < 0.004 && y < top && y > top - 0.09 {
            v = 0.18;
            col = [0.05, 0.32, 0.20];
        }
        let bd = ((x - cx0).powi(2) + (y - (top - 0.09)).powi(2)).sqrt();
        if bd < 0.014 {
            let blink = 0.6 + 0.4 * (t * 3.0 + gi as f32).sin().abs();
            v = blink;
            col = [1.0, 0.22, 0.20];
        }
    }
    // wet street ripples and mist at the bottom
    if y > 0.36 {
        let wy = y - 0.36;
        let mist = (fbm2(x * 4.0 + t * 0.15, wy * 9.0, 3) * 0.5 + 0.5).powf(1.4);
        let ripple = (wy * 42.0 - t * 2.2 + (x * 9.0).sin() * 1.2).sin().abs().powf(10.0)
            * (1.0 - wy * 1.6).max(0.0);
        let m = mist * 0.22 + ripple * 0.32;
        v = (v * 0.75 + m).min(1.0);
        col = mix3(col, [0.18, 0.55, 0.42], (m * 0.65).min(1.0));
    }
    (v.min(1.0), col)
}

pub fn pulse_rings(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.04f32;
    let mut col = [0.03, 0.04, 0.12];
    // deep-space colour wash
    let g = clamp01(y + 0.5);
    col = mix3([0.02, 0.02, 0.10], [0.07, 0.04, 0.18], g);
    v = 0.05 + 0.04 * g;
    // nebula veils
    let nb = fbm2(x * 2.6 + t * 0.025, y * 3.2 - t * 0.02, 4) * 0.5 + 0.5;
    let neb = smoothstep(0.48, 0.82, nb) * 0.5;
    v = (v + neb * 0.22).min(1.0);
    col = mix3(col, hsv(0.70 + 0.12 * nb, 0.7, 0.85), (neb * 0.7).min(1.0));
    // stars and fine dust
    let st = stars(x, y, t, 22.0, 13) * 0.8;
    v = (v + st * 0.55).min(1.0);
    col = mix3(col, [0.85, 0.9, 1.0], (st * 0.8).min(1.0));
    let dust = star_dust(x, y, t, 36.0, 5) * 0.4;
    v = (v + dust * 0.35).min(1.0);
    col = mix3(col, [0.7, 0.8, 1.0], (dust * 0.45).min(1.0));

    let cx = 0.0f32;
    let cy = -0.01f32;
    let dx = x - cx;
    let dy = y - cy;
    let r = (dx * dx + dy * dy).sqrt();
    let ang = dy.atan2(dx);

    // radial energy rays
    let rays = (ang * 12.0 + t * 0.4).sin().abs().powf(10.0) * glow(r, 0.55) * smoothstep(0.06, 0.20, r) * 0.42;
    if rays > 0.0 {
        v = (v + rays).min(1.0);
        col = mix3(col, hsv(0.55 + 0.12 * (ang / TAU + 0.5), 0.65, 1.0), (rays * 0.8).min(1.0));
    }

    // gyroscope rings: tilted ellipses that rotate at different speeds
    for i in 0..7 {
        let fi = i as f32;
        let rr = 0.17 + fi * 0.105 + 0.012 * (t * 0.8 + fi * 1.3).sin();
        let tilt = 0.55 + 0.40 * (t * 0.22 + fi * 0.9).sin();
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = fi * 0.7 + t * (0.18 + fi * 0.03) * dir;
        let ca = a.cos();
        let sa = a.sin();
        let rx = dx * ca + dy * sa;
        let ry = (-dx * sa + dy * ca) / tilt;
        let d = (rx * rx + ry * ry).sqrt();
        let ring = glow((d - rr).abs(), 0.017) * 0.75 + glow((d - rr).abs(), 0.007) * 0.6;
        let th = ry.atan2(rx);
        let seg = (th * (7.0 + fi * 2.0) + t * (0.6 + fi * 0.2) * dir).sin().abs().powf(0.6);
        let breathe = 0.65 + 0.35 * (t * 1.1 + fi * 1.7).sin().abs();
        let k = ring * (0.35 + 0.65 * seg) * breathe;
        if k > 0.0 {
            v = (v + k * 0.75).min(1.0);
            let rc = hsv(0.52 + fi * 0.072 + 0.05 * (t * 0.3 + fi).sin(), 0.72, 1.0);
            col = mix3(col, rc, (k * 0.9).min(1.0));
        }
        // bright runner node and its short trail on each ring
        for tr in 0..4 {
            let ftr = tr as f32;
            let na = t * (1.2 + fi * 0.25) * dir + fi * 1.9 - dir * ftr * 0.085;
            let nrx = rr * na.cos();
            let nry = rr * na.sin();
            let nd = ((rx - nrx).powi(2) + (ry - nry).powi(2)).sqrt();
            let node = glow(nd, 0.045) * (1.0 - ftr * 0.22) * 0.95;
            if node > 0.0 {
                v = (v + node).min(1.0);
                let nc = if tr == 0 { [1.0, 0.96, 0.85] } else { hsv(0.52 + fi * 0.072, 0.6, 1.0) };
                col = mix3(col, nc, node.min(1.0));
            }
        }
    }

    // expanding shockwave rings
    for k in 0..2 {
        let fk = k as f32;
        let ph = (t * 0.42 + fk * 0.5).fract();
        let shr = 0.08 + ph * 0.98;
        let shock = glow((r - shr).abs(), 0.022 + ph * 0.045) * (1.0 - ph).powf(1.6) * 0.95;
        if shock > 0.0 {
            v = (v + shock * 0.7).min(1.0);
            col = mix3(col, mix3([0.45, 0.85, 1.0], [1.0, 0.55, 0.9], fk), (shock * 0.85).min(1.0));
        }
    }

    // pulsing energy core: plasma orb, halo and lens flare
    let pulse = 0.75 + 0.25 * (t * 2.4).sin().abs();
    let orb = smoothstep(0.096, 0.078, r);
    let inner = fbm2(dx * 9.0 + t * 0.5, dy * 9.0 - t * 0.4, 3) * 0.5 + 0.5;
    let core = orb * (0.60 + 0.40 * inner) * pulse;
    let halo = glow(r, 0.40) * 0.75 * pulse;
    let shell = glow((r - 0.115).abs(), 0.020) * 0.55 * pulse;
    let fl_h = glow(dy.abs(), 0.026) * glow(dx.abs(), 0.58) * 0.45;
    let fl_v = glow(dx.abs(), 0.026) * glow(dy.abs(), 0.30) * 0.38;
    v = (v + halo * 0.7 + shell * 0.7 + core * 1.05 + fl_h + fl_v).min(1.0);
    col = mix3(col, [0.40, 0.78, 1.0], (halo * 0.7 + shell * 0.8).min(1.0));
    col = mix3(col, [0.95, 0.90, 1.0], ((fl_h + fl_v) * 1.2).min(1.0));
    col = mix3(col, mix3([0.75, 0.95, 1.0], [1.0, 0.72, 0.95], inner), core.min(1.0));
    col = mix3(col, [1.0, 1.0, 0.96], (smoothstep(0.040, 0.015, r) * pulse).min(1.0));

    // orbiting sparks around the core
    for i in 0..8 {
        let fi = i as f32;
        let h = hash2i(i, 77);
        let rr = 0.24 + fi * 0.052;
        let tilt = 0.5 + 0.4 * (t * 0.3 + fi).sin();
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let na = t * (0.9 + h * 0.8) * dir + fi * 1.3;
        for tr in 0..3 {
            let ftr = tr as f32;
            let nga = na - dir * ftr * 0.10;
            let tx = rr * nga.cos();
            let ty = rr * tilt * nga.sin();
            let d = ((dx - tx).powi(2) + (dy - ty).powi(2)).sqrt();
            let spk = glow(d, 0.030) * (1.0 - ftr * 0.28) * (0.6 + 0.4 * h);
            if spk > 0.0 {
                v = (v + spk * 0.75).min(1.0);
                let c = mix3(hsv(0.52 + h * 0.35, 0.65, 1.0), [1.0, 1.0, 1.0], if tr == 0 { 0.7 } else { 0.2 });
                col = mix3(col, c, (spk * 0.9).min(1.0));
            }
        }
    }

    // drifting particles and vignette
    let m = motes(x, y, t * 1.1, 16.0, 51) * 0.4;
    v = (v + m * 0.3).min(1.0);
    col = mix3(col, [0.9, 0.85, 1.0], (m * 0.4).min(1.0));
    let vig = smoothstep(0.62, 1.05, r) * 0.38;
    v = (v * (1.0 - vig) + 0.03 * vig).min(1.0);
    (v, col)
}

pub fn dragon_fire(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.08;
    let mut col = [0.12, 0.04, 0.02];
    let n = fbm2(x * 3.0 + t * 0.4, y * 3.0 - t * 0.3, 5);
    let flames = smoothstep(0.4, 0.75, n);
    v += flames * 0.7;
    col = mix3(col, [1.0, 0.35, 0.05], (flames * 0.9).min(1.0));
    let hot = smoothstep(0.7, 0.9, n);
    v += hot * 0.4;
    col = mix3(col, [1.0, 0.9, 0.4], (hot * 0.8).min(1.0));
    let n2 = fbm2(x * 6.0 - t * 0.6, y * 6.0 + t * 0.2, 4);
    let flames2 = smoothstep(0.5, 0.8, n2) * 0.4;
    v += flames2;
    col = mix3(col, [1.0, 0.5, 0.1], (flames2 * 0.7).min(1.0));
    for i in 0..18 {
        let fi = i as f32;
        let h = hash2i(i, 11);
        let px = -0.9 + h * 1.8;
        let ph = (t * (0.5 + h * 0.4) + fi * 0.3).fract();
        let py = 0.5 - ph * 1.2;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let k = glow(d, 0.012) * (1.0 - ph) * 0.8;
        if k > 0.0 {
            v += k;
            col = mix3(col, [1.0, 0.85, 0.4], k.min(1.0));
        }
    }
    if y > 0.35 {
        let ember = glow(y - 0.4, 0.15) * 0.2 * (0.5 + 0.5 * (x * 20.0 + t * 1.0).sin().abs());
        v += ember;
        col = mix3(col, [1.0, 0.5, 0.1], (ember * 0.6).min(1.0));
    }
    // smoke
    let sm = fbm2(x * 3.0 + t * 0.2, y * 4.0 + 2.0, 3) * 0.5 + 0.5;
    let sm = sm * 0.12 * (0.5 - y).max(0.0);
    v = (v + sm).min(1.0);
    col = mix3(col, [0.3, 0.3, 0.35], (sm * 0.5).min(1.0));
    (v.min(1.0), col)
}

pub fn comet_storm(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05;
    let mut col = [0.02, 0.04, 0.12];
    let st = stars(x, y, t, 24.0, 9) * 0.8;
    let dust = star_dust(x, y, t, 36.0, 5) * 0.5;
    v += st + dust * 0.5;
    col = mix3(col, [0.8, 0.88, 1.0], (st + dust * 0.5).min(1.0));
    for i in 0..26 {
        let fi = i as f32;
        let h = hash2i(i, 5);
        let speed = 0.9 + h * 0.6;
        let phase = (t * speed + fi * 0.37).fract();
        let sx = -0.9 + h * 1.8 - phase * 1.2;
        let sy = 0.5 - phase * 1.6;
        let dx = x - sx;
        let dy = y - sy;
        let along = dx * 0.7 + dy * 0.7;
        let perp = (dx * 0.7 - dy * 0.7).abs();
        if along > 0.0 && along < 0.35 {
            let k = glow(perp, 0.012) * (1.0 - phase) * 1.2 * (1.0 - along / 0.35);
            if k > 0.0 {
                v += k;
                col = mix3(col, [1.0, 0.9, 0.7], k.min(1.0));
            }
        }
        if phase < 0.12 {
            let hd = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
            let hk = glow(hd, 0.025) * (1.0 - phase / 0.12);
            if hk > 0.0 {
                v += hk;
                col = mix3(col, [1.0, 1.0, 0.9], hk.min(1.0));
            }
        }
    }
    let hg = glow(y - 0.4, 0.15) * 0.2 * (0.6 + 0.4 * (x * 3.0 + t * 0.2).sin().abs());
    v += hg;
    col = mix3(col, [0.4, 0.5, 0.7], (hg * 0.5).min(1.0));
    // dust
    let ds = star_dust(x, y, t, 40.0, 59) * 0.15;
    v = (v + ds * 0.2).min(1.0);
    col = mix3(col, [0.6, 0.7, 0.9], (ds * 0.3).min(1.0));
    (v.min(1.0), col)
}
