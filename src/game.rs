//! Ablauf und Wertung der Fahrt auf dem 13A.

use crate::{
    drive::{Bus, Contact},
    route::Route,
};
use glam::Vec2;

const OPEN_TIME: f32 = 0.6;
const EXCHANGE_TIME: f32 = 2.4;
const READY: f32 = OPEN_TIME + EXCHANGE_TIME;
const STOP_LENGTH: f32 = 4.5;
const STOP_WIDTH: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bend {
    Ahead,
    Clean,
    Touched,
    Passed,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub throttle: f32,
    pub brake: f32,
    pub steer: f32,
    pub reverse: bool,
    /// Einzelner Tastendruck.
    pub door: bool,
}

pub struct Game {
    pub bus: Bus,
    pub travel: f32,
    pub practice: bool,
    pub auto: bool,
    pub door: f32,
    pub next: usize,
    pub score: u32,
    pub halt_points: u32,
    pub bend_points: u32,
    pub combo_points: u32,
    pub combo: u32,
    pub finished: bool,
    pub contact: Option<Contact>,
    pub notice: String,
    pub done: [bool; 3],
    exchange: Option<f32>,
    notice_time: f32,
    contact_time: f32,
    blocked_for: f32,
    approach: &'static str,
    bends: [Bend; 2],
}

impl Game {
    pub fn new(route: &Route, practice: bool, auto: bool) -> Self {
        let (p, f) = route.frame(route.at[usize::from(practice)]);
        Self {
            bus: Bus::new(p, f.x.atan2(-f.y)),
            travel: 0.,
            practice,
            auto,
            door: 0.,
            next: if practice { 2 } else { 0 },
            score: 0,
            halt_points: 0,
            bend_points: 0,
            combo_points: 0,
            combo: 0,
            finished: false,
            contact: None,
            notice: String::new(),
            done: [practice, practice, false],
            exchange: None,
            notice_time: 0.,
            contact_time: 0.,
            blocked_for: 0.,
            approach: if practice || auto {
                ""
            } else {
                "Türen öffnen"
            },
            bends: [Bend::Ahead; 2],
        }
    }

    pub fn step(&mut self, route: &Route, dt: f32, input: Input, obstacles: &[[Vec2; 2]]) {
        if self.finished || dt <= 0. || !dt.is_finite() {
            return;
        }
        self.notice_time -= dt;
        if self.notice_time <= 0. {
            self.notice.clear();
        }
        if self.exchange.is_some() {
            self.serve(route, dt, input.door);
            return;
        }
        let (s, x) = route.project(self.bus.pos);
        if self.next == 1 && s > route.at[1] + 14. {
            self.next = 2;
            self.combo = 0;
            self.notify("Neubaugasse verpasst".into());
        }
        let offset = s - route.at[self.next];
        let facing = self.bus.forward().dot(route.frame(route.at[self.next]).1) > 0.85;
        let parked = offset.abs() <= STOP_LENGTH
            && x.abs() <= STOP_WIDTH
            && facing
            && self.bus.speed.abs() < 0.12;
        if parked && (self.auto || input.door) {
            self.serve(route, dt, input.door);
            return;
        }
        self.approach = if parked {
            "Türen öffnen"
        } else if offset > STOP_LENGTH {
            "Zum Haltepunkt zurücksetzen"
        } else if offset.abs() <= STOP_LENGTH {
            if x.abs() > STOP_WIDTH || !facing {
                "Bus ausrichten"
            } else {
                "Anhalten"
            }
        } else {
            ""
        };
        if self.next == 0 {
            return;
        }
        // Auch bei langsamen Bildern darf der Bus keine schmale Sperre überspringen.
        let steps = (dt * 60.).ceil() as u32;
        for _ in 0..steps {
            if !self.drive(route, dt / steps as f32, input, obstacles) {
                break;
            }
        }
    }

    fn drive(&mut self, route: &Route, dt: f32, input: Input, obstacles: &[[Vec2; 2]]) -> bool {
        self.contact_time -= dt;
        if self.contact_time <= 0. {
            self.contact = None;
        }
        let old = self.bus;
        self.bus
            .step(dt, input.throttle, input.brake, input.steer, input.reverse);
        let (s, x) = route.project(self.bus.pos);
        let corner = route.bends.into_iter().find(|&bend| (s - bend).abs() < 25.);
        let limit = if corner.is_some() { 7. } else { 4.5 };
        let start = route.at[usize::from(self.practice)];
        if x.abs() > limit || s < start - 6. || s > route.at[2] + 11. {
            self.check_bends(route, s, true);
            self.recover(route, s);
            return false;
        }
        if self.bus.pos == old.pos {
            self.blocked_for = 0.;
            return false;
        }
        for (i, &edge) in route.gates.iter().chain(obstacles).enumerate() {
            if self.bus.hits(edge) && !old.hits(edge) {
                let mid = (edge[0] + edge[1]) * 0.5;
                let delta = mid - self.bus.joint();
                let rear = delta.dot(self.bus.forward()) < 0.;
                let axis = if rear {
                    self.bus.rear_forward()
                } else {
                    self.bus.forward()
                };
                self.touch(
                    Contact {
                        rear,
                        right: delta.dot(axis.perp()) > 0.,
                    },
                    "Kontakt · zurücksetzen",
                );
                self.check_bends(route, s, true);
                self.bus = Bus {
                    speed: 0.,
                    steer: self.bus.steer,
                    ..old
                };
                if i < route.gates.len() {
                    self.blocked_for += dt;
                    if self.blocked_for >= 1.5 {
                        self.recover(route, s);
                        return false;
                    }
                }
                return true;
            }
        }
        self.blocked_for = 0.;
        self.travel += self.bus.pos.distance(old.pos);
        let curb = self.bus.curb_contact(&route.curbs);
        if let Some(hit) = curb {
            if self.contact.is_none() {
                self.bus.speed *= 0.72;
            }
            self.touch(hit, "Gehsteig berührt");
        }
        self.check_bends(route, s, curb.is_some());
        true
    }

    fn recover(&mut self, route: &Route, s: f32) {
        let start = route.at[usize::from(self.practice)];
        let mut back = s - 14.;
        for bend in route.bends {
            if (back - bend).abs() < 25. {
                back = bend - 25.;
            }
        }
        let (p, f) = route.frame(back.max(start));
        self.bus = Bus::new(p, f.x.atan2(-f.y));
        self.blocked_for = 0.;
        self.combo = 0;
        self.notify("Zurück auf der Strecke".into());
    }

    fn check_bends(&mut self, route: &Route, s: f32, hit: bool) {
        // Erst werten, wenn auch das Heck die Kurve verlassen hat.
        for (i, bend) in route.bends.into_iter().enumerate() {
            let d = s - bend;
            if self.bends[i] == Bend::Passed || d < -18. {
                continue;
            }
            if hit && d <= 23. {
                self.bends[i] = Bend::Touched;
            } else if d <= 0. && self.bends[i] == Bend::Ahead && self.bus.speed > 0. {
                self.bends[i] = Bend::Clean;
            } else if d >= 23. && self.bus.speed > 0. {
                if self.bends[i] == Bend::Clean {
                    self.bend_points += 150;
                    self.award("Saubere Kurve", 150);
                }
                self.bends[i] = Bend::Passed;
            }
        }
    }

    fn touch(&mut self, hit: Contact, text: &str) {
        if self.contact.is_none() {
            self.notify(text.into());
        }
        self.combo = 0;
        self.contact = Some(hit);
        self.contact_time = 0.35;
    }

    fn serve(&mut self, route: &Route, dt: f32, pressed: bool) {
        self.contact = None;
        self.bus.speed = 0.;
        let t = self.exchange.unwrap_or(0.);
        // Ein zu früher Tastendruck darf das Schließen nicht vormerken.
        let t = if !self.auto && (t < READY || (t == READY && !pressed)) {
            (t + dt).min(READY)
        } else {
            t + dt
        };
        let left = OPEN_TIME - (t - READY);
        self.door = (t.min(left) / OPEN_TIME).clamp(0., 1.);
        if left <= 0. {
            self.exchange = None;
            self.approach = "";
            self.done[self.next] = true;
            if self.next > 0 {
                let error = self.bus.pos.distance(route.stops[self.next]);
                let points = 200 - (error * 25.).round().min(125.) as u32;
                self.halt_points += points;
                self.award("Halt", points);
            }
            if self.next == 2 {
                self.finished = true;
            } else {
                self.next += 1;
            }
        } else {
            self.exchange = Some(t);
        }
    }

    fn notify(&mut self, text: String) {
        self.notice = text;
        self.notice_time = 2.4;
    }

    fn award(&mut self, label: &str, points: u32) {
        self.combo += 1;
        let bonus = 25 * (self.combo - 1);
        self.combo_points += bonus;
        let gained = points + bonus;
        self.score += gained;
        self.notify(format!("{label}  +{gained}"));
    }

    pub fn boarding(&self) -> Option<f32> {
        self.exchange
            .map(|t| ((t - OPEN_TIME) / EXCHANGE_TIME).clamp(0., 1.))
    }

    pub fn hint(&self) -> &'static str {
        match self.exchange {
            Some(t) if t > READY => "Türen schließen sich",
            Some(t) if t == READY => "Türen schließen",
            Some(_) => "Fahrgastwechsel",
            None => self.approach,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press_door(game: &mut Game, route: &Route) {
        game.step(
            route,
            0.02,
            Input {
                door: true,
                ..Input::default()
            },
            &[],
        );
    }

    fn place(game: &mut Game, route: &Route, s: f32) {
        let (p, f) = route.frame(s);
        game.bus = Bus::new(p, f.x.atan2(-f.y));
    }

    fn through_turn(game: &mut Game, route: &Route, bend: f32) {
        for ds in [-15., -1., 8., 20., 26.] {
            place(game, route, bend + ds);
            game.bus.speed = 4.;
            game.step(route, 0.02, Input::default(), &[]);
        }
    }

    #[test]
    fn each_clean_bend_pays_once_and_the_second_gets_a_combo_bonus() {
        let mut route = Route::vienna();
        route.curbs.clear();
        let mut game = Game::new(&route, true, true);
        through_turn(&mut game, &route, route.bends[0]);
        let first = game.score;
        assert!(first > 0);
        assert_eq!(game.combo, 1);
        through_turn(&mut game, &route, route.bends[0]);
        assert_eq!(game.score, first);
        through_turn(&mut game, &route, route.bends[1]);
        assert_eq!(game.combo, 2);
        assert!(game.score > 2 * first);
    }

    #[test]
    fn a_scrape_costs_only_the_affected_bend() {
        let mut route = Route::vienna();
        let mut game = Game::new(&route, true, false);
        let obstacle = route.frame(route.bends[0] - 15.).0;
        route.curbs = vec![[obstacle, obstacle + Vec2::X]];
        through_turn(&mut game, &route, route.bends[0]);
        assert_eq!(game.score, 0);
        through_turn(&mut game, &route, route.bends[1]);
        assert!(game.score > 0);
        assert_eq!(game.combo, 1);
    }

    #[test]
    fn holding_gas_against_a_gate_restores_a_drivable_approach() {
        let mut route = Route::vienna();
        let mut game = Game::new(&route, true, false);
        place(&mut game, &route, route.at[1] + 24.);
        let f = game.bus.forward();
        let barrier = game.bus.pos + f * 3.;
        route
            .gates
            .push([barrier - f.perp() * 3., barrier + f.perp() * 3.]);
        let gas = Input {
            throttle: 1.,
            ..Input::default()
        };
        for _ in 0..150 {
            game.step(&route, 1. / 60., gas, &[]);
        }
        assert!(game.bus.pos.distance(barrier) > 10.);
        assert_eq!(game.score, 0);
        assert_eq!(game.next, 2);
    }

    #[test]
    fn barriers_and_other_vehicles_block_the_front_but_leave_room_to_back_up() {
        for gate in [true, false] {
            let mut route = Route::vienna();
            route.curbs.clear();
            let mut game = Game::new(&route, true, false);
            let start = game.bus.pos;
            let f = game.bus.forward();
            let line = [
                start + 4. * f - f.perp() * 3.,
                start + 4. * f + f.perp() * 3.,
            ];
            let mut obstacles = vec![];
            if gate {
                route.gates.push(line);
            } else {
                obstacles.push(line);
            }
            game.bus.speed = 8.;
            game.step(&route, 0.5, Input::default(), &obstacles);
            assert!(game.bus.pos.distance(start) <= 1.31);
            assert_eq!(game.bus.speed, 0.);
            assert!(game.contact.is_some_and(|c| !c.rear));
            let where_blocked = game.bus.pos;
            game.step(
                &route,
                0.6,
                Input {
                    throttle: 1.,
                    reverse: true,
                    ..Input::default()
                },
                &obstacles,
            );
            assert!((game.bus.pos - where_blocked).dot(f) < -0.3);
        }
    }

    #[test]
    fn grazing_the_rear_breaks_the_combo_without_sticking() {
        let mut route = Route::vienna();
        let mut game = Game::new(&route, true, false);
        let axle = game.bus.rear_axle();
        let right = game.bus.rear_forward().perp();
        route.curbs = vec![[axle - right * 1.1, axle - right * 1.8]];
        game.combo = 2;
        game.bus.speed = 5.;
        game.step(&route, 0.03, Input::default(), &[]);
        assert_eq!(
            game.contact,
            Some(Contact {
                rear: true,
                right: false
            })
        );
        assert_eq!(game.combo, 0);
        assert!(game.bus.speed < 4.9 && game.bus.speed > 0.);
        game.step(
            &route,
            2.,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            &[],
        );
        assert!(game.travel > 4.);
        assert!(game.contact.is_none());
    }

    #[test]
    fn driving_out_of_bounds_returns_to_the_route_before_the_turn_without_free_points() {
        let route = Route::vienna();
        let mut game = Game::new(&route, true, false);
        let (p, f) = route.frame(route.bends[0]);
        game.bus.pos = p + f.perp() * 15.;
        game.step(&route, 0.1, Input::default(), &[]);
        let (s, x) = route.project(game.bus.pos);
        assert!(x.abs() < 0.1 && s < route.bends[0] - 10.);
        assert_eq!(game.score, 0);
        assert_eq!(game.next, 2);
        assert_eq!(game.travel, 0.);
    }

    #[test]
    fn automatic_round_counts_each_served_stop_once_and_freezes_at_the_goal() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        game.step(&route, 5., Input::default(), &[]);
        assert_eq!(game.next, 1);
        place(&mut game, &route, route.at[1]);
        game.step(&route, 5., Input::default(), &[]);
        let before = game.score;
        assert!(before > 0);
        assert_eq!(game.next, 2);
        game.step(&route, 5., Input::default(), &[]);
        assert_eq!(game.score, before);
        assert!(game.boarding().is_none());
        place(&mut game, &route, route.at[2]);
        game.step(&route, 5., Input::default(), &[]);
        assert!(game.finished && game.score > before);
        assert_eq!(game.done, [true; 3]);
        assert_eq!(game.next, 2);
        assert_eq!(game.door, 0.);
        let score = game.score;
        game.step(
            &route,
            5.,
            Input {
                throttle: 1.,
                door: true,
                ..Input::default()
            },
            &[],
        );
        assert_eq!(game.score, score);
        assert_eq!(game.bus.speed, 0.);
        assert!(game.boarding().is_none());
    }

    #[test]
    fn precise_stop_scores_more_than_a_late_stop() {
        let route = Route::vienna();
        let final_score = |offset| {
            let mut game = Game::new(&route, true, true);
            place(&mut game, &route, route.at[2] + offset);
            game.step(&route, 5., Input::default(), &[]);
            assert!(game.finished);
            game.score
        };
        assert!(final_score(0.) > final_score(3.));
    }

    #[test]
    fn doors_stay_shut_while_rolling_or_facing_the_wrong_way() {
        let route = Route::vienna();
        let mut game = Game::new(&route, true, true);
        place(&mut game, &route, route.at[2]);
        game.bus.speed = 2.;
        press_door(&mut game, &route);
        assert_eq!(game.boarding(), None);
        game.bus = Bus::new(route.stops[2], 0.);
        press_door(&mut game, &route);
        assert_eq!(game.boarding(), None);
        place(&mut game, &route, route.at[2]);
        press_door(&mut game, &route);
        assert_eq!(game.boarding(), Some(0.));
    }

    #[test]
    fn passing_neubaugasse_allows_correction_then_skips_only_that_stop() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        game.step(&route, 5., Input::default(), &[]);
        place(&mut game, &route, route.at[1] + 7.);
        game.step(&route, 0.1, Input::default(), &[]);
        assert_eq!(game.next, 1);
        assert_eq!(game.boarding(), None);
        assert!(!game.hint().is_empty());
        place(&mut game, &route, route.at[1] + 19.);
        game.step(&route, 0.1, Input::default(), &[]);
        assert_eq!(game.next, 2);
        assert_eq!(game.score, 0);
        assert!(!game.done[1]);
        assert!(!game.notice.is_empty());
        // Der gleichnamige Gegenhalt in der Schadekgasse zählt in dieser Richtung nicht.
        place(&mut game, &route, route.at[1] + 115.);
        game.step(&route, 5., Input::default(), &[]);
        assert_eq!(game.boarding(), None);
        assert!(game.notice.is_empty());
        place(&mut game, &route, route.at[2]);
        game.step(&route, 5., Input::default(), &[]);
        assert!(game.finished);
        assert_eq!(game.done, [true, false, true]);
    }

    #[test]
    fn manual_boarding_locks_the_bus_until_passengers_are_clear() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, false);
        let gas = Input {
            throttle: 1.,
            ..Input::default()
        };
        let start = game.bus.pos;
        game.step(&route, 1., gas, &[]);
        assert_eq!(game.bus.pos, start);
        assert!(!game.hint().is_empty());
        press_door(&mut game, &route);
        game.step(&route, 1.4, gas, &[]);
        assert_eq!(game.door, 1.);
        let progress = game.boarding().expect("Fahrgastwechsel");
        assert!(progress > 0.0 && progress < 1.);
        press_door(&mut game, &route);
        game.step(&route, 5., gas, &[]);
        assert_eq!(game.bus.pos, start);
        assert_eq!(game.boarding(), Some(1.));
        assert_eq!(game.door, 1.);
        press_door(&mut game, &route);
        game.step(&route, 1., Input::default(), &[]);
        assert_eq!(game.door, 0.);
        assert_eq!(game.boarding(), None);
        assert!(game.done[0]);
        assert_eq!(game.next, 1);
        assert_eq!(game.score, 0);
        game.step(&route, 1., gas, &[]);
        assert!(game.travel > 1.);
    }

    #[test]
    fn start_at_siebensterngasse_or_ready_to_drive_at_neubaugasse() {
        let route = Route::vienna();
        for (practice, at_stop, next) in [(false, 0, 0), (true, 1, 2)] {
            let game = Game::new(&route, practice, false);
            assert!(game.bus.pos.distance(route.stops[at_stop]) < 0.1);
            assert!(game.bus.forward().y > 0.8);
            assert_eq!(game.next, next);
            assert_eq!(game.done[1], practice);
            assert_eq!(game.score, 0);
            assert!(!game.finished);
        }
    }
}
