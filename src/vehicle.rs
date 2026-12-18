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
    eye: Vec3,
    dimensions: Dimensions,
    parts: Vec<Part>,
    bellows: Model,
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
    doors: [f32; drive::DOORS.len()],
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
    mesh: Model,
    fine: Option<Model>,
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
    rig().map(|_| ())
}

fn frame(pos: Vec2, heading: f32) -> Mat4 {
    Mat4::from_translation(xyz(pos, 0.)) * Mat4::from_rotation_y(-heading)
}

pub fn eye(bus: &Bus) -> Vec3 {
    rig().expect("Busmodell vor der Fahrt prüfen").eye(bus)
}

pub fn draw(m: &mut Mesh, bus: &Bus, door: f32, cockpit: bool, brake: bool, travel: f32) {
    rig()
        .expect("Busmodell vor der Fahrt prüfen")
        .draw(m, bus, door, cockpit, brake, travel);
}

pub fn draw_fine(m: &mut Mesh, bus: &Bus, cockpit: bool) {
    let rig = rig().expect("Busmodell vor der Fahrt prüfen");
    let front = frame(bus.pos, bus.heading);
    let rear = frame(bus.joint(), bus.rear_heading);
    for part in &rig.parts {
        if let Some(model) = &part.fine
            && (part.view == View::Both || (part.view == View::Cockpit) == cockpit)
        {
            model.place(
                m,
                rig.dimensions.mount(part.mount, front, rear) * Mat4::from_translation(part.offset),
            );
        }
    }
}

impl Rig {
    fn load() -> Result<Self> {
        let model: Rig = assets::load_json(MANIFEST)?;
        model.validate().with_context(|| {
            format!(
                "Ungültiges Busmodell „{}“",
                assets::root().join(MANIFEST).display()
            )
        })?;
        Ok(model)
    }

    fn eye(&self, bus: &Bus) -> Vec3 {
        frame(bus.pos, bus.heading).transform_point3(self.eye)
    }

    fn draw(&self, m: &mut Mesh, bus: &Bus, door: f32, cockpit: bool, brake: bool, travel: f32) {
        let front = frame(bus.pos, bus.heading);
        let rear = frame(bus.joint(), bus.rear_heading);
        let door = door.clamp(0., 1.);
        let kph = bus.speed.abs() * 3.6;
        let steer_angle = bus.steer_angle();
        let view = if cockpit {
            View::Cockpit
        } else {
            View::Outside
        };
        for part in &self.parts {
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
            let mut transform = self.dimensions.mount(part.mount, front, rear)
                * Mat4::from_translation(part.offset);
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
                let body = if i < 2 { front } else { rear };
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
        for face in self.bellows.vertices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|v| {
                let [x, y, t] = v.position;
                let start = front.transform_point3(Vec3::new(x, y, d.hitch - d.bellows_half));
                let end = rear.transform_point3(Vec3::new(x, y, d.bellows_half));
                start.lerp(end, t)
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
