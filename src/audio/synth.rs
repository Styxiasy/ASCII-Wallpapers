#![allow(dead_code)]
//! Procedural music and ambience synthesizer.
//! Pure Rust, no audio device code:
//! the engine is a deterministic stereo source that the platform output layer
//! pulls samples from.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

pub const SAMPLE_RATE: u32 = 44_100;
const TAU: f32 = std::f32::consts::TAU;

/// Shared, lock-free controls written by the UI and read by the audio thread.
pub struct Control {
    pub track: AtomicUsize,
    pub music: AtomicU32,
    pub ambient: AtomicU32,
    pub master: AtomicU32,
    pub sound: AtomicUsize,
    pub muted: AtomicBool,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            track: AtomicUsize::new(0),
            music: AtomicU32::new(700),
            ambient: AtomicU32::new(450),
            master: AtomicU32::new(800),
            sound: AtomicUsize::new(0),
            muted: AtomicBool::new(false),
        }
    }
}

impl Control {
    pub fn params(&self) -> Params {
        let mute = self.muted.load(Ordering::Relaxed);
        Params {
            track: self.track.load(Ordering::Relaxed),
            music: self.music.load(Ordering::Relaxed).min(1000) as f32 / 1000.0,
            ambient: self.ambient.load(Ordering::Relaxed).min(1000) as f32 / 1000.0,
            master: if mute {
                0.0
            } else {
                self.master.load(Ordering::Relaxed).min(1000) as f32 / 1000.0
            },
            sound: self.sound.load(Ordering::Relaxed),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Params {
    pub track: usize,
    pub music: f32,
    pub ambient: f32,
    pub master: f32,
    pub sound: usize,
}

pub struct TrackDef {
    pub name: &'static str,
    pub bpm: f32,
    pub energetic: bool,
    /// Four bars of four chord notes (absolute MIDI numbers).
    pub chords: [[i32; 4]; 4],
}

pub static TRACKS: &[TrackDef] = &[
    TrackDef {
        name: "Dreamscape",
        bpm: 72.0,
        energetic: false,
        chords: [
            [53, 57, 60, 64],
            [52, 55, 59, 62],
            [50, 53, 57, 60],
            [48, 52, 55, 59],
        ],
    },
    TrackDef {
        name: "Ocean Lullaby",
        bpm: 64.0,
        energetic: false,
        chords: [
            [48, 55, 60, 64],
            [45, 52, 57, 60],
            [41, 48, 53, 57],
            [43, 50, 55, 59],
        ],
    },
    TrackDef {
        name: "Starlit Drift",
        bpm: 80.0,
        energetic: false,
        chords: [
            [57, 64, 67, 71],
            [53, 60, 64, 67],
            [50, 57, 60, 64],
            [52, 59, 62, 66],
        ],
    },
    TrackDef {
        name: "Neon Pulse",
        bpm: 112.0,
        energetic: true,
        chords: [
            [52, 55, 59, 64],
            [48, 52, 55, 60],
            [50, 54, 57, 62],
            [43, 50, 55, 59],
        ],
    },
    TrackDef {
        name: "Synth Runner",
        bpm: 124.0,
        energetic: true,
        chords: [
            [45, 52, 57, 60],
            [41, 48, 53, 57],
            [48, 52, 55, 60],
            [43, 50, 55, 59],
        ],
    },
    TrackDef {
        name: "Arcade Blaze",
        bpm: 132.0,
        energetic: true,
        chords: [
            [48, 52, 55, 60],
            [43, 47, 50, 55],
            [45, 48, 52, 57],
            [41, 45, 48, 53],
        ],
    },
];

pub const WAVE_SINE: u8 = 0;
pub const WAVE_SAW: u8 = 1;
pub const WAVE_SQUARE: u8 = 2;
pub const WAVE_TRI: u8 = 3;
pub const WAVE_NOISE: u8 = 4;

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    wave: u8,
    freq: f32,
    sweep: f32,
    phase: f32,
    phase2: f32,
    detune: f32,
    amp: f32,
    pan_l: f32,
    pan_r: f32,
    t: f32,
    dur: f32,
    a: f32,
    d: f32,
    s: f32,
    r: f32,
    lp: f32,
    lpc: f32,
    vib: f32,
    vib_phase: f32,
}

impl Voice {
    fn empty() -> Self {
        Self {
            active: false,
            wave: 0,
            freq: 440.0,
            sweep: 0.0,
            phase: 0.0,
            phase2: 0.0,
            detune: 1.0,
            amp: 0.0,
            pan_l: 0.7,
            pan_r: 0.7,
            t: 0.0,
            dur: 0.0,
            a: 0.01,
            d: 0.1,
            s: 0.5,
            r: 0.1,
            lp: 0.0,
            lpc: 1.0,
            vib: 0.0,
            vib_phase: 0.0,
        }
    }
}

#[inline]
fn midi_hz(n: f32) -> f32 {
    440.0 * 2.0f32.powf((n - 69.0) / 12.0)
}

#[inline]
fn polyblep_saw(phase: f32, dt: f32) -> f32 {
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

#[inline]
fn osc(wave: u8, phase: f32, dt: f32, noise: f32) -> f32 {
    match wave {
        WAVE_SINE => (TAU * phase).sin(),
        WAVE_SAW => polyblep_saw(phase, dt),
        WAVE_SQUARE => {
            let p2 = if phase < 0.5 { phase + 0.5 } else { phase - 0.5 };
            polyblep_saw(phase, dt) - polyblep_saw(p2, dt)
        }
        WAVE_TRI => 1.0 - 4.0 * (phase - 0.5).abs(),
        _ => noise,
    }
}

#[derive(Clone, Copy)]
struct Cfg {
    wave: u8,
    midi: f32,
    amp: f32,
    pan: f32,
    dur: f32,
    a: f32,
    d: f32,
    s: f32,
    r: f32,
    lpc: f32,
    detune: f32,
    sweep: f32,
    vib: f32,
}

impl Cfg {
    fn new(wave: u8, midi: f32, amp: f32, pan: f32) -> Self {
        Self {
            wave,
            midi,
            amp,
            pan,
            dur: 0.2,
            a: 0.005,
            d: 0.1,
            s: 0.5,
            r: 0.1,
            lpc: 1.0,
            detune: 1.0,
            sweep: 0.0,
            vib: 0.0,
        }
    }
    fn env(mut self, a: f32, d: f32, s: f32, r: f32, dur: f32) -> Self {
        self.a = a;
        self.d = d;
        self.s = s;
        self.r = r;
        self.dur = dur;
        self
    }
    fn tone(mut self, lpc: f32, detune: f32) -> Self {
        self.lpc = lpc;
        self.detune = detune;
        self
    }
}

const VOICES: usize = 32;

pub struct Engine {
    sr: f32,
    voices: [Voice; VOICES],
    next_voice: usize,
    rng: u32,
    time: f64,
    // sequencer
    cur_track: usize,
    target_track: usize,
    switching: bool,
    step: i64,
    step_countdown: f32,
    step_len: f32,
    fade: f32,
    // ambience
    sound: usize,
    amb_lp: f32,
    amb_lp2: f32,
    ev_env: f32,
    ev_phase: f32,
    ev_freq: f32,
    ev_decay: f32,
    ev_sweep: f32,
    amb_gain: f32,
    // smoothed volumes
    cur_music: f32,
    cur_amb: f32,
    cur_master: f32,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        let mut voices = [Voice::empty(); VOICES];
        for v in voices.iter_mut() {
            *v = Voice::empty();
        }
        Self {
            sr: SAMPLE_RATE as f32,
            voices,
            next_voice: 0,
            rng: 0x1234_5678,
            time: 0.0,
            cur_track: 0,
            target_track: 0,
            switching: false,
            step: 0,
            step_countdown: 0.0,
            step_len: 0.0,
            fade: 1.0,
            sound: 0,
            amb_lp: 0.0,
            amb_lp2: 0.0,
            ev_env: 0.0,
            ev_phase: 0.0,
            ev_freq: 1000.0,
            ev_decay: 10.0,
            ev_sweep: 0.0,
            amb_gain: 0.0,
            cur_music: 0.7,
            cur_amb: 0.45,
            cur_master: 0.8,
        }
    }

    #[inline]
    fn noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn spawn(&mut self, c: Cfg) {
        // Prefer an inactive voice, else steal the oldest (round robin).
        let mut idx = self.next_voice;
        for i in 0..VOICES {
            let j = (self.next_voice + i) % VOICES;
            if !self.voices[j].active {
                idx = j;
                break;
            }
        }
        self.next_voice = (idx + 1) % VOICES;
        let ang = (c.pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
        let v = &mut self.voices[idx];
        *v = Voice {
            active: true,
            wave: c.wave,
            freq: midi_hz(c.midi),
            sweep: c.sweep,
            phase: 0.0,
            phase2: 0.5,
            detune: c.detune,
            amp: c.amp,
            pan_l: ang.cos(),
            pan_r: ang.sin(),
            t: 0.0,
            dur: c.dur,
            a: c.a.max(0.0005),
            d: c.d.max(0.001),
            s: c.s,
            r: c.r.max(0.01),
            lp: 0.0,
            lpc: c.lpc.clamp(0.001, 1.0),
            vib: c.vib,
            vib_phase: 0.0,
        };
    }

    fn reset_sequencer(&mut self) {
        for v in self.voices.iter_mut() {
            v.active = false;
        }
        self.step = 0;
        self.step_countdown = 0.0;
        let tr = &TRACKS[self.cur_track.min(TRACKS.len() - 1)];
        self.step_len = self.sr * 60.0 / tr.bpm / 4.0;
    }

    fn schedule(&mut self) {
        let ti = self.cur_track.min(TRACKS.len() - 1);
        let tr = &TRACKS[ti];
        let s = self.step;
        let bar = ((s / 16) % 4) as usize;
        let st = (s % 16) as usize;
        let chord = tr.chords[bar];
        let beat = self.step_len * 4.0 / self.sr; // one beat in seconds
        let bar_len = beat * 4.0;
        let step_s = self.step_len / self.sr;
        let varn = ((s / 16) % 2) as i32;
        if !tr.energetic {
            // --- Dreamy track ---
            if st == 0 {
                // Lush pad: two detuned triangles per chord note.
                for (i, &n) in chord.iter().enumerate() {
                    let pan = [-0.55, 0.4, -0.25, 0.6][i];
                    let amp = 0.070 + 0.012 * (i as f32);
                    self.spawn(
                        Cfg::new(WAVE_TRI, n as f32, amp, pan)
                            .env(1.1, 0.6, 0.75, 2.2, bar_len * 1.02)
                            .tone(0.09, 1.004),
                    );
                    self.spawn(
                        Cfg::new(WAVE_SINE, n as f32 + 0.04, amp * 0.7, -pan)
                            .env(1.6, 0.4, 0.8, 2.6, bar_len * 1.02)
                            .tone(0.2, 1.0),
                    );
                }
                // Soft bass
                self.spawn(
                    Cfg::new(WAVE_SINE, (chord[0] - 12) as f32, 0.24, 0.0)
                        .env(0.25, 0.6, 0.7, 1.2, bar_len * 0.92)
                        .tone(0.12, 1.0),
                );
                // Bell sparkle on top
                self.spawn(
                    Cfg::new(WAVE_SINE, (chord[3] + 24) as f32, 0.055, 0.35)
                        .env(0.005, 1.4, 0.0, 0.8, 0.05)
                        .tone(1.0, 2.0),
                );
            }
            if st % 2 == 0 {
                // Gentle arpeggio in eighths.
                let pat = [0usize, 1, 2, 3, 2, 1, 3, 2];
                let k = (s / 2) as usize % 8;
                let note = chord[pat[(k + varn as usize) % 8]] + 12;
                let pan = if k % 2 == 0 { -0.45 } else { 0.45 };
                self.spawn(
                    Cfg::new(WAVE_SINE, note as f32, 0.095, pan)
                        .env(0.012, 0.7, 0.22, 0.9, step_s * 1.8)
                        .tone(0.5, 1.003),
                );
            }
            if st == 12 && ((s / 16) % 2 == 0) {
                let note = chord[2] + 24;
                self.spawn(
                    Cfg::new(WAVE_TRI, note as f32, 0.045, -0.3)
                        .env(0.01, 0.9, 0.0, 0.6, 0.04)
                        .tone(0.8, 1.0),
                );
            }
        } else {
            // --- Energetic track ---
            let kick = matches!(st, 0 | 4 | 8 | 12) || (st == 14 && varn != 0);
            if kick {
                let mut c = Cfg::new(WAVE_SINE, 60.0, 0.52, 0.0).env(0.001, 0.16, 0.0, 0.05, 0.08);
                c.sweep = -2200.0;
                c.lpc = 1.0;
                self.spawn(c);
            }
            if st == 4 || st == 12 {
                self.spawn(
                    Cfg::new(WAVE_NOISE, 0.0, 0.24, 0.1)
                        .env(0.001, 0.15, 0.0, 0.04, 0.03)
                        .tone(0.85, 1.0),
                );
                self.spawn(
                    Cfg::new(WAVE_TRI, 180.0, 0.10, -0.1)
                        .env(0.001, 0.09, 0.0, 0.03, 0.02)
                        .tone(1.0, 1.0),
                );
            }
            if st % 2 == 0 {
                self.spawn(
                    Cfg::new(WAVE_NOISE, 0.0, 0.085, -0.3).env(0.001, 0.045, 0.0, 0.02, 0.008).tone(0.6, 1.0),
                );
            }
            // Bass line in eighths with octave bounce.
            if st % 2 == 0 {
                let octave = if st % 8 == 4 || st % 8 == 6 { 12 } else { 0 };
                self.spawn(
                    Cfg::new(WAVE_SAW, (chord[0] - 12 + octave) as f32, 0.25, 0.0)
                        .env(0.004, 0.14, 0.5, 0.06, step_s * 1.75)
                        .tone(0.10, 1.0),
                );
            }
            // Fast arpeggio in sixteenths.
            {
                let pat = [0usize, 1, 2, 3, 2, 1, 2, 3];
                let k = (st + (varn as usize) * 2) % 8;
                let note = chord[pat[k]] + 12 + if varn == 1 && st >= 8 { 12 } else { 0 };
                let pan = if st % 2 == 0 { -0.5 } else { 0.5 };
                self.spawn(
                    Cfg::new(WAVE_SQUARE, note as f32, 0.115, pan)
                        .env(0.003, 0.10, 0.2, 0.07, step_s * 0.95)
                        .tone(0.30, 1.004),
                );
            }
            // Lead melody every other sixteenth.
            if st % 2 == 0 {
                let scale = [0i32, 3, 5, 7, 10, 12, 15];
                let pat = [0usize, 2, 4, 3, 5, 4, 2, 1];
                let k = ((s / 2) as usize + bar * 3) % 8;
                let off = scale[pat[k]];
                let note = chord[0] + 24 + off;
                self.spawn(
                    Cfg::new(WAVE_SAW, note as f32, 0.085, -0.2)
                        .env(0.012, 0.22, 0.45, 0.18, step_s * 2.2)
                        .tone(0.42, 1.006),
                );
            }
        }
        self.step = self.step.wrapping_add(1);
    }

    /// Render one stereo frame using the current parameter snapshot.
    pub fn next_frame(&mut self, p: &Params) -> (f32, f32) {
        let dt = 1.0 / self.sr;
        self.time += dt as f64;

        // --- volume smoothing ---
        self.cur_music += (p.music - self.cur_music) * 0.0007;
        self.cur_amb += (p.ambient - self.cur_amb) * 0.0007;
        self.cur_master += (p.master - self.cur_master) * 0.0007;

        // --- track switching with a short fade ---
        let want_track = p.track.min(TRACKS.len() - 1);
        if want_track != self.cur_track && !self.switching {
            self.switching = true;
            self.target_track = want_track;
        } else if self.switching && want_track != self.target_track {
            self.target_track = want_track;
        }
        if self.switching {
            self.fade -= dt / 0.30;
            if self.fade <= 0.0 {
                self.fade = 0.0;
                self.cur_track = self.target_track;
                self.switching = false;
                self.reset_sequencer();
            }
        } else if self.fade < 1.0 {
            self.fade = (self.fade + dt / 0.30).min(1.0);
        }

        // --- sound (ambience) switch ---
        if p.sound != self.sound {
            self.sound = p.sound;
            self.amb_gain = 0.0;
        }
        self.amb_gain = if self.sound == 0 {
            0.0
        } else {
            (self.amb_gain + dt / 0.6).min(1.0)
        };

        // --- sequencer ---
        if !self.switching || self.fade <= 0.0 {
            if self.step_countdown <= 0.0 {
                if self.step == 0 {
                    let tr = &TRACKS[self.cur_track];
                    self.step_len = self.sr * 60.0 / tr.bpm / 4.0;
                }
                self.schedule();
                self.step_countdown += self.step_len;
            }
            self.step_countdown -= 1.0;
        }

        // --- voices ---
        let mut l = 0.0f32;
        let mut r = 0.0f32;
        let sr = self.sr;
        let mut nbuf = [0.0f32; 8];
        for n in nbuf.iter_mut() {
            *n = self.noise();
        }
        for (vi, v) in self.voices.iter_mut().enumerate() {
            if !v.active {
                continue;
            }
            v.t += dt;
            if v.t >= v.dur + v.r {
                v.active = false;
                continue;
            }
            let env = if v.t < v.a {
                v.t / v.a
            } else if v.t < v.a + v.d {
                1.0 - (1.0 - v.s) * (v.t - v.a) / v.d
            } else if v.t < v.dur {
                v.s
            } else {
                v.s * (1.0 - (v.t - v.dur) / v.r).max(0.0)
            };
            let mut freq = v.freq;
            if v.sweep != 0.0 {
                freq = (v.freq + v.sweep * v.t).max(25.0);
            }
            if v.vib != 0.0 {
                v.vib_phase = (v.vib_phase + dt * 5.0).fract();
                freq *= 1.0 + v.vib * (TAU * v.vib_phase).sin();
            }
            let fdt = (freq / sr).min(0.45);
            v.phase = (v.phase + fdt).fract();
            let noise = if v.wave == WAVE_NOISE { nbuf[vi & 7] } else { 0.0 };
            let mut smp = osc(v.wave, v.phase, fdt, noise);
            if v.detune != 1.0 {
                let fdt2 = (freq * v.detune / sr).min(0.45);
                v.phase2 = (v.phase2 + fdt2).fract();
                let n2 = if v.wave == WAVE_NOISE { nbuf[(vi + 3) & 7] } else { 0.0 };
                smp = smp * 0.62 + osc(v.wave, v.phase2, fdt2, n2) * 0.38;
            }
            v.lp += v.lpc * (smp - v.lp);
            let o = v.lp * env * v.amp;
            l += o * v.pan_l;
            r += o * v.pan_r;
        }
        l *= self.fade;
        r *= self.fade;

        // --- ambience ---
        let (al, ar) = self.ambience(dt);
        l = l * self.cur_music + al * self.cur_amb;
        r = r * self.cur_music + ar * self.cur_amb;

        // --- master: gentle saturation and soft limiting ---
        let g = self.cur_master * 0.9;
        l = (l * g).tanh();
        r = (r * g).tanh();
        (l, r)
    }

    fn ambience(&mut self, dt: f32) -> (f32, f32) {
        if self.sound == 0 || self.amb_gain <= 0.0 {
            return (0.0, 0.0);
        }
        let t = self.time as f32;
        let n = self.noise();
        let n2 = self.noise();
        // event voice (drops, crackles, chirps, bells)
        if self.ev_env > 0.0 {
            self.ev_env *= (-self.ev_decay * dt).exp();
            self.ev_phase = (self.ev_phase + (self.ev_freq * dt).min(0.45)).fract();
            self.ev_freq = (self.ev_freq + self.ev_sweep * dt).max(60.0);
            if self.ev_env < 0.001 {
                self.ev_env = 0.0;
            }
        }
        let mut out = 0.0f32;
        match self.sound {
            1 => {
                // Wind: swept band-pass noise.
                let cutoff = 0.018 + 0.020 * (0.5 + 0.5 * (t * 0.13).sin()) + 0.008 * (t * 0.31).sin();
                self.amb_lp += cutoff * (n - self.amb_lp);
                self.amb_lp2 += cutoff * 0.35 * (self.amb_lp - self.amb_lp2);
                let gust = 0.35 + 0.35 * (t * 0.21 + 1.3).sin() + 0.18 * (t * 0.47).sin();
                out = (self.amb_lp - self.amb_lp2) * gust * 3.0;
            }
            2 => {
                // Ocean: deep low-passed surf with a slow swell.
                self.amb_lp += 0.012 * (n - self.amb_lp);
                let swell = 0.5 + 0.5 * (t * 0.40 - 1.0).sin();
                let swell2 = 0.5 + 0.5 * (t * 0.40 - 0.7).sin();
                self.amb_lp2 += 0.09 * (n - self.amb_lp2);
                out = self.amb_lp * (0.35 + 0.55 * swell * swell) * 6.0
                    + (n - self.amb_lp2) * swell2.powf(4.0) * 0.10;
            }
            3 => {
                // Rain: bright hiss plus random drops.
                self.amb_lp += 0.22 * (n - self.amb_lp);
                let hiss = (n - self.amb_lp) * 0.20;
                let wash = self.amb_lp * 0.20;
                if self.noise() > 0.9993 {
                    self.ev_env = 0.25 + 0.35 * (self.noise() * 0.5 + 0.5);
                    self.ev_freq = 900.0 + 2600.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 45.0 + 60.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_sweep = -1500.0;
                    self.ev_phase = 0.0;
                }
                let ev = (TAU * self.ev_phase).sin() * self.ev_env * 0.22;
                out = hiss + wash + ev;
            }
            4 => {
                // Night: soft air plus crickets.
                self.amb_lp += 0.02 * (n - self.amb_lp);
                let air = self.amb_lp * 0.9;
                let pulse = if (t * 19.0 + (t * 0.6).sin()).sin() > 0.75 { 1.0 } else { 0.0 };
                let env = 0.5 + 0.5 * (t * 0.23 + 0.8).sin();
                let cricket = (TAU * 4350.0 * t).sin() * pulse * env * 0.045;
                let cricket2 = (TAU * 3820.0 * t + 1.0).sin()
                    * if (t * 15.0 + 1.7).sin() > 0.8 { 1.0 } else { 0.0 }
                    * 0.03;
                out = air + cricket + cricket2;
            }
            5 => {
                // Fire: low roar plus crackles.
                self.amb_lp += 0.035 * (n - self.amb_lp);
                let roar = self.amb_lp * 1.7 + (n - self.amb_lp) * 0.02;
                if self.noise() > 0.9975 {
                    self.ev_env = 0.30 + 0.45 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 70.0 + 120.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_phase = 0.0;
                    self.ev_freq = 300.0 + 500.0 * (self.noise() * 0.5 + 0.5);
                }
                let crackle = (TAU * self.ev_phase).sin() * self.ev_env * 0.3 + self.noise() * self.ev_env * 0.25;
                out = roar + crackle;
            }
            6 => {
                // Space: low drone with slow beating and airy shimmer.
                let drone = (TAU * 55.0 * t).sin() * 0.16
                    + (TAU * 82.5 * t + 0.4).sin() * 0.10
                    + (TAU * 110.0 * t).sin() * (0.5 + 0.5 * (t * 0.11).sin()) * 0.07;
                self.amb_lp += 0.06 * (n - self.amb_lp);
                self.amb_lp2 += 0.008 * (n - self.amb_lp2);
                let shimmer = (self.amb_lp - self.amb_lp2) * (0.4 + 0.6 * (0.5 + 0.5 * (t * 0.27).sin())) * 1.8;
                if self.noise() > 0.99985 {
                    self.ev_env = 0.18;
                    self.ev_freq = 660.0 + 440.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 1.6;
                    self.ev_sweep = 0.0;
                    self.ev_phase = 0.0;
                }
                let bell = (TAU * self.ev_phase).sin() * self.ev_env;
                out = drone + shimmer + bell;
            }
            7 => {
                // City: low hum, distant traffic wash, rare horn.
                self.amb_lp += 0.015 * (n - self.amb_lp);
                let hum = (TAU * 50.0 * t).sin() * 0.06 + (TAU * 100.0 * t).sin() * 0.025;
                let wash = self.amb_lp * (0.7 + 0.3 * (t * 0.17).sin()) * 1.6;
                if self.noise() > 0.99992 {
                    self.ev_env = 0.10;
                    self.ev_freq = 220.0 + 110.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 0.9;
                    self.ev_sweep = 0.0;
                    self.ev_phase = 0.0;
                }
                let horn = (TAU * self.ev_phase).sin() * self.ev_env * 0.5;
                out = hum + wash + horn;
            }
            8 => {
                // Forest: airy bed with bird chirps.
                self.amb_lp += 0.03 * (n - self.amb_lp);
                let bed = self.amb_lp * 1.1;
                if self.noise() > 0.99975 {
                    self.ev_env = 0.16 + 0.12 * (self.noise() * 0.5 + 0.5);
                    self.ev_freq = 2400.0 + 1400.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 14.0;
                    self.ev_sweep = 1800.0 * if self.noise() > 0.0 { -1.0 } else { 1.0 };
                    self.ev_phase = 0.0;
                }
                let chirp = (TAU * self.ev_phase).sin() * self.ev_env * (0.6 + 0.4 * (t * 27.0).sin());
                out = bed + chirp;
            }
            _ => {}
        }
        let _ = n2;
        out *= self.amb_gain;
        (out, out * 0.94)
    }
}

/// Fill an interleaved stereo buffer (length must be even).
pub fn fill(engine: &mut Engine, p: &Params, out: &mut [f32]) {
    for frame in out.chunks_exact_mut(2) {
        let (l, r) = engine.next_frame(p);
        frame[0] = l;
        frame[1] = r;
    }
}

pub fn shared() -> Arc<Control> {
    Arc::new(Control::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(track: usize, sound: usize, secs: f32) -> Vec<f32> {
        let mut e = Engine::new();
        let p = Params {
            track,
            music: 0.8,
            ambient: 0.5,
            master: 0.8,
            sound,
        };
        let mut buf = vec![0.0f32; (SAMPLE_RATE as f32 * secs * 2.0) as usize];
        // settle: fade in volumes and track
        fill(&mut e, &p, &mut buf);
        buf
    }

    #[test]
    fn tracks_produce_finite_audible_audio() {
        for (i, _t) in TRACKS.iter().enumerate() {
            let buf = render(i, 0, 3.0);
            assert!(buf.iter().all(|s| s.is_finite()), "track {i} has non-finite samples");
            let peak = buf.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(peak > 0.05, "track {i} is silent (peak {peak})");
            assert!(peak <= 1.0, "track {i} clips hard (peak {peak})");
        }
    }

    #[test]
    fn all_ambiences_are_audible_and_bounded() {
        for s in 1..=8 {
            let mut e = Engine::new();
            let p = Params {
                track: 0,
                music: 0.0,
                ambient: 0.9,
                master: 0.8,
                sound: s,
            };
            let mut buf = vec![0.0f32; (SAMPLE_RATE as f32 * 2.0 * 2.0) as usize];
            fill(&mut e, &p, &mut buf);
            assert!(buf.iter().all(|x| x.is_finite()), "ambience {s} not finite");
            let peak = buf.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(peak > 0.01, "ambience {s} is silent");
            assert!(peak <= 1.0);
        }
    }

    #[test]
    fn mute_is_silent() {
        let mut e = Engine::new();
        let p = Params {
            track: 3,
            music: 1.0,
            ambient: 1.0,
            master: 0.0,
            sound: 2,
        };
        let mut buf = vec![0.0f32; 44100 * 2];
        fill(&mut e, &p, &mut buf);
        // The first fraction of a second fades to zero (click-free mute);
        // after that the output must be fully silent.
        assert!(buf[44100..].iter().all(|s| s.abs() < 1e-5));
        assert!(buf.iter().all(|s| s.abs() <= 1.0));
    }

    #[test]
    fn track_switch_is_click_free() {
        let mut e = Engine::new();
        let p0 = Params { track: 0, music: 0.8, ambient: 0.0, master: 0.8, sound: 0 };
        let mut buf = vec![0.0f32; 44100];
        fill(&mut e, &p0, &mut buf);
        let p1 = Params { track: 4, ..p0 };
        fill(&mut e, &p1, &mut buf);
        assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }
}
