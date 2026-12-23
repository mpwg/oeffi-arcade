// SPDX-License-Identifier: AGPL-3.0-or-later
//! Getrennte, gegen Fahrbahn und Schleppkurve geprüfte Spuren entlang der Linie.
use super::{
    rig::{Motion, Rig},
    transform,
};
use crate::{
    assets,
    drive::Bus,
    mesh::{Mesh, xyz},
    route::{Line, Route},
};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Parked {
    position: Vec2,
    forward: Vec2,
    variant: usize,
}

#[derive(Deserialize)]
struct Vehicle {
    s: f32,
    speed: f32,
    variant: usize,
}

#[derive(Deserialize)]
struct Lane {
    start: f32,
    end: f32,
    offset: f32,
    wake: f32,
    vehicles: Vec<Vehicle>,
}

#[derive(Deserialize)]
struct Plans {
    half_size: Vec2,
    reference: f32,
    lanes: Vec<Lane>,
    parked: Vec<Parked>,
    #[serde(skip)]
    districts: std::collections::HashMap<Line, District>,
}

struct District {
    parked: Vec<Parked>,
    lanes: std::ops::Range<usize>,
}

impl Plans {
    fn range(&self, route: &Route) -> std::ops::Range<usize> {
        self.districts[&route.service].lanes.clone()
    }

    fn load() -> Result<Self> {
        let mut plans: Plans = assets::load_json("leben/verkehr.json")?;
        plans.districts.insert(
            Line::Hauptbahnhof,
            District {
                parked: std::mem::take(&mut plans.parked),
                lanes: 0..plans.lanes.len(),
            },
        );
        for line in Line::donaustadt() {
            let start = plans.lanes.len();
            plans
                .lanes
                .extend(assets::load_json::<Vec<Lane>>(&line.file("-verkehr.json"))?);
            plans.districts.insert(
                line,
                District {
                    parked: assets::load_json(&line.file("-parken.json"))?,
                    lanes: start..plans.lanes.len(),
                },
            );
        }
        ensure!(plans.half_size.min_element() > 0., "Ungültige Fahrzeugmaße");
        for car in plans.districts.values().flat_map(|d| &d.parked) {
            ensure!(
                (car.forward.length() - 1.).abs() < 0.001,
                "Ungültige Parkrichtung"
            );
        }
        for lane in &plans.lanes {
            let axis = (lane.end - lane.start).signum();
            let mut last = f32::INFINITY;
            for car in &lane.vehicles {
                let progress = axis * (car.s - lane.start);
                ensure!(
                    (0.0..(lane.end - lane.start).abs()).contains(&progress)
                        && progress + 2. * plans.half_size.y < last
                        && car.speed > 0.,
                    "Fahrspur bei {} m ist blockiert",
                    lane.start
                );
                last = progress;
            }
        }
        Ok(plans)
    }
}

fn models() -> Result<&'static Rig> {
    static DATA: OnceLock<Result<Rig, String>> = OnceLock::new();
    DATA.get_or_init(|| assets::load_json("leben/fahrzeuge.json").map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

// Die reine Fahrsimulation lädt nur die Pläne einschließlich Kollisionsmaßen.
fn plans() -> Result<&'static Plans> {
    static DATA: OnceLock<Result<Plans, String>> = OnceLock::new();
    DATA.get_or_init(|| Plans::load().map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub(super) fn validate() -> Result<()> {
    plans()?;
    models().map(drop)
}

pub(super) fn shift(route: &Route) -> f32 {
    if route.is_full() {
        0.
    } else {
        plans().expect("Fahrspuren").reference - route.at[0]
    }
}

pub(super) struct Car {
    pub center: Vec2,
    pub forward: Vec2,
    pub variant: usize,
    pub travel: Option<f32>,
}

impl Car {
    fn at(route: &Route, lane: &Lane, car: &Vehicle, state: &State, shift: f32) -> Self {
        let s = state.s - shift;
        let (p, _) = route.frame(s);
        let forward = (route.frame(s + 2.).0 - route.frame(s - 2.).0).normalize();
        Self {
            center: p + forward.perp() * lane.offset,
            forward: forward * (lane.end - lane.start).signum(),
            variant: car.variant,
            travel: Some((state.s - car.s).abs()),
        }
    }

    pub(super) fn edges(&self, clearance: f32) -> [[Vec2; 2]; 4] {
        let size = plans().expect("Fahrzeugmaße").half_size;
        let x = self.forward.perp() * size.x;
        let nose = self.center + self.forward * (size.y + clearance);
        let rear = self.center - self.forward * size.y;
        let [a, b, c, d] = [nose + x, rear + x, rear - x, nose - x];
        [[a, b], [b, c], [c, d], [d, a]]
    }

    pub(super) fn draw(&self, mesh: &mut Mesh, bus: Vec2) {
        models().expect("Fahrzeugmodelle").draw(
            mesh,
            transform(xyz(self.center, 0.), self.forward),
            self.variant,
            Motion {
                distance: self.travel,
                range: self.center.distance(bus),
                ..Motion::default()
            },
        );
    }
}

struct State {
    s: f32,
    speed: f32,
}

pub struct Traffic {
    lanes: Vec<Vec<State>>,
    position: Option<Vec2>,
}

impl Default for Traffic {
    fn default() -> Self {
        let data = plans().expect("Fahrspuren");
        let lanes = data
            .lanes
            .iter()
            .map(|lane| {
                lane.vehicles
                    .iter()
                    .map(|v| State {
                        s: v.s,
                        speed: v.speed,
                    })
                    .collect()
            })
            .collect();
        Self {
            lanes,
            position: None,
        }
    }
}

impl Traffic {
    /// Aktivierung bei Annäherung. Der Verlauf der übrigen Fahrt beeinflusst
    /// nicht, ob die Fahrzeuge im nächsten Abschnitt noch zu sehen sind.
    pub fn step(&mut self, route: &Route, bus: &Bus, dt: f32) {
        if dt <= 0. || !dt.is_finite() {
            return;
        }
        self.position = Some(bus.pos);
        let plans = plans().expect("Fahrspuren");
        let shift = shift(route);
        let s = route.project(bus.pos).0 + shift;
        let range = plans.range(route);
        for (lane, states) in plans.lanes[range.clone()]
            .iter()
            .zip(&mut self.lanes[range])
        {
            if lane.start < shift || s < lane.wake || s > lane.end.max(lane.start) + 150. {
                continue;
            }
            let direction = (lane.end - lane.start).signum();
            let steps = (dt / 0.08).ceil() as u32;
            let tick = dt / steps as f32;
            for _ in 0..steps {
                // Vor dem Ende des geprüften Abschnitts ebenfalls anhalten.
                // So verschwinden auch langsamere Autos nicht vor dem Bus.
                let mut leader = direction * lane.end + 2. * plans.half_size.y + 1.;
                for (v, state) in lane.vehicles.iter().zip(states.iter_mut()) {
                    let blocked = |speed, clearance| {
                        let next = State {
                            s: state.s + direction * speed * tick,
                            speed,
                        };
                        leader - direction * next.s < 2. * plans.half_size.y + clearance
                            || Car::at(route, lane, v, &next, shift)
                                .edges(clearance)
                                .into_iter()
                                .any(|e| bus.hits(e))
                    };
                    let mut speed = (state.speed + 2.5 * tick).min(v.speed);
                    // Bremsweg bei 4,5 m/s² plus ein Meter Abstand zum Hindernis.
                    if blocked(speed, 1.15 + speed * speed / 9.) {
                        speed = (state.speed - 4.5 * tick).max(0.);
                        if speed > 0. && blocked(speed, 1.) {
                            speed = 0.;
                        }
                    }
                    state.speed = speed;
                    state.s += direction * speed * tick;
                    leader = direction * state.s;
                }
            }
        }
    }

    pub(super) fn cars(&self, route: &Route) -> impl Iterator<Item = Car> {
        let shift = shift(route);
        let plans = plans().expect("Fahrspuren");
        let end = shift + route.at.last().unwrap();
        let range = plans.range(route);
        let moving = plans.lanes[range.clone()]
            .iter()
            .zip(&self.lanes[range])
            .filter(move |(lane, _)| lane.start >= shift && lane.start <= end)
            .flat_map(move |(lane, states)| {
                lane.vehicles
                    .iter()
                    .zip(states)
                    .map(move |(v, state)| Car::at(route, lane, v, state, shift))
            });
        let parked = plans.districts[&route.service].parked.iter().map(|p| Car {
            center: p.position,
            forward: p.forward,
            variant: p.variant,
            travel: None,
        });
        moving.chain(parked)
    }

    pub fn obstacles(&self, route: &Route) -> Vec<[Vec2; 2]> {
        let position = self.position.unwrap_or(route.stops[0]);
        self.cars(route)
            .filter(|car| car.center.distance_squared(position) < 110. * 110.)
            .flat_map(|car| car.edges(0.))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Frustum, MeshView};
    use glam::{Mat4, Vec3};

    #[test]
    fn oncoming_cars_move_toward_the_bus_in_oberdorfstrasse() {
        let route = Route::aspern().unwrap();
        let mut traffic = Traffic::default();
        let position = |traffic: &Traffic| {
            let car = traffic.cars(&route).find(|c| c.travel.is_some()).unwrap();
            route.project(car.center).0
        };
        let before = position(&traffic);
        let bus = Bus::new(route.frame(667.).0, 0.);
        traffic.step(&route, &bus, 1.);
        assert!(position(&traffic) < before - 4.);
    }

    #[test]
    fn parking_obstacles_follow_the_bus_in_essling() {
        let route = Route::aspern().unwrap();
        let mut traffic = Traffic::default();
        let car = traffic
            .cars(&route)
            .find(|c| c.travel.is_none() && route.project(c.center).0 > 5200.)
            .unwrap();
        let edges = car.edges(0.);
        assert!(!traffic.obstacles(&route).contains(&edges[0]));
        let bus = Bus::new(route.frame(route.project(car.center).0).0, 0.);
        traffic.step(&route, &bus, 1. / 60.);
        let obstacles = traffic.obstacles(&route);
        assert!(edges.iter().all(|e| obstacles.contains(e)));
    }

    #[test]
    fn camera_skips_hidden_cars_and_selects_detail_from_the_eye() {
        let car = Car {
            center: Vec2::new(0., -10.),
            forward: Vec2::NEG_Y,
            variant: 1,
            travel: None,
        };
        let mut mesh = Mesh::default();
        car.draw(&mut mesh, car.center);
        let full = std::mem::take(&mut mesh.vertices);
        let camera = |z| {
            let eye = Vec3::new(0., 1., z);
            let vp = glam::camera::rh::proj::directx::perspective(1., 1.6, 0.12, 400.)
                * Mat4::from_translation(-eye);
            Some(MeshView {
                eye,
                frustum: Frustum::new(vp),
                lod_scale: 2.5,
            })
        };
        mesh.view = camera(-25.);
        car.draw(&mut mesh, car.center);
        assert!(mesh.vertices.is_empty());
        mesh.view = camera(0.);
        car.draw(&mut mesh, car.center);
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&mesh.vertices),
            bytemuck::cast_slice::<_, u8>(&full)
        );
        mesh.vertices.clear();
        mesh.view = camera(25.);
        car.draw(&mut mesh, car.center);
        assert!(!mesh.vertices.is_empty() && mesh.vertices.len() < full.len());
    }

    #[test]
    fn a_rotated_car_at_the_screen_edge_keeps_every_visible_vertex() {
        let vp = glam::camera::rh::proj::directx::perspective(1., 1.6, 0.12, 400.);
        let car = Car {
            center: Vec2::new(9., -10.),
            forward: Vec2::new(0.8, 0.6),
            variant: 1,
            travel: Some(3.),
        };
        let mut mesh = Mesh::default();
        car.draw(&mut mesh, Vec2::ZERO);
        let full = std::mem::take(&mut mesh.vertices);
        mesh.view = Some(MeshView {
            eye: Vec3::ZERO,
            frustum: Frustum::new(vp),
            lod_scale: 2.5,
        });
        car.draw(&mut mesh, Vec2::ZERO);
        let inside = |v: &&crate::mesh::Vertex| {
            let p = vp.project_point3(Vec3::from(v.position));
            p.x.abs() <= 1. && p.y.abs() <= 1. && (0.0..=1.).contains(&p.z)
        };
        let expected = full.iter().filter(inside).count();
        assert!(expected > 0 && expected < full.len());
        assert_eq!(mesh.vertices.iter().filter(inside).count(), expected);
    }

    #[test]
    fn distant_cars_keep_position_and_outline_with_fewer_triangles() {
        let car = Car {
            center: Vec2::new(1.2, 2.4),
            forward: Vec2::NEG_Y,
            variant: 1,
            travel: Some(2.),
        };
        let dimensions = |distance: f32| {
            let mut mesh = Mesh::default();
            car.draw(&mut mesh, Vec2::X * distance);
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for v in &mesh.vertices {
                let p = Vec3::from(v.position);
                min = min.min(p);
                max = max.max(p);
            }
            (mesh.vertices.len(), min, max)
        };
        let (near, a, b) = dimensions(8.);
        let (far, x, y) = dimensions(85.);
        assert!(near > far * 3, "Fahrzeuge in der Ferne sind zu detailliert");
        assert!(a.distance(x) < 0.15 && b.distance(y) < 0.15);
    }
    #[test]
    fn extra_car_parts_only_appear_in_close_views() {
        for variant in [0, 1, 2, 5] {
            let car = Car {
                center: Vec2::ZERO,
                forward: Vec2::NEG_Y,
                variant,
                travel: Some(1.),
            };
            let count = |eye| {
                let mut m = Mesh {
                    detail_eye: eye,
                    ..Default::default()
                };
                car.draw(&mut m, Vec2::ZERO);
                m.vertices.len()
            };
            assert!(count(Some(Vec3::ZERO)) > count(None));
            assert_eq!(count(Some(Vec3::Z * 38.)), count(None));
        }
    }
}
