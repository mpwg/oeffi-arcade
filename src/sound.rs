// SPDX-License-Identifier: AGPL-3.0-or-later
//! Synthetische Fahrtgeräusche für die beiden Stereokanäle.
use crate::game::Game;

use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use std::f32::consts::TAU;

const RATE: u32 = 48_000;
const DT: f32 = 1. / RATE as f32;

pub struct Sound {
    stream: AudioStreamWithCallback<Mixer>,
}

impl Sound {
    pub fn open(sdl: &sdl3::Sdl) -> anyhow::Result<Self> {
        let audio = sdl.audio()?;
        let spec = AudioSpec {
            freq: Some(RATE as i32),
            channels: Some(2),
            format: Some(AudioFormat::f32_sys()),
        };
        let mixer = Mixer {
            silent: true,
            ..Mixer::default()
        };
        let stream = audio.open_playback_stream(&spec, mixer)?;
        stream.resume()?;
        Ok(Self { stream })
    }

    pub fn update(&mut self, game: &Game, throttle: f32, horn: bool, silent: bool) {
        if let Some(mut mixer) = self.stream.lock() {
            mixer.update(game, throttle, horn, silent);
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        let _ = self.stream.pause();
    }
}

#[derive(Default)]
struct Mixer {
    silent: bool,
    throttle: f32,
    speed: f32,
    load: f32,
    motor: f32,
    horn: bool,
    horn_gain: f32,
    horn_low: f32,
    horn_high: f32,
    door: f32,
    ready: bool,
    touching: bool,
    right: bool,
    air: f32,
    chime: f32,
    scrape: f32,
    seed: u32,
    rumble: f32,
}

impl Mixer {
    fn update(&mut self, game: &Game, throttle: f32, horn: bool, silent: bool) {
        self.silent = silent;
        self.throttle = throttle.clamp(0., 1.);
        self.speed = game.bus.speed.abs();
        self.horn = horn;
        // Ereignisse nur beim Zustandswechsel starten, auch wenn die Kamera wechselt.
        if (self.door == 0. && game.door > 0.) || (self.door == 1. && game.door < 1.) {
            self.air = 0.50;
        }
        let ready = game.boarding() == Some(1.);
        if ready && !self.ready {
            self.chime = 0.42;
        }
        if let Some(hit) = game.contact
            && !self.touching
        {
            self.right = hit.right;
            self.scrape = 0.22;
        }
        self.door = game.door;
        self.ready = ready;
        self.touching = game.contact.is_some();
        if silent {
            self.horn_gain = 0.;
            self.air = 0.;
            self.chime = 0.;
            self.scrape = 0.;
        }
    }

    fn sample(&mut self) -> [f32; 2] {
        if self.silent {
            return [0., 0.];
        }
        self.load += (self.throttle - self.load) * 0.0004;
        let pitch = 35. + self.speed * 2.8 + self.load * 19.;
        let motor = phase(&mut self.motor, pitch);
        let mut mix = (0.017 + self.load * 0.028)
            * (motor.sin() + 0.54 * (2. * motor).sin() + 0.28 * (3. * motor).sin());

        self.horn_gain += (f32::from(self.horn) - self.horn_gain) * 0.003;
        if self.horn_gain > 0.0001 {
            let low = phase(&mut self.horn_low, 330.);
            let high = phase(&mut self.horn_high, 414.);
            mix +=
                self.horn_gain * (0.085 * low.sin() + 0.07 * high.sin() + 0.025 * (2. * low).sin());
        }
        if self.chime > 0. {
            let t = 0.42 - self.chime;
            // Die zweite Glocke setzt leicht versetzt ein.
            let bell = (TAU * 784. * t).sin() + (TAU * 1046.5 * (t - 0.12).max(0.)).sin();
            mix += 0.18 * self.chime * bell;
            self.chime -= DT;
        }
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (self.seed as i32 as f32) / 2147483648.;
        self.rumble += (noise - self.rumble) * 0.16;
        if self.air > 0. {
            // Druckluft beim Öffnen und Schließen.
            mix += self.air * (0.08 * noise + 0.14 * self.rumble);
            self.air -= DT;
        }
        let mut stereo = [mix; 2];
        if self.scrape > 0. {
            let t = 0.22 - self.scrape;
            let impact = self.scrape * (0.4 * (TAU * 88. * t).sin() + 0.75 * self.rumble);
            stereo[usize::from(self.right)] += impact;
            stereo[usize::from(!self.right)] += 0.18 * impact;
            self.scrape -= DT;
        }
        stereo
    }
}

fn phase(value: &mut f32, hz: f32) -> f32 {
    *value += TAU * hz * DT;
    if *value >= TAU {
        *value -= TAU;
    }
    *value
}

impl AudioCallback<f32> for Mixer {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        // SDL zählt einzelne Samples. Ein Stereobild umfasst zwei Samples.
        let mut frames = (requested.max(0) as usize).div_ceil(2);
        let mut buffer = [0.; 1024];
        while frames > 0 {
            let count = frames.min(buffer.len() / 2);
            let block = &mut buffer[..count * 2];
            for lr in block.as_chunks_mut::<2>().0 {
                *lr = self.sample();
            }
            if stream.put_data_f32(block).is_err() {
                break;
            }
            frames -= count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Contact, game::Input, route::Route};

    fn power(mixer: &mut Mixer, samples: usize) -> [f32; 2] {
        let mut sum = [0.; 2];
        for _ in 0..samples {
            let [l, r] = mixer.sample();
            assert!(l.abs() < 1. && r.abs() < 1.);
            sum[0] += l * l;
            sum[1] += r * r;
        }
        sum
    }

    #[test]
    fn motor_grows_with_load_and_revs_with_speed() {
        let mut game = Game::new(&Route::vienna(), true, false);
        let mut mixer = Mixer::default();
        mixer.update(&game, 0., false, false);
        let idle = power(&mut mixer, 24000)[0];
        assert!(idle > 0.);
        mixer.update(&game, 1., false, false);
        assert!(power(&mut mixer, 24000)[0] > idle * 1.5);
        let periods = |mixer: &mut Mixer| {
            let mut last = 0.;
            let mut crossings = 0;
            for _ in 0..24000 {
                let [l, _] = mixer.sample();
                if last < 0. && l >= 0. {
                    crossings += 1;
                }
                last = l;
            }
            crossings
        };
        let stationary = periods(&mut mixer);
        game.bus.speed = 13.;
        mixer.update(&game, 1., false, false);
        assert!(periods(&mut mixer) > stationary);
    }

    #[test]
    fn horn_releases_and_muting_suppresses_every_channel() {
        let mut game = Game::new(&Route::vienna(), true, false);
        let mut mixer = Mixer::default();
        mixer.update(&game, 0., true, false);
        let horn = power(&mut mixer, 12000)[0];
        mixer.update(&game, 0., false, false);
        power(&mut mixer, 6000);
        assert!(horn > power(&mut mixer, 12000)[0] * 3.);
        game.contact = Some(Contact {
            rear: true,
            right: false,
        });
        mixer.update(&game, 1., true, true);
        assert_eq!(power(&mut mixer, 12000), [0., 0.]);
    }

    #[test]
    fn a_scrape_is_short_and_panned_and_does_not_repeat_during_contact() {
        let mut game = Game::new(&Route::vienna(), true, false);
        let mut mixer = Mixer::default();
        for right in [true, false] {
            game.contact = Some(Contact { rear: true, right });
            mixer.update(&game, 0., false, false);
            let hit = power(&mut mixer, 5000);
            assert!(hit[usize::from(right)] > 2. * hit[usize::from(!right)]);
            power(&mut mixer, 12000);
            mixer.update(&game, 0., false, false);
            let [l, r] = power(&mut mixer, 5000);
            assert_eq!(l, r);
            game.contact = None;
            mixer.update(&game, 0., false, false);
        }
    }

    #[test]
    fn doors_hiss_and_signal_once_when_all_passengers_are_clear() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, false);
        let mut mixer = Mixer::default();
        mixer.update(&game, 0., false, false);
        let idle = power(&mut mixer, 8000)[0];
        let button = Input {
            door: true,
            ..Input::default()
        };
        game.step(&route, 0.1, button, &[]);
        mixer.update(&game, 0., false, false);
        assert!(power(&mut mixer, 8000)[0] > idle * 1.5);
        game.step(&route, 1., Input::default(), &[]);
        mixer.update(&game, 0., false, false);
        power(&mut mixer, 48000);
        game.step(&route, 3., Input::default(), &[]);
        mixer.update(&game, 0., false, false);
        assert!(power(&mut mixer, 8000)[0] > idle * 1.5);
        power(&mut mixer, 48000);
        mixer.update(&game, 0., false, false);
        assert!(power(&mut mixer, 8000)[0] < idle * 1.5);
        game.step(&route, 0.1, button, &[]);
        mixer.update(&game, 0., false, false);
        assert!(power(&mut mixer, 8000)[0] > idle * 1.5);
    }
}
