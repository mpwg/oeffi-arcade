// SPDX-License-Identifier: GPL-3.0-or-later
//! Geometrie in Metern. X zeigt nach Osten, Y nach oben und Z nach Süden.
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

pub const LIT: u32 = 1 << 24;
pub const ASPHALT: u32 = 2 << 24;
pub const PAVING: u32 = 3 << 24;
pub const GLASS: u32 = 4 << 24;
pub const STUCCO: u32 = 5 << 24;
const VEHICLE_SHADOW: u32 = 14 << 24;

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
}

pub fn xyz(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

pub fn forward(heading: f32) -> Vec2 {
    Vec2::new(heading.sin(), -heading.cos())
}

impl Mesh {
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

    pub fn cylinder(&mut self, a: Vec3, b: Vec3, radius: f32, sides: usize, color: u32) {
        let axis = (b - a).normalize_or_zero();
        if axis == Vec3::ZERO {
            return;
        }
        let x = axis.any_orthonormal_vector() * radius;
        let y = axis.cross(x);
        let mut u = x;
        for i in 1..=sides {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            let v = x * c + y * s;
            self.quad(a + u, a + v, b + v, b + u, color);
            self.tri(a + v, a + u, a, color);
            self.tri(b + u, b + v, b, color);
            u = v;
        }
    }

    pub fn shadow(&mut self, center: Vec3, width: f32, length: f32, heading: f32) {
        let f = forward(heading);
        let x = xyz(f.perp(), 0.) * (width * 0.5);
        let z = xyz(f, 0.) * (length * 0.5);
        let c = center.with_y(0.018);
        self.quad(
            c - x - z,
            c + x - z,
            c + x + z,
            c - x + z,
            VEHICLE_SHADOW | 0x28272a,
        );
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

fn glyph(c: char) -> [u8; 5] {
    const FONT: [[u8; 5]; 36] = [
        [62, 81, 73, 69, 62],
        [0, 66, 127, 64, 0],
        [98, 81, 73, 73, 70],
        [34, 65, 73, 73, 54],
        [24, 20, 18, 127, 16],
        [39, 69, 69, 69, 57],
        [62, 73, 73, 73, 50],
        [1, 1, 113, 9, 7],
        [54, 73, 73, 73, 54],
        [38, 73, 73, 73, 62],
        [126, 9, 9, 9, 126],
        [127, 73, 73, 73, 54],
        [62, 65, 65, 65, 34],
        [127, 65, 65, 34, 28],
        [127, 73, 73, 73, 65],
        [127, 9, 9, 9, 1],
        [62, 65, 73, 73, 122],
        [127, 8, 8, 8, 127],
        [0, 65, 127, 65, 0],
        [32, 64, 65, 63, 1],
        [127, 8, 20, 34, 65],
        [127, 64, 64, 64, 64],
        [127, 2, 12, 2, 127],
        [127, 4, 8, 16, 127],
        [62, 65, 65, 65, 62],
        [127, 9, 9, 9, 6],
        [62, 65, 81, 33, 94],
        [127, 9, 25, 41, 70],
        [38, 73, 73, 73, 50],
        [1, 1, 127, 1, 1],
        [63, 64, 64, 64, 63],
        [31, 32, 64, 32, 31],
        [63, 64, 48, 64, 63],
        [99, 20, 8, 20, 99],
        [7, 8, 112, 8, 7],
        [97, 81, 73, 69, 67],
    ];
    match c.to_ascii_uppercase() {
        '0'..='9' => FONT[c as usize - '0' as usize],
        'A'..='Z' => FONT[c.to_ascii_uppercase() as usize - 'A' as usize + 10],
        '.' => [0, 96, 96, 0, 0],
        '-' => [8; 5],
        ':' => [0, 54, 54, 0, 0],
        _ => [0; 5],
    }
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
