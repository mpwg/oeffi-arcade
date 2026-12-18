// SPDX-License-Identifier: AGPL-3.0-or-later
//! Das Tablet variiert die Sichtweite ohne neue Renderziele anzulegen.
//! Die Kamera und die weiche Ausblendung verwenden dieselbe Entfernung.

use super::quality::Platform;

const DISTANCES: [f32; 3] = [400., 320., 240.];

pub fn target_fps() -> f32 {
    target_for(Platform::current())
}

fn target_for(platform: Platform) -> f32 {
    if platform == Platform::Fire { 30. } else { 45. }
}

pub struct TabletBudget {
    target: f32,
    level: usize,
    distance: f32,
    seconds: f32,
    frames: u32,
    stable: u32,
    retry: u32,
}

impl Default for TabletBudget {
    fn default() -> Self {
        Self {
            target: target_fps(),
            level: 0,
            distance: DISTANCES[0],
            seconds: 0.,
            frames: 0,
            stable: 0,
            retry: 5,
        }
    }
}

impl TabletBudget {
    pub fn observe(&mut self, elapsed: f32) -> u32 {
        if elapsed > 0. && elapsed <= 0.25 {
            // Über ganze Zeitfenster mitteln: Bei 60 Hz können sich kurze
            // und lange Bilder abwechseln. Einzelne Ausreißer begrenzen.
            self.seconds += elapsed.min(0.05);
            self.frames += 1;
            if self.seconds >= 1. {
                let fps = self.frames as f32 / self.seconds;
                self.frames = 0;
                self.seconds = 0.;
                if fps < self.target - 2. {
                    self.level = (self.level + 1).min(DISTANCES.len() - 1);
                    self.stable = 0;
                } else if fps >= self.target - 0.5 && self.level > 0 {
                    self.stable += 1;
                    if self.stable >= self.retry {
                        self.level -= 1;
                        self.stable = 0;
                        self.retry = (self.retry * 2).min(30);
                    }
                } else {
                    self.stable = 0;
                    if self.level == 0 && self.distance == DISTANCES[0] {
                        self.retry = 5;
                    }
                }
            }
            let step = elapsed * 120.;
            self.distance += (DISTANCES[self.level] - self.distance).clamp(-step, step);
        }
        self.distance.round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fire_keeps_distance_at_thirty_and_recovers_after_overload() {
        let mut budget = TabletBudget {
            target: target_for(Platform::Fire),
            ..Default::default()
        };
        for _ in 0..180 {
            assert_eq!(budget.observe(1. / 30.), 400);
        }
        for _ in 0..80 {
            budget.observe(1. / 24.);
        }
        assert_eq!(budget.observe(0.), 240);
        for _ in 0..600 {
            budget.observe(1. / 30.);
        }
        assert_eq!(budget.observe(0.), 400);
    }

    #[test]
    fn stable_target_and_isolated_stalls_preserve_distance() {
        let mut budget = TabletBudget {
            target: target_for(Platform::Android),
            ..Default::default()
        };
        for i in 0..450 {
            let dt = if i % 45 == 0 { 0.18 } else { 1. / 45. };
            assert_eq!(budget.observe(dt), 400);
        }
    }

    #[test]
    fn mixed_refresh_intervals_and_resuming_do_not_trigger_a_drop() {
        let mut budget = TabletBudget {
            target: target_for(Platform::Android),
            ..Default::default()
        };
        for _ in 0..180 {
            for dt in [1. / 60., 1. / 30., 1. / 60., 0., 1.] {
                assert_eq!(budget.observe(dt), 400);
            }
        }
    }

    #[test]
    fn sustained_load_fades_out_and_recovers_without_oscillating() {
        let mut budget = TabletBudget {
            target: target_for(Platform::Android),
            ..Default::default()
        };
        let mut previous = 400;
        for _ in 0..150 {
            let distance = budget.observe(1. / 30.);
            assert!((previous - 4..=previous).contains(&distance));
            previous = distance;
        }
        assert_eq!(previous, 240);
        for _ in 0..240 {
            assert_eq!(budget.observe(1. / 60.), 240);
        }
        for _ in 0..130 {
            budget.observe(1. / 60.);
        }
        assert_eq!(budget.observe(0.), 320);
        for _ in 0..90 {
            budget.observe(1. / 30.);
        }
        for _ in 0..420 {
            assert_eq!(budget.observe(1. / 60.), 240);
        }
        for _ in 0..1800 {
            budget.observe(1. / 60.);
        }
        assert_eq!(budget.observe(0.), 400);
    }
}
