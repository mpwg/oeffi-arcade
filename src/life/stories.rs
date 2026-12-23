// SPDX-License-Identifier: AGPL-3.0-or-later
//! Besetzung einer Fahrt. Nur die Spielzeit und die tatsächlich bedienten Halte
//! beeinflussen die Menschen. Die Kamera kann beliebig oft gewechselt werden.
use super::{
    PAVEMENT, Pose,
    actors::{self, Person},
    approach,
    rig::{Carry, Gesture, Motion, Rig},
    transform,
};
use crate::{
    assets,
    drive::Bus,
    game::Game,
    mesh::{Mesh, xyz},
    route::Route,
};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Activity {
    Hurry,
    Wave,
    Phone,
    Watch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Platform {
    id: u64,
    paths: [Vec2; 4],
    activities: Vec<Activity>,
    meet: Vec<Option<usize>>,
    #[serde(default)]
    rail: bool,
}

#[derive(Deserialize)]
struct Reader {
    position: Vec2,
    toward: Vec2,
}

#[derive(Deserialize)]
struct Script {
    platforms: HashMap<String, Platform>,
    reader: Reader,
    #[serde(default, deserialize_with = "encounters")]
    encounters: HashMap<String, Encounter>,
}

/// Einmaliger Weg ab der Annäherung an einen Halt. Auch bei offenen
/// Türen oder beim Zurücksetzen beginnt die Begegnung kein zweites Mal.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Encounter {
    path: [Vec2; 2],
    duration: f32,
    greeting: [f32; 4],
    range: f32,
    person: Rig,
}

fn encounters<'de, D: serde::Deserializer<'de>>(
    source: D,
) -> Result<HashMap<String, Encounter>, D::Error> {
    let path = String::deserialize(source)?;
    assets::load_json(&path).map_err(|error| serde::de::Error::custom(format!("{error:#}")))
}

impl Encounter {
    fn pose(&self, elapsed: f32, bus: &Bus) -> (Pose, Gesture) {
        let [a, b] = self.path;
        let progress = (elapsed / self.duration).clamp(0., 1.);
        let at = a.lerp(b, progress);
        let axis = (b - a).normalize();
        let mut pose = Pose::standing(at, axis);
        pose.stride = (progress < 1.).then_some(progress * a.distance(b));
        let focus = (bus.pos - at).normalize_or(axis);
        let [start, up, down, end] = self.greeting;
        let attention = ease(2. * (1. - at.distance(bus.pos) / self.range));
        let raise = ease((elapsed - start) / (up - start));
        let lower = ease((elapsed - down) / (end - down));
        let greet = raise * (1. - lower) * attention;
        pose.turn_to(focus, greet);
        let glance = pose.facing.perp_dot(focus) * attention * (1. - lower);
        (
            pose,
            Gesture {
                glance,
                greet,
                ..Default::default()
            },
        )
    }

    fn draw(&self, mesh: &mut Mesh, bus: &Bus, elapsed: f32) {
        let (pose, gesture) = self.pose(elapsed, bus);
        self.person.draw(
            mesh,
            transform(pose.feet, pose.facing),
            0,
            Motion {
                distance: pose.stride,
                range: self.path[1].distance(bus.pos),
                clock: elapsed,
                gesture,
                ..Default::default()
            },
        );
    }
}

fn script() -> Result<&'static Script> {
    static DATA: OnceLock<Result<Script, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        #[derive(Deserialize)]
        struct Stops {
            platforms: HashMap<String, Platform>,
        }
        let mut script: Script =
            assets::load_json("leben/alltag.json").map_err(|e| format!("{e:#}"))?;
        for line in crate::route::Line::donaustadt() {
            let stops: Stops =
                assets::load_json(&line.file("-stationen.json")).map_err(|e| format!("{e:#}"))?;
            script.platforms.extend(
                stops
                    .platforms
                    .into_iter()
                    .map(|(name, platform)| (line.key(&name), platform)),
            );
        }
        Ok(script)
    })
    .as_ref()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

pub(super) fn validate() -> Result<()> {
    let script = script()?;
    for (name, scene) in &script.encounters {
        ensure!(
            script.platforms.contains_key(name)
                && scene.path[0].distance(scene.path[1]) > 0.1
                && scene.range > 0.
                && scene.duration > 0.
                && scene.greeting.windows(2).all(|pair| pair[0] < pair[1]),
            "Ungültige Begegnung bei {name}"
        );
    }
    let mut ids = std::collections::HashSet::new();
    for name in crate::route::platform_keys()? {
        let p = script
            .platforms
            .get(&name)
            .ok_or_else(|| anyhow::anyhow!("Alltag fehlt bei {name}"))?;
        ensure!(
            ids.insert(p.id)
                && !p.activities.is_empty()
                && !p.meet.is_empty()
                && p.meet.iter().flatten().all(|i| matches!(i, 1 | 3))
                && p.paths
                    .iter()
                    .zip(actors::platform(&name))
                    .all(|(a, b)| a.distance(b) > 1.),
            "Ungültige Szene bei {name}"
        );
    }
    ensure!(
        script.reader.position.distance(script.reader.toward) > 0.1,
        "Blickrichtung fehlt"
    );
    Ok(())
}

// SplitMix64. Feste Schlüssel pro Ort statt einer vom Zeichnen abhängigen
// Zufallsfolge. Auch auf der Kurzkarte behält die Haltestelle ihre Besetzung.
pub(super) fn sample(seed: u64, key: u64) -> usize {
    let n = seed.wrapping_add(key.wrapping_mul(0x9e3779b97f4a7c15));
    let n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    (n ^ (n >> 31)) as usize
}

pub(super) fn ease(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
struct Visit {
    actors: [Person; 4],
    activities: [Activity; 4],
    meet: Option<usize>,
    friend: Person,
    arrival: Option<f32>,
    departure: Option<f32>,
}

pub struct Stories {
    pub(super) seed: u64,
    visits: Vec<Visit>,
    next: usize,
}

// Kleine alternative Modellpakete dürfen auch weniger Varianten enthalten.
fn available_style(preferred: usize, taken: &[Person]) -> usize {
    let count = actors::styles();
    (0..count)
        .map(|offset| (preferred + offset) % count)
        .find(|&style| taken.iter().all(|person| person.style != style))
        .unwrap_or(preferred % count)
}

impl Stories {
    /// Je Fahrt vier Fahrgäste an Bord. An Zwischenhalten wechseln zwei
    /// davon. Auf diese Weise lässt sich eine Person mit ihrem Gepäck über
    /// mehrere Halte wiedererkennen, ohne die Haltezeit zu verlängern.
    pub fn new(route: &Route, game: &Game, seed: u64) -> Self {
        let script = script().expect("Alltag");
        let end = game.terminus(route);
        let mut visits = Vec::with_capacity(end + 1);
        let mut aboard = [Person::default(); 4];
        for (i, name) in route.keys[..=end].iter().enumerate() {
            let station = &script.platforms[name];
            let pick = |key| sample(seed, station.id.wrapping_mul(16) + key);
            let first = pick(1) % station.activities.len();
            let activities = std::array::from_fn(|j| {
                station.activities[(first + [0, 2, 1, 3][j]) % station.activities.len()]
            });
            let style = pick(2) % actors::styles();
            let mut actors = std::array::from_fn(|door| Person {
                style: (style + 5 * door) % actors::styles(),
                carry: if pick(3 + door as u64) % 4 == 0 {
                    Carry::Bag
                } else {
                    Carry::None
                },
            });
            // Die letzten Zusteigenden fahren mit Gepäck zum Bahnhof.
            if i + 1 == end && script.platforms[&route.keys[end]].rail {
                actors[0].carry = Carry::Case;
                actors[2].carry = Carry::Case;
            }
            if i == 0 {
                for door in 1..actors.len() {
                    actors[door].style = available_style(actors[door].style, &actors[..door]);
                }
                aboard = actors;
            } else if i == end {
                actors = aboard;
            } else {
                let one = pick(7) % 4;
                let two = (one + 1 + pick(8) % 3) % 4;
                actors[1] = aboard[one];
                actors[3] = aboard[two];
                // Auch wer erst später aussteigt, behält sein Erscheinungsbild.
                actors[0].style = available_style(actors[0].style, &aboard);
                let [a, b, c, d] = aboard;
                actors[2].style = available_style(actors[2].style, &[a, b, c, d, actors[0]]);
                // Bei verpassten Halten bleiben alle bisherigen Fahrgäste
                // an Bord. Es steigt auch später kein Phantom wieder aus.
                if i >= game.next || game.done[i] {
                    aboard[one] = actors[0];
                    aboard[two] = actors[2];
                }
            }
            let meet = if i == 0 {
                None
            } else {
                station.meet[pick(9) % station.meet.len()]
            };
            visits.push(Visit {
                actors,
                activities,
                meet,
                friend: Person {
                    style: available_style(style + 11, &actors),
                    ..Person::default()
                },
                arrival: None,
                departure: None,
            });
        }
        Self {
            seed,
            visits,
            next: game.next,
        }
    }

    pub fn restart(&mut self, route: &Route, game: &Game) {
        *self = Self::new(route, game, self.seed.wrapping_add(1));
    }

    pub fn step(&mut self, route: &Route, game: &Game, time: f32) {
        if self.next < game.next && game.done[self.next..game.next].contains(&false) {
            let replanned = Self::new(route, game, self.seed);
            self.visits[game.next..].copy_from_slice(&replanned.visits[game.next..]);
        }
        self.next = game.next;
        let visit = &mut self.visits[self.next];
        if route.stops[self.next].distance_squared(game.bus.pos) < 34. * 34. {
            visit.arrival.get_or_insert(time);
        }
        if game.boarding() == Some(1.) {
            visit.departure.get_or_insert(time);
        }
    }

    pub(super) fn platforms(&self, mesh: &mut Mesh, route: &Route, game: &Game, time: f32) {
        let script = script().expect("Alltag");
        let reader = &script.reader;
        if reader.position.distance_squared(game.bus.pos) < 75. * 75. {
            let toward = (reader.toward - reader.position).normalize();
            let mut pose = Pose::standing(reader.position, toward);
            let turn = ease((time * 0.48).sin() * 2.);
            pose.facing = Vec2::from_angle(turn * 0.61).rotate(toward);
            Person {
                style: sample(self.seed, 970) % actors::styles(),
                carry: Carry::Book,
            }
            .draw(
                mesh,
                pose,
                Gesture {
                    lean: 0.42 * (1. - turn),
                    ..Default::default()
                },
                time,
                &game.bus,
            );
        }
        for (stop, visit) in self.visits.iter().enumerate() {
            if route.stops[stop].distance_squared(game.bus.pos) > 125. * 125. {
                continue;
            }
            let name = &route.keys[stop];
            if let Some(scene) = script.encounters.get(name) {
                scene.draw(
                    mesh,
                    &game.bus,
                    visit.arrival.map_or(0., |start| time - start),
                );
            }
            let stage = &script.platforms[name];
            let (_, f) = route.frame(route.at[stop]);
            let progress = if game.done[stop] {
                1.
            } else if game.next == stop {
                game.boarding().unwrap_or(0.)
            } else {
                0.
            };
            let near = route.stops[stop].distance(game.bus.pos);
            let elapsed = visit
                .arrival
                .map_or(if near < 4. { 6. } else { 0. }, |t| time - t);
            let leaving = visit.departure.map_or(0., |t| time - t);
            let arrival = Arrival {
                toward_road: -f.perp(),
                bus: game.bus.pos,
                elapsed,
                closed: 1. - ease(game.door),
                watching: ease((38. - near) / 16.),
            };
            for (i, wait) in actors::platform(name).into_iter().enumerate() {
                let exiting = stop + 1 == self.visits.len() || (stop > 0 && i % 2 == 1);
                // Bei drei Türen teilen sich die letzten beiden Personen den
                // hinteren Einstieg. Aussteigen vor dem Einsteigen.
                let t = if game.bus.kind == crate::drive::BusType::Solo && i >= 2 {
                    (progress * 2. - f32::from(i == 2)).clamp(0., 1.)
                } else {
                    let delay = 0.045 * i as f32;
                    ((progress - delay) / (1. - delay)).clamp(0., 1.)
                };
                let path = stage.paths[i];
                let axis = (path - wait).normalize();
                let meet = visit.meet == Some(i);
                let hello = ease((t - 0.42) * 2.5) * (1. - ease((leaving - 0.6) * 1.3));
                if meet {
                    let mut friend = Pose::standing(path, -axis);
                    friend.turn_to(-f.perp(), 1. - ease(t * 2.));
                    let gesture = Gesture {
                        greet: ease((t - 0.08) * 4.) * (1. - ease((t - 0.82) * 5.)),
                        talk: ease(leaving * 1.6),
                        ..Default::default()
                    };
                    visit.friend.draw(mesh, friend, gesture, time, &game.bus);
                }
                if (exiting && t == 0.) || (!exiting && t == 1.) {
                    continue;
                }
                let mut gesture = Gesture::default();
                let pose = if exiting {
                    if meet {
                        gesture.greet = hello;
                    }
                    if t < 1. {
                        let mut pose = approach(&game.bus, i, wait, 1. - t);
                        pose.facing = -pose.facing;
                        // Keinen Schritt rückwärts abspielen.
                        pose.stride = pose.stride.map(|d| -d);
                        pose
                    } else {
                        let limit = (path.distance(wait) - if meet { 0.87 } else { 0. }).max(0.);
                        let distance = (leaving * 1.26).min(limit);
                        let mut pose = Pose::standing(wait + axis * distance, f.perp());
                        pose.turn_to(axis, ease(leaving * 3.));
                        pose.stride = (distance < limit).then_some(distance);
                        if meet {
                            gesture.talk = ease((distance - limit + 0.4) * 2.5);
                        }
                        pose
                    }
                } else if t > 0. {
                    approach(&game.bus, i, wait, t)
                } else {
                    let activity = if stop == 0 && visit.activities[i] == Activity::Hurry {
                        Activity::Watch
                    } else {
                        visit.activities[i]
                    };
                    let (pose, reaction) = activity.wait(&arrival, wait, path);
                    gesture = reaction;
                    pose
                };
                visit.actors[i].draw(mesh, pose, gesture, time, &game.bus);
            }
        }
    }
}

struct Arrival {
    toward_road: Vec2,
    bus: Vec2,
    elapsed: f32,
    closed: f32,
    watching: f32,
}

impl Activity {
    fn wait(self, scene: &Arrival, wait: Vec2, path: Vec2) -> (Pose, Gesture) {
        let mut pose = Pose::standing(wait, scene.toward_road);
        let focus = (scene.bus - wait).normalize_or(scene.toward_road);
        let attention = scene.watching * scene.closed;
        pose.turn_to(focus, 0.42 * attention);
        let mut gesture = Gesture {
            glance: pose.facing.perp_dot(focus) * attention,
            ..Default::default()
        };
        match self {
            Activity::Hurry => {
                let remain = (path.distance(wait) - scene.elapsed * 2.05).max(0.) * scene.closed;
                if remain > 0. {
                    let axis = (path - wait).normalize();
                    pose.feet = xyz(wait + axis * remain, PAVEMENT);
                    pose.stride = (scene.elapsed > 0.).then_some(-remain);
                    pose.turn_to(-axis, ease(remain * 2.));
                    gesture.lean = ease(scene.elapsed * 4.) * ease(remain * 2.);
                }
            }
            Activity::Phone => gesture.phone = (1. - scene.watching) * scene.closed,
            Activity::Wave => {
                gesture.greet =
                    ease(scene.elapsed * 2.) * (1. - ease(scene.elapsed - 1.6)) * attention
            }
            Activity::Watch => {}
        }
        (pose, gesture)
    }
}

impl Pose {
    pub(super) fn standing(at: Vec2, facing: Vec2) -> Self {
        Self {
            feet: xyz(at, PAVEMENT),
            facing,
            stride: None,
        }
    }

    pub(super) fn turn_to(&mut self, target: Vec2, fraction: f32) {
        self.facing = Vec2::from_angle(self.facing.angle_to(target) * fraction).rotate(self.facing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Bus, game::Input};

    #[test]
    fn skodagasse_worker_walks_then_acknowledges_the_bus_once() {
        let route = Route::full();
        let game = Game::new(&route, false, true);
        let scene = &script().unwrap().encounters[&route.names[0]];
        let (start, _) = scene.pose(0., &game.bus);
        let (walking, _) = scene.pose(1.2, &game.bus);
        let (rest, greeting) = scene.pose(3.1, &game.bus);
        assert!(walking.feet.distance(start.feet) > 1.);
        assert!(walking.stride.is_some());
        assert!(rest.stride.is_none());
        assert!(rest.feet.distance(start.feet) > 3.5);
        assert!(rest.facing.dot((game.bus.pos - scene.path[1]).normalize()) > 0.9);
        assert!(greeting.greet > 0.9);
        let (late, gesture) = scene.pose(42., &game.bus);
        assert_eq!(late.feet, rest.feet);
        assert_eq!(gesture.greet, 0.);
        let mut distant = game.bus;
        distant.pos += Vec2::X * 50.;
        assert_eq!(scene.pose(3.1, &distant).1.greet, 0.);
    }

    #[test]
    fn passengers_and_friends_at_the_same_stop_have_distinct_looks() {
        let route = Route::full();
        let game = Game::new(&route, false, true);
        for seed in 0..128 {
            let line = Stories::new(&route, &game, seed);
            for (name, visit) in route.names.iter().zip(&line.visits) {
                let mut seen = std::collections::HashSet::new();
                for person in visit.actors.iter().chain(visit.meet.map(|_| &visit.friend)) {
                    assert!(seen.insert(person.style), "{name}, Fahrt {seed}");
                }
            }
        }
    }

    #[test]
    fn seats_change_hands_and_luggage_arrives_at_the_train() {
        let route = Route::full();
        let game = Game::new(&route, false, true);
        let line = Stories::new(&route, &game, 0);
        let mut aboard = line.visits[0].actors.to_vec();
        let mut greetings = 0;
        for visit in &line.visits[1..17] {
            for door in [1, 3] {
                let index = aboard
                    .iter()
                    .position(|p| *p == visit.actors[door])
                    .expect("Aussteiger war nie an Bord");
                aboard.remove(index);
            }
            aboard.extend([visit.actors[0], visit.actors[2]]);
            greetings += usize::from(visit.meet.is_some());
        }
        assert!((1..16).contains(&greetings));
        let terminal = &line.visits[17];
        assert_eq!(
            terminal
                .actors
                .iter()
                .filter(|p| p.carry == Carry::Case)
                .count(),
            2
        );
        for guest in terminal.actors {
            let index = aboard
                .iter()
                .position(|p| *p == guest)
                .expect("Falscher Fahrgast am Bahnhof");
            aboard.remove(index);
        }
        assert!(aboard.is_empty());
    }

    #[test]
    fn phone_is_put_away_and_latecomers_reach_the_door() {
        let mut arrival = Arrival {
            toward_road: Vec2::Y,
            bus: Vec2::new(29., 2.),
            elapsed: 0.,
            closed: 1.,
            watching: 0.,
        };
        let wait = Vec2::ZERO;
        let path = Vec2::X * 2.;
        let reaction = |activity: Activity, scene: &Arrival| activity.wait(scene, wait, path);
        assert_eq!(reaction(Activity::Phone, &arrival).1.phone, 1.);
        arrival.watching = 1.;
        arrival.elapsed = 0.55;
        assert_eq!(reaction(Activity::Phone, &arrival).1.phone, 0.);
        assert!(reaction(Activity::Wave, &arrival).1.greet > 0.9);
        let walking = reaction(Activity::Hurry, &arrival).0;
        assert!((0.2..1.9).contains(&walking.feet.x));
        assert!(walking.stride.is_some());
        arrival.closed = 0.;
        let (ready, gesture) = reaction(Activity::Hurry, &arrival);
        assert_eq!(ready.feet, xyz(wait, PAVEMENT));
        assert_eq!(gesture.lean, 0.);
        assert_eq!(reaction(Activity::Wave, &arrival).1.greet, 0.);
    }

    #[test]
    fn skipping_a_stop_does_not_pick_up_the_people_waiting_there() {
        let r = Route::vienna();
        let mut g = Game::new(&r, false, true);
        let mut trip = Stories::new(&r, &g, 7);
        g.step(&r, 4., Input::default(), &[]);
        trip.step(&r, &g, 4.);
        let (p, f) = r.frame(r.at[1] + 35.);
        g.bus = Bus::new(p, f.x.atan2(-f.y));
        g.step(&r, 0.1, Input::default(), &[]);
        trip.step(&r, &g, 4.1);
        assert_eq!(g.next, 2);
        assert!(!g.done[1]);
        assert!(trip.visits[0].actors == trip.visits[2].actors);
    }

    #[test]
    fn arrival_and_greeting_are_not_replayed_when_reversing_or_holding_doors() {
        let r = Route::vienna();
        let mut g = Game::new(&r, false, false);
        let mut trip = Stories::new(&r, &g, 2);
        trip.step(&r, &g, 0.);
        let pos = g.bus.pos;
        g.bus.pos += Vec2::Y * 40.;
        trip.step(&r, &g, 3.);
        g.bus.pos = pos;
        trip.step(&r, &g, 5.);
        assert_eq!(trip.visits[0].arrival, Some(0.));
        g.step(
            &r,
            3.2,
            Input {
                door: true,
                ..Default::default()
            },
            &[],
        );
        trip.step(&r, &g, 8.2);
        let at = trip.visits[0].departure;
        assert!(at.is_some());
        g.step(&r, 10., Input::default(), &[]);
        trip.step(&r, &g, 18.2);
        assert_eq!(trip.visits[0].departure, at);
        assert_eq!(g.next, 0);
    }
}
