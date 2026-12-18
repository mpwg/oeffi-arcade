// SPDX-License-Identifier: AGPL-3.0-or-later
//! Einmalig beim Laden die im Paket definierten Bildausschnitte auf UV-Flächen abbilden.
use super::quality::Platform;
use super::*;
use anyhow::ensure;
use glam::Vec2;
use oeffi_arcade::assets;
use serde::Deserialize;
use std::io::Cursor;
use zune_jpeg::{JpegDecoder, zune_core::bytestream::ZCursor};

const SIZE: usize = 1024;
const COLOR_LAYERS: usize = 11;
const SURFACE_LAYERS: usize = 3;
const LAYERS: usize = COLOR_LAYERS + SURFACE_LAYERS;
type Pixel = [u8; 4];

fn upload_size(platform: Platform) -> usize {
    match platform {
        Platform::Desktop | Platform::RedmiPadSe => SIZE,
        Platform::Android | Platform::Fire => SIZE / 2,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    file: String,
    uv: Option<[Vec2; 4]>,
    rect: Option<[f32; 4]>,
    normal: Option<String>,
    arm: Option<String>,
}

struct Photo {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Photo {
    fn open(path: &str) -> Result<Self> {
        let bytes = assets::read(path)?;
        let mut decoder = JpegDecoder::new(ZCursor::new(bytes.as_slice()));
        decoder.decode_headers()?;
        let (width, height) = decoder.dimensions().context("Bildmaße fehlen")?;
        ensure!(width * height <= 24_000_000, "Foto zu groß");
        let rgb = decoder.decode()?;
        ensure!(rgb.len() == width * height * 3, "RGB-JPEG erwartet");
        Ok(Self { width, height, rgb })
    }

    fn tile(&self, layer: &Layer) -> Result<Vec<Pixel>> {
        let Some([a, b, c, d]) = layer.uv else {
            ensure!(
                self.width == SIZE && self.height == SIZE,
                "Texturgröße muss {SIZE}² sein"
            );
            return Ok(self
                .rgb
                .as_chunks::<3>()
                .0
                .iter()
                .map(|&[r, g, b]| [r, g, b, 255])
                .collect());
        };
        let [x, y, x2, y2] = layer.rect.context("Zielfläche fehlt")?;
        ensure!(
            0. <= x && x < x2 && x2 <= 1. && 0. <= y && y < y2 && y2 <= 1.,
            "Ungültige Zielfläche"
        );
        let bounds = Vec2::new(self.width as f32, self.height as f32);
        ensure!(
            [a, b, c, d]
                .iter()
                .all(|v| v.cmpge(Vec2::ZERO).all() && v.cmplt(bounds).all()),
            "UV außerhalb des Fotos"
        );
        let mut pixels = vec![[0; 4]; SIZE * SIZE];
        for j in 0..SIZE {
            let v = (j as f32 / SIZE as f32 - y) / (y2 - y);
            if !(0. ..=1.).contains(&v) {
                continue;
            }
            let left = a.lerp(d, v);
            let right = b.lerp(c, v);
            for i in 0..SIZE {
                let u = (i as f32 / SIZE as f32 - x) / (x2 - x);
                if !(0. ..=1.).contains(&u) {
                    continue;
                }
                let p = left.lerp(right, u).as_usizevec2();
                let offset = (p.y * self.width + p.x) * 3;
                let [r, g, b] = self.rgb[offset..offset + 3] else {
                    unreachable!()
                };
                pixels[j * SIZE + i] = [r, g, b, 255];
            }
        }
        Ok(pixels)
    }
}

fn png_layer(path: &str) -> Result<Vec<Pixel>> {
    let mut decoder = png::Decoder::new(Cursor::new(assets::read(path)?)).read_info()?;
    let info = decoder.info();
    ensure!(
        info.width == SIZE as u32
            && info.height == SIZE as u32
            && info.color_type == png::ColorType::Rgba
            && info.bit_depth == png::BitDepth::Eight,
        "RGBA8 mit {SIZE}² erwartet"
    );
    let mut buf = vec![[0; 4]; SIZE * SIZE];
    decoder.next_frame(bytemuck::cast_slice_mut(&mut buf))?;
    Ok(buf)
}

fn mipmaps(mut pixels: Vec<Pixel>, output: &mut Vec<Pixel>, size: usize) {
    let mut width = SIZE;
    if size == SIZE {
        output.extend_from_slice(&pixels);
    }
    while width > 1 {
        for j in 0..width / 2 {
            for i in 0..width / 2 {
                let k = 2 * (j * width + i);
                pixels[j * width / 2 + i] = std::array::from_fn(|c| {
                    let sum = [k, k + 1, k + width, k + width + 1]
                        .iter()
                        .map(|&index| u16::from(pixels[index][c]))
                        .sum::<u16>();
                    ((sum + 2) / 4) as u8
                });
            }
        }
        width /= 2;
        output.extend_from_slice(&pixels[..width * width]);
    }
}

// RG sind die X- und Y-Komponente der OpenGL-Normale. BA enthalten
// Umgebungsverdeckung und Rauheit. Alle vier Kanäle bleiben linear.
fn relief(layer: &Layer) -> Result<Vec<Pixel>> {
    let read = |file: &str| -> Result<Vec<u8>> {
        let photo = Photo::open(file).with_context(|| format!("Reliefkarte „{file}“"))?;
        ensure!(
            photo.width == SIZE && photo.height == SIZE,
            "Ungültige Größe für {file}"
        );
        Ok(photo.rgb)
    };
    match (&layer.normal, &layer.arm) {
        (None, None) => Ok(vec![[128, 128, 255, 255]; SIZE * SIZE]),
        (Some(n), Some(arm)) => Ok(read(n)?
            .as_chunks::<3>()
            .0
            .iter()
            .zip(read(arm)?.as_chunks::<3>().0)
            .map(|(n, arm)| [n[0], n[1], arm[0], arm[1]])
            .collect()),
        _ => anyhow::bail!("Normalen und Rauheit für {} gemeinsam angeben", layer.file),
    }
}

fn load(size: usize) -> Result<Vec<Pixel>> {
    let layers: [Layer; COLOR_LAYERS] = assets::load_json("material/atlas.json")?;
    let mut last: Option<(String, Photo)> = None;
    let mut atlas = Vec::with_capacity(size * size * LAYERS * 4 / 3);
    for (index, layer) in layers.iter().enumerate() {
        ensure!(
            index < SURFACE_LAYERS || (layer.normal.is_none() && layer.arm.is_none()),
            "Unerwartete Reliefkarte für {}",
            layer.file
        );
        let path = &layer.file;
        let pixels = if path.ends_with(".png") {
            png_layer(path)
        } else {
            if last.as_ref().is_none_or(|(name, _)| name != path) {
                last = Some((
                    path.clone(),
                    Photo::open(path).with_context(|| format!("Foto „{path}“"))?,
                ));
            }
            last.as_ref().unwrap().1.tile(layer)
        }
        .with_context(|| format!("Textur „{path}“"))?;
        mipmaps(pixels, &mut atlas, size);
    }
    drop(last);
    for layer in &layers[..SURFACE_LAYERS] {
        mipmaps(relief(layer)?, &mut atlas, size);
    }
    Ok(atlas)
}

#[cfg(not(target_os = "android"))]
fn cached_atlas() -> Result<&'static [Pixel]> {
    use std::sync::OnceLock;
    static DATA: OnceLock<Result<Vec<Pixel>, String>> = OnceLock::new();
    DATA.get_or_init(|| load(SIZE).map_err(|e| format!("{e:#}")))
        .as_deref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub(super) fn upload(device: &Device, queue: &Queue) -> Result<TextureView> {
    let size = upload_size(Platform::current());
    // Nach dem Upload auf Android die CPU-Kopie freigeben.
    #[cfg(target_os = "android")]
    let data = &load(size)?;
    #[cfg(not(target_os = "android"))]
    let data = cached_atlas()?;
    let texture = device.create_texture_with_data(
        queue,
        &TextureDescriptor {
            label: Some("Wiener Oberflächen"),
            size: Extent3d {
                width: size as u32,
                height: size as u32,
                depth_or_array_layers: LAYERS as u32,
            },
            mip_level_count: size.ilog2() + 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(data),
    );
    Ok(texture.create_view(&Default::default()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Particles {
    mesh: oeffi_arcade::model::Model,
    count: u32,
    span: f32,
    height: f32,
    wind: Vec3,
    spin: f32,
    wake: f32,
}
impl Renderer {
    pub fn particles(&self, m: &mut Mesh, eye: Vec3, bus: &oeffi_arcade::drive::Bus, time: f32) {
        let Some(p) = &self.lighting.particles else {
            return;
        };
        let center = oeffi_arcade::mesh::xyz(bus.pos, 0.);
        // Weltfestes periodisches Feld. Die Teilchen schrumpfen am Rand vor dem Umbruch.
        for i in 0..p.count {
            let unit = |prime: u32| (i.wrapping_mul(prime) as f32) / 4294967296.;
            let seed = Vec3::new(unit(2654435769), unit(362437913), unit(1794246737));
            let mut pos = seed * Vec3::new(p.span, p.height, p.span) + p.wind * time;
            for k in [0, 2] {
                pos[k] =
                    eye[k] + (pos[k] - eye[k] + p.span * 0.5).rem_euclid(p.span) - p.span * 0.5;
            }
            pos.y = pos.y.rem_euclid(p.height);
            let scale = (p.span * 0.5 - pos.distance(eye))
                .min(pos.y * 5.)
                .min((p.height - pos.y) * 5.)
                .min(pos.distance(eye) - 1.)
                .clamp(0., 1.);
            if scale <= 0. {
                continue;
            }
            let delta = pos - center;
            let wake = p.wake * bus.speed.abs() / (1. + delta.length_squared() * 0.13);
            let angle = p.spin * time + seed.x * std::f32::consts::TAU;
            pos += Vec3::new(angle.cos(), wake, angle.sin()) * 0.27;
            p.mesh.place(
                m,
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(scale),
                    glam::Quat::from_rotation_y(angle)
                        * glam::Quat::from_rotation_x(angle.sin() + wake),
                    pos,
                ),
            );
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LightingVariant {
    wear: Vec2,
    direct: Vec3,
    ground: Vec3,
    sky: Vec3,
    reflections: Vec3,
    puddles: Vec2,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Light {
    ultra: Option<LightingVariant>,
    particles: Option<Particles>,
    pub sun: Vec3,
    direct: Vec3,
    ground: Vec3,
    sky: Vec3,
    asphalt: Vec3,
    granite: Vec3,
    paving: Vec3,
    approaching: Vec3,
    boarding: Vec3,
    puddles: Vec2,
    reflections: Vec3,
    haze: f32,
    #[serde(default)]
    pub relief: Vec3,
    #[serde(default)]
    pub fine_relief: Vec3,
    #[serde(default)]
    pub depth: f32,
    #[serde(default)]
    pub sway: Vec3,
}
impl Light {
    pub fn load() -> Result<Self> {
        let mut data: Self = assets::load_json("material/licht.json")?;
        ensure!(
            data.sun.y > 0.
                && data.sun.cross(Vec3::Y).length() > 0.01
                && data.puddles.x < data.puddles.y
                && data.haze >= 0.
                && data.relief.min_element() >= 0.
                && data.relief.max_element() <= 1.
                && data.fine_relief.min_element() >= 0.
                && data.fine_relief.max_element() <= 1.
                && (0.0..=0.25).contains(&data.depth),
            "Ungültige Sonne oder Oberfläche in material/licht.json"
        );
        if let Some(v) = &data.ultra {
            ensure!(
                v.puddles.x < v.puddles.y
                    && v.direct.min_element() >= 0.
                    && v.sky.min_element() >= 0.
                    && v.ground.min_element() >= 0.
                    && v.reflections.min_element() >= 0.,
                "Ungültige Ultra-Beleuchtung"
            );
        }
        if let Some(p) = &data.particles {
            ensure!(
                p.span > 0. && p.height > 0. && p.count <= 2048 && p.wake >= 0.,
                "Ungültiges Partikelfeld"
            );
        }
        data.sun = data.sun.normalize();
        Ok(data)
    }

    pub fn uniforms(&self, ultra: bool) -> [[f32; 4]; 9] {
        let v = self.ultra.as_ref().filter(|_| ultra);
        let wet = v.map_or(self.puddles, |v| v.puddles);
        [
            v.map_or(self.direct, |v| v.direct).extend(self.haze),
            v.map_or(self.ground, |v| v.ground).extend(self.relief.x),
            v.map_or(self.sky, |v| v.sky).extend(self.relief.y),
            self.asphalt.extend(wet.x),
            self.granite.extend(wet.y),
            self.paving.extend(self.relief.z),
            self.approaching.extend(v.map_or(0., |v| v.wear.x)),
            self.boarding.extend(v.map_or(0., |v| v.wear.y)),
            v.map_or(self.reflections, |v| v.reflections).extend(0.),
        ]
        .map(|v| v.to_array())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redmi_keeps_the_original_texture_level() {
        assert_eq!(upload_size(Platform::RedmiPadSe), SIZE);
        assert_eq!(upload_size(Platform::Android), SIZE / 2);
        assert_eq!(upload_size(Platform::Fire), SIZE / 2);
    }

    #[test]
    fn relief_retains_linear_normals_occlusion_and_roughness_through_mips() {
        let atlas = load(SIZE).unwrap();
        let mobile = load(SIZE / 2).unwrap();
        assert_eq!(mobile.len(), LAYERS * (SIZE * SIZE - 1) / 3);
        for (full, small) in atlas
            .chunks_exact(atlas.len() / LAYERS)
            .zip(mobile.chunks_exact(mobile.len() / LAYERS))
        {
            assert_eq!(&full[SIZE * SIZE..], small);
        }
        let stride = (SIZE * SIZE * 4 - 1) / 3;
        let surfaces: Vec<serde_json::Value> = assets::load_json("material/atlas.json").unwrap();
        for (i, layer) in surfaces.iter().take(3).enumerate() {
            let start = (COLOR_LAYERS + i) * stride;
            let surface = atlas
                .get(start..start + stride)
                .expect("Reliefdaten fehlen");
            let n = Photo::open(layer["normal"].as_str().unwrap()).unwrap();
            let arm = Photo::open(layer["arm"].as_str().unwrap()).unwrap();
            for index in [0, SIZE * 151 + 301, SIZE * SIZE - 1] {
                let j = index * 3;
                assert_eq!(
                    surface[index],
                    [n.rgb[j], n.rgb[j + 1], arm.rgb[j], arm.rgb[j + 1]]
                );
            }
            // In der Ferne bleibt die mittlere Neigung, ohne sRGB-Umrechnung.
            for c in 0..4 {
                let mean = surface[..SIZE * SIZE]
                    .iter()
                    .map(|p| p[c] as u64)
                    .sum::<u64>() as f32
                    / (SIZE * SIZE) as f32;
                assert!((mean - surface[stride - 1][c] as f32).abs() < 2.);
            }
        }
    }
}
