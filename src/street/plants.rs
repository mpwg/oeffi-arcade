// SPDX-License-Identifier: AGPL-3.0-or-later
//! Größen und Kronenversatz folgen dem Wiener Baumkataster.
use super::{Detail, Model, assets, pose, scale, scene};
use crate::{
    mesh::{Mesh, xyz},
    route::Route,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Plants {
    lawn: u32,
    lawn_level: f32,
    ground_cover: Vec<Model>,
    density: f32,
    max_per_patch: usize,
    cover_distance: f32,
    bed: Model,
    support: Model,
    bed_distance: f32,
    bed_radius: [f32; 2],
    support_height: f32,
    support_clearance: f32,
    base_ratio: f32,
    base: [f32; 2],
    fork: f32,
}

impl Plants {
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            !self.ground_cover.is_empty()
                && self.base[0] > 0.
                && self.base[0] <= self.base[1]
                && self.bed_radius[0] > 0.
                && self.bed_radius[0] <= self.bed_radius[1]
                && (0.0..1.0).contains(&self.fork),
            "Ungültige Pflanzenmaße oder fehlende Bodendecker in strasse/szene.json"
        );
        Ok(())
    }

    fn base_height(&self, height: f32) -> f32 {
        (height * self.base_ratio).clamp(self.base[0], self.base[1])
    }

    fn cover(&self, mesh: &mut Mesh, [a, b, c]: [Vec2; 3]) {
        let area = (b - a).perp_dot(c - a).abs() * 0.5;
        // Gleichmäßige Abdeckung über baryzentrische Koordinaten.
        for i in 0..((area * self.density) as usize).min(self.max_per_patch) {
            let seed = (a.x * 0.762 + a.y * 0.413).abs();
            let t = i as f32 + 0.5;
            let u = (t * 0.75488).fract().sqrt();
            let v = (t * 0.56984).fract();
            let p = a.lerp(b.lerp(c, v), u);
            let plant = &self.ground_cover[i % self.ground_cover.len()];
            let size = 0.68 + 0.69 * (t * 2.819).fract();
            plant.place(
                mesh,
                pose(p, Vec2::from_angle(t * 2.4 + seed)) * Mat4::from_scale(Vec3::splat(size)),
            );
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Greenery {
    grass: Vec<[Vec2; 3]>,
    #[serde(default)]
    pub(super) surfaces: std::collections::BTreeMap<String, Vec<[Vec2; 3]>>,
    pub(super) kerbs: Option<Vec<usize>>,
    pub(super) trees: Vec<Tree>,
}

#[derive(Deserialize)]
pub(super) struct Tree {
    pub(super) index: usize,
    height: f32,
    pub(super) radius: f32,
    pub(super) trunk: f32,
    pub(super) offset: Vec2,
}

impl Greenery {
    pub(super) fn load(path: &str, count: usize, plants: &Plants) -> Result<Self> {
        let data: Self = assets::load_json(path)?;
        for t in &data.trees {
            ensure!(
                t.index < count
                    && t.radius > 0.
                    && t.trunk > 0.
                    && t.height > plants.base_height(t.height),
                "Ungültiger Baum {} in {path}",
                t.index
            );
        }
        Ok(data)
    }

    pub(super) fn plant(&self, mesh: &mut Mesh, route: &Route, detail: Detail) {
        let plants = &scene().models.plants;
        for &[a, b, c] in &self.grass {
            let sub = |p| xyz(p, plants.lawn_level);
            mesh.tri(sub(a), sub(b), sub(c), plants.lawn);
            if detail != Detail::Light {
                let center = (a + b + c) / 3.;
                let (s, _) = route.project(center);
                if center.distance(route.frame(s).0) < plants.cover_distance {
                    plants.cover(mesh, [a, b, c]);
                }
            }
        }
        for tree in &self.trees {
            let root = route.trees[tree.index];
            if detail == Detail::Adaptive {
                mesh.with_lod(
                    |m| tree.grow(m, root, Detail::Full),
                    |m| tree.grow(m, root, Detail::Light),
                );
            } else {
                tree.grow(mesh, root, detail);
            }
            if detail != Detail::Light {
                let (s, _) = route.project(root);
                let (p, along) = route.frame(s);
                if root.distance(p) < plants.bed_distance {
                    tree.planting(mesh, root, along);
                }
            }
        }
    }
}

impl Tree {
    pub(super) fn grow(&self, mesh: &mut Mesh, root: Vec2, detail: Detail) {
        let plants = &scene().models.plants;
        let variants = detail.variants();
        let base = plants.base_height(self.height);
        let height = self.height - base;
        let seed = root.x * 1.53 + root.y * 0.91;
        let axis = Vec2::from_angle(seed);
        // Die Scherung verbindet den Stammfuß mit der verschobenen Krone.
        // Der vermessene Freiraum am Kronenrand bleibt unverändert.
        let mut trunk = pose(root, axis) * scale(self.trunk, 1., self.trunk);
        trunk.y_axis = xyz(self.offset, base + height * plants.fork).extend(0.);
        variants.trunk.place(mesh, trunk);
        let crown = &variants.crowns[(seed.abs() * 17.) as usize % variants.crowns.len()];
        let placement = Mat4::from_translation(Vec3::Y * base) * pose(root + self.offset, axis);
        crown.place(mesh, placement * scale(self.radius, height, self.radius));
    }

    fn planting(&self, mesh: &mut Mesh, root: Vec2, along: Vec2) {
        let plants = &scene().models.plants;
        let [min, max] = plants.bed_radius;
        let bed = (self.radius - self.offset.length()).clamp(min, max);
        if bed < self.trunk * 1.5 {
            return;
        }
        let placement = pose(root, along);
        plants.bed.place(mesh, placement * scale(bed, 1., bed));
        if self.height < plants.support_height && bed > plants.support_clearance {
            plants.support.place(mesh, placement);
        }
    }
}
