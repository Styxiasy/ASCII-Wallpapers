//! Scene registry. Every scene is a pure field function
//! `f(x, y, t) -> (intensity, rgb)` with x in height units (centred, about
//! -0.89..0.89 for 16:9), y in -0.5..0.5 (down is positive) and t in seconds.

pub mod calm1;
pub mod calm2;
pub mod calm3;
pub mod calm4;
pub mod calm5;
pub mod eng1;
pub mod eng1b;
pub mod eng2;
pub mod eng3;
pub mod eng4;
pub mod eng5;
pub mod season;
pub mod custom;

use crate::mathx::*;

pub type Out = (f32, [f32; 3]);
pub type Field = fn(f32, f32, f32) -> Out;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Energetic,
}

impl Mood {
    pub fn label(self) -> &'static str {
        match self {
            Mood::Calm => "CALM",
            Mood::Energetic => "ENERGETIC",
        }
    }
    /// Accent colour for UI chips.
    pub fn color(self) -> u32 {
        match self {
            Mood::Calm => 0x0064_D4FF,
            Mood::Energetic => 0x00FF_5FA8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    Wind,
    Ocean,
    Rain,
    Night,
    Fire,
    Space,
    City,
    Forest,
    None,
}

impl Sound {
    pub fn label(self) -> &'static str {
        match self {
            Sound::Wind => "Wind",
            Sound::Ocean => "Ocean",
            Sound::Rain => "Rain",
            Sound::Night => "Night",
            Sound::Fire => "Fire",
            Sound::Space => "Space",
            Sound::City => "City",
            Sound::Forest => "Forest",
            Sound::None => "None",
        }
    }
    pub fn all() -> &'static [Sound] {
        &[
            Sound::None,
            Sound::Wind,
            Sound::Ocean,
            Sound::Rain,
            Sound::Night,
            Sound::Fire,
            Sound::Space,
            Sound::City,
            Sound::Forest,
        ]
    }
}

pub struct Scene {
    pub name: &'static str,
    pub mood: Mood,
    pub sound: Sound,
    pub f: Field,
}

macro_rules! scene {
    ($m:ident, $f:ident, $name:expr, $mood:ident, $sound:ident) => {
        Scene {
            name: $name,
            mood: Mood::$mood,
            sound: Sound::$sound,
            f: $m::$f,
        }
    };
}

pub static SCENES: &[Scene] = &[
    // ---- Calm: dreamy, slow, peaceful ----
    scene!(calm1, aurora_veil, "Aurora Veil", Calm, Wind),
    scene!(calm1, moonlit_ocean, "Moonlit Ocean", Calm, Ocean),
    scene!(calm1, starfall_lake, "Starfall Lake", Calm, Night),
    scene!(calm1, sakura_breeze, "Sakura Breeze", Calm, Wind),
    scene!(calm1, cloud_drift, "Cloud Drift", Calm, Wind),
    scene!(calm1, zen_garden, "Zen Garden", Calm, Wind),
    scene!(calm2, snowfall, "Snowfall Silence", Calm, Wind),
    scene!(calm2, nebula_bloom, "Nebula Bloom", Calm, Space),
    scene!(calm2, silk_ribbons, "Silk Ribbons", Calm, None),
    scene!(calm2, bioluminescent_bay, "Bioluminescent Bay", Calm, Ocean),
    scene!(calm2, golden_dunes, "Golden Dunes", Calm, Wind),
    scene!(calm2, rain_on_glass, "Rain on Glass", Calm, Rain),
    scene!(calm3, misty_mountains, "Misty Mountains", Calm, Wind),
    scene!(calm3, willow_lake, "Willow Lake", Calm, Ocean),
    scene!(calm3, pastel_waves, "Pastel Waves", Calm, Ocean),
    scene!(calm3, lantern_sky, "Lantern Sky", Calm, Night),
    scene!(calm3, firefly_meadow, "Firefly Meadow", Calm, Night),
    scene!(calm3, glacier_light, "Glacier Light", Calm, Wind),
    scene!(calm4, ripple_mandala, "Ripple Mandala", Calm, None),
    scene!(calm4, butterfly_garden, "Butterfly Garden", Calm, Forest),
    scene!(calm4, deep_jellyfish, "Deep Sea Jellyfish", Calm, Ocean),
    scene!(calm4, floating_islands, "Floating Islands", Calm, Wind),
    scene!(calm4, twilight_tide, "Twilight Tide", Calm, Ocean),
    scene!(calm4, rain_forest, "Rain Forest", Calm, Rain),
    scene!(calm5, crystal_cave, "Crystal Cave", Calm, Space),
    scene!(calm5, midnight_city, "Midnight City", Calm, City),
    scene!(calm5, campfire_glow, "Campfire Glow", Calm, Fire),
    scene!(calm5, clockwork, "Clockwork Universe", Calm, None),
    scene!(calm5, koi_pond, "Koi Pond", Calm, Ocean),
    scene!(calm5, dreamcore_sparkler, "Dreamcore Sparkler", Calm, Fire),
    scene!(season, winter_spring_falls, "Winter & Spring Falls", Calm, Ocean),
    // ---- Energetic: fast, bright, rhythmic ----
    scene!(eng1, synth_grid, "Synth Grid", Energetic, None),
    scene!(eng1, warp_drive, "Warp Drive", Energetic, Space),
    scene!(eng1, neon_rain, "Neon Rain", Energetic, Rain),
    scene!(eng1b, cyber_circuit, "Cyber Circuit", Energetic, None),
    scene!(eng1b, laser_horizon, "Laser Horizon", Energetic, None),
    scene!(eng1b, arcade_rush, "Arcade Rush", Energetic, None),
    scene!(eng2, fireworks_finale, "Fireworks Finale", Energetic, City),
    scene!(eng2, storm_front, "Storm Front", Energetic, Rain),
    scene!(eng2, volcano_pulse, "Volcano Pulse", Energetic, Fire),
    scene!(eng2, thunder_run, "Thunder Run", Energetic, Rain),
    scene!(eng2, speed_tunnel, "Speed Tunnel", Energetic, None),
    scene!(eng2, equalizer_wall, "Equalizer Wall", Energetic, City),
    scene!(eng3, plasma_storm, "Plasma Storm", Energetic, None),
    scene!(eng3, starlane_runner, "Starlane Runner", Energetic, Space),
    scene!(eng3, matrix_rain, "Matrix Rain", Energetic, None),
    scene!(eng3, pulse_rings, "Pulse Rings", Energetic, None),
    scene!(eng3, dragon_fire, "Dragon Fire", Energetic, Fire),
    scene!(eng3, comet_storm, "Comet Storm", Energetic, Space),
    scene!(eng4, robo_factory, "Robo Factory", Energetic, City),
    scene!(eng4, jump_gate, "Jump Gate", Energetic, Space),
    scene!(eng4, skyline_traffic, "Skyline Traffic", Energetic, City),
    scene!(eng4, lightning_field, "Lightning Field", Energetic, Rain),
    scene!(eng4, prism_rave, "Prism Rave", Energetic, None),
    scene!(eng4, rocket_launch, "Rocket Launch", Energetic, Fire),
    scene!(eng5, hyper_chessboard, "Hyper Chessboard", Energetic, None),
    scene!(eng5, molten_core, "Molten Core", Energetic, Fire),
    scene!(eng5, star_forge, "Star Forge", Energetic, Space),
    scene!(eng5, black_hole, "Black Hole", Energetic, Space),
    scene!(eng5, digital_tide, "Digital Tide", Energetic, Ocean),
    scene!(custom, custom_scene, "Custom Scene", Calm, None),
];

/// Twinkling star field sampled on a jittered grid (scale = grid cells per
/// screen height unit). Returns brightness 0..1.
pub fn stars(x: f32, y: f32, t: f32, scale: f32, seed: i32) -> f32 {
    let gx = x * scale;
    let gy = y * scale;
    let ix = gx.floor() as i32;
    let iy = gy.floor() as i32;
    let mut best = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = ix + dx;
            let cy = iy + dy;
            let h = hash3i(cx, cy, seed);
            if h > 0.78 {
                let px = cx as f32 + hash3i(cx, cy, seed + 11);
                let py = cy as f32 + hash3i(cx, cy, seed + 37);
                let ddx = gx - px;
                let ddy = gy - py;
                let d = (ddx * ddx + ddy * ddy).sqrt();
                let tw = 0.62 + 0.38 * (t * (0.7 + h * 2.5) + h * 30.0).sin();
                let b = star_point(d, 0.09 + 0.13 * h) * tw;
                if b > best {
                    best = b;
                }
            }
        }
    }
    best
}

/// One layer of falling rain streaks. Returns (brightness 0..1, streak hash).
/// `cols` = number of streaks across the screen, `slant` tilts the streaks,
/// `speed` is in screen-heights per second, `density` 0..1.
pub fn rain_layer(
    x: f32,
    y: f32,
    t: f32,
    cols: f32,
    slant: f32,
    speed: f32,
    seed: i32,
    density: f32,
) -> (f32, f32) {
    let xs = (x + y * slant) * cols;
    let col = xs.floor() as i32;
    let fx = xs - col as f32;
    let h0 = hash2i(col, seed);
    let h1 = hash2i(col, seed + 7);
    if h0 > density {
        return (0.0, h0);
    }
    let yy = y * 9.0 + h1 * 13.0 - t * speed * 9.0 * (0.75 + 0.5 * h0);
    let fr = fract(yy);
    let core_y = (1.0 - (fr / 0.16).min(1.0)).max(0.0);
    let core_x = glow((fx - 0.5).abs() * 2.0, 0.42);
    let b = core_y * core_x * (0.55 + 0.45 * h1) * (1.0 - (fr / 0.16).min(1.0)) * 1.1;
    (b.min(1.0), h1)
}

/// Fine dust layer of tiny twinkling stars, 0..1.
pub fn star_dust(x: f32, y: f32, t: f32, scale: f32, seed: i32) -> f32 {
    let gx = x * scale;
    let gy = y * scale;
    let ix = gx.floor() as i32;
    let iy = gy.floor() as i32;
    let h = hash2i(ix, iy + seed * 7);
    if h < 0.45 {
        return 0.0;
    }
    let px = ix as f32 + hash2i(ix + seed, iy);
    let py = iy as f32 + hash2i(ix, iy + seed);
    let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
    let tw = 0.55 + 0.45 * (t * (0.5 + h * 1.8) + h * 21.0).sin();
    star_point(d, 0.06 + 0.05 * h) * tw * 0.45
}

/// Soft drifting motes (pollen, dust, fireflies), 0..1.
pub fn motes(x: f32, y: f32, t: f32, scale: f32, seed: i32) -> f32 {
    let gx = x * scale;
    let gy = y * scale;
    let ix = gx.floor() as i32;
    let iy = gy.floor() as i32;
    let mut best = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = ix + dx;
            let cy = iy + dy;
            let h = hash2i(cx, cy + seed);
            if h < 0.72 {
                continue;
            }
            let h2 = hash2i(cx + 11, cy + seed);
            let px = cx as f32 + 0.5 + 0.35 * (t * (0.13 + 0.2 * h) + h * 20.0).sin();
            let py = cy as f32 + 0.5 + 0.30 * (t * (0.11 + 0.17 * h2) + h2 * 13.0).cos();
            let d = ((gx - px).powi(2) + (gy - py).powi(2)).sqrt();
            let tw = 0.35 + 0.65 * (t * (0.5 + h) + h * 9.0).sin().abs();
            let k = star_point(d, 0.10 + 0.10 * h) * tw;
            if k > best {
                best = k;
            }
        }
    }
    best
}

/// Sparkling glints on water, 0..1.
pub fn water_glints(x: f32, y: f32, t: f32, lx: f32, spread: f32, seed: i32) -> f32 {
    let col = (x * 34.0 + y * 6.0).floor() as i32;
    let row = (y * 46.0).floor() as i32;
    let h = hash2i(col, row + seed);
    if h < 0.70 {
        return 0.0;
    }
    let fx = (x * 34.0 + y * 6.0).fract() - 0.5;
    let fy = (y * 46.0).fract() - 0.5;
    let tw = (t * (0.8 + h * 2.2) + h * 33.0).sin().max(0.0).powf(2.0);
    let near = glow((x - lx).abs() / spread.max(1e-3), 1.0);
    glow((fx * fx * 2.2 + fy * fy * 4.0).sqrt(), 0.5) * tw * (0.25 + 0.75 * near)
}

