// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ortsfeste Wege auf Gehsteigen, Geh- und Tieranimationen und Fahrgastwechsel.

use super::{
    PAVEMENT, Pose,
    rig::{Carry, Gesture, Motion, Rig},
    stories::{ease, sample},
    transform,
};
use crate::{
    assets,
    drive::Bus,
    mesh::{Mesh, xyz},
};
use anyhow::Result;
use glam::{Vec2, Vec3Swizzles};
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

#[derive(Deserialize)]
struct Path {
    ends: [Vec2; 2],
    dog: bool,
    companion: Option<Vec2>,
    window: Option<Vec2>,
    #[serde(default)]
    rail: bool,
}

#[derive(Deserialize)]
struct Paths {
    platforms: HashMap<String, [Vec2; 4]>,
    paths: Vec<Path>,
    roosts: Vec<[Vec2; 2]>,
}

struct Actors {
    people: Rig,
    dog: Rig,
    pigeon: Rig,
    paths: Paths,
}

impl Actors {
    fn load() -> Result<Self> {
        #[derive(Deserialize)]
        struct Stops {
            waits: HashMap<String, [Vec2; 4]>,
        }
        let mut paths: Paths = assets::load_json("leben/wege.json")?;
        for line in crate::route::Line::donaustadt() {
            let stops: Stops = assets::load_json(&line.file("-stationen.json"))?;
            paths.platforms.extend(
                stops
                    .waits
                    .into_iter()
                    .map(|(name, wait)| (line.key(&name), wait)),
            );
        }
        for p in &paths.paths {
            anyhow::ensure!(p.ends[0].distance(p.ends[1]) > 3., "Fußweg zu kurz");
            anyhow::ensure!(
                p.companion.is_none_or(|v| !p.dog && v.length() > 0.75)
                    && p.window.is_none_or(|v| v.distance(p.ends[1]) > 0.5),
                "Ungültiges Fußwegziel"
            );
        }
        for [start, end] in &paths.roosts {
            anyhow::ensure!(start.distance(*end) > 1., "Flugweg zu kurz");
        }
        Ok(Self {
            people: assets::load_json("leben/menschen.json")?,
            dog: assets::load_json("leben/hund.json")?,
            pigeon: assets::load_json("leben/taube.json")?,
            paths,
        })
    }
}

fn actors() -> Result<&'static Actors> {
    static DATA: OnceLock<Result<Actors, String>> = OnceLock::new();
    DATA.get_or_init(|| Actors::load().map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub(super) fn validate() -> Result<()> {
    let a = actors()?;
    anyhow::ensure!(a.people.styles() > 0, "Farbvarianten fehlen");
    for name in crate::route::platform_keys()? {
        anyhow::ensure!(
            a.paths.platforms.contains_key(&name),
            "Wartebereich fehlt bei {name}"
        );
    }
    Ok(())
}

pub(super) fn platform(name: &str) -> [Vec2; 4] {
    actors().expect("Gehwege").paths.platforms[name]
}

pub(super) fn styles() -> usize {
    actors().expect("Menschen").people.styles()
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Person {
    pub style: usize,
    pub carry: Carry,
}

impl Person {
    pub(super) fn draw(self, mesh: &mut Mesh, pose: Pose, gesture: Gesture, time: f32, bus: &Bus) {
        actors().expect("Menschen").people.draw(
            mesh,
            transform(pose.feet, pose.facing),
            self.style,
            Motion {
                range: pose.feet.xz().distance(bus.pos),
                gesture,
                carry: self.carry,
                ..pose.motion(time + self.style as f32)
            },
        );
    }
}

impl Pose {
    fn motion(&self, clock: f32) -> Motion {
        Motion {
            clock,
            distance: self.stride,
            ..Motion::default()
        }
    }
}

struct Walk {
    pose: Pose,
    gesture: Gesture,
    companion: Option<Vec2>,
}

impl Path {
    fn walk(&self, id: usize, time: f32) -> Walk {
        let [a, b] = self.ends;
        let f = (b - a).normalize();
        let companion = self.companion.filter(|_| id % 5 < 3);
        let window = self.window.filter(|_| !id.is_multiple_of(4));
        // Mit Hund auch beim Richtungswechsel auf dem Gehsteig bleiben.
        let margin = if self.dog { 1.24 } else { 0. };
        let run = a.distance(b) - 2. * margin;
        let speed = if !self.dog && !self.rail && companion.is_none() && id.is_multiple_of(7) {
            2.28
        } else {
            0.95 + 0.078 * (id % 8) as f32
        };
        let pause = 1.3 + 0.31 * (id % 5) as f32;
        let linger = if window.is_some() || companion.is_some() {
            3.8
        } else {
            0.
        };
        let duration = run / speed + pause;
        let phase = (time + (id % 800) as f32 * 3.71) % (duration * 2. + linger);
        let back = phase >= duration + linger;
        let t = if back {
            phase - duration - linger
        } else {
            phase
        };
        let distance = (t * speed).min(run);
        let forward = if back { -f } else { f };
        let start = if back { b } else { a };
        let stopped = t - run / speed;
        let mut pose = Pose::standing(start + forward * (margin + distance), forward);
        let mut gesture = Gesture::default();
        if distance < run {
            pose.stride = Some(distance);
            gesture.lean = if speed > 2. { 0.8 } else { 0. };
            if let Some(side) = companion {
                let talk = ease((time * 1.17 + (id % 23) as f32).sin() * 1.7);
                gesture.glance = forward.perp_dot(side) * 0.82 * talk;
                gesture.talk = talk * 0.68;
            }
        } else if !back && linger > 0. {
            // Im Schaufenster etwas entdecken oder beim Gespräch anhalten.
            let toward = window.map(|p| p - b).or(companion).unwrap().normalize();
            pose.turn_to(toward, ease(stopped / 0.8));
            pose.turn_to(-forward, ease((stopped - linger) / pause));
            let amount = ease(stopped / 0.9) * (1. - ease((stopped - linger) / pause));
            if window.is_some() {
                gesture.lean = amount * 0.83;
                gesture.glance = (time * 1.82).sin() * amount * 0.45;
            } else {
                gesture.talk = amount;
            }
        } else {
            pose.facing =
                Vec2::from_angle(std::f32::consts::PI * ease(stopped / pause)).rotate(forward);
        }
        Walk {
            pose,
            gesture,
            companion,
        }
    }
}

fn bird([origin, end]: [Vec2; 2], bus: Vec2) -> Pose {
    let t = ((22. - origin.distance(bus)) / 16.).clamp(0., 1.);
    let rise = t * t * (3. - 2. * t);
    Pose {
        feet: xyz(origin.lerp(end, rise), PAVEMENT + 2.55 * rise),
        facing: (end - origin).normalize(),
        stride: None,
    }
}

pub(super) fn draw(mesh: &mut Mesh, bus: &Bus, time: f32, seed: u64) {
    let a = actors().expect("Straßenleben");
    for (id, path) in a.paths.paths.iter().enumerate() {
        if path.ends[0].distance_squared(bus.pos) > 110. * 110. {
            continue;
        }
        let key = sample(seed, 1000 + id as u64);
        let Walk {
            pose,
            gesture,
            companion,
        } = path.walk(key, time);
        let transform = transform(pose.feet, pose.facing);
        let style = (key / 17) % a.people.styles();
        let mut motion = pose.motion(time + style as f32);
        motion.leash = path.dog;
        motion.gesture = gesture;
        motion.range = pose.feet.xz().distance(bus.pos);
        if path.rail {
            motion.carry = Carry::Case;
        } else if !path.dog && key % 11 == 1 && !key.is_multiple_of(7) {
            motion.carry = Carry::Bag;
        }
        a.people.draw(mesh, transform, style, motion);
        if path.dog {
            a.dog.draw(mesh, transform, id, motion);
        } else if let Some(offset) = companion {
            let mut friend = Pose::standing(pose.feet.xz() + offset, pose.facing);
            let mut response = gesture;
            if let Some(distance) = pose.stride {
                friend.stride = Some(distance + 0.44);
                response.glance = -gesture.glance;
                response.talk = 0.58 - gesture.talk * 0.74;
            } else if gesture.talk > 0. {
                friend.turn_to(-offset.normalize(), gesture.talk);
                response.talk = 0.46 * gesture.talk;
            }
            Person {
                style: (style + 7) % a.people.styles(),
                ..Person::default()
            }
            .draw(mesh, friend, response, time, bus);
        }
    }
    for (id, &path) in a.paths.roosts.iter().enumerate() {
        if path[0].distance_squared(bus.pos) > 55. * 55. {
            continue;
        }
        let mut pose = bird(path, bus.pos);
        // Am Scheitelpunkt des Fluges allmählich zur Landestelle eindrehen.
        let along = (bus.pos - path[0]).dot(bus.forward());
        let turn = ease(((along + 3.) / 6.).clamp(0., 1.));
        pose.facing = Vec2::from_angle(std::f32::consts::PI * turn).rotate(pose.facing);
        let mut motion = pose.motion(time + id as f32);
        motion.flight = ((pose.feet.y - PAVEMENT) * 4.).min(1.);
        a.pigeon
            .draw(mesh, transform(pose.feet, pose.facing), id, motion);
    }
}

pub(super) fn passenger(mesh: &mut Mesh, pose: Pose, id: usize, time: f32, bus: &Bus) {
    Person {
        style: id,
        ..Person::default()
    }
    .draw(mesh, pose, Gesture::default(), time, bus);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Game, route::Route};

    #[test]
    fn walkers_are_in_motion_even_between_stops_and_restart_in_step() {
        let r = Route::full();
        let mut game = Game::new(&r, false, true);
        for pair in r.at.windows(2) {
            let (p, f) = r.frame((pair[0] + pair[1]) * 0.5);
            game.bus = Bus::new(p, f.x.atan2(-f.y));
            let sample = |t| {
                let mut m = Mesh::default();
                draw(&mut m, &game.bus, t, 0);
                m.vertices
                    .into_iter()
                    .map(|v| v.position)
                    .collect::<Vec<_>>()
            };
            let first = sample(0.);
            let second = sample(1.);
            assert!(first.iter().any(|v| v[1] > 1.5));
            assert_ne!(first, second);
            assert_eq!(first, sample(0.));
        }
    }

    #[test]
    fn friends_turn_towards_each_other_and_shoppers_face_the_window() {
        let a = actors().unwrap();
        let path = a
            .paths
            .paths
            .iter()
            .find(|p| p.companion.is_some() && p.window.is_some())
            .unwrap();
        let goal = |id| {
            (0..1000)
                .map(|t| path.walk(id, t as f32 * 0.1))
                .find(|w| {
                    w.pose.stride.is_none()
                        && w.pose.feet.xz().distance(path.ends[1]) < 0.01
                        && (w.gesture.lean > 0.82 || w.gesture.talk > 0.99)
                })
                .unwrap()
        };
        let pair = goal(0);
        assert!(pair.pose.facing.dot(path.companion.unwrap().normalize()) > 0.99);
        let shopper = goal(3);
        assert!(
            shopper
                .pose
                .facing
                .dot((path.window.unwrap() - path.ends[1]).normalize())
                > 0.99
        );
    }

    #[test]
    fn dogs_stay_with_their_owners_and_pigeons_flap_clear_of_the_bus() {
        let scene = actors().unwrap();
        let dog = scene.paths.paths.iter().find(|p| p.dog).unwrap();
        for t in (0..100).map(|i| i as f32 * 0.4) {
            let pose = dog.walk(12, t).pose;
            let mut mesh = Mesh::default();
            scene.dog.draw(
                &mut mesh,
                transform(pose.feet, pose.facing),
                0,
                pose.motion(t),
            );
            assert!(!mesh.vertices.is_empty());
            for v in mesh.vertices {
                assert!(glam::Vec3::from(v.position).distance(pose.feet) < 1.5);
            }
        }
        let arm = scene.paths.roosts[0];
        let far = bird(arm, arm[0] + Vec2::X * 50.);
        let near = bird(arm, arm[0]);
        assert!(near.feet.y > far.feet.y + 1.);
    }
}

#[test]
fn distant_bodies_keep_animated_limbs_with_fewer_triangles() {
    let scene = actors().unwrap();
    for rig in [&scene.people, &scene.dog] {
        let vertices = |range, dist| {
            let mut m = Mesh::default();
            rig.draw(
                &mut m,
                glam::Mat4::IDENTITY,
                1,
                Motion {
                    range,
                    distance: Some(dist),
                    ..Motion::default()
                },
            );
            m.vertices
                .into_iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        let near = vertices(10., 0.);
        let far = vertices(56., 0.);
        assert!(near.len() > far.len() * 3);
        assert_ne!(far, vertices(56., 0.4));
        for axis in 0..3 {
            for sign in [1., -1.] {
                let bound = |points: &[[f32; 3]]| {
                    points
                        .iter()
                        .map(|p| sign * p[axis])
                        .fold(f32::NEG_INFINITY, f32::max)
                };
                assert!((bound(&far) - bound(&near)).abs() < 0.09);
            }
        }
    }
}

#[test]
fn fine_people_keep_their_animated_variants() {
    let rig = &actors().unwrap().people;
    for id in 0..rig.styles() {
        let build = |eye, clock| {
            let mut mesh = Mesh {
                detail_eye: eye,
                ..Default::default()
            };
            rig.draw(
                &mut mesh,
                glam::Mat4::IDENTITY,
                id,
                Motion {
                    clock,
                    ..Default::default()
                },
            );
            mesh.vertices
        };
        let near = build(Some(glam::Vec3::Z), 0.);
        assert!(near.len() > build(None, 0.).len());
        assert_eq!(
            build(Some(glam::Vec3::Z * 32.), 0.).len(),
            build(None, 0.).len()
        );
        assert!(
            near.iter()
                .zip(build(Some(glam::Vec3::Z), 0.7))
                .any(|(a, b)| a.position != b.position)
        );
    }
}

#[test]
fn animals_have_moving_near_details_and_distinct_coats() {
    let a = actors().unwrap();
    for rig in [&a.dog, &a.pigeon] {
        let build = |id, eye, clock| {
            let mut mesh = Mesh {
                detail_eye: eye,
                ..Default::default()
            };
            rig.draw(
                &mut mesh,
                glam::Mat4::IDENTITY,
                id,
                Motion {
                    clock,
                    distance: Some(clock),
                    ..Default::default()
                },
            );
            mesh.vertices
        };
        let eye = Some(glam::Vec3::Z);
        let near = build(0, eye, 0.);
        assert!(near.len() > build(0, None, 0.).len());
        assert!(
            near.iter()
                .zip(build(1, eye, 0.))
                .any(|(a, b)| a.color != b.color)
        );
        assert!(
            near.iter()
                .zip(build(0, eye, 0.35))
                .any(|(a, b)| a.position != b.position)
        );
    }
}
