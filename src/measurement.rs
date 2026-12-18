// SPDX-License-Identifier: AGPL-3.0-or-later
//! Vollbildmessung der Übergabe an die Fensterverwaltung. Der Compositor
//! kann danach noch Bilder verwerfen. Keine Aussage über die Scanout-Zeit.
use super::*;
use std::time::Duration;

#[derive(Default)]
pub struct Drive {
    start: Option<Instant>,
    waiting_since: Option<Instant>,
    previous: Option<Instant>,
    frames: Vec<f64>,
    moving: f64,
    changes: usize,
    runs: u32,
    previous_pose: Option<(glam::Vec2, glam::Vec3)>,
}

impl Drive {
    pub fn check_output(&mut self, now: Instant) -> Result<()> {
        let since = *self.waiting_since.get_or_insert(now);
        let last = self.previous.unwrap_or(since);
        anyhow::ensure!(
            now.duration_since(last) < Duration::from_secs(3),
            "Messfahrt abgebrochen: drei Sekunden ohne Bildübergabe. Vollbild sichtbar halten."
        );
        Ok(())
    }

    pub fn advance(&mut self, play: &mut Play, dt: f32) {
        if play.game.finished {
            return;
        }
        play.step(support::input_for(&play.game, &play.route), dt);
    }

    pub fn presented(&mut self, gfx: &Renderer, play: &Play) -> bool {
        let now = Instant::now();
        let start = *self.start.get_or_insert(now);
        if self.runs == 3 {
            return now.duration_since(start) >= Duration::from_secs(2);
        }
        let previous = self.previous.replace(now).unwrap_or(now);
        let pose = (play.game.bus.pos, play.viewpoint().eye);
        let prior = self.previous_pose.replace(pose);
        if now.duration_since(start) < Duration::from_secs(30) {
            return false;
        }
        if play.game.bus.speed.abs() > 1.
            && let Some((pos, eye)) = prior
        {
            self.moving += now.duration_since(previous).as_secs_f64();
            self.changes += usize::from(pos != pose.0 && eye != pose.1);
        }
        self.frames
            .push(now.duration_since(previous).as_secs_f64() * 1000.);
        if now.duration_since(start) < Duration::from_secs(150) {
            return false;
        }
        self.runs += 1;
        let (elapsed, last_slot, missed, longest) = intervals_at_60_hz(&self.frames);
        self.frames.sort_unstable_by(f64::total_cmp);
        let n = self.frames.len();
        println!(
            "Vollbild {} · {:?} → {:?} · RT {} · temporal {} · {n} Übergaben · {:.2} FPS · p99 {:.2} ms · {missed}/{last_slot} leere Intervalle · längste Lücke {longest}",
            self.runs,
            gfx.internal_size(),
            gfx.size,
            gfx.tracing(),
            gfx.temporal_active(),
            1000. * n as f64 / elapsed,
            self.frames[(99 * n).div_ceil(100) - 1]
        );
        println!(
            "Bewegung {:.2} s · {:.2} Positionswechsel/s · {:.3} % unter 16,67 ms",
            self.moving,
            self.changes as f64 / self.moving.max(0.001),
            100. * self.frames.partition_point(|&ms| ms < 16.67) as f64 / n as f64
        );
        self.moving = 0.;
        self.changes = 0;
        self.frames.clear();
        self.start = None;
        false
    }
}

fn intervals_at_60_hz(intervals: &[f64]) -> (f64, usize, usize, usize) {
    let mut missed = 0;
    let mut longest = 0;
    let mut last_slot = 0;
    let mut elapsed = 0.;
    // Mehrere Übergaben in einem 60-Hz-Intervall gleichen keine Lücke aus.
    for interval in intervals {
        elapsed += interval;
        let slot = (elapsed * 0.06).round() as usize;
        let gap = slot.saturating_sub(last_slot + 1);
        missed += gap;
        longest = longest.max(gap);
        last_slot = slot;
    }
    (elapsed, last_slot, missed, longest)
}

#[test]
fn faster_frames_do_not_hide_missed_deadlines() {
    let period = 1000. / 60.;
    let (_, slots, missed, longest) = intervals_at_60_hz(&[period / 2.; 120]);
    assert_eq!((slots, missed, longest), (60, 0, 0));
    let (_, slots, missed, longest) =
        intervals_at_60_hz(&[period, 3. * period, period / 2., period / 2., 2. * period]);
    assert_eq!((slots, missed, longest), (7, 3, 2));
}

#[test]
fn measurement_stops_without_a_visible_surface() {
    let mut drive = Drive::default();
    let start = Instant::now();
    drive.check_output(start).unwrap();
    drive.previous = Some(start + Duration::from_secs(2));
    drive.check_output(start + Duration::from_secs(4)).unwrap();
    assert!(drive.check_output(start + Duration::from_secs(5)).is_err());
}
