// SPDX-License-Identifier: GPL-3.0-or-later
//! Wartende, Fahrgastwechsel und Straßenverkehr auf dem 13A.

mod actors;
mod rig;
mod traffic;
use traffic::Car;
pub use traffic::Traffic;
pub(crate) mod signals;
use crate::{
    drive::{Bus, DOORS, HALF_WIDTH},
    game::Game,
    mesh::{Mesh, xyz},
    route::Route,
};
use actors::passenger;
use glam::{Vec2, Vec3};

pub fn validate() -> anyhow::Result<()> {
    actors::validate()?;
    traffic::validate()?;
    signals::validate()
}

fn transform(position: Vec3, facing: Vec2) -> glam::Mat4 {
    glam::Mat4::from_cols(
        xyz(facing.perp(), 0.).extend(0.),
        Vec3::Y.extend(0.),
        xyz(-facing, 0.).extend(0.),
        position.extend(1.),
    )
}

const PAVEMENT: f32 = -0.025;

pub fn draw(mesh: &mut Mesh, route: &Route, game: &Game, time: f32, traffic: &Traffic) {
    actors::draw(mesh, &game.bus, time);
    game.signals.draw(mesh, &game.bus, time);
    for car in traffic.cars(route) {
        if car.center.distance_squared(game.bus.pos) < 150. * 150. {
            car.draw(mesh, game.bus.pos);
        }
    }
    let end = game.terminus(route);
    for (stop, &position) in route.stops[..=end].iter().enumerate() {
        if game.bus.pos.distance_squared(position) > 125. * 125. {
            continue;
        }
        let (_, f) = route.frame(route.at[stop]);
        let progress = if game.done[stop] {
            1.
        } else if game.next == stop {
            game.boarding().unwrap_or(0.)
        } else {
            0.
        };
        let platform = actors::platform(&route.names[stop]);
        for (i, wait) in platform.into_iter().enumerate() {
            let exiting = stop == end || (stop > 0 && i % 2 == 1);
            let delay = 0.045 * i as f32;
            let t = ((progress - delay) / (1. - delay)).clamp(0., 1.);
            let t = if exiting { 1. - t } else { t };
            if t == 1. {
                continue;
            }
            let mut pose = if t == 0. {
                Pose {
                    feet: xyz(wait, PAVEMENT),
                    facing: -f.perp(),
                    stride: None,
                }
            } else {
                approach(&game.bus, i, wait, t)
            };
            if exiting {
                pose.facing = -pose.facing;
            }
            passenger(mesh, pose, i + stop, time, &game.bus);
        }
    }
}

struct Pose {
    feet: Vec3,
    facing: Vec2,
    stride: Option<f32>,
}

/// Vom Gehsteig zunächst vor die tatsächliche Tür, dann gerade über die Stufe.
fn approach(bus: &Bus, i: usize, wait: Vec2, t: f32) -> Pose {
    let (origin, f) = if i < 2 {
        (bus.pos, bus.forward())
    } else {
        (bus.joint(), bus.rear_forward())
    };
    let out = f.perp();
    let sill = origin + DOORS[i] * f + HALF_WIDTH * out;
    let landing = sill + out * 0.62;
    let first = wait.distance(landing);
    let travelled = t * (first + 1.6);
    let step = travelled - first;
    let (pos, facing, y) = if step < 0. {
        let dir = (landing - wait).normalize();
        (wait + travelled * dir, dir, PAVEMENT)
    } else {
        let raise = ((step - 0.24) / 0.44).clamp(0., 1.);
        (landing - out * step, -out, PAVEMENT + 0.387 * raise)
    };
    Pose {
        feet: xyz(pos, y),
        facing,
        stride: Some(travelled),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Input;

    fn visible_at(mesh: &Mesh, pos: Vec2, radius: f32) -> bool {
        mesh.vertices.iter().any(|v| {
            let [x, y, z] = v.position;
            (1.51..2.2).contains(&y) && pos.distance(Vec2::new(x, z)) < radius
        })
    }

    #[test]
    fn four_people_wait_on_the_pavement_then_enter_the_actual_doorways() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        let mut mesh = Mesh::default();
        let f = game.bus.forward();
        let waiting = [1.62, -3.8, -9.4, -13.7].map(|s| game.bus.pos + f * s + f.perp() * 3.);
        draw(&mut mesh, &route, &game, 0., &Traffic::default());
        for pos in waiting {
            assert!(visible_at(&mesh, pos, 0.9), "Wartender bei {pos} fehlt");
        }

        // Versetzt halten mit leicht geknicktem Gelenk.
        game.bus.pos += 2. * f - 0.45 * f.perp();
        game.bus.rear_heading += 0.08;
        let back = game.bus.rear_forward();
        let doors = [
            game.bus.front_door(),
            game.bus.pos - f * 3.8 + f.perp() * 1.275,
            game.bus.joint() - back * 2. + back.perp() * 1.275,
            game.bus.joint() - back * 6.3 + back.perp() * 1.275,
        ];
        let mut crossed = [false; 4];
        for i in 1..=38 {
            game.step(&route, 0.1, Input::default(), &[]);
            mesh.vertices.clear();
            draw(
                &mut mesh,
                &route,
                &game,
                i as f32 * 0.1,
                &Traffic::default(),
            );
            for (hit, pos) in crossed.iter_mut().zip(doors) {
                if visible_at(&mesh, pos, 0.22) {
                    assert!(game.door > 0.97);
                    *hit = true;
                }
            }
        }
        assert_eq!(crossed, [true; 4]);
        assert!(game.done[0]);
        assert!(waiting.into_iter().all(|p| !visible_at(&mesh, p, 1.)));
    }

    #[test]
    fn passengers_change_at_neubaugasse_and_leave_at_the_last_stop() {
        let route = Route::vienna();
        let mut game = Game::new(&route, false, true);
        let mut mesh = Mesh::default();
        game.step(&route, 4., Input::default(), &[]);
        for i in [1, 2] {
            let (p, f) = route.frame(route.at[i]);
            game.bus = Bus::new(p, f.x.atan2(-f.y));
            let on_platform = |m: &Mesh| {
                [1.62, -3.8, -9.4, -13.7].map(|s| visible_at(m, p + s * f + 3.2 * f.perp(), 0.94))
            };
            mesh.vertices.clear();
            draw(&mut mesh, &route, &game, 4., &Traffic::default());
            if i == 1 {
                assert_eq!(on_platform(&mesh), [true, false, true, false]);
            } else {
                assert_eq!(on_platform(&mesh), [false; 4]);
            }
            game.step(&route, 4., Input::default(), &[]);
            mesh.vertices.clear();
            draw(&mut mesh, &route, &game, 8., &Traffic::default());
            assert!(game.done[i]);
            if i == 1 {
                assert_eq!(on_platform(&mesh), [false, true, false, true]);
            } else {
                assert_eq!(on_platform(&mesh), [true; 4]);
            }
        }
    }

    #[test]
    fn oncoming_cars_wait_for_the_approach_to_siebensterngasse() {
        let route = Route::full();
        let short = Route::vienna();
        let mut bus = Game::new(&route, false, true).bus;
        let mut traffic = Traffic::default();
        traffic.step(&route, &bus, 180.);
        // An der Startstation gibt es bereits Parkplätze. Das erste
        // entgegenkommende Shuttle wartet aber noch an der Neubaugasse.
        assert!(!traffic.obstacles(&route).is_empty());
        let nearby = |traffic: &Traffic, map: &Route| {
            traffic
                .cars(map)
                .filter(|c| {
                    c.travel.is_some()
                        && c.center.distance(short.stops[0]) < 250.
                        && map.project(c.center).0 > map.at[map.practice_start() - 1]
                })
                .map(|c| c.center)
                .collect::<Vec<_>>()
        };
        let before = nearby(&traffic, &route);
        assert_eq!(before.len(), 2);
        assert_eq!(before, nearby(&Traffic::default(), &route));
        bus.pos = short.stops[0];
        traffic.step(&route, &bus, 0.1);
        let cars = nearby(&traffic, &route);
        assert_eq!(cars.len(), 2, "Gegenverkehr fehlt");
        assert_ne!(before, cars);
        let mut reference = Traffic::default();
        reference.step(&short, &bus, 0.1);
        for (center, expected) in cars.iter().zip(nearby(&reference, &short)) {
            assert!(center.distance(expected) < 0.25);
        }
    }

    #[test]
    fn every_intermediate_stop_has_both_arriving_and_departing_passengers() {
        let route = Route::full();
        for practice in [false, true] {
            let mut game = Game::new(&route, practice, true);
            let end = if practice {
                route.practice_start() + 1
            } else {
                route.at.len() - 1
            };
            for i in game.next..=end {
                let (p, f) = route.frame(route.at[i]);
                game.bus = Bus::new(p, f.x.atan2(-f.y));
                let on_platform = |game: &Game| {
                    let mut mesh = Mesh::default();
                    draw(&mut mesh, &route, game, 0., &Traffic::default());
                    assert!(mesh.vertices.iter().all(|v| {
                        let [x, _, z] = v.position;
                        Vec2::new(x, z).distance(p) < 154.
                    }));
                    actors::platform(&route.names[i]).map(|point| visible_at(&mesh, point, 0.6))
                };
                let waiting = on_platform(&game);
                game.step(&route, 4., Input::default(), &[]);
                let left = on_platform(&game);
                let expected = if i == 0 {
                    [true; 4]
                } else if i == end {
                    [false; 4]
                } else {
                    [true, false, true, false]
                };
                assert_eq!(waiting, expected, "Wartende bei {}", route.names[i]);
                assert_eq!(
                    left,
                    expected.map(|w| !w),
                    "Aussteiger bei {}",
                    route.names[i]
                );
            }
        }
    }

    #[test]
    fn cars_keep_clear_of_the_bus_lane_pavement_stops_and_tight_bends() {
        let route = Route::vienna();
        let asphalt = |p: Vec2| {
            route.road.iter().any(|&[a, b, c]| {
                let turns = [
                    (b - a).perp_dot(p - a),
                    (c - b).perp_dot(p - b),
                    (a - c).perp_dot(p - c),
                ];
                turns.iter().all(|v| *v >= 0.) || turns.iter().all(|v| *v <= 0.)
            })
        };
        let mut traffic = Traffic::default();
        let bus = Game::new(&route, false, true).bus;
        for _ in 0..240 {
            let edges = traffic
                .cars(&route)
                .filter(|c| c.travel.is_some())
                .flat_map(|c| c.edges(0.))
                .collect::<Vec<_>>();
            traffic.step(&route, &bus, 0.2);
            for [a, b] in edges {
                for p in [a, (a + b) * 0.5, b] {
                    let (s, x) = route.project(p);
                    assert!(
                        x < -1.85 && s < route.at[1] - 25.,
                        "Zu nah an der Fahrspur oder im engen Teil bei {p}"
                    );
                    assert!(asphalt(p), "Auto ragt auf den Gehsteig bei {p}");
                }
            }
        }
    }

    #[test]
    fn oncoming_car_mesh_and_collision_shape_move_together() {
        let route = Route::vienna();
        let game = Game::new(&route, false, false);
        let mut mesh = Mesh::default();
        let mut centres = vec![];
        let mut traffic = Traffic::default();
        for t in [0., 8.] {
            traffic.step(&route, &game.bus, t);
            let edges = traffic.obstacles(&route);
            assert!(edges.len() >= 4);
            let centre = edges[..4].iter().map(|e| e[0]).sum::<Vec2>() / 4.;
            centres.push(centre);
            mesh.vertices.clear();
            draw(&mut mesh, &route, &game, t, &traffic);
            let has_roof = |p: Vec2| {
                mesh.vertices.iter().any(|v| {
                    let [x, y, z] = v.position;
                    (1.7..1.9).contains(&y) && Vec2::new(x, z).distance(p) < 1.9
                })
            };
            assert!(has_roof(centre));
            if t > 0. {
                assert!(!has_roof(centres[0]));
            }
        }
        let travelled = route.project(centres[0]).0 - route.project(centres[1]).0;
        assert!((32.0..70.).contains(&travelled));
    }

    #[test]
    fn both_cars_queue_before_a_stopped_bus_and_resume_after_it_clears_the_lane() {
        let route = Route::vienna();
        let (p, f) = route.frame(route.at[0] + 30.);
        let mut bus = Bus::new(p - 2.9 * f.perp(), f.x.atan2(-f.y));
        let mut traffic = Traffic::default();
        let dt = 0.08;
        for _ in 0..600 {
            traffic.step(&route, &bus, dt);
            let edges = traffic.obstacles(&route);
            assert!(
                edges.iter().all(|edge| !bus.hits(*edge)),
                "Pkw durchquert den Bus"
            );
        }
        let queue = traffic.obstacles(&route);
        assert_eq!(queue.len(), 8, "Beide Fahrzeuge müssen warten");
        let center = |edges: &[[Vec2; 2]], i: usize| {
            edges[i * 4..i * 4 + 4]
                .iter()
                .map(|edge| edge[0])
                .sum::<Vec2>()
                / 4.
        };
        let first = center(&queue, 0);
        let second = center(&queue, 1);
        assert!((5.5..9.).contains(&(first - bus.pos).dot(f)));
        assert!((5.0..9.).contains(&(second - first).dot(f)));
        traffic.step(&route, &bus, dt);
        assert_eq!(traffic.obstacles(&route), queue);

        bus.pos = p;
        for _ in 0..65 {
            traffic.step(&route, &bus, dt);
        }
        let ahead = traffic.obstacles(&route);
        assert!((first - center(&ahead, 0)).dot(f) > 10.);
        assert!((second - center(&ahead, 1)).dot(f) > 10.);
    }
}
