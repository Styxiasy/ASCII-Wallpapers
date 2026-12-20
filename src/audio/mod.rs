//! Audio front-end: shared controls, engine selection and platform output.

#![allow(dead_code)]

pub mod synth;

use std::sync::Arc;

pub use synth::{Control, CHIPTUNE_TRACK, TRACKS};

use crate::scenes::Sound;

/// Map a scene's ambience to the engine's sound index (same order as
/// `Sound::all()`).
pub fn sound_index(s: Sound) -> usize {
    match s {
        Sound::None => 0,
        Sound::Wind => 1,
        Sound::Ocean => 2,
        Sound::Rain => 3,
        Sound::Night => 4,
        Sound::Fire => 5,
        Sound::Space => 6,
        Sound::City => 7,
        Sound::Forest => 8,
    }
}

/// Track chosen automatically for a scene mood.
pub fn track_for_mood(calm: bool, scene_idx: usize) -> usize {
    if calm {
        scene_idx % 3
    } else {
        3 + scene_idx % 3
    }
}

/// True when the process must not touch any audio device (headless previews,
/// CI smoke tests, servers). Set `AW_HEADLESS=1` to enable.
fn headless() -> bool {
    matches!(
        std::env::var("AW_HEADLESS").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}

/// Keeps the audio device alive. Dropping it stops playback.
pub struct AudioHandle {
    #[cfg(any(windows, target_os = "macos"))]
    _inner: out::Inner,
}

/// Start audio output. Returns None when no output device is available (the
/// app keeps working silently) or when running headless.
pub fn start(control: Arc<Control>) -> Option<AudioHandle> {
    if headless() {
        return None;
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        out::start(control).map(|inner| AudioHandle { _inner: inner })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = control;
        None
    }
}

#[cfg(any(windows, target_os = "macos"))]
mod out {
    use std::sync::Arc;
    use std::time::Duration;

    use rodio::{OutputStream, Sink, Source};

    use super::synth::{Control, Engine, Params, SAMPLE_RATE};

    pub struct Inner {
        _stream: OutputStream,
        _sink: Sink,
    }

    struct EngineSource {
        engine: Engine,
        control: Arc<Control>,
        params: Params,
        right: Option<f32>,
    }

    impl Iterator for EngineSource {
        type Item = f32;

        fn next(&mut self) -> Option<f32> {
            if let Some(r) = self.right.take() {
                return Some(r);
            }
            self.params = self.control.params();
            let (l, r) = self.engine.next_frame(&self.params);
            self.right = Some(r);
            Some(l)
        }
    }

    impl Source for EngineSource {
        fn current_frame_len(&self) -> Option<usize> {
            None
        }
        fn channels(&self) -> u16 {
            2
        }
        fn sample_rate(&self) -> u32 {
            SAMPLE_RATE
        }
        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    pub fn start(control: Arc<Control>) -> Option<Inner> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        let sink = Sink::try_new(&handle).ok()?;
        sink.append(EngineSource {
            engine: Engine::new(),
            params: control.params(),
            control,
            right: None,
        });
        sink.play();
        Some(Inner {
            _stream: stream,
            _sink: sink,
        })
    }
}
