// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::{Mat4, Vec3};
#[cfg(any(test, target_os = "android"))]
use oeffi_arcade::mesh::Vertex;
use oeffi_arcade::mesh::{Frustum, Mesh};
use std::{collections::BTreeMap, ops::Range};

pub(super) struct Block {
    range: Range<u32>,
    far: Option<Range<u32>>,
    center: Vec3,
    radius: Vec3,
}

impl Block {
    fn select(&self, eye: Vec3, detail: f32) -> Range<u32> {
        if let Some(far) = &self.far {
            // Der nächstgelegene Punkt zählt auch bei sehr langen Fassaden.
            let delta = ((eye - self.center).abs() - self.radius).max(Vec3::ZERO);
            if delta.length_squared() > detail * detail {
                return far.clone();
            }
        }
        self.range.clone()
    }
}

pub(super) fn visible_ranges(
    blocks: &[Block],
    vp: Mat4,
    eye: Vec3,
    detail: f32,
) -> impl Iterator<Item = Range<u32>> {
    let frustum = Frustum::new(vp);
    let mut visible = blocks
        .iter()
        .filter(move |b| frustum.intersects(b.center, b.radius))
        .map(move |b| b.select(eye, detail))
        .peekable();

    // Nur lückenlos aufeinanderfolgende Bereiche bündeln.
    std::iter::from_fn(move || {
        let mut span = visible.next()?;
        while let Some(next) = visible.next_if(|b| b.start == span.end) {
            span.end = next.end;
        }
        Some(span)
    })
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
    let mut pairs = mesh.lod_pairs.iter().peekable();
    for (i, face) in mesh.vertices.as_chunks::<3>().0.iter().enumerate() {
        if let Some((near, far)) = pairs.peek()
            && near.start <= i * 3
        {
            if i * 3 + 3 == far.end {
                pairs.next();
            }
            continue;
        }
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
            far: None,
            center: (max + min) * 0.5,
            radius: (max - min) * 0.5,
        });
    }
    // Beide Stufen eines Objekts teilen eine Hülle. Ganze Modelle umschalten,
    // damit am Blockrand weder Teile fehlen noch beide Varianten übereinanderliegen.
    let mut objects: Vec<_> = mesh
        .lod_pairs
        .iter()
        .map(|(near, far)| {
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for v in &mesh.vertices[near.start..far.end] {
                let p = Vec3::from(v.position);
                min = min.min(p);
                max = max.max(p);
            }
            ((min + max) * 0.5, (max - min) * 0.5, near, far)
        })
        .collect();
    objects.sort_unstable_by_key(|(center, ..)| {
        (
            (center.x / width).floor() as i32,
            (center.z / width).floor() as i32,
        )
    });
    let mut append = |r: &Range<usize>| {
        let start = indices.len() as u32;
        indices.extend(r.start as u32..r.end as u32);
        start..indices.len() as u32
    };
    let first = blocks.len();
    // Nah- und Fernstufen getrennt packen, um benachbarte Aufrufe zu bündeln.
    for &(center, radius, near, _) in &objects {
        blocks.push(Block {
            center,
            radius,
            range: append(near),
            far: None,
        });
    }
    for (block, (_, _, _, far)) in blocks[first..].iter_mut().zip(objects) {
        block.far = Some(append(far));
    }
    (indices, blocks)
}

// 65 535 ist durch drei teilbar. Selbst ohne gemeinsame Eckpunkte bleibt
// der größte Index unter der Kennung 0xffff für einen leeren Cacheplatz.
#[cfg(any(test, target_os = "android"))]
pub(super) const INDEX_PAGE_SIZE: u32 = u16::MAX as u32;

/// Benachbarte Dreiecke teilen oft zwei Eckpunkte. Direkt im Seitenpuffer
/// verdichten, dabei auch Normalen, Material und UVs bitgenau vergleichen.
#[cfg(any(test, target_os = "android"))]
pub(super) fn index_page(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) {
    assert!(vertices.len() <= INDEX_PAGE_SIZE as usize);
    indices.clear();
    indices.reserve(vertices.len());
    let mut count = 0usize;
    // Die oberen zehn Hashbits wählen einen von 1024 Einträgen (2 KiB).
    // Eine Kollision verdrängt den alten Eintrag, nie die Geometrie.
    let mut cache = [u16::MAX; 1024];
    for i in 0..vertices.len() {
        let vertex = vertices[i];
        let bits: [u32; 9] = bytemuck::cast(vertex);
        let hash = bits
            .into_iter()
            .fold(0u32, |acc, part| acc.rotate_left(7) ^ part)
            .wrapping_mul(0x9e37_79b9);
        let slot = &mut cache[(hash >> 22) as usize];
        if *slot == u16::MAX
            || bytemuck::bytes_of(&vertices[usize::from(*slot)]) != bytemuck::bytes_of(&vertex)
        {
            *slot = count as u16;
            vertices[count] = vertex;
            count += 1;
        }
        indices.push(*slot);
    }
    vertices.truncate(count);
}

/// Ein zusammenhängender Bereich kann mehrere Puffer überlappen.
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
    fn lod_switches_whole_objects_and_preserves_surrounding_geometry() {
        let mut mesh = Mesh::default();
        let face = |mesh: &mut Mesh, color| mesh.tri(Vec3::ZERO, Vec3::X, Vec3::Y, color);
        face(&mut mesh, 0);
        mesh.with_lod(
            |m| {
                face(m, 1);
                face(m, 2);
            },
            |m| face(m, 3),
        );
        face(&mut mesh, 4);
        mesh.with_lod(|m| face(m, 5), |m| face(m, 6));
        let (indices, blocks) = partition_grid(&mesh, 16.);
        assert_eq!(indices.len(), mesh.vertices.len());
        let colors = |eye, radius| {
            let mut selected: Vec<_> = visible_ranges(&blocks, Mat4::IDENTITY, eye, radius)
                .flatten()
                .step_by(3)
                .map(|index| mesh.vertices[indices[index as usize] as usize].color)
                .collect();
            selected.sort_unstable();
            selected
        };
        let eye = Vec3::X * 101.;
        assert_eq!(colors(eye, 100.), [0, 1, 2, 4, 5]);
        assert_eq!(colors(eye, 99.), [0, 3, 4, 6]);
        assert_eq!(colors(Vec3::ZERO, 0.), [0, 1, 2, 4, 5]);
    }

    #[test]
    fn adjacent_draws_merge_across_pages_without_drawing_invisible_gaps() {
        let blocks: [Block; 6] = std::array::from_fn(|i| Block {
            center: Vec3::new(if i == 3 { 5. } else { 0. }, 0., 0.5),
            radius: Vec3::splat(0.1),
            far: None,
            range: (3 * i) as u32..(3 * i + 3) as u32,
        });
        let draws = visible_ranges(&blocks, Mat4::IDENTITY, Vec3::ZERO, 0.)
            .flat_map(|span| pages(span, 6))
            .collect::<Vec<_>>();
        assert_eq!(draws, [(0, 0..6), (1, 0..3), (2, 0..6)]);
    }

    #[test]
    fn indices_preserve_uv_normals_tints_and_vertex_bits() {
        let v = Vertex {
            position: [0.; 3],
            normal: [0., 1., 0.],
            color: 0,
            uv: [0.; 2],
        };
        let mut vertices = vec![
            v,
            Vertex {
                normal: [1., 0., 0.],
                ..v
            },
            Vertex { uv: [1., 0.], ..v },
            Vertex { color: 1, ..v },
            Vertex {
                position: [-0., 0., 0.],
                ..v
            },
            Vertex {
                position: [-0., 0., 0.],
                ..v
            },
        ];
        let mut indices = vec![42];
        index_page(&mut vertices, &mut indices);
        assert_eq!(indices, [0, 1, 2, 3, 4, 4]);
        assert_eq!(vertices.len(), 5);
    }

    #[test]
    fn a_full_page_of_distinct_vertices_fits_u16() {
        let mut vertices: Vec<_> = (0..INDEX_PAGE_SIZE)
            .map(|color| Vertex {
                position: [0.; 3],
                normal: [0., 1., 0.],
                color,
                uv: [0.; 2],
            })
            .collect();
        let mut indices = Vec::new();
        index_page(&mut vertices, &mut indices);
        assert_eq!(vertices.len(), INDEX_PAGE_SIZE as usize);
        assert!(indices.into_iter().map(u32::from).eq(0..INDEX_PAGE_SIZE));
    }

    #[test]
    #[ignore = "zählt die Zeichenaufrufe der Stadt auf der gesamten 13A-Referenzfahrt"]
    fn tablet_draw_calls_at_400_metres() {
        use crate::world::CityDetail;
        for detail in [
            CityDetail::Light,
            CityDetail::Full,
            CityDetail::Compact,
            CityDetail::Adaptive,
        ] {
            check_draw_calls(detail);
        }
    }

    fn check_draw_calls(detail: crate::world::CityDetail) {
        use crate::{Play, support::input_for};
        let mut play = Play::line(false, true);
        let mesh = crate::world::build(&play.route, detail);
        let (order, blocks) = partition_grid(&mesh, 16.);
        assert_eq!(order.len(), mesh.vertices.len());
        let dual = matches!(
            detail,
            crate::world::CityDetail::Adaptive | crate::world::CityDetail::Compact
        );
        assert_eq!(!mesh.lod_pairs.is_empty(), dual);
        assert_eq!(
            blocks.iter().filter(|b| b.far.is_some()).count(),
            mesh.lod_pairs.len()
        );
        let mut indices = Vec::new();
        let mut packed = 0;
        let mut stored = 0;
        let mut elapsed = std::time::Duration::ZERO;
        for page in order.chunks(INDEX_PAGE_SIZE as usize) {
            let mut vertices: Vec<_> = page.iter().map(|&i| mesh.vertices[i as usize]).collect();
            let start = std::time::Instant::now();
            index_page(&mut vertices, &mut indices);
            elapsed += start.elapsed();
            assert_eq!(indices.len(), page.len());
            for (&index, &source) in indices.iter().zip(page) {
                assert_eq!(
                    bytemuck::bytes_of(&vertices[usize::from(index)]),
                    bytemuck::bytes_of(&mesh.vertices[source as usize])
                );
            }
            stored += vertices.len();
            packed +=
                vertices.len() * size_of::<Vertex>() + (indices.len() * 2).next_multiple_of(4);
        }
        let original = order.len() * size_of::<Vertex>();
        assert!(packed < original);
        println!(
            "13A · Eckpunkte {} → {stored} · Puffer {original} → {packed} Byte · Indizierung {elapsed:?}",
            order.len()
        );
        let page_size = (32 * 1024 * 1024 / size_of::<[Vertex; 3]>()) as u32 * 3;
        let (mut samples, mut before, mut merged, mut indexed) = (0, 0, 0, 0);
        for tick in 0..75_000 {
            if play.game.finished {
                break;
            }
            play.step(input_for(&play.game, &play.route), 1. / 60.);
            if tick % 120 != 0 {
                continue;
            }
            let view = play.viewpoint();
            let (_, relative) = view.projection(1280. / 800., 400, true);
            let vp = relative * Mat4::from_translation(-view.eye);
            // Referenz: ursprüngliche Prüfung und ein Zeichenaufruf pro Block und Seite.
            let [x, y, z, w] = [0, 1, 2, 3].map(|i| vp.row(i));
            let old = blocks
                .iter()
                .filter(|b| {
                    [w + x, w - x, w + y, w - y, z, w - z]
                        .into_iter()
                        .all(|plane| {
                            plane.dot(b.center.extend(1.)) + plane.truncate().abs().dot(b.radius)
                                >= 0.
                        })
                })
                .flat_map(|b| pages(b.select(view.eye, 120.), page_size));
            let new = visible_ranges(&blocks, vp, view.eye, 120.).flat_map(|span| {
                merged += pages(span.clone(), page_size).count();
                pages(span, INDEX_PAGE_SIZE)
            });
            let old = old.inspect(|_| before += 1);
            let new = new.inspect(|_| indexed += 1);
            let vertices = |size| {
                move |(page, range): (usize, Range<u32>)| range.map(move |i| page as u32 * size + i)
            };
            assert!(
                old.flat_map(vertices(page_size))
                    .eq(new.flat_map(vertices(INDEX_PAGE_SIZE))),
                "Schritt {tick}"
            );
            samples += 1;
        }
        assert!(play.game.finished);
        assert!(indexed < before);
        println!(
            "13A · 400 m · {samples} Ansichten · Zeichenaufrufe der Stadt {before} → gebündelt {merged} → indiziert {indexed}"
        );
    }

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
            visible_ranges(&blocks, vp, Vec3::ZERO, 0.)
                .map(|span| span.len())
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
        let visible: Vec<_> = visible_ranges(&blocks, vp, Vec3::ZERO, 0.).collect();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].len(), 3);
    }
}
