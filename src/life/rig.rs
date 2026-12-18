// SPDX-License-Identifier: AGPL-3.0-or-later
//! Hierarchische Modellteile mit datengesteuerten Gelenkbewegungen.
use crate::{mesh::Mesh, model::Model};
use glam::{Mat4, Vec3};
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Detail {
    at: f32,
    mesh: Model,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    mesh: Option<Model>,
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
        if self.driving && motion.distance.is_none()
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
        if let Some(model) = visible {
            model.place_tinted(mesh, transform, |color| {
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

    pub(super) fn draw(&self, mesh: &mut Mesh, transform: Mat4, id: usize, motion: Motion) {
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
