// SPDX-License-Identifier: AGPL-3.0-or-later
//! Vollbildmessung der Übergabe an die Fensterverwaltung. Der Compositor
//! kann danach noch Bilder verwerfen. Keine Aussage über die Scanout-Zeit.
use super::*;
use std::time::Duration;

#[derive(Default)]
pub struct Drive {
    start: Option<Instant>,
    previous: Option<Instant>,
    frames: Vec<f64>,
    simulation: f64,
    runs: u32,
}

impl Drive {
    pub fn advance(&mut self, play: &mut Play, dt: f32) {
        self.simulation += f64::from(dt);
        while self.simulation >= 1. / 60. && !play.game.finished {
            play.step(support::input_for(&play.game, &play.route), 1. / 60.);
            self.simulation -= 1. / 60.;
        }
    }

    pub fn presented(&mut self, gfx: &Renderer) -> bool {
        let now = Instant::now();
        let start = *self.start.get_or_insert(now);
        let previous = self.previous.replace(now).unwrap_or(now);
        if now.duration_since(start) < Duration::from_secs(30) {
            return false;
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
        self.frames.clear();
        self.start = None;
        self.runs == 3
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
