//! Energetic scenes, part 1b.

use crate::mathx::*;
use crate::scenes::{motes, star_dust, stars, Out};

pub fn cyber_circuit(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.05f32;
    let mut col = [0.02, 0.05, 0.12];
    // board gradient + soft glow haze
    let g = clamp01(y + 0.5);
    col = mix3([0.015, 0.03, 0.08], [0.03, 0.07, 0.14], g);
    v = 0.05 + 0.04 * g;
    let haze = glow(((x * 0.55).powi(2) + y * y).sqrt(), 0.85) * 0.22;
    v = (v + haze).min(1.0);
    col = mix3(col, [0.04, 0.22, 0.30], (haze * 1.2).min(1.0));
    let st = star_dust(x, y, t, 30.0, 5) * 0.35;
    v = (v + st * 0.4).min(1.0);
    col = mix3(col, [0.5, 0.8, 1.0], (st * 0.5).min(1.0));

    // keep a clean halo around the chip
    let mask = 1.0 - smoothstep(0.21, 0.17, x.abs()) * smoothstep(0.20, 0.16, y.abs());

    // horizontal bus traces
    let ly = (y - 0.035) / 0.07;
    let li = ly.floor() as i32;
    let lf = ly - li as f32;
    let dhy = (lf - 0.5).abs() * 0.07;
    let cx = (x + 1.0) / 0.17;
    let ci = cx.floor() as i32;
    let cf = cx - cx.floor();
    let hh = hash2i(ci * 3 + 5, li * 13 + 7);
    let onh: f32 = if hh > 0.28 { 1.0 } else { 0.0 };
    let segh = smoothstep(0.0, 0.08, cf) * smoothstep(1.0, 0.92, cf);
    let ph = ((x * 5.0 - t * (1.4 + hh * 1.6) + hh * 9.0).sin().abs()).powf(10.0);
    let hmask = glow(dhy, 0.008) * 0.9 + glow(dhy, 0.0035) * 0.6;
    let th = hmask * onh * segh * mask;

    // vertical bus traces
    let lx = (x + 0.015) / 0.11;
    let lxi = lx.floor() as i32;
    let lxf = lx - lxi as f32;
    let dvx = (lxf - 0.5).abs() * 0.11;
    let cyy = (y + 0.5) / 0.14;
    let cyi = cyy.floor() as i32;
    let cfy = cyy - cyy.floor();
    let hv = hash2i(lxi * 11 + 3, cyi * 7 + 19);
    let onv: f32 = if hv > 0.32 { 1.0 } else { 0.0 };
    let segv = smoothstep(0.0, 0.10, cfy) * smoothstep(1.0, 0.90, cfy);
    let pv = ((y * 7.0 - t * (1.6 + hv * 1.8) + hv * 13.0).sin().abs()).powf(10.0);
    let vmask = glow(dvx, 0.008) * 0.9 + glow(dvx, 0.0035) * 0.6;
    let tv = vmask * onv * segv * mask;

    let tr = th.max(tv);
    if tr > 0.0 {
        let base = tr * 0.42;
        let spark = (th * ph + tv * pv).max(0.0) * mask;
        v = (v + base + spark * 0.95).min(1.0);
        col = mix3(col, [0.10, 0.82, 1.0], (base * 0.9 + spark * 0.5).min(1.0));
        col = mix3(col, [0.80, 1.0, 0.85], (spark * 0.9).min(1.0));
    }
    // solder pads at live intersections
    let via = glow(dhy.max(dvx), 0.020) * onh * onv * segh * segv * mask;
    if via > 0.0 {
        let pulse = 0.55 + 0.45 * (t * 2.2 + x * 5.0 + y * 5.0).sin().abs();
        let k = via * pulse;
        v = (v + k * 0.8).min(1.0);
        col = mix3(col, [1.0, 0.45, 0.95], (k * 0.9).min(1.0));
    }

    // central processor chip
    let ax = x.abs();
    let ay = y.abs();
    let body = smoothstep(0.180, 0.172, ax) * smoothstep(0.160, 0.152, ay);
    if body > 0.0 {
        v = (v * (1.0 - body * 0.85) + body * 0.14).min(1.0);
        col = mix3(col, [0.04, 0.09, 0.16], (body * 0.9).min(1.0));
    }
    let b1 = glow((ax - 0.174).abs(), 0.011) * smoothstep(0.162, 0.154, ay);
    let b2 = glow((ay - 0.154).abs(), 0.011) * smoothstep(0.182, 0.174, ax);
    let border = b1.max(b2);
    if border > 0.0 {
        let pb = 0.70 + 0.30 * (t * 2.0).sin().abs();
        v = (v + border * pb).min(1.0);
        col = mix3(col, [0.20, 0.95, 1.0], (border * pb).min(1.0));
    }
    // gold pins on all four sides
    for j in 0..9 {
        let fi = j as f32;
        let px = -0.136 + fi * 0.034;
        let pin_tb = glow((x - px).abs(), 0.007) * smoothstep(0.154, 0.160, ay) * smoothstep(0.192, 0.184, ay);
        let py = -0.128 + fi * 0.032;
        let pin_lr = glow((y - py).abs(), 0.007) * smoothstep(0.174, 0.180, ax) * smoothstep(0.212, 0.204, ax);
        let pin = pin_tb.max(pin_lr);
        if pin > 0.0 {
            let pp = 0.65 + 0.35 * (t * 3.0 + fi * 0.8).sin().abs();
            v = (v + pin * pp * 0.85).min(1.0);
            col = mix3(col, [1.0, 0.80, 0.35], (pin * pp).min(1.0));
        }
    }
    // inner die with tiny logic cells
    let die = smoothstep(0.108, 0.100, ax) * smoothstep(0.098, 0.090, ay);
    if die > 0.0 {
        let gx = (x + 0.3) / 0.030;
        let gy2 = (y + 0.3) / 0.030;
        let hc = hash2i(gx.floor() as i32, gy2.floor() as i32 + 9);
        let fx = gx - gx.floor();
        let fy = gy2 - gy2.floor();
        let cell: f32 = if hc > 0.40 && fx > 0.18 && fx < 0.82 && fy > 0.18 && fy < 0.82 { 1.0 } else { 0.0 };
        let blink = 0.55 + 0.45 * (t * (1.0 + hc * 2.0) + hc * 17.0).sin().abs();
        let dc = if hc > 0.82 { hsv(0.86, 0.6, 1.0) } else { hsv(0.52, 0.7, 1.0) };
        v = (v * (1.0 - die * 0.6) + die * (0.10 + cell * blink * 0.42)).min(1.0);
        col = mix3(mix3(col, [0.03, 0.10, 0.15], die), dc, (cell * blink * die * 0.9).min(1.0));
    }
    // chip glow, ring pulses and bright core
    let cd = (x * x + (y * 1.08).powi(2)).sqrt();
    let pulse = 0.75 + 0.25 * (t * 2.4).sin().abs();
    let core = smoothstep(0.050, 0.028, cd) * pulse;
    let halo = glow(cd, 0.15) * 0.65 * pulse;
    let cheb = ax.max(ay);
    let rph = (cheb * 3.6 - t * 1.4).fract();
    let ring = smoothstep(0.0, 0.05, rph) * smoothstep(0.20, 0.08, rph) * smoothstep(0.19, 0.26, cheb) * 0.55;
    v = (v + core * 1.0 + halo * 0.55 + ring * 0.55).min(1.0);
    col = mix3(col, [0.35, 0.85, 1.0], (halo * 0.7 + ring * 0.8).min(1.0));
    col = mix3(col, [0.95, 1.0, 1.0], core.min(1.0));

    // auxiliary chips in the corners
    for (mx, my, mw, mh, hue) in [
        (-0.66f32, -0.30f32, 0.11f32, 0.085f32, 0.52f32),
        (0.64f32, -0.27f32, 0.13f32, 0.10f32, 0.86f32),
        (-0.62f32, 0.28f32, 0.12f32, 0.08f32, 0.33f32),
        (0.66f32, 0.31f32, 0.10f32, 0.08f32, 0.12f32),
    ] {
        let dxm = (x - mx).abs();
        let dym = (y - my).abs();
        let mbody = smoothstep(mw, mw - 0.008, dxm) * smoothstep(mh, mh - 0.008, dym);
        let mbor = glow((dxm - mw).abs(), 0.010).max(glow((dym - mh).abs(), 0.010))
            * smoothstep(mw + 0.02, mw + 0.004, dxm) * smoothstep(mh + 0.02, mh + 0.004, dym);
        if mbody > 0.0 {
            let dot = glow(((dxm - mw * 0.45).powi(2) + (dym - mh * 0.35).powi(2)).sqrt(), 0.018)
                * (0.5 + 0.5 * (t * 2.5 + hue * 10.0).sin().abs());
            v = (v * (1.0 - mbody * 0.8) + mbody * (0.14 + dot * 0.8)).min(1.0);
            col = mix3(mix3(col, [0.04, 0.08, 0.14], mbody), hsv(hue, 0.65, 1.0), (dot * mbody).min(1.0));
        }
        if mbor > 0.0 {
            v = (v + mbor * 0.55).min(1.0);
            col = mix3(col, hsv(hue, 0.70, 1.0), (mbor * 0.9).min(1.0));
        }
    }
    // traveling data streams above the board
    let ds = ((x * 18.0 - t * 4.0).sin().abs().powf(7.0)) * 0.10 * (1.0 - (y * 2.0).abs().min(1.0)) * (1.0 - mask);
    v = (v + ds).min(1.0);
    col = mix3(col, [0.3, 1.0, 0.65], (ds * 0.6).min(1.0));
    let m = motes(x, y, t * 1.1, 14.0, 23) * 0.35;
    v = (v + m * 0.35).min(1.0);
    col = mix3(col, [0.6, 0.95, 1.0], (m * 0.45).min(1.0));
    (v.min(1.0), col)
}

pub fn laser_horizon(x: f32, y: f32, t: f32) -> Out {
    let hz = 0.06f32;
    let mut v = 0.06f32;
    let mut col = [0.04, 0.02, 0.14];

    // night sky: gradient, nebula, stars and a ringed moon
    if y < hz {
        let g = clamp01((y + 0.5) / (hz + 0.5));
        col = mix3([0.025, 0.02, 0.11], [0.20, 0.06, 0.36], g.powf(1.5));
        v = 0.07 + 0.10 * g;
        let nb = fbm2(x * 2.2 + t * 0.025, y * 3.4 + 2.0, 4) * 0.5 + 0.5;
        let neb = smoothstep(0.50, 0.84, nb) * 0.45;
        v = (v + neb * 0.20).min(1.0);
        col = mix3(col, hsv(0.78 + 0.10 * nb, 0.65, 0.9), (neb * 0.65).min(1.0));
        let st = stars(x, y, t, 24.0, 9) * 0.9;
        let dust = star_dust(x, y, t, 38.0, 13) * 0.5;
        v = (v + st * 0.55 + dust * 0.30).min(1.0);
        col = mix3(col, [0.85, 0.88, 1.0], (st * 0.75 + dust * 0.4).min(1.0));

        // ringed moon
        let mdx = x + 0.57;
        let mdy = y + 0.30;
        let mr = (mdx * mdx + mdy * mdy).sqrt();
        let rrx = mdx * 0.92 + mdy * 0.39;
        let rry = (-mdx * 0.39 + mdy * 0.92) * 3.4;
        let rd = (rrx * rrx + rry * rry).sqrt();
        let ring_base = glow((rd - 0.112).abs(), 0.014) + glow((rd - 0.135).abs(), 0.008) * 0.7;
        let halo = glow(mr, 0.22) * 0.35;
        v = (v + halo * 0.6 + ring_base * 0.40).min(1.0);
        col = mix3(col, [0.75, 0.60, 0.95], (halo * 0.7).min(1.0));
        col = mix3(col, [1.0, 0.78, 0.88], (ring_base * 0.5).min(1.0));
        let moon = smoothstep(0.066, 0.056, mr);
        let maria = fbm2(x * 16.0 + 4.0, y * 16.0 + 2.0, 2) * 0.5 + 0.5;
        let mcol = mix3([0.72, 0.70, 0.86], [1.0, 0.95, 0.90], maria * 0.7);
        v = (v * (1.0 - moon * 0.92) + moon * (0.78 + halo * 0.3)).min(1.0);
        col = mix3(col, mcol, (moon * 0.95).min(1.0));
        // front arc of the ring crosses the moon
        let front = ring_base * moon * smoothstep(-0.012, 0.012, mdy) * 0.9;
        v = (v + front).min(1.0);
        col = mix3(col, [1.0, 0.85, 0.92], front.min(1.0));

        // distant skyline silhouette on the horizon
        for i in 0..24 {
            let fi = i as f32;
            let h0 = hash2i(i, 511);
            let h1 = hash2i(i, 512);
            let xc = -0.98 + fi * 0.083;
            let hw = 0.028 + h0 * 0.010;
            let top = hz - 0.008 - h1 * 0.070;
            let dx = x - xc;
            if dx.abs() < hw && y > top {
                let wx = (dx + 0.05) / 0.024;
                let wy = (y - top) / 0.024;
                let wh = hash2i(wx.floor() as i32 + i * 31, wy.floor() as i32 + 7);
                let fx = wx - wx.floor();
                let fy = wy - wy.floor();
                let lit: f32 = if wh > 0.72 && fx > 0.3 && fx < 0.7 && fy > 0.3 && fy < 0.7 { 0.55 } else { 0.0 };
                v = 0.085 + lit * 0.25;
                col = mix3([0.05, 0.035, 0.14], hsv(0.82, 0.5, 1.0), lit.min(1.0));
                let rim = smoothstep(0.0, 0.06, y - top) * smoothstep(0.30, 0.06, y - top);
                v = (v + rim * 0.20).min(1.0);
                col = mix3(col, [0.95, 0.40, 0.85], (rim * 0.6).min(1.0));
            }
        }
    }

    // laser beams: 5 emitters fanning coloured beams into the sky
    let emit = [-0.66f32, -0.33f32, 0.0f32, 0.33f32, 0.66f32];
    let hues = [0.33f32, 0.52f32, 0.88f32, 0.60f32, 0.13f32];
    let mut beams_sky = 0.0f32;
    let mut beams_col = [0.0f32; 3];
    let mut beams_gnd = 0.0f32;
    let mut beams_gcol = [0.0f32; 3];
    let mut beams_sky_amt = 0.0f32;
    for e in 0..5 {
        let fe = e as f32;
        let ex = emit[e];
        for j in 0..3 {
            let fj = j as f32;
            let ang = -std::f32::consts::FRAC_PI_2
                + 0.85 * (t * 0.55 + fe * 1.7).sin()
                + (fj - 1.0) * 0.23
                + 0.10 * (t * 0.9 + fe + fj * 1.3).sin();
            let ux = ang.cos();
            let uy = ang.sin();
            let bc = hsv(hues[e] + fj * 0.045, 0.72, 1.0);
            let dx = x - ex;
            let dy = y - hz;
            let s = dx * ux + dy * uy;
            if s > 0.0 {
                let pd = (dy * ux - dx * uy).abs();
                let k = glow(pd, 0.006 + s * 0.022) * smoothstep(0.0, 0.05, s) * smoothstep(1.10, 0.42, s)
                    * (0.75 + 0.25 * (t * 2.0 + fe + fj).sin().abs()) * 1.25;
                if k > 0.0 {
                    if beams_sky <= 0.0 {
                        beams_col = bc;
                    } else {
                        beams_col = mix3(beams_col, bc, (k * 1.2).min(1.0));
                    }
                    beams_sky_amt = (beams_sky_amt + k * 1.2).min(1.0);
                    beams_sky = (beams_sky + k * 0.9).min(1.0);
                }
            }
            let ryd = (2.0 * hz - y) - hz;
            let s2 = dx * ux + ryd * uy;
            if y > hz && s2 > 0.0 {
                let pd2 = (ryd * ux - dx * uy).abs();
                let wy = ((y - hz) / 0.44).min(1.0);
                let wob = 0.55 + 0.45 * (wy * 60.0 - t * 4.0 + x * 9.0).sin().abs();
                let k2 = glow(pd2, 0.010 + s2 * 0.045) * smoothstep(0.0, 0.05, s2) * smoothstep(0.90, 0.30, s2)
                    * wob * (1.0 - wy * 0.7) * 0.55;
                if k2 > 0.0 {
                    if beams_gnd <= 0.0 {
                        beams_gcol = bc;
                    } else {
                        beams_gcol = mix3(beams_gcol, bc, (k2 * 1.3).min(1.0));
                    }
                    beams_gnd = (beams_gnd + k2).min(1.0);
                }
            }
        }
    }

    if y > hz {
        // glossy perspective floor
        let wy = y - hz;
        let persp = 0.20 / (wy + 0.085);
        let gx = (x * persp * 3.6).sin().abs();
        let gz = (persp * 4.6 - t * 2.0).sin().abs();
        let line = 1.0 - smoothstep(0.0, 0.10, gx.min(gz));
        let fade = clamp01(wy / 0.12) * (1.0 - smoothstep(0.30, 0.48, wy) * 0.45);
        let grid = line * fade;
        let base = 0.06 + 0.06 * clamp01(wy / 0.44);
        v = (base + grid * 0.45).min(1.0);
        col = mix3([0.04, 0.03, 0.12], [0.35, 0.18, 0.75], (grid * 0.8).min(1.0));
        let hg = glow(wy, 0.055) * (0.55 + 0.45 * (t * 0.8).sin().abs());
        v = (v + hg * 0.55).min(1.0);
        col = mix3(col, [1.0, 0.35, 0.85], (hg * 0.75).min(1.0));
    }
    // additive beams
    if beams_sky > 0.0 {
        v = (v + beams_sky * 0.85).min(1.0);
        col = mix3(col, beams_col, beams_sky_amt);
    }
    if beams_gnd > 0.0 {
        v = (v + beams_gnd).min(1.0);
        col = mix3(col, beams_gcol, (beams_gnd * 0.9).min(1.0));
    }
    // emitter hotspots on the horizon
    for e in 0..5 {
        let ex = emit[e];
        let k = glow(((x - ex).powi(2) + ((y - hz) * 2.4).powi(2)).sqrt(), 0.050)
            * (0.65 + 0.35 * (t * 3.0 + e as f32).sin().abs());
        if k > 0.0 {
            v = (v + k * 0.9).min(1.0);
            col = mix3(col, hsv(hues[e] + 0.1, 0.55, 1.0), (k * 1.2).min(1.0));
        }
    }
    // horizon haze and drifting sparks
    let hz_glow = glow((y - hz).abs(), 0.10) * 0.20 * (0.5 + 0.5 * (t * 0.7).sin().abs());
    v = (v + hz_glow).min(1.0);
    col = mix3(col, [1.0, 0.4, 0.8], (hz_glow * 0.6).min(1.0));
    let sp = motes(x, y, t * 1.2, 14.0, 31) * 0.35 * (1.0 - (y * 1.6).abs().min(1.0));
    v = (v + sp * 0.4).min(1.0);
    col = mix3(col, [0.85, 0.9, 1.0], (sp * 0.55).min(1.0));
    (v.min(1.0), col)
}

pub fn arcade_rush(x: f32, y: f32, t: f32) -> Out {
    const P: f32 = 0.028;
    let px = (x / P).floor() as i32;
    let py = (y / P).floor() as i32;
    let mut v = 0.05f32;
    let mut col = [0.025, 0.025, 0.10];
    // cabinet backdrop
    let bg = clamp01(y + 0.5);
    col = mix3([0.02, 0.02, 0.09], [0.06, 0.03, 0.16], bg);
    v = 0.05 + 0.05 * bg;

    // starfield pixels
    let sh = hash2i(px, py + 51);
    if sh > 0.915 && py < 6 {
        let tw = 0.35 + 0.65 * (t * 3.0 + sh * 40.0).sin().abs();
        v = (v + tw * 0.6).min(1.0);
        col = mix3(col, [0.85, 0.9, 1.0], (tw * 0.8).min(1.0));
    }

    // pixel skyline behind the play field
    if py >= 8 {
        let block = px.div_euclid(3);
        let bh = 2 + (hash2i(block, 31) * 5.0) as i32;
        if py >= 15 - bh {
            let win = hash2i(px * 13 + 1, py * 7 + 3);
            let fx = (px.rem_euclid(3) == 1) as i32 as f32;
            let on_row = (py - (15 - bh)) % 2 == 0;
            let lit: f32 = if fx > 0.5 && win > 0.62 && on_row { 0.55 } else { 0.0 };
            v = 0.14 + lit * 0.3;
            col = mix3([0.06, 0.04, 0.16], if win > 0.85 { hsv(0.88, 0.6, 1.0) } else { hsv(0.52, 0.65, 1.0) }, lit.min(1.0));
        }
    }
    // neon ground line
    if py == 15 {
        let k = 0.55 + 0.35 * (((px + (t * 6.0) as i32) & 1) as f32);
        v = (v * 0.4 + k * 0.6).min(1.0);
        col = [0.35, 0.85, 1.0];
    }

    // moving invader formation and the shot in flight
    let fx = (0.16 * (t * 0.55).sin() / P).round() as i32;
    let target_k = (t * 1.25).floor() as i32;
    let bph = (t * 1.25).fract();
    let tk = target_k.rem_euclid(15);
    let trow = tk / 5;
    let tcol = tk % 5;
    let tox = -22 + tcol * 9 + fx;
    let toy = -11 + trow * 9;

    let mut drawn = false;
    for k in 0..15 {
        let row = k / 5;
        let cix = k % 5;
        let ox = -22 + cix * 9 + fx;
        let oy = -11 + row * 9;
        let is_target = k == tk;
        let cxw = (ox as f32 + 3.5) * P;
        let cyw = (oy as f32 + 3.5) * P;
        let bl = glow(((x - cxw).powi(2) + (y - cyw).powi(2)).sqrt(), 0.085) * 0.12;
        let rc = match row {
            0 => [1.0, 0.36, 0.80],
            1 => [0.30, 0.88, 1.0],
            _ => [1.0, 0.84, 0.30],
        };
        if bl > 0.0 && !drawn {
            v = (v + bl).min(1.0);
            col = mix3(col, rc, (bl * 2.2).min(1.0));
        }
        let sprite = if row % 2 == 0 { &INVADER_A } else { &INVADER_B };
        let killed = is_target && bph > 0.80;
        if !killed && !drawn && pixel_mask(sprite, px, py, ox, oy, 8) {
            v = 0.95;
            col = rc;
            drawn = true;
        }
        if is_target && (0.80..0.93).contains(&bph) {
            let e = ((bph - 0.80) / 0.13).clamp(0.0, 1.0);
            if !drawn {
                let bl2 = glow(((x - cxw).powi(2) + (y - cyw).powi(2)).sqrt(), 0.11) * (1.0 - e) * 0.6;
                if bl2 > 0.0 {
                    v = (v + bl2).min(1.0);
                    col = mix3(col, [1.0, 0.9, 0.6], (bl2 * 1.4).min(1.0));
                }
            }
            if !drawn && pixel_mask(&BOOM_PX, px, py, tox, toy, 8) {
                v = 0.95;
                col = mix3([1.0, 0.95, 0.6], [1.0, 0.5, 0.25], e);
                drawn = true;
            }
        }
    }

    // player ship and its laser shot
    let ship_xf = 0.24 * (t * 0.8).sin();
    let sxp = (ship_xf / P).round() as i32 - 4;
    let syp = 10;
    let bx = sxp + 4;
    if bph < 0.80 && !drawn {
        let target_y = (toy + 4) as f32;
        let byf = 10.0 - (bph / 0.80) * (10.0 - target_y);
        let byi = byf.floor() as i32;
        let bdx = (x - (bx as f32 + 0.5) * P).powi(2) + (y - (byf + 1.0) * P).powi(2);
        let bl = glow(bdx.sqrt(), 1.8 * P) * 0.55;
        if bl > 0.0 {
            v = (v + bl).min(1.0);
            col = mix3(col, [0.5, 0.95, 1.0], (bl * 1.5).min(1.0));
        }
        if (px == bx || px == bx + 1) && (py == byi || py == byi + 1) {
            v = 0.98;
            col = [0.85, 1.0, 1.0];
            drawn = true;
        }
    }
    if !drawn {
        let bl = glow(
            ((x - (sxp as f32 + 4.0) * P).powi(2) + (y - (syp as f32 + 4.0) * P).powi(2)).sqrt(),
            0.10,
        ) * 0.30;
        if bl > 0.0 {
            v = (v + bl).min(1.0);
            col = mix3(col, [0.35, 0.85, 1.0], (bl * 1.6).min(1.0));
        }
        if pixel_mask(&SHIP_PX, px, py, sxp, syp, 8) {
            v = 0.96;
            col = [0.55, 0.95, 1.0];
            drawn = true;
        }
    }

    // HUD: score digits and remaining lives
    let score = 4820 + ((t * 30.0) as i32).rem_euclid(500);
    for d in 0..5 {
        let div = [10000, 1000, 100, 10, 1][d];
        let digit = (score / div) % 10;
        let ox = -28 + d as i32 * 4;
        let rows = digit_rows(digit);
        if pixel_mask(&rows, px, py, ox, -16, 3) {
            v = 0.92;
            col = [1.0, 0.88, 0.35];
            drawn = true;
        }
    }
    for h in 0..2 {
        let ox = 14 + h * 8;
        if pixel_mask(&HEART_PX, px, py, ox, -16, 8) {
            v = 0.92;
            col = [1.0, 0.30, 0.42];
            drawn = true;
        }
    }

    // CRT scanlines, rounded vignette and frame edge
    if py.rem_euclid(3) == 2 {
        v *= 0.80;
    }
    let ex = (x / 0.889).clamp(-1.0, 1.0);
    let ey = (y / 0.5).clamp(-1.0, 1.0);
    let vig = smoothstep(0.62, 1.02, (ex.powi(4) + ey.powi(4)).powf(0.25)) * 0.55;
    v = (v * (1.0 - vig) + 0.02 * vig).min(1.0);
    if px <= -32 || px >= 31 || py <= -18 || py >= 17 {
        v *= 0.7;
    }
    (v.min(1.0), col)
}

const INVADER_A: [u8; 8] = [0x3C, 0x7E, 0xDB, 0xFF, 0x24, 0x5A, 0xA5, 0x42];
const INVADER_B: [u8; 8] = [0x18, 0x3C, 0x7E, 0xDB, 0xFF, 0x24, 0x5A, 0x81];
const SHIP_PX: [u8; 8] = [0x18, 0x3C, 0x7E, 0xFF, 0xFF, 0xE7, 0xC3, 0x81];
const BOOM_PX: [u8; 8] = [0x24, 0x18, 0x7E, 0xDB, 0xDB, 0x7E, 0x18, 0x24];
const HEART_PX: [u8; 8] = [0x00, 0x66, 0xFF, 0xFF, 0x7E, 0x3C, 0x18, 0x00];

/// Test one pixel against an 8-wide (or 3-wide for digits) bitmap sprite.
fn pixel_mask(rows: &[u8], px: i32, py: i32, ox: i32, oy: i32, w: i32) -> bool {
    if px < ox || px >= ox + w {
        return false;
    }
    let iy = py - oy;
    if iy < 0 || iy >= rows.len() as i32 {
        return false;
    }
    let bit = w - 1 - (px - ox);
    ((rows[iy as usize] >> bit) & 1) != 0
}

/// 3x5 pixel font rows for the digits 0-9.
fn digit_rows(d: i32) -> [u8; 5] {
    match d {
        0 => [0b111, 0b101, 0b101, 0b101, 0b111],
        1 => [0b010, 0b110, 0b010, 0b010, 0b111],
        2 => [0b111, 0b001, 0b111, 0b100, 0b111],
        3 => [0b111, 0b001, 0b111, 0b001, 0b111],
        4 => [0b101, 0b101, 0b111, 0b001, 0b001],
        5 => [0b111, 0b100, 0b111, 0b001, 0b111],
        6 => [0b111, 0b100, 0b111, 0b101, 0b111],
        7 => [0b111, 0b001, 0b001, 0b010, 0b010],
        8 => [0b111, 0b101, 0b111, 0b101, 0b111],
        _ => [0b111, 0b101, 0b111, 0b001, 0b111],
    }
}
