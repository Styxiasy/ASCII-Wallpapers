//! Energetic scenes, part 4.

use crate::mathx::*;
use crate::scenes::{motes, rain_layer, star_dust, stars, Out};

pub fn robo_factory(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.05, 0.07, 0.12];
    let grid = ((x * 14.0).sin().abs() * (y * 14.0).sin().abs()).powf(4.0);
    v += grid * 0.3;
    col = mix3(col, [0.3, 0.5, 0.7], (grid * 0.5).min(1.0));
    // sparks
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i, 7);
        let px = -0.9 + h * 1.8;
        let ph = (t * (0.6 + h * 0.3) + fi * 0.4).fract();
        let py = 0.4 - ph * 0.9;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let k = glow(d, 0.012) * (1.0 - ph) * 0.6;
        if k > 0.0 {
            v += k;
            col = mix3(col, [1.0, 0.85, 0.4], k.min(1.0));
        }
    }
    // conveyor belt
    let belt = glow(y - 0.35, 0.04) * 0.4;
    v += belt;
    col = mix3(col, [0.6, 0.5, 0.3], (belt * 0.6).min(1.0));
    let rivet = (x * 20.0 - t * 4.0).sin().abs().powf(12.0) * belt * 0.5;
    v += rivet;
    col = mix3(col, [0.9, 0.8, 0.5], rivet.min(1.0));
    // factory lights
    let fl = motes(x, y, t * 0.6, 6.0, 61) * 0.12 * (0.3 - y).max(0.0);
    v = (v + fl * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.6], (fl * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn jump_gate(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt();
    let ang = y.atan2(x);
    let spin = ang - t * 0.8;
    let ring = glow((r - 0.5).abs(), 0.04) * (0.6 + 0.4 * (spin * 6.0).sin().abs());
    let v = (0.06 + ring * (1.0 - smoothstep(0.0, 0.9, r)) + 0.1 * (1.0 - smoothstep(0.0, 0.15, r))).min(1.0);
    let col = mix3([0.02, 0.02, 0.06], [0.6, 0.4, 1.0], (ring * 0.9).min(1.0));
    let st = stars(x, y, t, 26.0, 21) * smoothstep(0.15, 0.9, r) * 0.7;
    let v = (v + st).min(1.0);
    let col = mix3(col, [0.8, 0.85, 1.0], (st * 0.6).min(1.0));
    let photon = glow((r - 0.16).abs(), 0.015) * (0.6 + 0.4 * (spin * 12.0).sin().abs()) * 0.5;
    let v = (v + photon).min(1.0);
    let col = mix3(col, [1.0, 0.9, 0.7], (photon * 0.7).min(1.0));
    let lens = smoothstep(0.12, 0.35, r) * (1.0 - smoothstep(0.35, 0.7, r)) * (0.3 + 0.7 * (spin * 8.0).sin().abs()) * 0.25;
    let v = (v + lens).min(1.0);
    let col = mix3(col, [0.7, 0.75, 1.0], (lens * 0.5).min(1.0));
    // energy arcs
    let ea = star_dust(x, y, t * 0.9, 10.0, 63) * 0.1 * (0.5 - r).max(0.0);
    let vv = (v + ea * 0.2).min(1.0);
    let cc = mix3(col, [0.8, 0.7, 1.0], (ea * 0.3).min(1.0));
    (vv, cc)
}

pub fn skyline_traffic(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.03, 0.05, 0.14];
    let md = ((x + 0.55).powi(2) + (y + 0.34).powi(2)).sqrt();
    let moon = smoothstep(0.07, 0.06, md) + glow(md, 0.3) * 0.3;
    v += moon;
    col = mix3(col, [0.95, 0.97, 1.0], moon.min(1.0));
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
                if fx > 0.22 && fx < 0.78 && fy > 0.25 && fy < 0.72 && lit > 0.42 {
                    v = 0.55 + 0.35 * hash2i(wx.floor() as i32, i as i32);
                    let warm = hash2i(wy.floor() as i32, i as i32 + 9);
                    col = mix3([1.0, 0.78, 0.40], [0.55, 0.85, 1.0], warm);
                }
                if bh > 0.45 && (x - (bx + bw * 0.5)).abs() < 0.008 && y < top + 0.04 {
                    let blink = ((t * (1.5 + hash2i(i, 9)) + i as f32).sin() * 0.5 + 0.5).powf(6.0);
                    v = (v + blink * 0.8).min(1.0);
                    col = mix3(col, [1.0, 0.2, 0.2], blink.min(1.0));
                }
            }
        }
    }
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
    // traffic trails
    let tt = motes(x, y, t * 1.2, 8.0, 67) * 0.1 * smoothstep(0.0, 0.4, y);
    v = (v + tt * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.6, 0.3], (tt * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn lightning_field(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.04;
    let mut col = [0.03, 0.05, 0.12];
    let storm = fbm2(x * 2.0 + t * 0.1, y * 3.0 + 5.0, 4) * 0.5 + 0.5;
    v += storm * 0.15;
    col = mix3(col, [0.18, 0.22, 0.32], (storm * 0.5).min(1.0));
    let bolt_phase = (t * 0.4).fract();
    if bolt_phase < 0.12 {
        let flash = (1.0 - bolt_phase / 0.12) * 0.9;
        v += flash * 0.5;
        col = mix3(col, [1.0, 1.0, 1.0], flash.min(1.0));
    }
    let mut bx = 0.0f32;
    let mut by = -0.5f32;
    let mut prev = (bx, by);
    for i in 0..14 {
        let fi = i as f32;
        let h = hash2i(i, 17);
        let step = 0.11;
        bx += (h - 0.5) * 0.30;
        by += step;
        if prev.1 <= y && y < by {
            let frac = (y - prev.1) / (by - prev.1);
            let lx = prev.0 + (bx - prev.0) * frac;
            let d = (x - lx).abs();
            let k = glow(d, 0.018) * (0.6 + 0.4 * (t * 2.0 + fi).sin().abs());
            if k > 0.0 {
                v += k;
                col = mix3(col, [0.85, 0.92, 1.0], k.min(1.0));
            }
            if h > 0.6 && i > 3 {
                let branch_x = lx + (h - 0.5) * 0.3;
                let bd = (x - branch_x).abs() + (y - by).abs() * 0.5;
                let bk = glow(bd, 0.022) * 0.5;
                if bk > 0.0 {
                    v += bk;
                    col = mix3(col, [0.85, 0.92, 1.0], (bk * 0.7).min(1.0));
                }
            }
        }
        prev = (bx, by);
    }
    if by > 0.3 {
        let gd = ((x - bx).powi(2) + (y - 0.4).powi(2)).sqrt();
        let gk = glow(gd, 0.25) * 0.3 * (1.0 - bolt_phase.min(0.12) / 0.12);
        v += gk;
        col = mix3(col, [0.9, 0.95, 1.0], (gk * 0.6).min(1.0));
    }
    for i in 0..2 {
        let (k, _) = rain_layer(x, y, t, 20.0 + i as f32 * 12.0, 0.25, 3.0 + i as f32, 300 + i, 0.7);
        if k > 0.0 {
            v += k * 0.4;
            col = mix3(col, [0.6, 0.7, 0.85], (k * 0.5).min(1.0));
        }
    }
    // rain mist
    let rm = motes(x, y, t * 0.7, 14.0, 71) * 0.1 * smoothstep(0.0, 0.5, y);
    v = (v + rm * 0.2).min(1.0);
    col = mix3(col, [0.7, 0.8, 0.9], (rm * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn prism_rave(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.04, 0.05, 0.12];
    let a = t * 0.3;
    let rx = x * a.cos() - y * a.sin();
    let ry = x * a.sin() + y * a.cos();
    let n = fbm2(rx * 4.0, ry * 4.0, 4) * 0.5 + 0.5;
    v += smoothstep(0.4, 0.7, n) * 0.5;
    col = mix3(col, hsv(n, 0.9, 1.0), (n * 0.6).min(1.0));
    let beam = ((rx * 8.0 + ry * 3.0 - t * 2.0).sin() * 0.5 + 0.5).powf(10.0) * 0.6;
    v += beam;
    col = mix3(col, [1.0, 1.0, 0.95], beam.min(1.0));
    let st = star_dust(rx, ry, t, 26.0, 3) * 0.3;
    v = (v + st).min(1.0);
    col = mix3(col, [0.8, 0.85, 1.0], (st * 0.4).min(1.0));
    // prism shards
    let sh = motes(rx, ry, t * 1.1, 10.0, 73) * 0.12;
    v = (v + sh * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.9, 1.0], (sh * 0.3).min(1.0));
    (v, col)
}

pub fn rocket_launch(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.03, 0.04, 0.12];
    let phase = (t * 0.25).fract();
    let rx = -0.1 + 0.05 * (t * 0.5).sin();
    let ry = 0.4 - phase * 1.0;
    let rocket = glow(((x - rx).powi(2) + (y - ry).powi(2) * 2.0).sqrt(), 0.04) * 0.9;
    v += rocket;
    col = mix3(col, [0.9, 0.9, 0.95], rocket.min(1.0));
    // flame
    if y > ry {
        let flame = glow((x - rx).abs(), 0.03) * glow(y - ry, 0.15) * (0.6 + 0.4 * (t * 8.0).sin().abs()) * 0.8;
        v += flame;
        col = mix3(col, [1.0, 0.5, 0.15], flame.min(1.0));
    }
    // smoke trail
    let smoke = (y - ry).max(0.0) * 0.3 * (0.5 + 0.5 * (x * 12.0 + t * 2.0).sin().abs());
    v += smoke * 0.2;
    col = mix3(col, [0.5, 0.5, 0.55], (smoke * 0.3).min(1.0));
    let st = star_dust(x, y, t, 22.0, 5) * (0.5 - y).max(0.0) * 2.0;
    v = (v + st * 0.4).min(1.0);
    col = mix3(col, [0.7, 0.8, 1.0], (st * 0.4).min(1.0));
    // exhaust sparks
    let es = motes(x, y, t * 2.0, 12.0, 79) * 0.12 * (y - ry).max(0.0);
    v = (v + es * 0.25).min(1.0);
    col = mix3(col, [1.0, 0.7, 0.3], (es * 0.35).min(1.0));
    (v.min(1.0), col)
}
