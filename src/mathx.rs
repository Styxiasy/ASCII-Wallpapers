//! Small deterministic math helpers used by all scene fields.
//! No global state, no randomness sources: every scene is a pure function of
//! (x, y, t), so the same frame always renders the same pixels.

#![allow(dead_code)]

pub const TAU: f32 = std::f32::consts::TAU;

#[inline]
pub fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// Integer hash (lowbias32 style).
#[inline]
fn ihash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// Deterministic hash of two integers to 0..1.
#[inline]
pub fn hash2i(x: i32, y: i32) -> f32 {
    let h = ihash((x as u32).wrapping_mul(0x9E37_79B1).wrapping_add((y as u32).wrapping_mul(0x85EB_CA77)));
    (h >> 8) as f32 / 16_777_215.0
}

/// Deterministic hash of three integers to 0..1.
#[inline]
pub fn hash3i(x: i32, y: i32, z: i32) -> f32 {
    let h = ihash(
        (x as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
            .wrapping_add((z as u32).wrapping_mul(0xC2B2_AE3D)),
    );
    (h >> 8) as f32 / 16_777_215.0
}

/// 2D value noise in 0..1.
pub fn noise2(x: f32, y: f32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2i(xi as i32, yi as i32);
    let b = hash2i(xi as i32 + 1, yi as i32);
    let c = hash2i(xi as i32, yi as i32 + 1);
    let d = hash2i(xi as i32 + 1, yi as i32 + 1);
    mix(mix(a, b, ux), mix(c, d, ux), uy)
}

/// 3D value noise in 0..1.
pub fn noise3(x: f32, y: f32, z: f32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let zi = z.floor();
    let fx = x - xi;
    let fy = y - yi;
    let fz = z - zi;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let ix = xi as i32;
    let iy = yi as i32;
    let iz = zi as i32;
    let n000 = hash3i(ix, iy, iz);
    let n100 = hash3i(ix + 1, iy, iz);
    let n010 = hash3i(ix, iy + 1, iz);
    let n110 = hash3i(ix + 1, iy + 1, iz);
    let n001 = hash3i(ix, iy, iz + 1);
    let n101 = hash3i(ix + 1, iy, iz + 1);
    let n011 = hash3i(ix, iy + 1, iz + 1);
    let n111 = hash3i(ix + 1, iy + 1, iz + 1);
    let a = mix(mix(n000, n100, ux), mix(n010, n110, ux), uy);
    let b = mix(mix(n001, n101, ux), mix(n011, n111, ux), uy);
    mix(a, b, uz)
}

/// Fractal 2D noise, roughly -1..1.
pub fn fbm2(x: f32, y: f32, oct: u32) -> f32 {
    let mut amp = 0.5;
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut fx = x;
    let mut fy = y;
    for _ in 0..oct {
        sum += amp * (noise2(fx, fy) * 2.0 - 1.0);
        norm += amp;
        amp *= 0.5;
        // rotate + scale to hide the grid
        let nx = fx * 1.6 + fy * 1.2 + 3.1;
        let ny = -fx * 1.2 + fy * 1.6 + 1.7;
        fx = nx;
        fy = ny;
    }
    sum / norm
}

/// Fractal 3D noise, roughly -1..1.
pub fn fbm3(x: f32, y: f32, z: f32, oct: u32) -> f32 {
    let mut amp = 0.5;
    let mut sum = 0.0;
    let mut norm = 0.0;
    let mut fx = x;
    let mut fy = y;
    let mut fz = z;
    for _ in 0..oct {
        sum += amp * (noise3(fx, fy, fz) * 2.0 - 1.0);
        norm += amp;
        amp *= 0.5;
        fx = fx * 1.7 + 2.3;
        fy = fy * 1.7 + 5.1;
        fz = fz * 1.7 + 1.3;
    }
    sum / norm
}

/// HSV (h in turns, s/v in 0..1) to RGB 0..1.
pub fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = (fract(h) * 6.0).clamp(0.0, 6.0);
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Cosine palette (Inigo Quilez style): a + b * cos(TAU * (c * t + d)).
pub fn pal(t: f32, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = clamp01(a[i] + b[i] * (TAU * (c[i] * t + d[i])).cos());
    }
    out
}

/// Glowing dot / point light: returns brightness at distance `d` from center.
#[inline]
pub fn glow(d: f32, radius: f32) -> f32 {
    if d >= radius {
        return 0.0;
    }
    let k = 1.0 - d / radius;
    k * k
}

/// Soft star point with a bright core.
#[inline]
pub fn star_point(d: f32, size: f32) -> f32 {
    if d >= size * 2.2 {
        0.0
    } else {
        let k = 1.0 - d / (size * 2.2);
        k * k * k
    }
}
