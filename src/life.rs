// SPDX-License-Identifier: GPL-3.0-or-later
//! Wartende, Fahrgastwechsel und Straßenverkehr auf dem 13A.

pub(crate) mod signals;

pub fn validate() -> anyhow::Result<()> {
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

use crate::{
    drive::{Bus, DOORS, HALF_WIDTH, HITCH},
    game::Game,
    mesh::{GLASS, LIT, Mesh, xyz},
    route::Route,
};
use glam::{Vec2, Vec3};

const PAVEMENT: f32 = -0.025;

pub fn draw(mesh: &mut Mesh, route: &Route, game: &Game, time: f32, traffic: &Traffic) {
    game.signals.draw(mesh, &game.bus, time);
    for car in traffic.cars(route) {
        if car.center.distance_squared(game.bus.pos) < 150. * 150. {
            car.draw(mesh);
        }
    }
    let end = game.terminus(route);
    for (stop, &position) in route.stops[..=end].iter().enumerate() {
        if game.bus.pos.distance_squared(position) > 125. * 125. {
            continue;
        }
        let (p, f) = route.frame(route.at[stop]);
        let progress = if game.done[stop] {
            1.
        } else if game.next == stop {
            game.boarding().unwrap_or(0.)
        } else {
            0.
        };
        let offset = if route.names[stop] == "Haus des Meeres" {
            [2.78, 3.2, 3.15, 3.66]
        } else {
            [2.78, 3.2, 2.71, 3.07]
        };
        for (i, s) in DOORS.into_iter().enumerate() {
            let along = if i < 2 { s } else { s - HITCH };
            let wait = p + along * f + f.perp() * offset[i];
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
                    stride: 0.,
                }
            } else {
                approach(&game.bus, i, wait, t)
            };
            if exiting {
                pose.facing = -pose.facing;
            }
            passenger(mesh, pose, i + stop, time);
        }
    }
}

struct Pose {
    feet: Vec3,
    facing: Vec2,
    stride: f32,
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
        stride: (travelled * 5.4).sin(),
    }
}

fn passenger(m: &mut Mesh, pose: Pose, id: usize, time: f32) {
    let variant = id % 4;
    let coat = [0x2b5266, 0x9c4836, 0xc98e39, 0x52654d][variant];
    let hair = [0x48322a, 0x312822, 0x9b663e, 0x797374][variant];
    let skin = [0xd6a184, 0xab7254, 0xedb093, 0xcc967b][variant];
    let pants = [0x343a42, 0x364762, 0x393435, 0x594535][variant];
    let scale = [1.035, 0.97, 0.945, 1.01][variant];
    let f = xyz(pose.facing, 0.);
    let r = xyz(pose.facing.perp(), 0.);
    let gait = pose.stride;
    let at = |x, y, z| pose.feet + scale * (x * r + y * Vec3::Y + z * f);
    let bob = -0.029 * gait.abs() + 0.004 * (time * 2. + id as f32).sin();

    // Abgerundete Querschnitte mit jeweils acht Umfangspunkten.
    let ring = |y, w, d| {
        let a = 0.707 * w;
        let b = 0.707 * d;
        [
            (w, 0.),
            (a, b),
            (0., d),
            (-a, b),
            (-w, 0.),
            (-a, -b),
            (0., -d),
            (a, -b),
        ]
        .map(|(x, z)| at(x, y + bob, z))
    };
    let mut last = ring(0.82, 0.188, 0.136);
    for (y, width, depth, color) in [
        (1.08, 0.169, 0.127, coat),
        (1.37, 0.204, 0.14, coat),
        (1.44, 0.17, 0.117, coat),
        (1.49, 0.068, 0.074, coat),
        (1.53, 0.067, 0.073, skin),
        (1.59, 0.092, 0.107, skin),
        (1.68, 0.093, 0.11, skin),
        (1.746, 0.078, 0.09, hair),
        (1.77, 0.016, 0.024, hair),
    ] {
        let row = ring(y, width, depth);
        for i in 0..8 {
            let j = (i + 1) % 8;
            let c = if y >= 1.59 && i >= 4 { hair } else { color };
            m.quad(last[i], last[j], row[j], row[i], c);
        }
        last = row;
    }
    if variant == 1 {
        m.cylinder(
            at(0., 1.35 + bob, -0.115),
            at(0., 1.65 + bob, -0.081),
            0.083,
            7,
            hair,
        );
    }
    let heading = pose.facing.x.atan2(-pose.facing.y);
    for side in [-1., 1.] {
        let swing = side * gait;
        let hip = at(0.094 * side, 0.88 + bob, 0.);
        let knee = at(0.094 * side, 0.5 + bob, 0.028 + 0.138 * swing);
        let foot = at(0.10 * side, 0.071, 0.25 * swing);
        m.cylinder(hip, knee, 0.087 * scale, 7, pants);
        m.cylinder(knee, foot, 0.068 * scale, 7, pants);
        m.cuboid(
            foot + f * 0.045 - 0.02 * Vec3::Y,
            Vec3::new(0.137, 0.10, 0.245),
            heading,
            0x252327,
        );
        let shoulder = at(0.175 * side, 1.39 + bob, 0.);
        let elbow = at(0.226 * side, 1.12 + bob, -0.034 - swing * 0.091);
        let wrist = at(0.222 * side, 0.91 + bob, 0.03 - swing * 0.2);
        m.cylinder(shoulder, elbow, 0.076 * scale, 7, coat);
        m.cylinder(elbow, wrist, 0.064 * scale, 7, coat);
        m.cylinder(wrist, wrist - 0.093 * Vec3::Y, 0.045 * scale, 6, skin);
    }
    if variant == 0 || variant == 2 {
        m.cuboid(
            at(0., 1.23 + bob, -0.176),
            Vec3::new(0.308, 0.368, 0.141),
            heading,
            0x302d34,
        );
        m.cuboid(
            at(0., 1.16 + bob, -0.254),
            Vec3::new(0.239, 0.135, 0.042),
            heading,
            0x4a4b51,
        );
    }
}

const CAR_WIDTH: f32 = 0.88; // Halbe Breite ohne Spiegel.
const CAR_LENGTH: f32 = 2.17;

struct Car {
    center: Vec2,
    forward: Vec2,
    paint: u32,
    moving: bool,
}

const EXIT: f32 = -21.5;
const CRUISE: [f32; 2] = [6.2, 6.65];

pub struct Traffic {
    distance: [f32; 2],
    speed: [f32; 2],
    nearby: bool,
}

impl Default for Traffic {
    fn default() -> Self {
        Self {
            distance: [82., 243.],
            speed: CRUISE,
            nearby: true,
        }
    }
}

impl Traffic {
    fn origin(route: &Route) -> Option<f32> {
        route
            .names
            .iter()
            .position(|name| name == "Siebensterngasse")
            .map(|i| route.at[i])
    }

    /// Die beiden Pkw fahren dem Bus entgegen, also zu kleineren Streckenmetern.
    pub fn step(&mut self, route: &Route, bus: &Bus, dt: f32) {
        if dt <= 0. || !dt.is_finite() {
            return;
        }
        // Nur den Abschnitt mit Gegenverkehr und parkenden Autos simulieren.
        // So sind die Pkw bei der Anfahrt auf die Siebensterngasse noch da.
        let Some(origin) = Self::origin(route) else {
            self.nearby = false;
            return;
        };
        let (middle, _) = route.frame(origin + 150.);
        self.nearby = bus.pos.distance_squared(middle) < 330. * 330.;
        if !self.nearby {
            return;
        }
        let steps = (dt / 0.08).ceil() as u32;
        let dt = dt / steps as f32;
        for _ in 0..steps {
            let mut leader = f32::NEG_INFINITY;
            for (i, cruise) in CRUISE.into_iter().enumerate() {
                let s = self.distance[i];
                if s < EXIT {
                    continue;
                }
                let blocked = |next, clearance| {
                    next - leader < 2. * CAR_LENGTH + clearance
                        || Car::at(route, origin + next, 0, true)
                            .edges(clearance)
                            .into_iter()
                            .any(|e| bus.hits(e))
                };
                let mut v = (self.speed[i] + 2.5 * dt).min(cruise);
                // Bremsweg bei 4,5 m/s² plus ein Meter Abstand zum Hindernis.
                if blocked(s - v * dt, 1.15 + v * v / 9.) {
                    v = (self.speed[i] - 4.5 * dt).max(0.);
                    if v > 0. && blocked(s - v * dt, 1.) {
                        v = 0.;
                    }
                }
                self.speed[i] = v;
                self.distance[i] -= v * dt;
                leader = self.distance[i];
            }
        }
    }

    fn cars(&self, route: &Route) -> impl Iterator<Item = Car> {
        let origin = Self::origin(route);
        [
            (self.distance[0], true, 0x507491),
            (self.distance[1], true, 0xc2bbb1),
            (288., false, 0x953c36),
            (295., false, 0x374756),
        ]
        .into_iter()
        .filter(move |(s, _, _)| self.nearby && *s >= EXIT)
        .filter_map(move |(s, moving, paint)| Some(Car::at(route, origin? + s, paint, moving)))
    }

    pub fn obstacles(&self, route: &Route) -> Vec<[Vec2; 2]> {
        if !self.nearby {
            return Vec::new();
        }
        let mut edges = Vec::with_capacity(16);
        for car in self.cars(route) {
            edges.extend(car.edges(0.));
        }
        edges
    }
}

impl Car {
    fn at(route: &Route, s: f32, paint: u32, moving: bool) -> Self {
        let (p, _) = route.frame(s);
        let (a, _) = route.frame(s - 2.);
        let (b, _) = route.frame(s + 2.);
        let forward = (a - b).normalize();
        let center = p + forward.perp() * if moving { 2.89 } else { 3.27 };
        Self {
            center,
            forward,
            paint,
            moving,
        }
    }

    fn edges(&self, clearance: f32) -> [[Vec2; 2]; 4] {
        let x = self.forward.perp() * CAR_WIDTH;
        let nose = self.center + self.forward * (CAR_LENGTH + clearance);
        let rear = self.center - self.forward * CAR_LENGTH;
        let [a, b, c, d] = [nose + x, rear + x, rear - x, nose - x];
        [[a, b], [b, c], [c, d], [d, a]]
    }

    fn draw(&self, m: &mut Mesh) {
        let heading = self.forward.x.atan2(-self.forward.y);
        let f = xyz(self.forward, 0.);
        let r = xyz(self.forward.perp(), 0.);
        let at = |x, y, z| xyz(self.center, y) + r * x + f * z;
        let glass = GLASS | 0x385063;
        let paint = self.paint;
        let trim = 0x202327;
        let lamp = if self.moving {
            LIT | 0xfff3cf
        } else {
            0xc5c8cb
        };
        m.shadow(at(0., 0., 0.), 1.65, 4.12, heading);
        // Achtkantige Profile für Stoßfänger, Gürtellinie und Glaskanzel.
        let row = |w: f32, y: f32, front: f32, rear: f32| {
            [
                (w, -rear + 0.15),
                (w, front - 0.15),
                (w - 0.13, front),
                (-w + 0.13, front),
                (-w, front - 0.15),
                (-w, -rear + 0.15),
                (-w + 0.13, -rear),
                (w - 0.13, -rear),
            ]
            .map(|(x, z)| at(x, y, z))
        };
        let mut lower = row(0.795, 0.17, 2.03, 2.);
        for (upper, color) in [
            (row(0.841, 0.3, 2.1, 2.12), trim),
            (row(CAR_WIDTH, 0.61, CAR_LENGTH, CAR_LENGTH), paint),
            (row(0.855, 0.79, 2.10, 2.09), paint),
            (row(0.831, 0.9, 1.14, 1.92), paint),
            (row(0.696, 1.362, 0.40, 1.538), glass),
            (row(0.603, 1.431, 0.325, 1.44), paint),
        ] {
            for i in 0..8 {
                let j = (i + 1) % 8;
                let c = if color == glass && i % 2 == 1 {
                    paint
                } else {
                    color
                };
                m.quad(lower[i], lower[j], upper[j], upper[i], c);
            }
            lower = upper;
        }
        for i in 0..8 {
            m.tri(lower[i], lower[(i + 1) % 8], at(0., 1.447, -0.5), paint);
        }
        let block =
            |m: &mut Mesh, x, y, z, size, color| m.cuboid(at(x, y, z), size, heading, color);
        for side in [-1., 1.] {
            // B-Säulen, Spiegel, Griffe, Reifen und Felgen.
            m.quad(
                at(0.84 * side, 0.9, -0.48),
                at(0.84 * side, 0.9, -0.35),
                at(0.703 * side, 1.36, -0.42),
                at(0.703 * side, 1.36, -0.55),
                trim,
            );
            block(
                m,
                side * 0.909,
                1.002,
                0.78,
                Vec3::new(0.224, 0.123, 0.17),
                paint,
            );
            for z in [-1.32, -0.2] {
                block(
                    m,
                    side * 0.863,
                    0.764,
                    z,
                    Vec3::new(0.018, 0.027, 0.164),
                    0xd2d2ce,
                );
            }
            for z in [-1.34, 1.33] {
                let wheel = |x| at(side * x, 0.316, z);
                m.cylinder(wheel(0.67), wheel(0.883), 0.316, 16, 0x191b1e);
                m.cylinder(wheel(0.884), wheel(0.892), 0.216, 16, 0xaab0b9);
                m.cylinder(wheel(0.893), wheel(0.896), 0.154, 12, 0x555962);
                m.cylinder(wheel(0.897), wheel(0.904), 0.075, 8, 0xbec5ce);
            }
            block(
                m,
                side * 0.58,
                0.651,
                2.147,
                Vec3::new(0.337, 0.119, 0.066),
                lamp,
            );
            block(
                m,
                side * 0.593,
                0.7,
                -2.131,
                Vec3::new(0.342, 0.156, 0.09),
                0xb32621,
            );
        }
        block(m, 0., 0.578, 2.155, Vec3::new(0.78, 0.17, 0.044), trim);
        for sign in [-1., 1.] {
            block(
                m,
                0.,
                0.41,
                2.157 * sign,
                Vec3::new(0.512, 0.106, 0.034),
                0xdedfdc,
            );
        }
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
        assert!(traffic.obstacles(&route).is_empty());
        bus.pos = short.stops[0];
        traffic.step(&route, &bus, 0.1);
        let cars = traffic.obstacles(&route);
        assert_eq!(cars.len(), 16, "Gegenverkehr fehlt");
        let mut reference = Traffic::default();
        reference.step(&short, &bus, 0.1);
        for (edge, expected) in cars.iter().zip(reference.obstacles(&short)) {
            assert!(edge[0].distance(expected[0]) < 0.25);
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
                    [1.62, -3.8, -9.4, -13.7]
                        .map(|s| visible_at(&mesh, p + s * f + 3.2 * f.perp(), 0.94))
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
        for _ in 0..220 {
            let edges = traffic.obstacles(&route);
            traffic.step(&route, &bus, 0.2);
            assert!(!edges.is_empty(), "Es fehlen parkende Autos");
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
                    (1.3..1.5).contains(&y) && Vec2::new(x, z).distance(p) < 1.9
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
        assert_eq!(queue.len(), 16, "Beide Pkw müssen warten");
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
