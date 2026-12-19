//! Shared helpers for the scene fields.

use crate::mathx::*;

pub fn stars(x: f32, y: f32, t: f32, density: f32, seed: i32) -> f32 {
    let mut acc = 0.0f32;
    let n = density as i32;
    for i in 0..n {
        let fi = i as f32;
        let h = hash2i(i + seed * 1000, 7);
        let h2 = hash2i(i + seed * 1000 + 1, 13);
        let h3 = hash2i(i + seed * 1000 + 2, 19);
        let px = -1.0 + h * 2.0;
        let py = -1.0 + h2 * 2.0;
        let tw = 0.3 + h3 * 1.7;
        let phase = (t * tw + h * 6.28 + fi * 0.7).sin() * 0.5 + 0.5;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let s = glow(d, 0.012 + h3 * 0.008) * (0.5 + 0.5 * phase);
        acc += s;
    }
    acc.min(1.0)
}

pub fn star_dust(x: f32, y: f32, t: f32, density: f32, seed: i32) -> f32 {
    let mut acc = 0.0f32;
    let n = density as i32;
    for i in 0..n {
        let fi = i as f32;
        let h = hash2i(i + seed * 999, 31);
        let h2 = hash2i(i + seed * 999 + 1, 37);
        let h3 = hash2i(i + seed * 999 + 2, 43);
        let px = -1.0 + h * 2.0;
        let py = -1.0 + h2 * 2.0;
        let tw = 0.1 + h3 * 0.4;
        let phase = (t * tw + h * 6.28).sin() * 0.5 + 0.5;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let s = glow(d, 0.006 + h3 * 0.006) * (0.3 + 0.7 * phase);
        acc += s;
    }
    (acc * 0.6).min(1.0)
}

pub fn motes(x: f32, y: f32, t: f32, density: f32, seed: i32) -> f32 {
    let mut acc = 0.0f32;
    let n = density as i32;
    for i in 0..n {
        let fi = i as f32;
        let h = hash2i(i + seed * 777, 53);
        let h2 = hash2i(i + seed * 777 + 1, 59);
        let speed = 0.03 + h * 0.08;
        let px = -1.0 + (h * 2.0 + t * speed * 0.6).sin() * 0.9 + h2 * 0.1;
        let py = -1.0 + (h2 * 2.0 + t * speed * 0.4).cos() * 0.9 + h * 0.1;
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        let s = glow(d, 0.018 + h * 0.012);
        acc += s;
    }
    (acc * 0.5).min(1.0)
}

pub fn water_glints(x: f32, y: f32, t: f32, cx: f32, width: f32, seed: i32) -> f32 {
    let mut acc = 0.0f32;
    for i in 0..12 {
        let fi = i as f32;
        let h = hash2i(i + seed * 11, 61);
        let h2 = hash2i(i + seed * 11 + 1, 67);
        let bx = -1.0 + h * 2.0;
        let by = 0.0 + h2 * 0.6;
        let speed = 0.4 + h * 1.2;
        let phase = t * speed + fi * 1.7 + bx * 2.0;
        let wave = (phase.sin() * 0.5 + 0.5).powf(4.0);
        let d = ((x - (bx + (t * 0.15 + fi).sin() * 0.05)).powi(2) + (y - by).powi(2)).sqrt();
        let g = glow(d, 0.04 + h2 * 0.03) * wave;
        let fade = (1.0 - (x - cx).abs() * width).max(0.0);
        acc += g * fade;
    }
    (acc * 0.7).min(1.0)
}

pub fn rain_layer(x: f32, y: f32, t: f32, density: f32, speed: f32, wind: f32, seed: i32, intensity: f32) -> (f32, f32) {
    let mut v = 0.0f32;
    let mut col_acc = 0.0f32;
    let n = density as i32;
    for i in 0..n {
        let fi = i as f32;
        let h = hash2i(i + seed, 71);
        let h2 = hash2i(i + seed + 1, 73);
        let hx = -1.0 + h * 2.0;
        let phase = (fi * 0.37 + t * speed + h * 6.0) % 1.0;
        let px = hx + (t * wind + h * 0.3).sin() * 0.05;
        let py = -1.0 + phase * 2.0;
        let d = ((x - px).powi(2) + (y - py).powi(2) * 4.0).sqrt();
        let drop = glow(d, 0.012) * intensity * (0.6 + 0.4 * (1.0 - phase));
        v += drop;
        col_acc += drop * (0.5 + 0.5 * h2);
    }
    let a = if v > 0.0 { (col_acc / v).clamp(0.0, 1.0) } else { 0.5 };
    (v.min(1.0), a)
}

pub type SceneFn = fn(f32, f32, f32) -> (f32, [f32; 3]);
pub struct Scene {
    pub name: &'static str,
    pub f: SceneFn,
}

pub static SCENES: [Scene; 58] = [
    Scene { name: "Aurora Veil", f: crate::scenes::calm1::aurora_veil },
    Scene { name: "Moonlit Ocean", f: crate::scenes::calm1::moonlit_ocean },
    Scene { name: "Starfall Lake", f: crate::scenes::calm1::starfall_lake },
    Scene { name: "Sakura Breeze", f: crate::scenes::calm1::sakura_breeze },
    Scene { name: "Cloud Drift", f: crate::scenes::calm1::cloud_drift },
    Scene { name: "Zen Garden", f: crate::scenes::calm1::zen_garden },
    Scene { name: "Ember Hearth", f: crate::scenes::calm2::ember_hearth },
    Scene { name: "Bioluminescent Bay", f: crate::scenes::calm2::bioluminescent_bay },
    Scene { name: "Desert Mirage", f: crate::scenes::calm2::desert_mirage },
    Scene { name: "Forest Canopy", f: crate::scenes::calm2::forest_canopy },
    Scene { name: "Abyssal Glow", f: crate::scenes::calm2::abyssal_glow },
    Scene { name: "Crystal Cave", f: crate::scenes::calm2::crystal_cave },
    Scene { name: "Aurora Borealis", f: crate::scenes::calm3::aurora_borealis },
    Scene { name: "Moonlit Forest", f: crate::scenes::calm3::moonlit_forest },
    Scene { name: "Starlit Desert", f: crate::scenes::calm3::starlit_desert },
    Scene { name: "Ocean Depths", f: crate::scenes::calm3::ocean_depths },
    Scene { name: "Mountain Lake", f: crate::scenes::calm3::mountain_lake },
    Scene { name: "Firefly Meadow", f: crate::scenes::calm3::firefly_meadow },
    Scene { name: "Nebula", f: crate::scenes::calm4::nebula },
    Scene { name: "Coral Reef", f: crate::scenes::calm4::coral_reef },
    Scene { name: "Northern Lights", f: crate::scenes::calm4::northern_lights },
    Scene { name: "Sunset Lake", f: crate::scenes::calm4::sunset_lake },
    Scene { name: "Moonlit Valley", f: crate::scenes::calm4::moonlit_valley },
    Scene { name: "Starlit Sky", f: crate::scenes::calm4::starlit_sky },
    Scene { name: "Aurora Dawn", f: crate::scenes::calm5::aurora_dawn },
    Scene { name: "Moonlit Meadow", f: crate::scenes::calm5::moonlit_meadow },
    Scene { name: "Starlit Ocean", f: crate::scenes::calm5::starlit_ocean },
    Scene { name: "Misty Mountains", f: crate::scenes::calm5::misty_mountains },
    Scene { name: "Quiet Forest", f: crate::scenes::calm5::quiet_forest },
    Scene { name: "Gentle Rain", f: crate::scenes::calm5::gentle_rain },
    Scene { name: "Neon City", f: crate::scenes::eng1::neon_city },
    Scene { name: "Cyber Pulse", f: crate::scenes::eng1::cyber_pulse },
    Scene { name: "Lightning Storm", f: crate::scenes::eng1::lightning_storm },
    Scene { name: "Plasma Grid", f: crate::scenes::eng1::plasma_grid },
    Scene { name: "Data Stream", f: crate::scenes::eng1::data_stream },
    Scene { name: "Reactor Core", f: crate::scenes::eng1::reactor_core },
    Scene { name: "Warp Speed", f: crate::scenes::eng2::warp_speed },
    Scene { name: "Matrix Rain", f: crate::scenes::eng2::matrix_rain },
    Scene { name: "Electric Vortex", f: crate::scenes::eng2::electric_vortex },
    Scene { name: "Photon Burst", f: crate::scenes::eng2::photon_burst },
    Scene { name: "Quantum Foam", f: crate::scenes::eng2::quantum_foam },
    Scene { name: "Solar Flare", f: crate::scenes::eng2::solar_flare },
    Scene { name: "Plasma Storm", f: crate::scenes::eng3::plasma_storm },
    Scene { name: "Starlane Runner", f: crate::scenes::eng3::starlane_runner },
    Scene { name: "Holo Grid", f: crate::scenes::eng3::holo_grid },
    Scene { name: "Particle Collider", f: crate::scenes::eng3::particle_collider },
    Scene { name: "Energy Cascade", f: crate::scenes::eng3::energy_cascade },
    Scene { name: "Void Rift", f: crate::scenes::eng3::void_rift },
    Scene { name: "Fractal Burn", f: crate::scenes::eng4::fractal_burn },
    Scene { name: "Pulse Wave", f: crate::scenes::eng4::pulse_wave },
    Scene { name: "Neon Highway", f: crate::scenes::eng4::neon_highway },
    Scene { name: "Storm Front", f: crate::scenes::eng4::storm_front },
    Scene { name: "Glitch Field", f: crate::scenes::eng4::glitch_field },
    Scene { name: "Overdrive", f: crate::scenes::eng4::overdrive },
    Scene { name: "Hyper Chessboard", f: crate::scenes::eng5::hyper_chessboard },
    Scene { name: "Molten Core", f: crate::scenes::eng5::molten_core },
    Scene { name: "Star Forge", f: crate::scenes::eng5::star_forge },
    Scene { name: "Black Hole", f: crate::scenes::eng5::black_hole },
    Scene { name: "Digital Tide", f: crate::scenes::eng5::digital_tide },
];
