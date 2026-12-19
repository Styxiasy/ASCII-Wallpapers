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
    let n = 24.0f32;
    let sx = x * n + t * 5.0 * (1.0 + (y * 2.0).abs());
    let line = (1.0 - (sx - sx.floor() - 0.5).abs() * 2.0).powf(3.0);
    let fade = 1.0 - (y.abs() * 1.4).min(1.0);
    let streak = line * fade * 0.7;
    v += streak;
    col = mix3(col, [0.6, 0.8, 1.0], streak.min(1.0));
    let core = glow(y, 0.05) * 0.5;
    v += core;
    col = mix3(col, [1.0, 1.0, 0.9], (core * 0.6).min(1.0));
    let st = star_dust(x, y, t, 28.0, 3) * fade * 0.5;
    v = (v + st).min(1.0);
    col = mix3(col, [0.5, 0.7, 1.0], (st * 0.5).min(1.0));
    // lane markers
    let lm = (x * 8.0 - t * 3.0).sin().abs().powf(8.0) * fade * 0.15;
    v = (v + lm).min(1.0);
    col = mix3(col, [1.0, 1.0, 0.6], (lm * 0.6).min(1.0));
    (v, col)
}

pub fn matrix_rain(x: f32, y: f32, t: f32) -> Out {
    let mut v = 0.06;
    let mut col = [0.02, 0.10, 0.04];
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
        v += 0.6;
        col = mix3(col, [0.8, 1.0, 0.85], 0.7);
    }
    let flicker = if hash2i(cx, (y * 20.0) as i32) > 0.85 { 0.15 } else { 0.0 };
    v += flicker;
    col = mix3(col, [0.4, 1.0, 0.6], flicker.min(1.0));
    // code ghosts
    let cg = motes(x, y, t * 0.4, 10.0, 47) * 0.1;
    v = (v + cg * 0.2).min(1.0);
    col = mix3(col, [0.3, 0.8, 0.5], (cg * 0.3).min(1.0));
    (v.min(1.0), col)
}

pub fn pulse_rings(x: f32, y: f32, t: f32) -> Out {
    let r = (x * x + y * y).sqrt();
    let mut v = 0.05;
    let mut col = [0.04, 0.06, 0.16];
    for i in 0..5 {
        let fi = i as f32;
        let rr = (0.15 + fi * 0.16 + 0.08 * (t * 0.6 + fi).sin()).max(0.01);
        let ring = glow((r - rr).abs(), 0.02) * (0.6 + 0.4 * (t * 1.2 + fi * 1.7).sin().abs());
        v += ring * 0.7;
        col = mix3(col, hsv(fi / 5.0, 0.8, 1.0), (ring * 0.8).min(1.0));
    }
    let core = glow(r, 0.08) * (0.7 + 0.3 * (t * 2.0).sin().abs());
    v += core;
    col = mix3(col, [1.0, 0.9, 0.7], (core * 0.6).min(1.0));
    let st = star_dust(x, y, t, 24.0, 9) * (1.0 - smoothstep(0.0, 0.9, r)) * 0.3;
    v = (v + st).min(1.0);
    col = mix3(col, [0.7, 0.8, 1.0], (st * 0.4).min(1.0));
    // sparkles
    let sp = motes(x, y, t * 1.2, 12.0, 51) * 0.1 * (1.0 - smoothstep(0.0, 0.6, r));
    v = (v + sp * 0.2).min(1.0);
    col = mix3(col, [1.0, 0.9, 0.7], (sp * 0.3).min(1.0));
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
