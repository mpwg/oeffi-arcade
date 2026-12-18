// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::{Mat4, Vec3};
use oeffi_arcade::mesh::Mesh;
use std::{collections::BTreeMap, ops::Range};
pub(super) struct Block {
    pub range: Range<u32>,
    center: Vec3,
    radius: Vec3,
}
impl Block {
    pub fn visible(&self, vp: Mat4) -> bool {
        let w = vp.row(3);
        let x = vp.row(0);
        let y = vp.row(1);
        let z = vp.row(2);
        // Vulkan verwendet für die Tiefe das Intervall [0, w].
        [w + x, w - x, w + y, w - y, z, w - z]
            .into_iter()
            .all(|plane| {
                plane.dot(self.center.extend(1.)) + plane.truncate().abs().dot(self.radius) >= 0.
            })
    }
}

/// Ganze Dreiecke zuordnen und ihre tatsächliche Ausdehnung behalten.
/// Dadurch bleiben lange Bordsteine auch am Bildrand sichtbar.
pub(super) fn partition(mesh: &Mesh) -> (Vec<u32>, Vec<Block>) {
    // Engere Grenzen auf Android sparen auch in schmalen Straßenzügen
    // verdeckte Seitenstraßen außerhalb des Sichtkegels ein.
    partition_grid(
        mesh,
        if cfg!(target_os = "android") {
            16.
        } else {
            32.
        },
    )
}

fn partition_grid(mesh: &Mesh, width: f32) -> (Vec<u32>, Vec<Block>) {
    let mut groups = BTreeMap::new();
    for (i, face) in mesh.vertices.as_chunks::<3>().0.iter().enumerate() {
        let p = face.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() / (3. * width);
        groups
            .entry((p.x.floor() as i32, p.z.floor() as i32))
            .or_insert_with(Vec::new)
            .push(i);
    }
    let mut indices = Vec::with_capacity(mesh.vertices.len());
    let mut blocks = Vec::with_capacity(groups.len());
    for faces in groups.into_values() {
        let start = indices.len() as u32;
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for i in faces {
            for (offset, vertex) in mesh.vertices.as_chunks::<3>().0[i].iter().enumerate() {
                let p = Vec3::from(vertex.position);
                min = min.min(p);
                max = max.max(p);
                indices.push((i * 3 + offset) as u32);
            }
        }
        blocks.push(Block {
            range: start..indices.len() as u32,
            center: (max + min) * 0.5,
            radius: (max - min) * 0.5,
        });
    }
    (indices, blocks)
}

/// Ein einzelner sichtbarer Stadtblock kann mehrere Puffer überlappen.
pub(super) fn pages(mut span: Range<u32>, size: u32) -> impl Iterator<Item = (usize, Range<u32>)> {
    std::iter::from_fn(move || {
        if span.is_empty() {
            return None;
        }
        let page = span.start / size;
        let start = span.start % size;
        let count = (span.end - span.start).min(size - start);
        span.start += count;
        Some((page as usize, start..start + count))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_block_can_cross_several_buffers_without_gaps_or_repetitions() {
        assert_eq!(
            pages(9..30, 12).collect::<Vec<_>>(),
            [(0, 9..12), (1, 0..12), (2, 0..6)]
        );
        assert_eq!(pages(12..24, 12).collect::<Vec<_>>(), [(1, 0..12)]);
        assert_eq!(pages(12..12, 12).count(), 0);
    }

    #[test]
    fn smaller_blocks_skip_offscreen_geometry_without_losing_crossing_faces() {
        let mut mesh = Mesh::default();
        for x in [2., 23., 28.] {
            let left = if x == 28. { -12. } else { x - 1. };
            mesh.tri(
                Vec3::new(left, 0., -10.),
                Vec3::new(x, 0., -10.),
                Vec3::new(x, 1., -10.),
                0,
            );
        }
        let vp = glam::camera::rh::proj::directx::perspective(1., 1., 0.1, 150.);
        let count = |width| {
            let (_, blocks) = partition_grid(&mesh, width);
            blocks
                .iter()
                .filter(|b| b.visible(vp))
                .map(|b| b.range.len())
                .sum::<usize>()
        };
        assert_eq!(count(32.), 9);
        assert_eq!(count(16.), 6);
    }

    #[test]
    fn visibility_keeps_crossing_triangles_but_skips_blocks_behind_the_camera() {
        let mut mesh = Mesh::default();
        for z in [40., -5., -185.] {
            mesh.tri(
                Vec3::new(-8., 0., z),
                Vec3::new(8., 0., z),
                Vec3::new(0., 8., z),
                0,
            );
        }
        let (_, blocks) = partition(&mesh);
        let vp = glam::camera::rh::proj::directx::perspective(1.0, 1., 0.1, 150.);
        let visible: Vec<_> = blocks.iter().filter(|b| b.visible(vp)).collect();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].range.len(), 3);
    }
}
