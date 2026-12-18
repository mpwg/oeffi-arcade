// SPDX-License-Identifier: AGPL-3.0-or-later
//! Hierarchische Modellteile mit datengesteuerten Gelenkbewegungen.
use crate::{
    mesh::{Mesh, MeshView},
    model::Model,
};
use glam::{Mat3, Mat4, Vec3};
use serde::Deserialize;

#[derive(Clone, Copy, Default)]
pub(super) struct Motion {
    pub clock: f32,
    pub range: f32,
    pub distance: Option<f32>,
    pub flight: f32,
    pub leash: bool,
    pub carry: Carry,
    pub gesture: Gesture,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Carry {
    #[default]
    None,
    Bag,
    Case,
    Book,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Gesture {
    pub greet: f32,
    pub phone: f32,
    pub glance: f32,
    pub lean: f32,
    pub talk: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Source {
    Clock,
    Stride,
    Flight,
    Ground,
    Roll,
    Greet,
    Phone,
    Glance,
    Lean,
    Talk,
    Read,
}

#[derive(Deserialize)]
struct Animation {
    source: Source,
    pivot: Vec3,
    axis: Vec3,
    angle: f32,
    rate: f32,
    #[serde(default)]
    shift: Vec3,
    #[serde(default)]
    phase: f32,
    #[serde(default)]
    positive: bool,
    #[serde(default)]
    leash: bool,
}

impl Animation {
    fn matrix(&self, motion: Motion) -> Mat4 {
        let oscillate = |value: f32| (self.phase + self.rate * value).sin();
        let weight = |value: f32| {
            if value == 0. || self.rate == 0. {
                value
            } else {
                value * oscillate(motion.clock)
            }
        };
        let wave = match self.source {
            Source::Clock => oscillate(motion.clock),
            Source::Ground => oscillate(motion.clock) * (1. - motion.flight),
            Source::Flight => oscillate(motion.clock) * motion.flight,
            Source::Roll => motion.distance.unwrap_or_default() * self.rate,
            Source::Stride if self.leash && (motion.leash || motion.carry != Carry::None) => 0.,
            Source::Stride => motion.distance.map_or(0., oscillate),
            Source::Greet => weight(motion.gesture.greet),
            Source::Phone => weight(motion.gesture.phone),
            Source::Glance => weight(motion.gesture.glance),
            Source::Lean => weight(motion.gesture.lean),
            Source::Talk => weight(motion.gesture.talk),
            Source::Read => weight(f32::from(motion.carry == Carry::Book)),
        };
        let wave = if self.positive { wave.max(0.) } else { wave };
        if wave == 0. {
            return Mat4::IDENTITY;
        }
        Mat4::from_translation(self.pivot + self.shift * wave)
            * Mat4::from_axis_angle(self.axis, self.angle * wave)
            * Mat4::from_translation(-self.pivot)
    }
}

/// Die Grenzen einmal beim Laden aus dem jeweiligen Modell bestimmen.
#[derive(Deserialize)]
#[serde(from = "Model")]
struct Geometry {
    model: Model,
    center: Vec3,
    radius: Vec3,
}

impl From<Model> for Geometry {
    fn from(model: Model) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for vertex in &model.vertices {
            let p = Vec3::from(vertex.position);
            min = min.min(p);
            max = max.max(p);
        }
        Self {
            model,
            center: (min + max) * 0.5,
            radius: (max - min) * 0.5,
        }
    }
}

impl Geometry {
    fn visible(&self, view: &MeshView, transform: Mat4) -> bool {
        // Nach Drehung und Skalierung jede Achse mit ihrem Betrag einrechnen.
        // Zwei Zentimeter Reserve für Rundung bei großen Weltkoordinaten.
        let center = transform.transform_point3(self.center);
        let radius = Mat3::from_mat4(transform).abs() * self.radius + Vec3::splat(0.02);
        view.frustum.intersects(center, radius)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Detail {
    at: f32,
    mesh: Geometry,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    mesh: Option<Geometry>,
    fine: Option<Detail>,
    until: Option<f32>,
    finish: Option<(u32, u8)>,
    distant: Option<Detail>,
    #[serde(default)]
    driving: bool,
    animation: Option<Animation>,
    #[serde(default)]
    gestures: Vec<Animation>,
    carry: Option<Carry>,
    #[serde(default)]
    phone: bool,
    #[serde(default)]
    variants: Vec<usize>,
    #[serde(default)]
    children: Vec<Part>,
}

#[derive(Deserialize)]
struct Style {
    scale: Option<Vec3>,
    tints: Vec<[u32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Distant {
    at: f32,
    parts: Vec<Part>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rig {
    distant: Option<Distant>,
    parts: Vec<Part>,
    #[serde(default)]
    styles: Vec<Style>,
}

impl Part {
    fn draw(
        &self,
        mesh: &mut Mesh,
        transform: Mat4,
        id: usize,
        motion: Motion,
        tints: &[[u32; 2]],
    ) {
        if self.until.is_some_and(|end| motion.range > end)
            || self.driving && motion.distance.is_none()
            || self.carry.is_some_and(|carry| motion.carry != carry)
            || self.phone && motion.gesture.phone <= 0.05
        {
            return;
        }
        if !self.variants.is_empty() && !self.variants.contains(&id) {
            return;
        }
        let mut transform = match &self.animation {
            Some(anim) => transform * anim.matrix(motion),
            None => transform,
        };
        for gesture in &self.gestures {
            transform *= gesture.matrix(motion);
        }
        let visible = match &self.distant {
            Some(part) if motion.range > part.at => Some(&part.mesh),
            _ => self.mesh.as_ref(),
        };
        // Bewegliche Kinder haben eigene Grenzen und können ins Bild ragen.
        if let Some(geometry) = visible
            && mesh
                .view
                .as_ref()
                .is_none_or(|v| geometry.visible(v, transform))
        {
            let finish = self.finish.filter(|_| mesh.detail_eye.is_some());
            geometry.model.place_tinted(mesh, transform, |color| {
                let rgb = tints
                    .iter()
                    .find(|pair| pair[0] == color)
                    .map_or(color, |pair| pair[1]);
                if let Some((part, material)) = finish
                    && part == color
                {
                    (rgb & 0xffffff) | (u32::from(material) << 24)
                } else {
                    rgb
                }
            });
        }
        if let Some(extra) = &self.fine
            && let Some(eye) = mesh.detail_eye
            && eye.distance_squared(transform.w_axis.truncate()) < extra.at * extra.at
        {
            extra.mesh.model.place_tinted(mesh, transform, |color| {
                tints
                    .iter()
                    .find(|pair| pair[0] == color)
                    .map_or(color, |pair| pair[1])
            });
        }
        for child in &self.children {
            child.draw(mesh, transform, id, motion, tints);
        }
    }
}

impl Rig {
    pub(super) fn styles(&self) -> usize {
        self.styles.len()
    }

    pub(super) fn draw(&self, mesh: &mut Mesh, transform: Mat4, id: usize, mut motion: Motion) {
        if let Some(view) = &mesh.view {
            motion.range = view.eye.distance(transform.w_axis.truncate()) * view.lod_scale;
        }
        let id = id % self.styles.len().max(1);
        let style = self.styles.get(id);
        let tints = style.map_or(&[][..], |s| s.tints.as_slice());
        let transform = match style.and_then(|s| s.scale) {
            Some(scale) => transform * Mat4::from_scale(scale),
            None => transform,
        };
        let parts = match &self.distant {
            Some(lod) if motion.range > lod.at => &lod.parts,
            _ => &self.parts,
        };
        for part in parts {
            part.draw(mesh, transform, id, motion, tints);
        }
    }
}
