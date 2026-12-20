#![allow(dead_code)]
//! Arranger: instrument helpers and the per-track step sequencer.

use super::*;

impl Engine {
    // -- helpers used by the arranger --------------------------------------

    pub(super) fn pad_chord(&mut self, chord: [i32; 4], bar_len: f32, energetic: bool) {
        let pans = [-0.55f32, 0.35, -0.2, 0.6];
        for (i, &n) in chord.iter().enumerate() {
            let mut c = Cfg::new(W_SAW, n as f32, if energetic { 0.036 } else { 0.050 }, pans[i]);
            let (a, r) = if energetic { (0.12, 0.55) } else { (0.9, 2.2) };
            c = c
                .env(a, 0.6, 0.82, r, bar_len * 1.02)
                .tone(if energetic { 2100.0 } else { 1650.0 })
                .sends(0.45, 0.0)
                .dup(if energetic { 0.55 } else { 0.18 });
            c.det = 0.007;
            c.f_lfo = 900.0;
            self.spawn(c);
            // warm octave layer, softer
            let mut c2 = Cfg::new(W_TRI, n as f32 + 0.03, if energetic { 0.022 } else { 0.034 }, -pans[i]);
            c2 = c2
                .env(a * 1.2, 0.4, 0.86, r * 1.15, bar_len * 1.02)
                .sends(0.6, 0.0)
                .dup(if energetic { 0.5 } else { 0.15 });
            self.spawn(c2);
        }
    }

    pub(super) fn bass_note(&mut self, midi: i32, amp: f32, dur: f32, energetic: bool) {
        if energetic {
            let mut c = Cfg::new(W_SAW, midi as f32, amp, 0.0);
            c = c
                .env(0.006, 0.16, 0.55, 0.09, dur)
                .tone(230.0)
                .dup(0.7);
            c.f_env = 2.4;
            c.f_decay = 9.0;
            self.spawn(c);
            let sub = Cfg::new(W_BASS, midi as f32, amp * 0.9, 0.0)
                .env(0.01, 0.2, 0.7, 0.1, dur)
                .dup(0.7);
            self.spawn(sub);
        } else {
            let b = Cfg::new(W_BASS, midi as f32, amp, 0.0)
                .env(0.22, 0.5, 0.72, 1.1, dur)
                .dup(0.2);
            self.spawn(b);
        }
    }

    pub(super) fn ep_note(&mut self, midi: f32, amp: f32, pan: f32, dur: f32, bright: bool) {
        let mut c = Cfg::new(W_EP, midi, amp, pan)
            .env(0.004, 0.5, 0.25, 0.45, dur)
            .sends(0.32, 0.42);
        c.fm_ratio = if bright { 2.0 } else { 1.0 };
        c.fm_index = if bright { 1.1 } else { 1.5 };
        self.spawn(c);
    }

    pub(super) fn bell_note(&mut self, midi: f32, amp: f32, pan: f32) {
        let mut c = Cfg::new(W_BELL, midi, amp, pan)
            .env(0.003, 2.4, 0.0, 1.2, 0.08)
            .sends(0.7, 0.35);
        c.fm_ratio = 3.01;
        c.fm_index = 2.2;
        self.spawn(c);
    }

    pub(super) fn kick(&mut self, varn: i32, soft: bool) {
        let mut c = Cfg::new(W_KICK, 43.0, if soft { 0.36 } else { 0.46 }, 0.0)
            .env(0.0015, 0.19, 0.0, 0.07, 0.1);
        c.sweep = 78.0;
        c.sweep_rate = 38.0;
        self.spawn(c);
        self.duck = 1.0;
        let _ = varn;
    }

    pub(super) fn clap(&mut self, amp: f32) {
        let c = Cfg::new(W_CLAP, 60.0, amp, 0.05)
            .env(0.002, 0.16, 0.0, 0.08, 0.06)
            .sends(0.28, 0.12);
        self.spawn(c);
    }

    pub(super) fn hat(&mut self, open: bool, amp: f32, pan: f32) {
        let c = Cfg::new(if open { W_OPENHAT } else { W_HAT }, 60.0, amp, pan)
            .env(0.001, if open { 0.22 } else { 0.05 }, 0.0, 0.04, 0.02)
            .sends(0.08, 0.0);
        self.spawn(c);
    }

    pub(super) fn shaker(&mut self, amp: f32, pan: f32) {
        let c = Cfg::new(W_SHAKER, 60.0, amp, pan).env(0.004, 0.055, 0.0, 0.03, 0.01);
        self.spawn(c);
    }

    /// Chiptune lead/arp voice: a band-limited pulse wave.
    pub(super) fn pulse_note(&mut self, midi: f32, amp: f32, pan: f32, dur: f32, duty: f32) {
        let mut c = Cfg::new(W_SQ, midi, amp, pan)
            .env(0.002, 0.09, 0.48, 0.09, dur)
            .sends(0.26, 0.24);
        c.duty = duty;
        self.spawn(c);
    }

    /// Chiptune bass: triangle wave plus a softly driven sub.
    pub(super) fn chip_bass(&mut self, midi: i32, amp: f32, dur: f32) {
        let tri = Cfg::new(W_TRI, midi as f32, amp, 0.0)
            .env(0.004, 0.10, 0.62, 0.06, dur)
            .tone(1400.0);
        self.spawn(tri);
        let sub = Cfg::new(W_BASS, midi as f32, amp * 0.55, 0.0).env(0.008, 0.12, 0.55, 0.07, dur);
        self.spawn(sub);
    }

    // -- sequencer ---------------------------------------------------------

    pub(super) fn schedule(&mut self) {
        let ti = self.cur_track.min(TRACKS.len() - 1);
        let tr = &TRACKS[ti];
        let style = tr.style;
        let energetic = tr.energetic;
        let s = self.step;
        let bar = ((s / 16) % 4) as usize;
        let st = (s % 16) as usize;
        let chord = tr.chords[bar];
        let beat = self.step_len * 4.0 / self.sr;
        let bar_len = beat * 4.0;
        let step_s = self.step_len / self.sr;
        let varn = ((s / 32) % 2) as i32;
        let half_bar = (s / 16) % 2;

        if style == 3 {
            // ---------------- Chiptune (Pixel Art mode) ----------------
            // Snappy drums: kick on 1 and 3, clap on 2 and 4, crisp 16th hats.
            let kick = matches!(st, 0 | 8) || (st == 6 && half_bar == 1);
            if kick {
                self.kick(varn, true);
            }
            if st == 4 || st == 12 {
                self.clap(0.17);
            }
            if st % 2 == 1 {
                self.hat(false, 0.022, -0.32);
            }
            if st % 4 == 2 {
                self.hat(true, 0.030, 0.28);
            }
            // Triangle bass: driving eighths with an octave bounce.
            if st % 2 == 0 {
                let oct = if st % 8 == 6 { 12 } else { 0 };
                self.chip_bass(chord[0] - 12 + oct, 0.24, step_s * 1.55);
            }
            // Fast pulse arpeggio in sixteenths: classic chiptune shimmer.
            {
                let k = st % 4;
                let note = (chord[k] + 12) as f32;
                let pan = if k % 2 == 0 { -0.38 } else { 0.38 };
                self.pulse_note(note, 0.040, pan, step_s * 0.82, 0.25);
            }
            // Heroic lead melody on eighths in a bright major scale.
            if st % 2 == 0 {
                let scale = [0i32, 2, 4, 5, 7, 9, 11, 12];
                let pat: [usize; 8] = [0, 2, 4, 7, 5, 4, 2, 3];
                let k = ((s / 2) as usize + bar * 2) % 8;
                let note = (chord[0] + 24 + scale[pat[k]]) as f32;
                let dur = step_s * if matches!(st, 0 | 8) { 2.4 } else { 1.7 };
                self.pulse_note(note, 0.062, -0.12, dur, 0.5);
            }
            // Glassy bell sparkle on the second bar.
            if st == 14 && half_bar == 0 {
                self.bell_note((chord[2] + 24) as f32, 0.020, 0.32);
            }
        } else if !energetic {
            // ---------------- Dreamy / chill tracks ----------------
            if st == 0 {
                self.pad_chord(chord, bar_len, false);
                self.bass_note(chord[0] - 12, if style == 1 { 0.20 } else { 0.17 }, bar_len * 0.9, false);
                if style == 2 {
                    self.bell_note((chord[3] + 24) as f32, 0.030, 0.4);
                }
            }
            // Arpeggio in eighths: electric piano, alternating pan.
            if st % 2 == 0 {
                let pat: [usize; 8] = match style {
                    0 => [0, 1, 2, 3, 2, 1, 3, 2],
                    1 => [0, 2, 1, 3, 2, 0, 3, 1],
                    _ => [1, 2, 3, 2, 0, 2, 3, 1],
                };
                let k = ((s / 2) as usize + bar * 2) % 8;
                let note = chord[pat[k]] as f32 + 12.0;
                let pan = if k % 2 == 0 { -0.42 } else { 0.42 };
                let accent = if k == 0 || k == 4 { 1.0 } else { 0.78 };
                self.ep_note(note, 0.085 * accent, pan, step_s * 1.6, style == 2);
            }
            // Soft bell on beat 4 of every other bar.
            if st == 12 && half_bar == 0 {
                let note = (chord[2] + 24) as f32;
                self.bell_note(note, 0.026, if style == 0 { -0.3 } else { 0.35 });
            }
            // Gentle mid-bar pad lift.
            if st == 8 && style == 1 {
                let n = (chord[1] + 12) as f32;
                let mut c = Cfg::new(W_TRI, n, 0.036, 0.25).env(0.5, 0.4, 0.8, 0.9, bar_len * 0.45);
                c = c.sends(0.6, 0.25);
                self.spawn(c);
            }
        } else {
            // ---------------- Energetic tracks ----------------
            // Kick: four on the floor with a soft pickup every other bar.
            let kick = matches!(st, 0 | 4 | 8 | 12) || (st == 14 && varn != 0 && half_bar == 1);
            if kick {
                self.kick(varn, style == 0);
            }
            // Clap on 2 and 4.
            if st == 4 || st == 12 {
                self.clap(if style == 1 { 0.20 } else { 0.23 });
            }
            // Hats: offbeat open hat, soft closed 16ths, light shaker.
            if st % 4 == 2 {
                self.hat(true, 0.040, 0.25);
            }
            if st % 2 == 1 {
                self.hat(false, 0.028, -0.3);
            }
            if style != 0 {
                self.shaker(if st % 2 == 0 { 0.020 } else { 0.012 }, if st % 2 == 0 { 0.4 } else { -0.4 });
            }
            // Pad bed every bar, sidechained to the kick.
            if st == 0 {
                self.pad_chord(chord, bar_len, true);
            }
            // Bass: rolling eighths with octave lift.
            if st % 2 == 0 {
                let oct = if (st == 6 && style != 2) || (st == 10 && style == 2) { 12 } else { 0 };
                self.bass_note(chord[0] - 12 + oct, 0.20, step_s * 1.7, true);
            }
            // Pluck arpeggio in sixteenths.
            {
                let pat: [usize; 8] = match style {
                    0 => [0, 1, 2, 3, 2, 1, 2, 3],
                    1 => [0, 2, 1, 3, 0, 2, 3, 1],
                    _ => [0, 3, 1, 2, 3, 1, 2, 0],
                };
                let k = (st + (varn as usize) * 2) % 8;
                let lift = if varn == 1 && st >= 8 { 12 } else { 0 };
                let note = (chord[pat[k]] + 12 + lift) as f32;
                let pan = if st % 2 == 0 { -0.46 } else { 0.46 };
                let acc = if st % 4 == 0 { 1.0 } else { 0.72 };
                self.ep_note(note, 0.052 * acc, pan, step_s * 0.95, true);
            }
            // Lead melody on eighths (style-dependent).
            if st % 2 == 0 {
                let scale = [0i32, 3, 5, 7, 10, 12, 15];
                let pat: [usize; 8] = match style {
                    0 => [0, 2, 4, 3, 5, 4, 2, 1],
                    1 => [2, 4, 3, 5, 4, 6, 4, 2],
                    _ => [0, 3, 4, 6, 4, 3, 5, 2],
                };
                let k = ((s / 2) as usize + bar * 3) % 8;
                let note = (chord[0] + 24 + scale[pat[k]]) as f32;
                if style == 1 {
                    self.ep_note(note, 0.060, -0.15, step_s * 2.0, false);
                } else {
                    let mut c = Cfg::new(W_TRI, note, 0.058, -0.15)
                        .env(0.015, 0.25, 0.5, 0.22, step_s * 2.0)
                        .sends(0.4, 0.38);
                    c.det = 0.004;
                    self.spawn(c);
                }
            }
            // Shimmer bell accents.
            if st == 8 && half_bar == 1 && style != 0 {
                self.bell_note((chord[2] + 24) as f32, 0.022, 0.3);
            }
        }
        self.step = self.step.wrapping_add(1);
    }
}
