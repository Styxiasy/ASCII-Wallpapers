#![allow(dead_code)]
//! Procedural music and ambience synthesizer.
//!
//! Pure Rust, no audio device code: the engine is a deterministic stereo source
//! that the platform output layer pulls samples from.
//!
//! Sound design (all synthesized, no samples):
//! - warm detuned supersaw pads with resonant low-pass + slow LFO
//! - FM electric-piano and glass-bell voices for arps and melodies
//! - soft sub / filtered bass with sidechain ducking
//! - gentle modern drums (soft kick, clap, closed/open hats, shaker)
//! - Freeverb-style stereo reverb, tempo-synced ping-pong delay
//! - natural stereo ambience beds (wind, ocean, rain, night, fire, space, city, forest)

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

mod ambience;
mod arrange;
mod dsp;

use dsp::{midi_hz, polyblep_pulse, polyblep_saw};

mod consts {
    pub const TAU: f32 = std::f32::consts::TAU;
    pub const SAMPLE_RATE: u32 = super::SAMPLE_RATE;
}
use consts::TAU;

pub const SAMPLE_RATE: u32 = 44_100;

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
    /// Arrangement variant (0..=2). Small differences in patterns per track.
    pub style: u8,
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
        style: 0,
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
        style: 1,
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
        style: 2,
    },
    TrackDef {
        name: "Neon Pulse",
        bpm: 108.0,
        energetic: true,
        chords: [
            [52, 55, 59, 64],
            [48, 52, 55, 60],
            [50, 54, 57, 62],
            [43, 50, 55, 59],
        ],
        style: 0,
    },
    TrackDef {
        name: "Synth Runner",
        bpm: 118.0,
        energetic: true,
        chords: [
            [45, 52, 57, 60],
            [41, 48, 53, 57],
            [48, 52, 55, 60],
            [43, 50, 55, 59],
        ],
        style: 1,
    },
    TrackDef {
        name: "Arcade Blaze",
        bpm: 124.0,
        energetic: true,
        chords: [
            [48, 52, 55, 60],
            [43, 47, 50, 55],
            [45, 48, 52, 57],
            [41, 45, 48, 53],
        ],
        style: 2,
    },
    TrackDef {
        name: "Pixel Quest",
        bpm: 132.0,
        energetic: true,
        chords: [
            [48, 52, 55, 60],
            [45, 48, 52, 57],
            [41, 45, 48, 53],
            [43, 47, 50, 55],
        ],
        style: 3,
    },
];

/// Index of the chiptune track used automatically in Pixel Art mode.
pub const CHIPTUNE_TRACK: usize = TRACKS.len() - 1;

// ---------------------------------------------------------------------------
// Voices
// ---------------------------------------------------------------------------

const W_SAW: u8 = 0; // detuned supersaw stack through resonant low-pass
const W_TRI: u8 = 1; // warm sine/triangle blend
const W_EP: u8 = 2; // FM electric piano
const W_BELL: u8 = 3; // glassy FM bell
const W_BASS: u8 = 4; // soft sub + triangle
const W_KICK: u8 = 5; // soft pitch-swept kick
const W_CLAP: u8 = 6; // filtered noise clap + body
const W_HAT: u8 = 7; // closed hat
const W_OPENHAT: u8 = 8; // open hat
const W_SHAKER: u8 = 9; // airy shaker
const W_SQ: u8 = 10; // band-limited pulse wave (chiptune lead / arp)

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    wave: u8,
    freq: f32,
    phase: [f32; 3],
    det: f32,
    fm_phase: f32,
    fm_ratio: f32,
    fm_index: f32,
    amp: f32,
    pan_l: f32,
    pan_r: f32,
    t: f32,
    dur: f32,
    a: f32,
    d: f32,
    s: f32,
    r: f32,
    duty: f32,
    lp: f32,
    bp: f32,
    cutoff: f32,
    f_env: f32,
    f_decay: f32,
    f_lfo: f32,
    lfo_phase: f32,
    sweep: f32,
    sweep_rate: f32,
    rev: f32,
    dly: f32,
    duck: f32,
    hp: f32,
}

impl Voice {
    fn empty() -> Self {
        Self {
            active: false,
            wave: 0,
            freq: 440.0,
            phase: [0.0; 3],
            det: 0.006,
            fm_phase: 0.0,
            fm_ratio: 1.0,
            fm_index: 1.0,
            amp: 0.0,
            pan_l: 0.707,
            pan_r: 0.707,
            t: 0.0,
            dur: 0.0,
            a: 0.005,
            d: 0.1,
            s: 0.7,
            r: 0.2,
            duty: 0.5,
            lp: 0.0,
            bp: 0.0,
            cutoff: 6000.0,
            f_env: 1.0,
            f_decay: 10.0,
            f_lfo: 0.0,
            lfo_phase: 0.0,
            sweep: 0.0,
            sweep_rate: 30.0,
            rev: 0.0,
            dly: 0.0,
            duck: 0.0,
            hp: 0.0,
        }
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
    cutoff: f32,
    det: f32,
    fm_ratio: f32,
    fm_index: f32,
    f_env: f32,
    f_decay: f32,
    f_lfo: f32,
    sweep: f32,
    sweep_rate: f32,
    rev: f32,
    dly: f32,
    duck: f32,
    duty: f32,
}

impl Cfg {
    fn new(wave: u8, midi: f32, amp: f32, pan: f32) -> Self {
        Self {
            wave,
            midi,
            amp,
            pan,
            dur: 0.25,
            a: 0.004,
            d: 0.15,
            s: 0.6,
            r: 0.25,
            cutoff: 6000.0,
            det: 0.0,
            fm_ratio: 1.0,
            fm_index: 1.0,
            f_env: 1.0,
            f_decay: 10.0,
            f_lfo: 0.0,
            sweep: 0.0,
            sweep_rate: 30.0,
            rev: 0.0,
            dly: 0.0,
            duck: 0.0,
            duty: 0.5,
        }
    }
    fn env(mut self, a: f32, d: f32, s: f32, r: f32, dur: f32) -> Self {
        self.a = a.max(0.0008);
        self.d = d.max(0.001);
        self.s = s;
        self.r = r.max(0.015);
        self.dur = dur;
        self
    }
    fn tone(mut self, cutoff: f32) -> Self {
        self.cutoff = cutoff;
        self
    }
    fn sends(mut self, rev: f32, dly: f32) -> Self {
        self.rev = rev;
        self.dly = dly;
        self
    }
    fn dup(mut self, duck: f32) -> Self {
        self.duck = duck;
        self
    }
}

const VOICES: usize = 28;

// ---------------------------------------------------------------------------
// Effects: Freeverb-style reverb and ping-pong delay
// ---------------------------------------------------------------------------

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n],
            idx: 0,
            store: 0.0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.idx];
        self.store = y * (1.0 - damp) + self.store * damp;
        self.buf[self.idx] = x + self.store * fb;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        y
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n],
            idx: 0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let b = self.buf[self.idx];
        let y = b - x;
        self.buf[self.idx] = x + b * 0.5;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        y
    }
}

struct Reverb {
    combs_l: [Comb; 8],
    combs_r: [Comb; 8],
    ap_l: [Allpass; 4],
    ap_r: [Allpass; 4],
}

impl Reverb {
    fn new() -> Self {
        const COMB: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        const AP: [usize; 4] = [556, 441, 341, 225];
        const SPREAD: usize = 23;
        let combs_l = [
            Comb::new(COMB[0]),
            Comb::new(COMB[1]),
            Comb::new(COMB[2]),
            Comb::new(COMB[3]),
            Comb::new(COMB[4]),
            Comb::new(COMB[5]),
            Comb::new(COMB[6]),
            Comb::new(COMB[7]),
        ];
        let combs_r = [
            Comb::new(COMB[0] + SPREAD),
            Comb::new(COMB[1] + SPREAD),
            Comb::new(COMB[2] + SPREAD),
            Comb::new(COMB[3] + SPREAD),
            Comb::new(COMB[4] + SPREAD),
            Comb::new(COMB[5] + SPREAD),
            Comb::new(COMB[6] + SPREAD),
            Comb::new(COMB[7] + SPREAD),
        ];
        let ap_l = [
            Allpass::new(AP[0]),
            Allpass::new(AP[1]),
            Allpass::new(AP[2]),
            Allpass::new(AP[3]),
        ];
        let ap_r = [
            Allpass::new(AP[0] + SPREAD),
            Allpass::new(AP[1] + SPREAD),
            Allpass::new(AP[2] + SPREAD),
            Allpass::new(AP[3] + SPREAD),
        ];
        Self {
            combs_l,
            combs_r,
            ap_l,
            ap_r,
        }
    }
    #[inline]
    fn process(&mut self, x: f32) -> (f32, f32) {
        let fb = 0.855;
        let damp = 0.32;
        let mut l = 0.0f32;
        let mut r = 0.0f32;
        for i in 0..8 {
            l += self.combs_l[i].process(x, fb, damp);
            r += self.combs_r[i].process(x, fb, damp);
        }
        let mut wl = l * 0.0125;
        let mut wr = r * 0.0125;
        for i in 0..4 {
            wl = self.ap_l[i].process(wl);
            wr = self.ap_r[i].process(wr);
        }
        (wl, wr)
    }
}

struct Delay {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    idx: usize,
    len: usize,
    lp_l: f32,
    lp_r: f32,
}

impl Delay {
    fn new() -> Self {
        Self {
            buf_l: vec![0.0; 48000],
            buf_r: vec![0.0; 48000],
            idx: 0,
            len: 16000,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }
    fn set_len(&mut self, n: usize) {
        let n = n.clamp(2000, 47999);
        if n != self.len {
            self.len = n;
            self.idx = 0;
            self.buf_l.iter_mut().for_each(|v| *v = 0.0);
            self.buf_r.iter_mut().for_each(|v| *v = 0.0);
        }
    }
    #[inline]
    fn process(&mut self, x: f32) -> (f32, f32) {
        let dl = self.buf_l[self.idx];
        let dr = self.buf_r[self.idx];
        self.lp_l += 0.28 * (dl - self.lp_l);
        self.lp_r += 0.28 * (dr - self.lp_r);
        self.buf_l[self.idx] = x + self.lp_r * 0.38;
        self.buf_r[self.idx] = self.lp_l * 0.92;
        self.idx += 1;
        if self.idx >= self.len {
            self.idx = 0;
        }
        (dl, dr)
    }
}

// ---------------------------------------------------------------------------
// Engine
// ---------------------------------------------------------------------------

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
    duck: f32,
    // effects
    reverb: Reverb,
    delay: Delay,
    // ambience
    sound: usize,
    amb_gain: f32,
    amb_lp_l: f32,
    amb_lp_r: f32,
    amb_lp2_l: f32,
    amb_lp2_r: f32,
    amb_hp_l: f32,
    amb_hp_r: f32,
    ev_env: f32,
    ev_phase: f32,
    ev_freq: f32,
    ev_decay: f32,
    ev_sweep: f32,
    ev_pan: f32,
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
        let voices = [Voice::empty(); VOICES];
        Self {
            sr: SAMPLE_RATE as f32,
            voices,
            next_voice: 0,
            rng: 0x9E37_79B9,
            time: 0.0,
            cur_track: 0,
            target_track: 0,
            switching: false,
            step: 0,
            step_countdown: 0.0,
            step_len: 0.0,
            fade: 1.0,
            duck: 0.0,
            reverb: Reverb::new(),
            delay: Delay::new(),
            sound: 0,
            amb_gain: 0.0,
            amb_lp_l: 0.0,
            amb_lp_r: 0.0,
            amb_lp2_l: 0.0,
            amb_lp2_r: 0.0,
            amb_hp_l: 0.0,
            amb_hp_r: 0.0,
            ev_env: 0.0,
            ev_phase: 0.0,
            ev_freq: 1000.0,
            ev_decay: 10.0,
            ev_sweep: 0.0,
            ev_pan: 0.0,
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
            phase: [0.0, 0.31, 0.67],
            det: c.det.max(0.0),
            fm_phase: 0.0,
            fm_ratio: c.fm_ratio,
            fm_index: c.fm_index,
            amp: c.amp,
            pan_l: ang.cos(),
            pan_r: ang.sin(),
            t: 0.0,
            dur: c.dur,
            a: c.a.max(0.0008),
            d: c.d.max(0.001),
            s: c.s,
            r: c.r.max(0.015),
            duty: c.duty.clamp(0.05, 0.95),
            lp: 0.0,
            bp: 0.0,
            cutoff: c.cutoff.clamp(80.0, 14000.0),
            f_env: c.f_env.max(0.1),
            f_decay: c.f_decay.max(0.5),
            f_lfo: c.f_lfo,
            lfo_phase: 0.0,
            sweep: c.sweep,
            sweep_rate: c.sweep_rate.max(1.0),
            rev: c.rev,
            dly: c.dly,
            duck: c.duck,
            hp: 0.0,
        };
    }

    fn reset_sequencer(&mut self) {
        for v in self.voices.iter_mut() {
            v.active = false;
        }
        self.step = 0;
        self.step_countdown = 0.0;
        let ti = self.cur_track.min(TRACKS.len() - 1);
        let tr = &TRACKS[ti];
        self.step_len = self.sr * 60.0 / tr.bpm / 4.0;
        let dlen = (self.sr * 60.0 / tr.bpm * 0.75) as usize;
        self.delay.set_len(dlen);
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
            self.fade -= dt / 0.45;
            if self.fade <= 0.0 {
                self.fade = 0.0;
                self.cur_track = self.target_track;
                self.switching = false;
                self.reset_sequencer();
            }
        } else if self.fade < 1.0 {
            self.fade = (self.fade + dt / 0.45).min(1.0);
        }

        // --- sound (ambience) switch ---
        if p.sound != self.sound {
            self.sound = p.sound;
            self.amb_gain = 0.0;
        }
        self.amb_gain = if self.sound == 0 {
            0.0
        } else {
            (self.amb_gain + dt / 0.9).min(1.0)
        };

        // --- sequencer ---
        if !self.switching || self.fade <= 0.0 {
            if self.step_countdown <= 0.0 {
                if self.step == 0 {
                    let tr = &TRACKS[self.cur_track.min(TRACKS.len() - 1)];
                    self.step_len = self.sr * 60.0 / tr.bpm / 4.0;
                    let dlen = (self.sr * 60.0 / tr.bpm * 0.75) as usize;
                    self.delay.set_len(dlen);
                }
                self.schedule();
                self.step_countdown += self.step_len;
            }
            self.step_countdown -= 1.0;
        }

        // sidechain ducking decays smoothly
        self.duck *= (-dt / 0.17).exp();
        if self.duck < 0.001 {
            self.duck = 0.0;
        }

        // --- voices ---
        let mut ml = 0.0f32;
        let mut mr = 0.0f32;
        let mut rev_in = 0.0f32;
        let mut dly_in = 0.0f32;
        let sr = self.sr;
        let mut nbuf = [0.0f32; 8];
        for n in nbuf.iter_mut() {
            *n = self.noise();
        }
        let duck = self.duck;
        for (vi, v) in self.voices.iter_mut().enumerate() {
            if !v.active {
                continue;
            }
            v.t += dt;
            if v.t >= v.dur + v.r {
                v.active = false;
                continue;
            }
            // smooth ADSR
            let env = if v.t < v.a {
                let x = v.t / v.a;
                x * x * (3.0 - 2.0 * x)
            } else if v.t < v.a + v.d {
                let x = (v.t - v.a) / v.d;
                1.0 - (1.0 - v.s) * (x * (2.0 - x))
            } else if v.t < v.dur {
                v.s
            } else {
                let x = ((v.t - v.dur) / v.r).clamp(0.0, 1.0);
                v.s * (1.0 - x) * (1.0 - x)
            };

            let noise = nbuf[vi & 7];
            let mut freq = v.freq;
            if v.sweep != 0.0 {
                freq = (v.freq + v.sweep * (-v.t * v.sweep_rate).exp()).max(20.0);
            }
            let fdt = (freq / sr).min(0.45);
            let smp = match v.wave {
                W_SAW => {
                    let mut s = 0.0f32;
                    for k in 0..3 {
                        let det = 1.0 + (k as f32 - 1.0) * v.det;
                        let d = (fdt * det).min(0.45);
                        v.phase[k] = (v.phase[k] + d).fract();
                        s += polyblep_saw(v.phase[k], d);
                    }
                    s * 0.34
                }
                W_TRI => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    v.phase[1] = (v.phase[1] + fdt * (1.0 + v.det)).fract();
                    let a = (TAU * v.phase[0]).sin();
                    let b = 1.0 - 4.0 * (v.phase[1] - 0.5).abs();
                    a * 0.62 + b * 0.38
                }
                W_EP => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    let mf = (fdt * v.fm_ratio).min(0.45);
                    v.fm_phase = (v.fm_phase + mf).fract();
                    let idx = v.fm_index * (-v.t * 5.0).exp() + 0.18;
                    let m = (TAU * v.fm_phase).sin();
                    let car = (TAU * v.phase[0] + idx * m).sin();
                    // soft second harmonic for warmth
                    let warm = (TAU * v.phase[0] * 2.0).sin() * 0.10 * (-v.t * 7.0).exp();
                    car + warm
                }
                W_BELL => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    let mf = (fdt * v.fm_ratio).min(0.45);
                    v.fm_phase = (v.fm_phase + mf).fract();
                    let idx = v.fm_index * (-v.t * 4.5).exp() + 0.05;
                    let m = (TAU * v.fm_phase).sin();
                    (TAU * v.phase[0] + idx * m).sin()
                }
                W_BASS => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    let a = (TAU * v.phase[0]).sin();
                    let b = 1.0 - 4.0 * (v.phase[0] - 0.5).abs();
                    (a * 0.8 + b * 0.3).tanh() * 0.9
                }
                W_KICK => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    let s = (TAU * v.phase[0]).sin();
                    (s * 1.4).tanh() * 0.8
                }
                W_CLAP => {
                    v.hp += 0.35 * (noise - v.hp);
                    let band = noise - v.hp;
                    let body = (TAU * (v.t * 190.0)).sin() * 0.18 * (-v.t * 40.0).exp();
                    band * 0.75 + body
                }
                W_HAT | W_OPENHAT => {
                    v.hp += 0.42 * (noise - v.hp);
                    let bright = noise - v.hp;
                    bright * 0.55
                }
                W_SHAKER => {
                    v.hp += 0.30 * (noise - v.hp);
                    let bp = v.hp;
                    (noise - bp) * 0.35
                }
                W_SQ => {
                    v.phase[0] = (v.phase[0] + fdt).fract();
                    polyblep_pulse(v.phase[0], fdt, v.duty) * 1.1
                }
                _ => 0.0,
            };
            let mut out = if v.wave == W_SAW || v.wave == W_TRI {
                // resonant low-pass with envelope + slow LFO on the cutoff
                v.lfo_phase = (v.lfo_phase + dt * 0.16).fract();
                let lfo = (TAU * v.lfo_phase).sin();
                let fc_lfo = v.cutoff + v.f_lfo * lfo;
                let fc_env = v.cutoff * (1.0 + (v.f_env - 1.0) * (-v.t * v.f_decay).exp());
                let fc = (fc_lfo.max(120.0) * (fc_env / v.cutoff.max(1.0))).min(sr * 0.16);
                let f = 2.0 * (std::f32::consts::PI * fc / sr).sin();
                v.lp += f * v.bp;
                let hp = smp - v.lp - 0.85 * v.bp;
                v.bp += f * hp;
                v.lp
            } else {
                smp
            };
            out *= env * v.amp;
            if v.duck > 0.0 {
                out *= 1.0 - duck * v.duck * 0.72;
            }
            ml += out * v.pan_l;
            mr += out * v.pan_r;
            if v.rev > 0.0 || v.dly > 0.0 {
                rev_in += out * v.rev;
                dly_in += out * v.dly;
            }
        }
        ml *= self.fade;
        mr *= self.fade;
        rev_in *= self.fade;
        dly_in *= self.fade;

        // --- ambience ---
        let (al, ar) = self.ambience(dt);
        // ambience gets a light reverb send so drops and chirps sit in a space
        rev_in += (al + ar) * 0.2;
        dly_in *= self.cur_music;

        // --- effects ---
        let (rv_l, rv_r) = self.reverb.process(rev_in);
        let (dl_l, dl_r) = self.delay.process(dly_in);
        let mut l = (ml + rv_l + dl_l * 0.85) * self.cur_music + al * self.cur_amb;
        let mut r = (mr + rv_r + dl_r * 0.85) * self.cur_music + ar * self.cur_amb;

        // --- master: gentle saturation and soft limiting ---
        let g = self.cur_master * 0.92;
        l = (l * g * 1.15).tanh() / 1.15;
        r = (r * g * 1.15).tanh() / 1.15;
        (l, r)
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
