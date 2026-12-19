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
    // deep space nebula backdrop
    let mut v = 0.06 + 0.05 * clamp01((y + 0.5) / 1.0);
    let mut col = [0.03, 0.03, 0.10];
    let nb = fbm2(x * 2.6 + t * 0.025, y * 3.2 - t * 0.02, 4) * 0.5 + 0.5;
    let neb = smoothstep(0.42, 0.80, nb) * 0.55;
    v = (v + neb * 0.35).min(1.0);
    col = mix3(col, hsv(0.66 + 0.14 * nb + t * 0.02, 0.62, 0.95), (neb * 0.75).min(1.0));
    let st = stars(x, y, t, 26.0, 21) * smoothstep(0.15, 0.9, r) * 0.7;
    v = (v + st).min(1.0);
    col = mix3(col, [0.8, 0.85, 1.0], (st * 0.6).min(1.0));
    // distant ringed planet
    let pdx = x + 0.56;
    let pdy = y + 0.32;
    let pr = (pdx * pdx + pdy * pdy).sqrt();
    let planet = smoothstep(0.075, 0.062, pr);
    let pbands = 0.5 + 0.5 * (pdy * 90.0 + 0.5 * noise2(x * 20.0, y * 20.0)).sin();
    let ring_r = (pdx * pdx + (pdy * 3.6).powi(2)).sqrt();
    let pring = glow((ring_r - 0.14).abs(), 0.02) * 0.6;
    v = (v + pring * 0.35 + planet * 0.5).min(1.0);
    col = mix3(col, [0.85, 0.75, 0.95], (pring * 0.7).min(1.0));
    col = mix3(col, mix3([0.22, 0.24, 0.50], [0.85, 0.70, 0.90], pbands), (planet * 0.9).min(1.0));
    // gate structure: segmented torus ring and struts
    let torus = (1.0 - smoothstep(0.020, 0.048, (r - 0.5).abs())) * 0.85;
    let seg = 0.55 + 0.45 * (spin * 6.0).sin().abs();
    let ring = glow((r - 0.5).abs(), 0.04) * seg;
    v = (v + ring * (1.0 - smoothstep(0.0, 0.9, r)) * 0.8 + torus * 0.35).min(1.0);
    col = mix3(col, [0.10, 0.09, 0.18], (torus * 0.9).min(1.0));
    col = mix3(col, [0.6, 0.4, 1.0], (ring * 0.9).min(1.0));
    // eight radial pylons / struts
    let spoke = (ang * 4.0 + t * 0.25).sin().abs().powf(26.0)
        * smoothstep(0.10, 0.20, r)
        * (1.0 - smoothstep(0.56, 0.66, r));
    let strut = (ang * 4.0 + t * 0.25 + std::f32::consts::FRAC_PI_2).cos().abs().powf(30.0)
        * smoothstep(0.10, 0.20, r)
        * (1.0 - smoothstep(0.56, 0.66, r));
    let pk = (spoke + strut).min(1.0);
    if pk > 0.02 {
        v = (v * (1.0 - pk) + (0.22 + 0.16 * (r * 30.0 + t * 2.0).sin().abs()) * pk).min(1.0);
        col = mix3(col, [0.35, 0.30, 0.55], pk.min(1.0));
        let rivet = ((r * 40.0 - t * 2.0).sin().abs().powf(8.0)) * pk * 0.5;
        v = (v + rivet).min(1.0);
        col = mix3(col, [0.9, 0.8, 1.0], rivet.min(1.0));
    }
    let photon = glow((r - 0.16).abs(), 0.015) * (0.6 + 0.4 * (spin * 12.0).sin().abs()) * 0.5;
    v = (v + photon).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (photon * 0.7).min(1.0));
    let lens = smoothstep(0.12, 0.35, r)
        * (1.0 - smoothstep(0.35, 0.7, r))
        * (0.3 + 0.7 * (spin * 8.0).sin().abs())
        * 0.25;
    v = (v + lens).min(1.0);
    col = mix3(col, [0.7, 0.75, 1.0], (lens * 0.5).min(1.0));
    // energy arcs
    let ea = star_dust(x, y, t * 0.9, 10.0, 63) * 0.1 * (0.5 - r).max(0.0);
    v = (v + ea * 0.2).min(1.0);
    col = mix3(col, [0.8, 0.7, 1.0], (ea * 0.3).min(1.0));
    // approaching ship with engine glow
    let sx = -0.30 + 0.10 * (t * 0.25).sin();
    let sy = 0.24 + 0.04 * (t * 0.5).sin();
    let dx = x - sx;
    let dy = y - sy;
    let hull = (dx * 0.8).powi(2) + (dy * 2.4).powi(2) < 0.022
        || (dx > 0.0 && dx < 0.14 && dy.abs() < 0.030 - dx * 0.14);
    if hull {
        v = 0.10;
        col = [0.17, 0.16, 0.26];
        if dx > -0.05 && dx < 0.01 && dy.abs() < 0.012 {
            v = 0.60;
            col = [0.60, 0.90, 1.0];
        }
    }
    if dx > -0.24 && dx < 0.0 {
        let trail = (1.0 - (-dx) / 0.24).powf(1.5);
        let w = glow(dy.abs(), 0.012 + (-dx) * 0.05);
        let fk = w * trail * (0.7 + 0.3 * (t * 9.0).sin().abs());
        if fk > 0.02 {
            v = (v + fk * 0.8).min(1.0);
            col = mix3(col, [0.6, 0.85, 1.0], (fk * 0.8).min(1.0));
        }
    }
    // floating particles
    let pm = motes(x, y, t * 1.3, 16.0, 67) * 0.2;
    v = (v + pm * 0.25).min(1.0);
    col = mix3(col, [0.75, 0.7, 1.0], (pm * 0.4).min(1.0));
    (v.min(1.0), col)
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
    // venue haze
    let haze = fbm2(x * 2.2 + t * 0.05, y * 2.8 - t * 0.03, 4) * 0.5 + 0.5;
    v = (v + smoothstep(0.4, 0.8, haze) * 0.22).min(1.0);
    col = mix3(col, [0.12, 0.08, 0.22], (haze * 0.5).min(1.0));
    // disco ball hanging from the ceiling
    let bx = 0.0f32;
    let by = -0.36f32;
    let bdx = x - bx;
    let bdy = y - by;
    let br = (bdx * bdx + bdy * bdy).sqrt();
    let ball = smoothstep(0.105, 0.092, br);
    if (x).abs() < 0.006 && y < by - 0.09 && y > -0.5 {
        v = 0.22;
        col = [0.35, 0.35, 0.45];
    }
    if ball > 0.0 {
        let ux = bdx / 0.098;
        let uy = bdy / 0.098;
        let tile_x = (ux * 6.0 + t * 0.6).floor();
        let tile_y = (uy * 6.0 - t * 0.4).floor();
        let tile = if ((tile_x + tile_y) as i32) & 1 == 0 { 0.55 } else { 0.25 };
        let glint = hash2i(tile_x as i32 * 7, tile_y as i32 * 13 + (t * 0.8).floor() as i32);
        let spark = if glint > 0.78 { 0.75 + 0.25 * (t * 8.0 + glint).sin().abs() } else { 0.0 };
        v = (v * (1.0 - ball) + (0.35 + tile * 0.5 + spark) * ball).min(1.0);
        col = mix3(col, hsv(0.72 + glint * 0.25, 0.45, 1.0), ball.min(1.0));
        col = mix3(col, [1.0, 1.0, 1.0], (ball * spark * 0.8).min(1.0));
        let halo = glow(br, 0.22) * 0.20;
        v = (v + halo).min(1.0);
    }
    // rainbow beams fan out from the central prism
    let pr = (x * x + (y - 0.02).powi(2)).sqrt();
    let ang = (y - 0.02).atan2(x);
    let beams = (ang * 7.0 - t * 0.6).sin().abs().powf(14.0)
        * smoothstep(0.09, 0.22, pr)
        * (1.0 - smoothstep(0.55, 1.0, pr));
    let rainbow = hsv((ang / std::f32::consts::PI + 0.5 + t * 0.05).fract(), 0.85, 1.0);
    v = (v + beams * 0.55).min(1.0);
    col = mix3(col, rainbow, (beams * 0.85).min(1.0));
    // central glass prism
    let px = x;
    let py = y - 0.02;
    let tri = py > -0.11 && py < 0.12 && px.abs() < (py + 0.11) * 0.62 && px.abs() < (0.12 - py) * 0.62;
    if tri {
        let edge = ((py + 0.11 - px.abs() / 0.62).abs().min((0.12 - py - px.abs() / 0.62).abs())) * 2.2;
        let inner = hsv((px * 2.5 + py * 1.2 + t * 0.2).fract(), 0.65, 1.0);
        v = 0.55 + 0.35 * (1.0 - edge.min(1.0));
        col = mix3([0.85, 0.95, 1.0], inner, 0.65);
    }
    // sweeping laser lines across the venue
    for i in 0..3 {
        let fi = i as f32;
        let sw = 0.55 * (t * (0.7 + fi * 0.23) + fi * 2.1).sin();
        let yl = -0.10 + fi * 0.10 + sw * (0.35 + 0.25 * x);
        let lk = glow((y - yl).abs(), 0.012) * (0.6 + 0.4 * (t * 3.0 + fi).sin().abs());
        v = (v + lk * 0.5).min(1.0);
        col = mix3(col, hsv(0.55 + fi * 0.18, 0.8, 1.0), (lk * 0.85).min(1.0));
    }
    // stage floor with lit tiles
    if y > 0.30 {
        let wy = y - 0.30;
        let persp = 0.20 / (wy + 0.10);
        let tx = x * persp + t * 0.15;
        let tz = persp * 1.5 - t * 0.7;
        let tile = ((tx.floor() + tz.floor()) as i32) & 1;
        let fxx = (tx - tx.floor() - 0.5).abs() * 2.0;
        let fzz = (tz - tz.floor() - 0.5).abs() * 2.0;
        let edge = (1.0 - smoothstep(0.80, 0.98, fxx.max(fzz))) * 0.45;
        let pulse = 0.5 + 0.5 * (t * 2.4 + tx + tz).sin();
        let base = if tile == 0 { 0.10 + 0.12 * pulse } else { 0.04 };
        let floor = (0.06 + base + edge * (0.5 + 0.5 * pulse)) * (1.0 - wy * 0.7);
        v = (v * (1.0 - smoothstep(0.0, 0.05, wy)) + floor).min(1.0);
        col = mix3(col, hsv(0.72 + edge * 0.25 + t * 0.03, 0.8, 1.0), (base * 2.0 + edge).min(1.0));
    }
    // crowd silhouettes along the bottom edge
    for i in 0..16 {
        let fi = i as f32;
        let hx = -0.98 + fi * 0.13 + 0.04 * hash2i(i, 301);
        let bounce = 0.018 * (t * (2.2 + hash2i(i, 307) * 1.8) + fi * 1.3).sin().abs();
        let hy = 0.40 + 0.03 * hash2i(i, 311) - bounce;
        let head = ((x - hx).powi(2) + ((y - hy) * 1.1).powi(2)).sqrt() < 0.030;
        let shoulders = (y - hy - 0.05).abs() < 0.055 && (x - hx).abs() < 0.048 && y > hy + 0.02;
        let arm = ((x - hx - 0.035).abs() < 0.010 && (y - hy + 0.050).abs() < 0.050)
            || ((x - hx + 0.035).abs() < 0.010 && (y - hy + 0.045).abs() < 0.045);
        if head || shoulders || arm {
            v = 0.05;
            col = [0.045, 0.035, 0.085];
            if head && (y - hy) < -0.005 && (x - hx).abs() < 0.010 {
                v = 0.12;
                col = hsv(0.72, 0.5, 0.7);
            }
        }
    }
    // confetti and prism shards
    let st = star_dust(x, y, t, 26.0, 3) * 0.3;
    v = (v + st * 0.7).min(1.0);
    col = mix3(col, [0.8, 0.85, 1.0], (st * 0.4).min(1.0));
    let sh = motes(x, y, t * 1.1, 10.0, 73) * 0.16;
    v = (v + sh * 0.25).min(1.0);
    col = mix3(col, hsv((x * 0.7 + y * 0.5 + t * 0.2).fract(), 0.75, 1.0), (sh * 0.5).min(1.0));
    (v.min(1.0), col)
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
