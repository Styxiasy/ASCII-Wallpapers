//! Custom scene template. Add your own `pub fn` here and register it in
//! `scenes/mod.rs` with the `scene!` macro. Rebuild to enable it.

use crate::mathx::*;
use crate::scenes::Out;

pub fn custom_scene(x: f32, y: f32, t: f32) -> Out {
    let v = (x * 6.0 + t).sin() * (y * 4.0 - t * 0.5).cos() * 0.5 + 0.5;
    let col = [v, 0.4 + 0.6 * v, 1.0 - v];
    (v.clamp(0.0, 1.0), col)
}
