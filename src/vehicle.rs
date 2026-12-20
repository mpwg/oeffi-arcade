// SPDX-License-Identifier: AGPL-3.0-or-later
//! Animiert die Baugruppe im Koordinatensystem der Fahrphysik.
//! Modellwechsel erfolgen über das Paket, auch für den Fahrerplatz.
use std::sync::OnceLock;

use anyhow::{Context, Result};
use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;

use crate::{
    assets,
    drive::{self, Bus},
    mesh::{Mesh, xyz},
    model::Model,
};

#[cfg(test)]
mod tests;
mod validation;

const MANIFEST: &str = "bus/modell.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rig {
    suspension: Option<Springs>,
    eye: Vec3,
    dimensions: Dimensions,
    parts: Vec<Part>,
    bellows: Option<Model>,
    speed_display: Display,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dimensions {
    front_overhang: f32,
    wheelbase: f32,
    hitch: f32,
    drawbar: f32,
    trailer_length: f32,
    half_width: f32,
    bellows_half: f32,
    doors: Vec<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Display {
    center: Vec3,
    step: Vec3,
    digits: [Model; 10],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    line: Option<String>,
    mesh: Model,
    fine: Option<Model>,
    #[serde(default)]
    unsprung: bool,
    mount: Mount,
    view: View,
    #[serde(default)]
    offset: Vec3,
    #[serde(default)]
    rotations: Vec<Rotation>,
    show_if: Option<Condition>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Mount {
    Front,
    Rear,
    MiddleAxle,
    RearAxle,
    Door(usize),
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum View {
    Outside,
    Cockpit,
    Both,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rotation {
    input: Input,
    axis: Vec3,
    ratio: f32,
    limit: Option<f32>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Input {
    Door,
    Steer,
    SteerAngle,
    Travel,
    Kph,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Condition {
    signal: Signal,
    active: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Signal {
    Brake,
    Reverse,
    DoorsOpen,
}

fn rig() -> Result<&'static Rig> {
    static DATA: OnceLock<Result<Rig, String>> = OnceLock::new();
    DATA.get_or_init(|| Rig::load().map_err(|error| format!("{error:#}")))
        .as_ref()
        .map_err(|message| anyhow::anyhow!("{message}"))
}

/// Lädt alle Teile beider Kameraansichten und prüft die Anschlüsse einmal vor der Fahrt.
pub fn validate() -> Result<()> {
    rig()?;
    solo().map(|_| ())
}

fn solo() -> Result<&'static Rig> {
    static DATA: OnceLock<Result<Rig, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        Rig::load_for("bus/solo.json", drive::BusType::Solo).map_err(|error| format!("{error:#}"))
    })
    .as_ref()
    .map_err(|message| anyhow::anyhow!("{message}"))
}
fn selected(bus: &Bus) -> &'static Rig {
    match bus.kind {
        drive::BusType::Articulated => rig(),
        drive::BusType::Solo => solo(),
    }
    .expect("geprüftes Fahrzeug")
}

fn frame(pos: Vec2, heading: f32) -> Mat4 {
    Mat4::from_translation(xyz(pos, 0.)) * Mat4::from_rotation_y(-heading)
}

pub fn eye(bus: &Bus) -> Vec3 {
    selected(bus).eye(bus)
}

pub fn draw(m: &mut Mesh, bus: &Bus, door: f32, cockpit: bool, brake: bool, travel: f32) {
    selected(bus).draw(m, bus, door, cockpit, brake, travel);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Springs {
    frequency: f32,
    damping: f32,
    pitch: f32,
    roll: f32,
    travel: f32,
    wavelength: f32,
    camera: f32,
}

/// Hub, Nicken und Wanken. Die Reifen und die Fahrphysik bleiben in der Kartenebene.
#[derive(Clone, Copy, Default)]
pub struct Suspension {
    pose: Vec3,
    velocity: Vec3,
    trailer: Vec3,
    trailer_velocity: Vec3,
}

impl Suspension {
    pub fn advance(&mut self, old_speed: f32, bus: &Bus, distance: f32, dt: f32) {
        let Some(s) = &selected(bus).suspension else {
            return;
        };
        if dt <= 0. {
            return;
        }
        let accel = ((bus.speed - old_speed) / dt).clamp(-6., 4.);
        let lateral = bus.speed.powi(2) * bus.steer_angle().tan() / drive::WHEELBASE;
        let omega = std::f32::consts::TAU * s.frequency;
        // Beide Wagen überfahren dieselben Unebenheiten zeitversetzt.
        let road = |x: f32| {
            let phase = x * std::f32::consts::TAU / s.wavelength;
            (phase.sin() + 0.42 * (phase * 2.37).sin()) * s.travel * (bus.speed.abs() * 0.5).min(1.)
        };
        let n = (dt * 120.).ceil().max(1.) as u32;
        let h = dt / n as f32;
        for i in 1..=n {
            let x = distance - bus.speed * (dt - h * i as f32);
            let (a, b, c) = (
                road(x),
                road(x - drive::WHEELBASE),
                road(x - drive::HITCH - drive::DRAWBAR),
            );
            let target = Vec3::new(
                (a + b) * 0.5,
                s.pitch * accel + (a - b) / drive::WHEELBASE,
                s.roll * lateral,
            );
            let step = |pose: &mut Vec3, velocity: &mut Vec3, goal: Vec3| {
                *velocity +=
                    ((goal - *pose) * omega * omega - 2. * s.damping * omega * *velocity) * h;
                *pose += *velocity * h;
            };
            step(&mut self.pose, &mut self.velocity, target);
            if bus.kind == drive::BusType::Solo {
                continue;
            }
            let rear = Vec3::new(
                c,
                (self.pose.x - self.pose.y * (drive::HITCH - drive::WHEELBASE * 0.5) - c)
                    / drive::DRAWBAR,
                self.pose.z,
            );
            step(&mut self.trailer, &mut self.trailer_velocity, rear);
        }
    }
    fn front(self, amount: f32) -> Mat4 {
        let pivot = Vec3::Z * (drive::WHEELBASE * 0.5);
        Mat4::from_translation(pivot + Vec3::Y * self.pose.x * amount)
            * Mat4::from_rotation_x(self.pose.y * amount)
            * Mat4::from_rotation_z(self.pose.z * amount)
            * Mat4::from_translation(-pivot)
    }
    fn frames(self, bus: &Bus) -> (Mat4, Mat4) {
        let front = frame(bus.pos, bus.heading) * self.front(1.);
        let joint = front.transform_point3(Vec3::Z * drive::HITCH);
        let rear = Mat4::from_translation(joint)
            * Mat4::from_rotation_y(-bus.rear_heading)
            * Mat4::from_rotation_x(self.trailer.y)
            * Mat4::from_rotation_z(self.trailer.z);
        (front, rear)
    }
    pub fn camera(self, bus: &Bus) -> Vec3 {
        let rig = selected(bus);
        let amount = rig.suspension.as_ref().map_or(0., |s| s.camera);
        (frame(bus.pos, bus.heading) * self.front(amount)).transform_point3(rig.eye)
    }
    pub fn render(self, m: &mut Mesh, bus: &Bus, state: Appearance) {
        selected(bus).render(m, bus, state, self);
    }
}
#[derive(Default)]
pub struct Appearance {
    pub line: &'static str,
    pub door: f32,
    pub cockpit: bool,
    pub brake: bool,
    pub travel: f32,
    pub fine: bool,
}

impl Rig {
    fn load() -> Result<Self> {
        Self::load_for(MANIFEST, drive::BusType::Articulated)
    }
    fn load_for(path: &str, kind: drive::BusType) -> Result<Self> {
        let model: Rig = assets::load_json(path)?;
        anyhow::ensure!(
            model.bellows.is_some() == (kind == drive::BusType::Articulated),
            "Falsche Gelenkausstattung in {path}"
        );
        model.validate().with_context(|| {
            format!(
                "Ungültiges Busmodell „{}“",
                assets::root().join(path).display()
            )
        })?;
        Ok(model)
    }

    fn eye(&self, bus: &Bus) -> Vec3 {
        frame(bus.pos, bus.heading).transform_point3(self.eye)
    }

    fn draw(&self, m: &mut Mesh, bus: &Bus, door: f32, cockpit: bool, brake: bool, travel: f32) {
        self.render(
            m,
            bus,
            Appearance {
                door,
                cockpit,
                brake,
                travel,
                fine: false,
                line: "13A",
            },
            Suspension::default(),
        );
    }
    fn render(&self, m: &mut Mesh, bus: &Bus, state: Appearance, suspension: Suspension) {
        let Appearance {
            door,
            cockpit,
            brake,
            travel,
            fine,
            line,
        } = state;
        let (front, rear) = suspension.frames(bus);
        let door = door.clamp(0., 1.);
        let kph = bus.speed.abs() * 3.6;
        let steer_angle = bus.steer_angle();
        let view = if cockpit {
            View::Cockpit
        } else {
            View::Outside
        };
        for part in &self.parts {
            if part.line.as_deref().is_some_and(|l| l != line) {
                continue;
            }
            if part.view != View::Both && part.view != view {
                continue;
            }
            if let Some(condition) = &part.show_if {
                let active = match condition.signal {
                    Signal::Brake => brake,
                    Signal::Reverse => bus.speed < 0.,
                    Signal::DoorsOpen => door > 0.,
                };
                if active != condition.active {
                    continue;
                }
            }
            let (body, tail) = if part.unsprung {
                (
                    frame(bus.pos, bus.heading),
                    frame(bus.joint(), bus.rear_heading),
                )
            } else {
                (front, rear)
            };
            let mut transform =
                self.dimensions.mount(part.mount, body, tail) * Mat4::from_translation(part.offset);
            for rotation in &part.rotations {
                let value = match rotation.input {
                    Input::Door => door,
                    Input::Steer => bus.steer,
                    Input::SteerAngle => steer_angle,
                    Input::Travel => travel,
                    Input::Kph => kph,
                };
                let angle = value.min(rotation.limit.unwrap_or(f32::INFINITY)) * rotation.ratio;
                transform *= Mat4::from_axis_angle(rotation.axis, angle);
            }
            part.mesh.place(m, transform);
            if fine && let Some(detail) = &part.fine {
                detail.place(m, transform);
            }
        }
        if cockpit {
            self.speed_display.draw(m, front, kph);
        } else {
            self.draw_bellows(m, front, rear);
        }
    }
}

impl Dimensions {
    fn mount(&self, mount: Mount, front: Mat4, rear: Mat4) -> Mat4 {
        match mount {
            Mount::Front => front,
            Mount::Rear => rear,
            Mount::MiddleAxle => front * Mat4::from_translation(Vec3::Z * self.wheelbase),
            Mount::RearAxle => rear * Mat4::from_translation(Vec3::Z * self.drawbar),
            Mount::Door(i) => {
                let body = if i < 2 || self.trailer_length == 0. {
                    front
                } else {
                    rear
                };
                body * Mat4::from_translation(Vec3::new(self.half_width, 0., -self.doors[i]))
            }
        }
    }
}

impl Rig {
    // Die Z-Koordinate gewichtet die beiden Anschlussebenen. Auch in engen
    // Kurven bleiben die Enden am jeweiligen Wagen und UVs an ihren Punkten.
    fn draw_bellows(&self, m: &mut Mesh, front: Mat4, rear: Mat4) {
        let d = &self.dimensions;
        // Der Mittelrahmen folgt der Winkelhalbierenden und behält seine Breite.
        let joint = front.transform_point3(Vec3::Z * d.hitch);
        let middle = Mat4::from_rotation_translation(
            glam::Quat::from_mat4(&front).slerp(glam::Quat::from_mat4(&rear), 0.5),
            joint,
        );
        let Some(bellows) = &self.bellows else {
            return;
        };
        for face in bellows.vertices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|v| {
                let [x, y, t] = v.position;
                let start = front.transform_point3(Vec3::new(x, y, d.hitch - d.bellows_half));
                let end = rear.transform_point3(Vec3::new(x, y, d.bellows_half));
                let mid = middle.transform_point3(Vec3::new(x, y, 0.));
                if t < 0.5 {
                    start.lerp(mid, 2. * t)
                } else {
                    mid.lerp(end, 2. * t - 1.)
                }
            });
            let normal = (b - a).cross(c - a).normalize_or_zero().to_array();
            m.vertices.extend(
                face.iter()
                    .zip([a, b, c])
                    .map(|(v, p)| crate::mesh::Vertex {
                        position: p.to_array(),
                        normal,
                        ..*v
                    }),
            );
        }
    }
}

impl Display {
    fn draw(&self, m: &mut Mesh, front: Mat4, kph: f32) {
        let text = (kph.round_ties_even() as u32).to_string();
        let mut position = self.center - self.step * ((text.len() - 1) as f32 * 0.5);
        for digit in text.bytes() {
            self.digits[usize::from(digit - b'0')]
                .place(m, front * Mat4::from_translation(position));
            position += self.step;
        }
    }
}
