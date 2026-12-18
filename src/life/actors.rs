// SPDX-License-Identifier: GPL-3.0-or-later
//! Ortsfeste Wege auf Gehsteigen, Geh- und Tieranimationen und Fahrgastwechsel.

use super::{
    PAVEMENT, Pose,
    rig::{Motion, Rig},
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
        let paths: Paths = assets::load_json("leben/wege.json")?;
        for p in &paths.paths {
            anyhow::ensure!(p.ends[0].distance(p.ends[1]) > 3., "Fußweg zu kurz");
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
    #[derive(Deserialize)]
    struct Stops {
        names: Vec<String>,
    }
    let a = actors()?;
    for name in assets::load_json::<Stops>("13a.json")?.names {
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

impl Pose {
    fn motion(&self, clock: f32) -> Motion {
        Motion {
            clock,
            distance: self.stride,
            ..Motion::default()
        }
    }
}

impl Path {
    fn pose(&self, id: usize, time: f32) -> Pose {
        let [a, b] = self.ends;
        let f = (b - a).normalize();
        // An jedem Ende genug Platz, um mit dem Hund umzukehren.
        let margin = if self.dog { 1.24 } else { 0. };
        let run = a.distance(b) - 2. * margin;
        let speed = 1.02 + 0.08 * (id % 7) as f32;
        let pause = 1.3 + 0.31 * (id % 5) as f32;
        let duration = run / speed + pause;
        let phase = (time + id as f32 * 3.71) % (duration * 2.);
        let back = phase >= duration;
        let t = phase % duration;
        let distance = (t * speed).min(run);
        let forward = if back { -f } else { f };
        let start = if back { b } else { a };
        let turn = ((t - run / speed) / pause).clamp(0., 1.);
        let facing =
            Vec2::from_angle(std::f32::consts::PI * turn * turn * (3. - 2. * turn)).rotate(forward);
        Pose {
            feet: xyz(start + forward * (margin + distance), PAVEMENT),
            facing,
            stride: (distance < run).then_some(distance),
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

pub(super) fn draw(mesh: &mut Mesh, bus: &Bus, time: f32) {
    let a = actors().expect("Straßenleben");
    for (id, path) in a.paths.paths.iter().enumerate() {
        if path.ends[0].distance_squared(bus.pos) > 110. * 110. {
            continue;
        }
        let pose = path.pose(id, time);
        let transform = transform(pose.feet, pose.facing);
        let mut motion = pose.motion(time + id as f32);
        motion.leash = path.dog;
        motion.range = pose.feet.xz().distance(bus.pos);
        a.people.draw(mesh, transform, id, motion);
        if path.dog {
            a.dog.draw(mesh, transform, id, motion);
        }
    }
    for (id, &path) in a.paths.roosts.iter().enumerate() {
        if path[0].distance_squared(bus.pos) > 55. * 55. {
            continue;
        }
        let mut pose = bird(path, bus.pos);
        if (path[0] - bus.pos).dot(bus.forward()) < 0. {
            pose.facing = -pose.facing;
        }
        let mut motion = pose.motion(time + id as f32);
        motion.flight = ((pose.feet.y - PAVEMENT) * 4.).min(1.);
        a.pigeon
            .draw(mesh, transform(pose.feet, pose.facing), id, motion);
    }
}

pub(super) fn passenger(mesh: &mut Mesh, pose: Pose, id: usize, time: f32, bus: &Bus) {
    actors().expect("Fahrgäste").people.draw(
        mesh,
        transform(pose.feet, pose.facing),
        id,
        Motion {
            range: pose.feet.xz().distance(bus.pos),
            ..pose.motion(time + id as f32)
        },
    );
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
                draw(&mut m, &game.bus, t);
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
    fn dogs_stay_with_their_owners_and_pigeons_flap_clear_of_the_bus() {
        let scene = actors().unwrap();
        let dog = scene.paths.paths.iter().find(|p| p.dog).unwrap();
        for t in (0..100).map(|i| i as f32 * 0.4) {
            let pose = dog.pose(12, t);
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
