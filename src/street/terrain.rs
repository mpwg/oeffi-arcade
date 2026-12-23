// SPDX-License-Identifier: AGPL-3.0-or-later
//! Teilt Fahrbahndreiecke an den Grenzen der Beläge ohne Überdeckung.
use super::{pose, scale, scene};
use crate::{
    mesh::{Mesh, xyz},
    route::Route,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec2};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Fittings {
    common: Locations,
    extra: Locations,
}

#[derive(Deserialize)]
struct Locations {
    drains: Vec<(Vec2, f32)>,
    manholes: Vec<(Vec2, f32)>,
}

impl Locations {
    fn place(&self, mesh: &mut Mesh) {
        let models = &scene().models;
        for (points, part) in [
            (&self.drains, &models.drain),
            (&self.manholes, &models.manhole),
        ] {
            for &(p, angle) in points {
                part.place(mesh, pose(p, Vec2::from_angle(angle)));
            }
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Surface {
    color: u32,
    outline: Vec<Vec2>,
}

impl Surface {
    fn edges(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.outline
            .iter()
            .copied()
            .zip(self.outline.iter().copied().cycle().skip(1))
    }

    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            self.outline.len() >= 3
                && self
                    .edges()
                    .all(|(a, b)| a != b
                        && self.outline.iter().all(|&p| (b - a).perp_dot(p - a) >= 0.)),
            "Umrisse der Straßenbeläge in strasse/szene.json müssen konvex und positiv orientiert sein"
        );
        Ok(())
    }
}

fn fill(mesh: &mut Mesh, polygon: &[Vec2], color: u32) {
    let Some((a, rest)) = polygon.split_first() else {
        return;
    };
    for edge in rest.windows(2) {
        mesh.tri(xyz(*a, 0.), xyz(edge[0], 0.), xyz(edge[1], 0.), color);
    }
}

fn paint(mesh: &mut Mesh, polygon: &[Vec2], patches: &[Surface], base: u32) {
    let Some((surface, rest)) = patches.split_first() else {
        return fill(mesh, polygon, base);
    };
    if surface
        .edges()
        .any(|(a, b)| polygon.iter().all(|&p| (b - a).perp_dot(p - a) <= 0.))
    {
        return paint(mesh, polygon, rest, base);
    }
    let mut inside = polygon.to_vec();
    for (a, b) in surface.edges() {
        let side = |p| (b - a).perp_dot(p - a);
        if inside.len() < 3 {
            return;
        }
        if inside.iter().all(|&p| side(p) >= 0.) {
            continue;
        }
        // Nur den äußeren Teil für den nächsten Belag weiterreichen.
        let mut outside = Vec::new();
        let mut clipped = Vec::new();
        let mut prev = *inside.last().unwrap();
        for p in inside {
            let from = side(prev);
            let to = side(p);
            if from * to < 0. {
                let q = prev.lerp(p, from / (from - to));
                clipped.push(q);
                outside.push(q);
            }
            if to >= 0. {
                clipped.push(p);
            }
            if to <= 0. {
                outside.push(p);
            }
            prev = p;
        }
        if outside.len() >= 3 {
            paint(mesh, &outside, rest, base);
        }
        inside = clipped;
    }
    fill(mesh, &inside, surface.color);
}

pub fn terrain(mesh: &mut Mesh, route: &Route) {
    let scene = scene();
    let models = &scene.models;
    let district = scene.districts.get(&route.service);
    let ground = if district.is_some() {
        Mat4::from_translation(glam::vec3(9900., 0., -1600.)) * scale(2., 1., 1.)
    } else {
        Mat4::IDENTITY
    };
    models.paving.place(mesh, ground);
    #[cfg(target_os = "macos")]
    let road_start = mesh.vertices.len();
    if let Some(area) = district {
        for (key, triangles) in &area.greenery.surfaces {
            let (color, level) = models.belts[key];
            for &tri in triangles {
                let [a, b, c] = tri.map(|p| xyz(p, level));
                mesh.tri(a, b, c, color);
            }
        }
    } else {
        for tri in &route.road {
            paint(mesh, tri, &models.surfaces, models.asphalt);
        }
    }
    #[cfg(target_os = "macos")]
    for v in &mut mesh.vertices[road_start..] {
        let (s, lateral) = route.project(Vec2::new(v.position[0], v.position[2]));
        v.uv = [s, lateral];
    }
    let kerbs = district.and_then(|area| area.greenery.kerbs.as_ref());
    for (index, &[a, b]) in route.curbs.iter().enumerate() {
        if kerbs.is_some_and(|edges| edges.binary_search(&index).is_err()) {
            continue;
        }
        let segment = b - a;
        if let Some(axis) = segment.try_normalize() {
            models.curb.place(
                mesh,
                pose((a + b) * 0.5, axis) * scale(segment.length(), 1., 1.),
            );
        }
    }
    if district.is_some() {
        return;
    }
    scene.fittings.common.place(mesh);
    if route.is_full() {
        scene.fittings.extra.place(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_boundaries_preserve_the_surveyed_road_area() {
        for route in [Route::vienna(), Route::full()] {
            let mut mesh = Mesh::default();
            terrain(&mut mesh, &route);
            let area = |[a, b, c]: [Vec2; 3]| (b - a).perp_dot(c - a).abs() as f64 * 0.5;
            let source = route.road.iter().copied().map(area).sum::<f64>();
            let result = mesh
                .vertices
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|tri| matches!(tri[0].color >> 24, 2 | 16))
                .map(|tri| area(tri.map(|v| Vec2::new(v.position[0], v.position[2]))))
                .sum::<f64>();
            assert!(
                (source - result).abs() < 0.05,
                "Straßenfläche {result} statt {source}"
            );
        }
    }
}
