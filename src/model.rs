// SPDX-License-Identifier: AGPL-3.0-or-later
//! Geprüfte, unindizierte Dreieckslisten. Das Dateiformat verwendet Little Endian.
use crate::{
    assets,
    mesh::{Mesh, Vertex},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat3, Mat4, Vec3};
use serde::{Deserialize, Deserializer, de::Error};

#[derive(Clone)]
pub struct Model {
    pub vertices: Vec<Vertex>,
}

impl<'de> Deserialize<'de> for Model {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::load(&String::deserialize(d)?).map_err(|e| D::Error::custom(format!("{e:#}")))
    }
}

impl Model {
    pub fn load(path: &str) -> Result<Self> {
        Self::decode(&assets::read(path)?).with_context(|| {
            format!(
                "Ungültiges Modell „{}“",
                assets::root().join(path).display()
            )
        })
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        ensure!(
            !bytes.is_empty() && bytes.len().is_multiple_of(size_of::<[Vertex; 3]>()),
            "Leere oder unvollständige Dreiecksliste"
        );
        let mut vertices: Vec<Vertex> = Vec::with_capacity(bytes.len() / size_of::<Vertex>());
        for data in bytes.as_chunks::<{ size_of::<Vertex>() }>().0 {
            let v: Vertex = bytemuck::pod_read_unaligned(data);
            #[cfg(target_endian = "big")]
            let v = {
                let swap = |f: f32| f32::from_bits(f.to_bits().swap_bytes());
                Vertex {
                    position: v.position.map(swap),
                    normal: v.normal.map(swap),
                    uv: v.uv.map(swap),
                    color: v.color.swap_bytes(),
                }
            };
            ensure!(
                v.position
                    .iter()
                    .chain(&v.normal)
                    .chain(&v.uv)
                    .all(|n| n.is_finite()),
                "Nicht endliche Koordinaten bei Punkt {}",
                vertices.len()
            );
            vertices.push(v);
        }
        Ok(Self { vertices })
    }

    pub fn place(&self, mesh: &mut Mesh, transform: Mat4) {
        self.place_tinted(mesh, transform, |c| c)
    }

    pub fn place_tinted(&self, mesh: &mut Mesh, transform: Mat4, tint: impl Fn(u32) -> u32) {
        let normal = Mat3::from_mat4(transform).inverse().transpose();
        mesh.vertices.extend(self.vertices.iter().map(|v| {
            Vertex {
                position: transform
                    .transform_point3(Vec3::from(v.position))
                    .to_array(),
                normal: (normal * Vec3::from(v.normal))
                    .normalize_or_zero()
                    .to_array(),
                color: tint(v.color),
                uv: v.uv,
            }
        }));
    }
}
