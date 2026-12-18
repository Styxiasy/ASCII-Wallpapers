#![allow(dead_code)]
//! Small DSP building blocks: oscillators helpers, reverb and delay.



#[inline]
pub(super) fn midi_hz(n: f32) -> f32 {
    440.0 * 2.0f32.powf((n - 69.0) / 12.0)
}

#[inline]
pub(super) fn polyblep_saw(phase: f32, dt: f32) -> f32 {
    let mut v = 2.0 * phase - 1.0;
    if phase < dt {
        let t = phase / dt;
        v -= t + t - t * t - 1.0;
    } else if phase > 1.0 - dt {
        let t = (phase - 1.0) / dt;
        v -= t * t + t + t + 1.0;
    }
    v
}

