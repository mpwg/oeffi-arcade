// SPDX-License-Identifier: AGPL-3.0-or-later
//! Gleiche Simulationsschritte pro Bild auf allen Geräten. Schneller Vorlauf
//! zwischen den Abschnitten ohne Grafik, mit regelmäßigen Android-Ereignissen.
use super::{Play, support::input_for};
use anyhow::{Result, ensure};
use std::time::Instant;

const SECTIONS: [&str; 2] = ["Laudongasse", "Hauptbahnhof"];
const WARMUP: usize = 60;
const FRAMES: usize = 600;

#[derive(Default)]
pub(super) struct Drive {
    section: usize,
    frame: usize,
    previous: Option<Instant>,
    interval: f32,
    times: Vec<f32>,
    distances: Option<(u32, u32)>,
    radii: Option<(u32, u32)>,
}

impl Drive {
    pub fn advance(&mut self, play: &mut Play) -> Result<bool> {
        for _ in 0..120 {
            ensure!(
                !play.game.finished && play.time < 1250.,
                "Messfahrt abgebrochen"
            );
            let ready = self.frame != 0
                || match self.section {
                    0 => play.game.travel >= 5.,
                    _ => {
                        play.route.project(play.game.bus.pos).0
                            >= play.route.bends.last().unwrap() - 28.
                    }
                };
            play.step(input_for(&play.game, &play.route), 1. / 60.);
            if ready {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn interval(&self) -> f32 {
        self.interval
    }

    pub fn presented(
        &mut self,
        now: Instant,
        size: [u32; 2],
        distance: u32,
        radius: Option<u32>,
    ) -> bool {
        self.frame += 1;
        if let Some(last) = self.previous.replace(now) {
            self.interval = (now - last).as_secs_f32();
            if self.frame > WARMUP {
                self.times.push(self.interval * 1000.);
                let (min, max) = self.distances.get_or_insert((distance, distance));
                *min = (*min).min(distance);
                *max = (*max).max(distance);
                if let Some(radius) = radius {
                    let (lo, hi) = self.radii.get_or_insert((radius, radius));
                    *lo = (*lo).min(radius);
                    *hi = (*hi).max(radius);
                }
            }
        }
        if self.frame < FRAMES {
            return false;
        }
        let n = self.times.len();
        let fps = 1000. * n as f32 / self.times.iter().sum::<f32>();
        self.times.sort_unstable_by(f32::total_cmp);
        let p95 = self.times[(95 * n).div_ceil(100) - 1];
        let budget = 1000. / super::render::target_fps();
        let slow = self.times.iter().filter(|&&ms| ms > budget).count();
        let (min, max) = self.distances.take().unwrap();
        let lod = self
            .radii
            .take()
            .map_or_else(String::new, |(lo, hi)| format!(" · Nahmodelle {lo}–{hi} m"));
        println!(
            "Messfahrt · {} · {size:?} · Sicht {min}–{max} m{lod} · {n} Übergaben · {fps:.2} FPS · p95 {p95:.2} ms · {slow} über {budget:.2} ms",
            SECTIONS[self.section]
        );
        self.section += 1;
        self.frame = 0;
        self.interval = 0.;
        self.previous = None;
        self.times.clear();
        self.section == SECTIONS.len()
    }
}

#[test]
fn drive_reaches_both_sections_and_skips_seek_intervals() {
    let mut play = Play::line(false, true);
    let mut drive = Drive::default();
    let mut now = Instant::now();
    for frame in 0..2 * FRAMES {
        while !drive.advance(&mut play).unwrap() {
            now += std::time::Duration::from_secs(1);
        }
        if frame % FRAMES == 0 {
            assert_eq!(drive.interval(), 0.);
        }
        now += std::time::Duration::from_millis(20);
        assert_eq!(
            drive.presented(now, [864, 540], 400, Some(120)),
            frame + 1 == 2 * FRAMES
        );
        assert!(drive.interval() <= 0.021);
    }
    assert!(play.game.travel > 5000.);
}
