// SPDX-License-Identifier: AGPL-3.0-or-later
use super::Play;
use oeffi_arcade::game::Input;

impl Play {
    pub(super) fn assisted(&self, mut input: Input) -> Input {
        let settings = self.menu.settings;
        let bus = &self.game.bus;
        let steer = settings.steering_assist && input.steer == 0.;
        if (!steer && !settings.brake_assist)
            || input.reverse
            || bus.speed < 0.
            || self.game.next == 0
            || self.game.boarding().is_some()
            || self.game.finished
        {
            return input;
        }
        let (s, _) = self.route.project(bus.pos);
        if steer && (bus.speed > 0. || input.throttle > 0.) {
            input.steer = self.route.steering(bus, s);
        }
        if settings.brake_assist {
            // v² = v_ziel² + 2as. Vor dem Halt mit etwa 2 m/s² verzögern.
            // Hinter der Haltestelle muss die Vorwärtsfahrt wieder möglich sein.
            let distance = self.route.at[self.game.next] - s;
            let mut limit = if distance >= -0.5 {
                (4. * (distance - 0.25).max(0.)).sqrt()
            } else {
                f32::INFINITY
            };
            // Auch unmarkierte Bögen und Spurwechsel brauchen Bremsweg.
            if let Some(ahead) = self.route.next_curve(s, 56.) {
                limit = limit.min((8_f32.powi(2) + 4. * (ahead - 12.).max(0.)).sqrt());
            }
            for &bend in &self.route.bends {
                let ahead = bend - s;
                if ahead >= -22. {
                    limit = limit.min((3.8_f32.powi(2) + 4. * (ahead - 22.).max(0.)).sqrt());
                }
            }
            // Nur Gas wegnehmen oder zusätzlich bremsen, niemals selbst anfahren.
            let error = bus.speed - limit;
            input.throttle = input.throttle.min((-error * 2.).clamp(0., 1.));
            input.brake = input.brake.max((error * 2.).clamp(0., 1.));
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;
    #[test]
    fn both_buses_reach_all_stops_with_only_the_accelerator() {
        for (kind, hz) in crate::menu::BUSES
            .into_iter()
            .flat_map(|k| [60, 120].map(|hz| (k, hz)))
        {
            let mut p = Play::line(false, true);
            p.activate(crate::menu::Action::SetBus(kind));
            p.menu.settings.brake_assist = true;
            p.menu.settings.steering_assist = true;
            p.keys.held.insert(KeyCode::KeyW);
            for _ in 0..1500 * hz {
                p.tick(1. / hz as f32);
                assert!(
                    p.game.contact.is_none(),
                    "{kind:?} bei {hz} Hz Kontakt bei {:?}",
                    p.route.project(p.game.bus.pos)
                );
                if p.game.finished {
                    break;
                }
            }
            assert_eq!(p.game.bend_points, 150 * p.route.bends.len() as u32);
            assert!(
                p.game.finished && p.game.done.iter().all(|v| *v),
                "{kind:?} {:?} {:?} {:?}",
                p.game.done,
                p.route.project(p.game.bus.pos),
                p.game.bus
            );
        }
    }

    #[test]
    fn independent_switches_respect_manual_input_and_reverse() {
        let mut p = Play::line(false, true);
        let (pos, f) = p.route.frame(p.route.at[1] - 5.);
        p.game.next = 1;
        p.game.bus = oeffi_arcade::drive::Bus::new(pos + f.perp() * 0.5, f.x.atan2(-f.y));
        p.game.bus.speed = 8.;
        let gas = Input {
            throttle: 1.,
            ..Default::default()
        };
        let raw = p.assisted(gas);
        assert_eq!((raw.steer, raw.brake, raw.throttle), (0., 0., 1.));
        for key in [
            KeyCode::KeyP,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::Enter,
        ] {
            p.key(key);
        }
        let guided = p.assisted(gas);
        assert!(guided.steer < 0. && guided.brake == 0. && guided.throttle == 1.);
        for pressed in [true, false] {
            p.pointer([1280, 720], None, glam::vec2(1170., 530.), pressed);
        }
        let both = p.assisted(gas);
        assert!(both.steer < 0. && both.brake > 0. && both.throttle == 0.);
        let manual = p.assisted(Input {
            steer: 0.35,
            brake: 1.,
            ..gas
        });
        assert_eq!((manual.steer, manual.brake), (0.35, 1.));
        let reverse = p.assisted(Input {
            reverse: true,
            ..gas
        });
        assert_eq!(
            (reverse.steer, reverse.brake, reverse.throttle),
            (0., 0., 1.)
        );
        p.menu.settings.steering_assist = false;
        let brake = p.assisted(gas);
        assert_eq!(brake.steer, 0.);
        assert!(brake.brake > 0.);
        p.game.bus.speed = 0.;
        assert_eq!(p.assisted(Input::default()).throttle, 0.);
    }
    #[test]
    fn manual_doors_wait_even_with_the_accelerator_held() {
        let mut p = Play::line(true, false);
        p.menu.settings.brake_assist = true;
        p.menu.settings.steering_assist = true;
        p.keys.held.insert(KeyCode::KeyW);
        let stop = p.game.next;
        for _ in 0..18000 {
            p.tick(1. / 120.);
            if p.game.waiting_for_doors() {
                break;
            }
        }
        for _ in 0..240 {
            p.tick(1. / 120.);
        }
        assert!(p.game.waiting_for_doors());
        assert_eq!(p.game.next, stop);
        assert_eq!(p.game.bus.speed, 0.);
        assert_eq!(p.game.door, 0.);
        p.key(KeyCode::Space);
        p.tick(1. / 120.);
        assert!(p.game.boarding().is_some());
    }
}
