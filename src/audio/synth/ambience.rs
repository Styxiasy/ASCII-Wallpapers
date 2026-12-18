#![allow(dead_code)]
//! Stereo ambience generator (wind, ocean, rain, night, fire, space, city, forest).

use super::*;

impl Engine {
    // -- ambience ----------------------------------------------------------

    pub(super) fn ambience(&mut self, dt: f32) -> (f32, f32) {
        if self.sound == 0 || self.amb_gain <= 0.0 {
            return (0.0, 0.0);
        }
        let t = self.time as f32;
        let nl = self.noise();
        let nr = self.noise();

        // event voice: drops, crackles, chirps, bells (panned)
        if self.ev_env > 0.0 {
            self.ev_env *= (-self.ev_decay * dt).exp();
            self.ev_phase = (self.ev_phase + (self.ev_freq * dt).min(0.45)).fract();
            self.ev_freq = (self.ev_freq + self.ev_sweep * dt).max(50.0);
            if self.ev_env < 0.0008 {
                self.ev_env = 0.0;
            }
        }
        let ev = (TAU * self.ev_phase).sin() * self.ev_env;

        let mut out_l = 0.0f32;
        let mut out_r = 0.0f32;
        match self.sound {
            1 => {
                // Wind: stereo band-passed noise with slow gusts.
                let cut = 0.020 + 0.016 * (0.5 + 0.5 * (t * 0.11).sin()) + 0.006 * (t * 0.29).sin();
                self.amb_lp_l += cut * (nl - self.amb_lp_l);
                self.amb_lp_r += cut * (nr - self.amb_lp_r);
                self.amb_lp2_l += cut * 0.32 * (self.amb_lp_l - self.amb_lp2_l);
                self.amb_lp2_r += cut * 0.32 * (self.amb_lp_r - self.amb_lp2_r);
                let gust_l = 0.34 + 0.30 * (t * 0.19 + 1.3).sin() + 0.16 * (t * 0.43).sin();
                let gust_r = 0.34 + 0.30 * (t * 0.19 + 1.55).sin() + 0.16 * (t * 0.41).sin();
                out_l = (self.amb_lp_l - self.amb_lp2_l) * gust_l * 3.0;
                out_r = (self.amb_lp_r - self.amb_lp2_r) * gust_r * 3.0;
            }
            2 => {
                // Ocean: deep surf with a slow swell and foam hiss.
                self.amb_lp_l += 0.010 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.010 * (nr - self.amb_lp_r);
                self.amb_lp2_l += 0.085 * (nl - self.amb_lp2_l);
                self.amb_lp2_r += 0.085 * (nr - self.amb_lp2_r);
                let s1 = 0.5 + 0.5 * (t * 0.42 - 1.0).sin();
                let s2 = 0.5 + 0.5 * (t * 0.42 - 0.78).sin();
                let a1 = s1.powf(2.2);
                let a2 = s2.powf(2.2);
                let foam_l = (nl - self.amb_lp2_l) * a1.powf(2.0) * 0.12;
                let foam_r = (nr - self.amb_lp2_r) * a2.powf(2.0) * 0.12;
                out_l = self.amb_lp_l * (0.30 + 0.62 * a1) * 5.5 + foam_l;
                out_r = self.amb_lp_r * (0.30 + 0.62 * a2) * 5.5 + foam_r;
            }
            3 => {
                // Rain: stereo hiss, soft wash and scattered drops.
                self.amb_lp_l += 0.24 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.24 * (nr - self.amb_lp_r);
                let hiss_l = (nl - self.amb_lp_l) * 0.19;
                let hiss_r = (nr - self.amb_lp_r) * 0.19;
                self.amb_lp2_l += 0.03 * (nl - self.amb_lp2_l);
                self.amb_lp2_r += 0.03 * (nr - self.amb_lp2_r);
                let wash_l = self.amb_lp2_l * 0.75;
                let wash_r = self.amb_lp2_r * 0.75;
                if self.noise() > 0.99955 {
                    self.ev_env = 0.16 + 0.22 * (self.noise() * 0.5 + 0.5);
                    self.ev_freq = 1100.0 + 2400.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 48.0 + 55.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_sweep = -1700.0;
                    self.ev_phase = 0.0;
                    self.ev_pan = self.noise();
                }
                let pan = self.ev_pan.clamp(-1.0, 1.0);
                let gl = ((1.0 - pan) * 0.5).sqrt();
                let gr = ((1.0 + pan) * 0.5).sqrt();
                out_l = hiss_l + wash_l + ev * gl * 0.5;
                out_r = hiss_r + wash_r + ev * gr * 0.5;
            }
            4 => {
                // Night: warm air and distant, soft crickets.
                self.amb_lp_l += 0.018 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.018 * (nr - self.amb_lp_r);
                self.amb_lp2_l += 0.006 * (nl - self.amb_lp2_l);
                self.amb_lp2_r += 0.006 * (nr - self.amb_lp2_r);
                let air_l = self.amb_lp_l * 0.85 + self.amb_lp2_l * 0.5;
                let air_r = self.amb_lp_r * 0.85 + self.amb_lp2_r * 0.5;
                let breathe = 0.55 + 0.45 * (t * 0.21 + 0.8).sin();
                let gate1 = ((t * 17.0 + (t * 0.5).sin()).sin() * 0.5 + 0.5).powf(6.0);
                let gate2 = ((t * 13.0 + 1.7 + (t * 0.37).sin()).sin() * 0.5 + 0.5).powf(8.0);
                let c1 = (TAU * 4180.0 * t).sin() * gate1 * breathe * 0.030;
                let c2 = (TAU * 3560.0 * t + 1.0).sin() * gate2 * (0.6 + 0.4 * (t * 0.19).sin()) * 0.022;
                out_l = air_l + c1 + c2 * 0.4;
                out_r = air_r + c1 * 0.4 + c2;
            }
            5 => {
                // Fire: low warm roar with soft crackles.
                self.amb_lp_l += 0.030 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.030 * (nr - self.amb_lp_r);
                let flutter = 0.82 + 0.18 * (t * 1.7 + (t * 0.9).sin()).sin();
                let roar_l = self.amb_lp_l * 1.55 * flutter + (nl - self.amb_lp_l) * 0.018;
                let roar_r = self.amb_lp_r * 1.55 * flutter + (nr - self.amb_lp_r) * 0.018;
                if self.noise() > 0.9972 {
                    self.ev_env = 0.16 + 0.26 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 65.0 + 110.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_phase = 0.0;
                    self.ev_freq = 380.0 + 620.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_sweep = 0.0;
                    self.ev_pan = self.noise();
                }
                let pan = self.ev_pan.clamp(-1.0, 1.0);
                let gl = ((1.0 - pan) * 0.5).sqrt();
                let gr = ((1.0 + pan) * 0.5).sqrt();
                let crackle = (ev * 0.6 + self.noise() * self.ev_env * 0.20) * 0.6;
                out_l = roar_l + crackle * gl;
                out_r = roar_r + crackle * gr;
            }
            6 => {
                // Space: warm drone with slow beating and shimmer.
                let beats = 0.5 + 0.5 * (t * 0.07).sin();
                let drone = (TAU * 55.0 * t).sin() * 0.14
                    + (TAU * 82.5 * t + 0.4).sin() * 0.085
                    + (TAU * 110.0 * t).sin() * (0.35 + 0.45 * beats) * 0.06
                    + (TAU * 164.8 * t + 0.9).sin() * (0.5 + 0.5 * (t * 0.13).sin()) * 0.028;
                self.amb_lp_l += 0.055 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.055 * (nr - self.amb_lp_r);
                self.amb_lp2_l += 0.007 * (nl - self.amb_lp2_l);
                self.amb_lp2_r += 0.007 * (nr - self.amb_lp2_r);
                let sh_l = (self.amb_lp_l - self.amb_lp2_l) * (0.4 + 0.6 * (0.5 + 0.5 * (t * 0.23).sin())) * 1.7;
                let sh_r = (self.amb_lp_r - self.amb_lp2_r) * (0.4 + 0.6 * (0.5 + 0.5 * (t * 0.23 + 0.4).sin())) * 1.7;
                if self.noise() > 0.99985 {
                    self.ev_env = 0.13;
                    self.ev_freq = 660.0 + 440.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 1.5;
                    self.ev_sweep = 0.0;
                    self.ev_phase = 0.0;
                    self.ev_pan = self.noise();
                }
                let pan = self.ev_pan.clamp(-1.0, 1.0);
                let gl = ((1.0 - pan) * 0.5).sqrt();
                let gr = ((1.0 + pan) * 0.5).sqrt();
                let bell = ev * 0.55;
                out_l = drone + sh_l + bell * gl;
                out_r = drone * 0.96 + sh_r + bell * gr;
            }
            7 => {
                // City: soft distant hum and traffic wash with rare low tones.
                self.amb_lp_l += 0.013 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.013 * (nr - self.amb_lp_r);
                let hum = (TAU * 50.0 * t).sin() * 0.045 + (TAU * 98.0 * t).sin() * 0.020
                    + (TAU * 147.0 * t + 0.3).sin() * 0.008;
                let wl = self.amb_lp_l * (0.65 + 0.35 * (t * 0.15).sin()) * 1.5;
                let wr = self.amb_lp_r * (0.65 + 0.35 * (t * 0.15 + 0.5).sin()) * 1.5;
                if self.noise() > 0.99992 {
                    self.ev_env = 0.085;
                    self.ev_freq = 196.0 + 55.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 0.8;
                    self.ev_sweep = 0.0;
                    self.ev_phase = 0.0;
                    self.ev_pan = self.noise();
                }
                let pan = self.ev_pan.clamp(-1.0, 1.0);
                let gl = ((1.0 - pan) * 0.5).sqrt();
                let gr = ((1.0 + pan) * 0.5).sqrt();
                let tone = ev * 0.5;
                out_l = hum + wl + tone * gl;
                out_r = hum + wr + tone * gr;
            }
            8 => {
                // Forest: airy bed with gentle bird chirps.
                self.amb_lp_l += 0.026 * (nl - self.amb_lp_l);
                self.amb_lp_r += 0.026 * (nr - self.amb_lp_r);
                let bed_l = self.amb_lp_l * 1.0 + self.amb_lp2_l * 0.6;
                let bed_r = self.amb_lp_r * 1.0 + self.amb_lp2_r * 0.6;
                self.amb_lp2_l += 0.004 * (nl - self.amb_lp2_l);
                self.amb_lp2_r += 0.004 * (nr - self.amb_lp2_r);
                if self.noise() > 0.99976 {
                    self.ev_env = 0.11 + 0.10 * (self.noise() * 0.5 + 0.5);
                    self.ev_freq = 2500.0 + 1300.0 * (self.noise() * 0.5 + 0.5);
                    self.ev_decay = 11.0;
                    self.ev_sweep = if self.noise() > 0.0 { -1500.0 } else { 1900.0 };
                    self.ev_phase = 0.0;
                    self.ev_pan = self.noise();
                }
                let pan = self.ev_pan.clamp(-1.0, 1.0);
                let gl = ((1.0 - pan) * 0.5).sqrt();
                let gr = ((1.0 + pan) * 0.5).sqrt();
                let chirp = ev * (0.55 + 0.45 * (t * 29.0).sin()) * 0.9;
                out_l = bed_l + chirp * gl;
                out_r = bed_r + chirp * gr;
            }
            _ => {}
        }
        out_l *= self.amb_gain;
        out_r *= self.amb_gain;
        (out_l, out_r)
    }
}
