// SPDX-License-Identifier: AGPL-3.0-or-later
//! Geometrie in Metern. X zeigt nach Osten, Y nach oben und Z nach Süden.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};

pub const LIT: u32 = 1 << 24;
pub const ASPHALT: u32 = 2 << 24;
pub const PAVING: u32 = 3 << 24;
pub const GLASS: u32 = 4 << 24;
pub const STUCCO: u32 = 5 << 24;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: u32,
    pub uv: [f32; 2],
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    /// Zusammengehörige Nah- und Fernmodelle der statischen Stadt, in Zeichenreihenfolge.
    pub lod_pairs: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)>,
    /// Nur bei Geometrie, die ausschließlich die Hauptkamera benötigt.
    pub view: Option<MeshView>,
    pub detail_eye: Option<Vec3>,
}

pub struct MeshView {
    pub frustum: Frustum,
    pub eye: Vec3,
    pub lod_scale: f32,
}

/// Die sechs Ebenen gelten für einen ganzen Durchgang. Vulkan und Metal
/// verwenden für die Tiefe das Intervall [0, w].
pub struct Frustum([(Vec4, Vec3); 6]);

impl Frustum {
    pub fn new(vp: Mat4) -> Self {
        let [x, y, z, w] = [0, 1, 2, 3].map(|i| vp.row(i));
        Self([w + x, w - x, w + y, w - y, z, w - z].map(|p| (p, p.truncate().abs())))
    }

    pub fn intersects(&self, center: Vec3, radius: Vec3) -> bool {
        self.0
            .iter()
            .all(|(plane, normal)| plane.dot(center.extend(1.)) + normal.dot(radius) >= 0.)
    }
}

pub fn xyz(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

pub fn forward(heading: f32) -> Vec2 {
    Vec2::new(heading.sin(), -heading.cos())
}

impl Mesh {
    pub fn with_lod(&mut self, near: impl FnOnce(&mut Self), far: impl FnOnce(&mut Self)) {
        let start = self.vertices.len();
        near(self);
        let split = self.vertices.len();
        far(self);
        let end = self.vertices.len();
        if start < split && split < end {
            self.lod_pairs.push((start..split, split..end));
        }
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: u32) {
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        self.vertices.extend([a, b, c].map(|v| Vertex {
            position: v.to_array(),
            normal: n,
            color,
            uv: [0., 0.],
        }));
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32) {
        self.tri(a, b, c, color);
        self.tri(c, d, a, color);
    }

    /// The facade shader repeats a window bay over one UV unit.
    pub fn facade(&mut self, a: Vec3, b: Vec3, h: f32, bays: f32, floors: f32, color: u32) {
        let v = Vec3::Y * h;
        self.mapped_quad(a, b, b + v, a + v, color | STUCCO);
        let n = self.vertices.len();
        for vert in &mut self.vertices[n - 6..] {
            vert.uv[0] *= bays;
            vert.uv[1] *= floors;
        }
    }

    pub fn leaf_card(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32) {
        self.mapped_quad(a, b, c, d, color);
    }

    fn mapped_quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32) {
        let start = self.vertices.len();
        self.quad(a, b, c, d, color);
        let uv = [[0., 0.], [1., 0.], [1., 1.], [1., 1.], [0., 1.], [0., 0.]];
        for (vert, tex) in self.vertices[start..].iter_mut().zip(uv) {
            vert.uv = tex;
        }
    }

    pub fn cuboid(&mut self, center: Vec3, size: Vec3, heading: f32, color: u32) {
        let f = forward(heading);
        let x = xyz(f.perp(), 0.) * size.x * 0.5;
        let z = xyz(-f, 0.) * size.z * 0.5;
        self.prism(center, x, z, size.y, color);
    }

    pub fn prism(&mut self, center: Vec3, x: Vec3, z: Vec3, height: f32, color: u32) {
        let h = Vec3::Y * height;
        let o = center - h * 0.5;
        let pts = [o - x - z, o + x - z, o + x + z, o - x + z];
        for i in 0..4 {
            let (a, b) = (pts[i], pts[(i + 1) % 4]);
            self.quad(a, b, b + h, a + h, color);
        }
        let [a, b, c, d] = pts;
        self.quad(a, b, c, d, color);
        self.quad(d + h, c + h, b + h, a + h, color);
    }

    pub fn text(&mut self, origin: Vec3, right: Vec3, down: Vec3, txt: &str, color: u32) {
        for (i, c) in txt.chars().enumerate() {
            for (x, bits) in glyph(c).into_iter().enumerate() {
                let mut y = 0;
                while y < 7 {
                    if bits & (1 << y) == 0 {
                        y += 1;
                        continue;
                    }
                    let start = y;
                    while y < 7 && bits & (1 << y) != 0 {
                        y += 1;
                    }
                    let p = origin + right * ((6 * i + x) as f32) + down * (start as f32);
                    let h = down * ((y - start) as f32);
                    self.quad(p, p + right, p + right + h, p + h, color);
                }
            }
        }
    }
}

type Alphabet = std::collections::BTreeMap<char, [u8; 5]>;
fn alphabet() -> anyhow::Result<&'static Alphabet> {
    static FONT: std::sync::OnceLock<Result<Alphabet, String>> = std::sync::OnceLock::new();
    FONT.get_or_init(|| crate::assets::load_json("haus/schrift.json").map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub fn validate() -> anyhow::Result<()> {
    anyhow::ensure!(
        !alphabet()?.is_empty(),
        "Leere Schrift in haus/schrift.json"
    );
    Ok(())
}

fn glyph(c: char) -> [u8; 5] {
    alphabet()
        .expect("Ladenbeschriftung")
        .get(&c.to_ascii_uppercase())
        .copied()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foliage_cards_keep_their_mask_coordinates_and_material() {
        let mut m = Mesh::default();
        m.leaf_card(Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y, 0x08446633);
        let uvs: Vec<_> = m.vertices.iter().map(|v| v.uv).collect();
        assert_eq!(
            uvs,
            [[0., 0.], [1., 0.], [1., 1.], [1., 1.], [0., 1.], [0., 0.]]
        );
        assert!(m.vertices.iter().all(|v| v.color == 0x08446633));
    }
}
