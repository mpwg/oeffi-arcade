// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ablauf und Wertung der Fahrt auf dem 13A.

use crate::{
    drive::{Bus, Contact},
    life::signals::Signals,
    route::Route,
};
use glam::Vec2;

const OPEN_TIME: f32 = 0.6;
const EXCHANGE_TIME: f32 = 2.4;
const READY: f32 = OPEN_TIME + EXCHANGE_TIME;
const MISSED_STOP: f32 = 30.;

/// Gemeinsamer Bezug für die Bodenmarkierung und die Vorderachse des Busses.
#[derive(Clone, Copy)]
pub struct StopZone {
    pub center: Vec2,
    pub forward: Vec2,
}

impl StopZone {
    pub const HALF_LENGTH: f32 = 10.;
    pub const HALF_WIDTH: f32 = 3.2;

    pub fn along(self, position: Vec2) -> f32 {
        (position - self.center).dot(self.forward)
    }

    pub fn approach(self, bus: &Bus) -> Approach {
        let along = self.along(bus.pos);
        let across = (bus.pos - self.center).dot(self.forward.perp());
        if along > Self::HALF_LENGTH {
            Approach::Overshot
        } else if along < -Self::HALF_LENGTH {
            Approach::Before
        } else if across.abs() > Self::HALF_WIDTH || bus.forward().dot(self.forward) < 0.5 {
            Approach::Align
        } else if bus.speed.abs() > 0.4 {
            Approach::Brake
        } else {
            Approach::Ready
        }
    }

    pub fn in_position(self, bus: &Bus) -> bool {
        matches!(self.approach(bus), Approach::Brake | Approach::Ready)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Approach {
    Before,
    Overshot,
    Align,
    Brake,
    Ready,
}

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
    /// Für die Raddrehung zählt der zurückgelegte Weg mit Vorzeichen.
    pub wheel_travel: f32,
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
    pub done: Vec<bool>,
    pub(crate) signals: Signals,
    exchange: Option<f32>,
    notice_time: f32,
    contact_time: f32,
    blocked_for: f32,
    approach: Approach,
    bends: Vec<Bend>,
}

impl Game {
    pub fn new(route: &Route, practice: bool, auto: bool) -> Self {
        let start = if practice { route.practice_start() } else { 0 };
        let next = start + usize::from(practice);
        let (p, f) = route.frame(route.at[start]);
        let mut done = vec![false; route.at.len()];
        done[..next].fill(true);
        Self {
            bus: Bus::new(p, f.x.atan2(-f.y)),
            travel: 0.,
            wheel_travel: 0.,
            practice,
            auto,
            door: 0.,
            next,
            score: 0,
            halt_points: 0,
            bend_points: 0,
            combo_points: 0,
            combo: 0,
            finished: false,
            contact: None,
            notice: String::new(),
            done,
            signals: Signals::new(route),
            exchange: None,
            notice_time: 0.,
            contact_time: 0.,
            blocked_for: 0.,
            approach: if practice {
                Approach::Before
            } else {
                Approach::Ready
            },
            bends: vec![Bend::Ahead; route.bends.len()],
        }
    }

    pub fn zone(&self, route: &Route) -> StopZone {
        let (center, forward) = route.frame(route.at[self.next]);
        StopZone { center, forward }
    }

    pub fn waiting_for_doors(&self) -> bool {
        !self.auto && self.approach == Approach::Ready && self.exchange.is_none()
    }

    pub fn waiting_at_signal(&self) -> bool {
        self.exchange.is_none() && self.signals.waiting()
    }

    pub fn assisted_braking(&self) -> bool {
        self.waiting_at_signal() && self.signals.assisted
    }

    pub fn step(&mut self, route: &Route, dt: f32, input: Input, obstacles: &[[Vec2; 2]]) {
        if self.finished || dt <= 0. || !dt.is_finite() {
            return;
        }
        self.notice_time -= dt;
        if self.notice_time <= 0. {
            self.notice.clear();
        }
        let (s, _) = route.project(self.bus.pos);
        self.signals.step(dt, &self.bus, s);
        if self.exchange.is_some() {
            self.serve(route, dt, input.door);
            return;
        }
        while self.next > 0
            && self.next < self.terminus(route)
            && s > route.at[self.next] + MISSED_STOP
        {
            self.notify(format!("{} verpasst", route.names[self.next]));
            self.next += 1;
            self.combo = 0;
        }
        self.approach = self.zone(route).approach(&self.bus);
        // Die Automatik wartet den Stillstand ab. Ein Türbefehl bei
        // Schrittgeschwindigkeit darf die letzten Zentimeter abbremsen.
        let stopped = self.bus.speed.abs() < 0.12;
        if self.approach == Approach::Ready
            && ((self.auto && stopped && !self.signals.assisted) || input.door)
        {
            self.serve(route, dt, input.door);
            return;
        }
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
        // Die Restbewegung zählt auch unmittelbar nach dem Gangwechsel.
        let reversing = old.speed < 0. || (old.speed == 0. && input.reverse);
        let brake = if reversing {
            input.brake
        } else {
            self.signals.brake(&old, input.brake)
        };
        self.bus
            .step(dt, input.throttle, brake, input.steer, input.reverse);
        if !reversing && self.signals.crossed(&self.bus) {
            self.bus = Bus { speed: 0., ..old };
            self.blocked_for = 0.;
            return false;
        }
        let (s, x) = route.project(self.bus.pos);
        let corner = route.bends.iter().any(|&bend| (s - bend).abs() < 25.);
        let limit = if corner { 7. } else { 4.5 };
        let end = route.at[self.terminus(route)];
        // Am Ende der Kartenlinie wächst die projizierte Distanz nicht mehr.
        let past_end = s > end + 11. || (s >= end && self.zone(route).along(self.bus.pos) > 11.);
        if x.abs() > limit || s < self.start(route) - 6. || past_end {
            self.check_bends(route, s, true);
            self.bus = old;
            self.recover(route, s, obstacles);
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
                let rear = self.bus.kind == crate::drive::BusType::Articulated
                    && delta.dot(self.bus.forward()) < 0.;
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
                        self.recover(route, s, obstacles);
                        return false;
                    }
                }
                return true;
            }
        }
        self.blocked_for = 0.;
        let delta = self.bus.pos - old.pos;
        let distance = delta.length();
        self.travel += distance;
        self.wheel_travel += distance.copysign(delta.dot(old.forward()));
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

    fn start(&self, route: &Route) -> f32 {
        let first = if self.practice {
            route.practice_start()
        } else {
            0
        };
        route.at[first]
    }

    pub fn terminus(&self, route: &Route) -> usize {
        if self.practice {
            route.practice_start() + 1
        } else {
            route.at.len() - 1
        }
    }

    fn recover(&mut self, route: &Route, s: f32, obstacles: &[[Vec2; 2]]) {
        self.combo = 0;
        self.blocked_for = 0.;
        let start = self.start(route);
        // Auch mit Tür-Automatik darf das Zurücksetzen keinen Halt schenken.
        let mut back = s.min(route.at[self.next]) - 14.;
        self.bus = loop {
            // Bei einer Kurvenfolge kann das Versetzen bis vor die vorige Kurve reichen.
            for &bend in route.bends.iter().rev() {
                if (back - bend).abs() < 25. {
                    back = bend - 25.;
                }
            }
            let (p, f) = route.frame(back.max(start));
            let bus = Bus {
                kind: self.bus.kind,
                ..Bus::new(p, f.x.atan2(-f.y))
            };
            let blocked = route
                .gates
                .iter()
                .chain(obstacles)
                .any(|&edge| bus.hits(edge));
            if !blocked && bus.curb_contact(&route.curbs).is_none() {
                break bus;
            }
            if back <= start {
                self.bus.speed = 0.;
                self.notify("Strecke blockiert".into());
                return;
            }
            back -= 2.;
        };
        self.approach = self.zone(route).approach(&self.bus);
        self.contact = None;
        self.notify("Zurück auf der Strecke".into());
    }

    fn check_bends(&mut self, route: &Route, s: f32, hit: bool) {
        // Gleicher Auslauf hinter dem Fahrzeug für beide Längen.
        let clear = self.bus.kind.tail() + 7.7;
        for (i, &bend) in route.bends.iter().enumerate() {
            let d = s - bend;
            if self.bends[i] == Bend::Passed || d < -18. {
                continue;
            }
            if hit && d <= clear {
                self.bends[i] = Bend::Touched;
            } else if d <= 0. && self.bends[i] == Bend::Ahead && self.bus.speed > 0. {
                self.bends[i] = Bend::Clean;
            } else if d >= clear && self.bus.speed > 0. {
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
            self.approach = Approach::Before;
            self.done[self.next] = true;
            if self.next > 0 {
                let error = self.bus.pos.distance(route.stops[self.next]);
                let points = 200 - (error * 25.).round().min(125.) as u32;
                self.halt_points += points;
                self.award("Halt", points);
            }
            if self.next == self.terminus(route) {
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
        if self.waiting_at_signal() {
            return if self.signals.assisted {
                "Rot · Bremsassistent"
            } else {
                "Ampel · vor der Linie halten"
            };
        }
        match self.exchange {
            Some(t) if t > READY => "Türen schließen sich",
            Some(t) if t == READY => "Türen schließen",
            Some(_) => "Fahrgastwechsel",
            None => match self.approach {
                Approach::Before => "",
                Approach::Overshot => "Zurück zur Haltezone",
                Approach::Align => "Bus ausrichten",
                Approach::Brake => "Jetzt anhalten",
                Approach::Ready if self.auto => "",
                Approach::Ready => "Türen öffnen",
            },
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
    fn only_a_manual_stop_awaits_the_door_button() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, false);
        assert!(game.waiting_for_doors());
        press_door(&mut game, &route);
        assert!(!game.waiting_for_doors());
        let mut game = Game::new(&route, true, false);
        assert!(!game.waiting_for_doors());
        place(&mut game, &route, route.at[2] - 8.);
        game.step(&route, 0.02, Input::default(), &[]);
        assert!(game.waiting_for_doors());
        game.auto = true;
        assert!(!game.waiting_for_doors());
    }

    #[test]
    fn either_door_mode_accepts_a_rough_stop_anywhere_in_the_zone() {
        let route = Route::vienna();
        for auto in [true, false] {
            for along in [-9.8, 0., 9.5] {
                for side in [-3., 1.] {
                    let mut game = Game::new(&route, false, auto);
                    game.next = 1;
                    let (p, f) = route.frame(route.at[1]);
                    game.bus = Bus::new(p + along * f + side * f.perp(), f.x.atan2(-f.y) + 0.65);
                    if auto {
                        game.step(&route, 0.02, Input::default(), &[]);
                    } else {
                        game.bus.speed = 0.3;
                        press_door(&mut game, &route);
                    }
                    assert_eq!(
                        game.boarding(),
                        Some(0.),
                        "auto={auto}, {along} m, {side} m"
                    );
                    assert_eq!(game.bus.speed, 0.);
                }
            }
        }
    }

    #[test]
    fn a_stop_outside_the_marking_is_not_served() {
        let route = Route::vienna();
        let (p, f) = route.frame(route.at[1]);
        for (along, side) in [(-10.2, 0.), (10.2, 0.), (0., -3.4), (0., 3.4)] {
            let mut game = Game::new(&route, false, true);
            game.next = 1;
            game.bus = Bus::new(p + along * f + side * f.perp(), f.x.atan2(-f.y));
            press_door(&mut game, &route);
            assert!(game.boarding().is_none());
            assert_eq!(game.next, 1);
        }
    }

    #[test]
    fn reversing_into_the_zone_after_overshooting_can_still_earn_the_stop() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        game.step(&route, 5., Input::default(), &[]);
        place(&mut game, &route, route.at[1] + 20.);
        game.step(&route, 0.1, Input::default(), &[]);
        assert_eq!(game.next, 1);
        assert!(!game.hint().is_empty());
        let reverse = Input {
            reverse: true,
            throttle: 1.,
            ..Default::default()
        };
        for _ in 0..300 {
            game.step(&route, 1. / 60., reverse, &[]);
        }
        assert!(game.bus.speed < -2.);
        assert!(game.wheel_travel < -10. && game.travel > 10.);
        assert!(game.boarding().is_none());
        let brake = Input {
            brake: 1.,
            ..Default::default()
        };
        for _ in 0..300 {
            game.step(&route, 1. / 60., brake, &[]);
        }
        assert!(game.done[1] && game.next == 2 && game.halt_points > 0);
    }

    #[test]
    fn passing_neubaugasse_allows_correction_then_skips_only_that_stop() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        game.step(&route, 5., Input::default(), &[]);
        place(&mut game, &route, route.at[1] + 12.);
        game.step(&route, 0.1, Input::default(), &[]);
        assert_eq!(game.next, 1);
        assert_eq!(game.boarding(), None);
        assert!(!game.hint().is_empty());
        place(&mut game, &route, route.at[1] + 35.);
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
