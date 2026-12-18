mod passes;
mod quality;
mod targets;
#[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
mod upscale;
#[cfg(not(all(feature = "dlss", target_os = "linux", target_arch = "x86_64")))]
#[path = "render/portable.rs"]
mod upscale;
use passes::{Passes, attachment, depth, group};
pub use quality::{FrameBudget, Quality};
use targets::Targets;
pub use upscale::Gpu;
use upscale::Upscaler;
mod visibility;
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use oeffi_arcade::{
    game::StopZone,
    mesh::{Mesh, Vertex},
};
use wgpu::{util::DeviceExt, *};

const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
type SceneUniform = [[f32; 4]; 22];

pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov: f32,
}

struct Batch {
    vertices: Buffer,
    count: u32,
}
impl Batch {
    fn new(device: &Device, mesh: &Mesh) -> Self {
        let vertices = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Geometrie"),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        });
        Self {
            vertices,
            count: mesh.vertices.len() as u32,
        }
    }
    fn update(&mut self, device: &Device, queue: &Queue, mesh: &Mesh) {
        let data = bytemuck::cast_slice(&mesh.vertices);
        if self.vertices.size() < data.len() as u64 {
            *self = Self::new(device, mesh);
        } else {
            queue.write_buffer(&self.vertices, 0, data);
            self.count = mesh.vertices.len() as u32;
        }
    }
    fn draw(&self, pass: &mut RenderPass<'_>) {
        if self.count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
    }
}

pub struct Renderer {
    pub hud: crate::hud::Hud,
    pub device: Device,
    pub queue: Queue,
    pub format: TextureFormat,
    pub size: [u32; 2],
    pub quality: Quality,
    adapter: Adapter,
    uniform: Buffer,
    pipes: Passes,
    targets: Targets,
    sun: TextureView,
    sky: BindGroup,
    cast: BindGroup,
    reflection: Option<BindGroup>,
    city: Batch,
    indices: Buffer,
    blocks: Vec<visibility::Block>,
    objects: Batch,
    up: Upscaler,
    previous: Option<(Mat4, Vec3, Vec3)>,
    motion: Motion,
    frame: u32,
}

#[derive(Default)]
struct Motion {
    buffer: Option<Buffer>,
    previous: Vec<Vertex>,
    positions: Vec<[f32; 3]>,
}

impl Motion {
    fn upload(&mut self, device: &Device, queue: &Queue, objects: &Mesh, reset: bool) {
        self.positions.clear();
        // Stabile Eckpunktreihenfolge der beweglichen Objekte nutzen. Bei
        // Türwechseln und wechselnden Fahrgastzahlen fragliche Zuordnungen verwerfen.
        for (i, v) in objects.vertices.iter().enumerate() {
            let old = self.previous.get(i).filter(|old| {
                !reset
                    && v.color == old.color
                    && Vec3::from(v.position).distance_squared(Vec3::from(old.position)) < 3.
            });
            self.positions.push(old.unwrap_or(v).position);
        }
        let bytes = bytemuck::cast_slice(&self.positions);
        if self
            .buffer
            .as_ref()
            .is_none_or(|b| b.size() < bytes.len() as u64)
        {
            self.buffer = Some(device.create_buffer(&BufferDescriptor {
                label: Some("Vorige Positionen"),
                size: (bytes.len() as u64).next_power_of_two().max(16),
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        queue.write_buffer(self.buffer.as_ref().unwrap(), 0, bytes);
        self.previous.clone_from(&objects.vertices);
    }
}
fn extent([width, height]: [u32; 2]) -> Extent3d {
    Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}
fn texture(
    device: &Device,
    size: [u32; 2],
    format: TextureFormat,
    samples: u32,
    extra: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: None,
        size: extent(size),
        mip_level_count: 1,
        sample_count: samples,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | extra,
        view_formats: &[],
    })
}

fn descriptor() -> InstanceDescriptor {
    InstanceDescriptor {
        backends: Backends::VULKAN,
        ..Default::default()
    }
}
#[cfg(test)]
pub fn instance() -> Gpu {
    Gpu::new(false)
}

impl Renderer {
    #[cfg(test)]
    pub fn new(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        city: &Mesh,
    ) -> Result<Self> {
        Self::create(gpu, surface, size, Some(Quality::Hoch), |_| city)
    }

    pub fn for_route(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        route: &oeffi_arcade::route::Route,
        quality: Option<Quality>,
    ) -> Result<Self> {
        Self::create(gpu, surface, size, quality, |q| {
            if q == Quality::Tablet {
                crate::world::city_light(route)
            } else {
                crate::world::city(route)
            }
        })
    }

    fn create<T: std::borrow::Borrow<Mesh>>(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        quality: Option<Quality>,
        make_city: impl FnOnce(Quality) -> T,
    ) -> Result<Self> {
        let adapter = pollster::block_on(gpu.instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .context("Kein passendes Vulkan-Gerät gefunden")?;
        let info = adapter.get_info();
        let quality = quality.unwrap_or_else(|| Quality::automatic(info.device_type));
        let format = match surface {
            None => TextureFormat::Rgba8Unorm,
            Some(s) => s
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
                .context("Kein 8-Bit-Fensterformat")?,
        };
        let (device, queue, mut up) = gpu.device(&adapter)?;
        if quality == Quality::Hoch {
            up.resize(&device, &queue, size);
        }
        let uniform = device.create_buffer(&BufferDescriptor {
            label: Some("Kamera und Licht"),
            size: size_of::<SceneUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sun = texture(
            &device,
            [quality.shadow(); 2],
            DEPTH,
            1,
            TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let active = up.resolution().is_some();
        let pipes = Passes::new(
            &device,
            format,
            quality,
            if active { 1 } else { quality.samples() },
            active,
        );
        let targets = Targets::new(
            &device,
            &pipes,
            &uniform,
            &sun,
            quality,
            size,
            up.resolution().unwrap_or_else(|| quality.internal(size)),
        );
        let sky = group(&device, &pipes.sky, &[uniform.as_entire_binding()]);
        let cast = group(&device, &pipes.cast, &[uniform.as_entire_binding()]);
        let reflection = pipes
            .mirror
            .as_ref()
            .map(|p| group(&device, p, &[uniform.as_entire_binding()]));
        let storage = make_city(quality);
        let mesh = storage.borrow();
        let (indices, blocks) = visibility::partition(mesh);
        let indices = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Stadtblöcke"),
            contents: bytemuck::cast_slice(&indices),
            usage: BufferUsages::INDEX,
        });
        let city = Batch::new(&device, mesh);
        let objects = Batch::new(&device, &Mesh::default());
        println!(
            "Öffi Arcade · {} · {:?} · {quality:?} · {} × {} → {} × {} · {} · {} Dreiecke",
            info.name,
            info.backend,
            targets.internal[0],
            targets.internal[1],
            size[0],
            size[1],
            if active { "DLSS Quality" } else { "Standard" },
            city.count / 3
        );
        Ok(Self {
            hud: crate::hud::Hud::new(&device, format),
            device,
            queue,
            format,
            size,
            quality,
            adapter,
            uniform,
            pipes,
            targets,
            sun,
            sky,
            cast,
            reflection,
            city,
            indices,
            blocks,
            objects,
            up,
            previous: None,
            motion: Motion::default(),
            frame: 0,
        })
    }

    pub fn dlss_active(&self) -> bool {
        self.up.resolution().is_some()
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.size = size;
        self.previous = None;
        if self.quality == Quality::Hoch {
            self.up.resize(&self.device, &self.queue, size);
        }
        let active = self.dlss_active();
        if self.pipes.moving.is_some() != active {
            self.pipes = Passes::new(
                &self.device,
                self.format,
                self.quality,
                if active { 1 } else { self.quality.samples() },
                active,
            );
            let bind = |pipe: &RenderPipeline| {
                group(&self.device, pipe, &[self.uniform.as_entire_binding()])
            };
            self.cast = bind(&self.pipes.cast);
            self.sky = bind(&self.pipes.sky);
            self.reflection = self.pipes.mirror.as_ref().map(bind);
        }
        self.rescale(1.);
    }

    pub fn rescale(&mut self, factor: f32) {
        let internal = self.up.resolution().unwrap_or_else(|| {
            self.quality
                .internal(self.size)
                .map(|n| ((n as f32 * factor).round() as u32).max(1))
        });
        self.targets = Targets::new(
            &self.device,
            &self.pipes,
            &self.uniform,
            &self.sun,
            self.quality,
            self.size,
            internal,
        );
    }

    fn geometry(&self, pass: &mut RenderPass<'_>, vp: Mat4, main: bool) {
        pass.set_vertex_buffer(0, self.city.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        for b in &self.blocks {
            if b.visible(vp) {
                pass.draw_indexed(b.range.clone(), 0, 0..1);
            }
        }
        if main
            && let (Some(p), Some(t), Some(m)) = (
                &self.pipes.moving,
                &self.targets.temporal,
                &self.motion.buffer,
            )
        {
            pass.set_pipeline(p);
            pass.set_bind_group(0, &t.moving, &[]);
            pass.set_vertex_buffer(1, m.slice(..));
        }
        self.objects.draw(pass);
    }

    pub fn draw(
        &mut self,
        output: &TextureView,
        view: View,
        objects: &Mesh,
        marking: Option<(StopZone, bool)>,
    ) -> CommandEncoder {
        self.objects.update(&self.device, &self.queue, objects);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let [w, h] = self.targets.internal.map(|x| x as f32);
        let jitter = self.up.jitter(self.frame, self.targets.internal);
        self.frame = self.frame.wrapping_add(1);
        let vp = Mat4::perspective_rh(view.fov, w / h, 0.12, 400.)
            * Mat4::look_at_rh(view.eye, view.target, Vec3::Y);
        let axis = (view.target - view.eye).normalize();
        let reset = self
            .previous
            .is_none_or(|(_, eye, f)| eye.distance(view.eye) > 4. || f.dot(axis) < 0.85);
        let last = if reset { vp } else { self.previous.unwrap().0 };
        self.previous = Some((vp, view.eye, axis));
        if self.targets.temporal.is_some() {
            self.motion
                .upload(&self.device, &self.queue, objects, reset);
        }
        let shift = Vec3::new(2. * jitter[0] / w, -2. * jitter[1] / h, 0.);
        let render_vp = Mat4::from_translation(shift) * vp;
        let sun = Vec3::new(0.189, 0.54, 0.85).normalize();
        let focus = view.target.with_y(0.) + Vec3::new(axis.x, 0., axis.z) * 13.;
        let radius = if self.quality == Quality::Tablet {
            39.
        } else {
            66.
        };
        let light = Mat4::orthographic_rh(-radius, radius, -radius, radius, 1., 250.)
            * Mat4::look_at_rh(focus + sun * 116., focus, Vec3::Y);
        // Das Schattenraster bei langsamer Fahrt an festen Weltpixeln ausrichten.
        let unit = 2. / self.quality.shadow() as f32;
        let offset = (light.w_axis.truncate() / unit).round() * unit - light.w_axis.truncate();
        let light = Mat4::from_translation(offset.with_z(0.)) * light;
        let mut matrix = SceneUniform::default();
        matrix[0..4].copy_from_slice(&render_vp.to_cols_array_2d());
        matrix[4..8].copy_from_slice(&render_vp.inverse().to_cols_array_2d());
        matrix[8..12].copy_from_slice(&light.to_cols_array_2d());
        matrix[12] = view.eye.extend(1.).to_array();
        matrix[13] = sun.extend(0.).to_array();
        if let Some((zone, inside)) = marking {
            matrix[14] = [zone.center.x, zone.center.y, zone.forward.x, zone.forward.y];
            matrix[15] = [
                StopZone::HALF_WIDTH,
                StopZone::HALF_LENGTH,
                f32::from(inside),
                0.,
            ];
        }
        matrix[16..20].copy_from_slice(&last.to_cols_array_2d());
        matrix[20] = [w, h, jitter[0], jitter[1]];
        matrix[21] = [
            f32::from(self.quality.reflect()),
            f32::from(self.quality == Quality::Tablet),
            unit / 2.,
            0.,
        ];
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&matrix));
        let t = &self.targets;
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Sonne"),
                depth_stencil_attachment: depth(&self.sun, true),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.cast);
            pass.set_bind_group(0, &self.cast, &[]);
            self.geometry(&mut pass, light, false);
        }
        if let (Some(pipe), Some(group)) = (&self.pipes.mirror, &self.reflection) {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Spiegelung"),
                color_attachments: &[attachment(&t.mirror, None)],
                depth_stencil_attachment: depth(&t.mirror_depth, false),
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, group, &[]);
            self.geometry(
                &mut pass,
                vp * Mat4::from_scale(Vec3::new(1., -1., 1.)),
                false,
            );
        }
        {
            let target = match &t.multi {
                Some(m) => attachment(m, Some(&t.hdr)),
                None => attachment(&t.hdr, None),
            };
            let colors = [
                target,
                t.temporal
                    .as_ref()
                    .and_then(|dl| attachment(&dl.velocity, None)),
            ];
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Wien"),
                color_attachments: &colors[..if t.temporal.is_some() { 2 } else { 1 }],
                depth_stencil_attachment: depth(&t.depth, t.temporal.is_some()),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.scene);
            pass.set_bind_group(0, &t.scene, &[]);
            self.geometry(&mut pass, vp, true);
            pass.set_pipeline(&self.pipes.sky);
            pass.set_bind_group(0, &self.sky, &[]);
            pass.draw(0..3, 0..1);
        }
        let mut finish = &t.finish;
        let mut stable = None;
        if let Some(dl) = &t.temporal
            && self.up.apply(
                &mut encoder,
                &self.adapter,
                [&t.hdr, &t.depth, &dl.velocity, &dl.output],
                jitter,
                reset,
            )
        {
            finish = &dl.finish;
            stable = Some(&dl.bloom);
        }
        if let (Some(bloom), Some((texture, bind))) = (&self.pipes.bloom, &t.highlights) {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Lichtschein"),
                color_attachments: &[attachment(texture, None)],
                ..Default::default()
            });
            pass.set_pipeline(bloom);
            pass.set_bind_group(0, stable.unwrap_or(bind), &[]);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Tonwerte"),
                color_attachments: &[attachment(output, None)],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.post);
            pass.set_bind_group(0, finish, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder
    }
    pub fn canvas(&self) -> Texture {
        texture(
            &self.device,
            self.size,
            self.format,
            1,
            TextureUsages::COPY_SRC,
        )
    }

    pub fn save(&self, mut encoder: CommandEncoder, image: &Texture, path: &str) -> Result<()> {
        let [w, h] = self.size;
        let pitch = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: u64::from(h) * u64::from(pitch),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            image.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            extent(self.size),
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(PollType::wait_indefinitely())?;
        rx.recv()??;
        let map = buf.slice(..).get_mapped_range();
        let rgba: Vec<u8> = map
            .chunks_exact(pitch as usize)
            .flat_map(|row| &row[..(w * 4) as usize])
            .copied()
            .collect();
        let mut png =
            png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
        png.set_color(png::ColorType::Rgba);
        png.write_header()?.write_image_data(&rgba)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
    #[ignore = "benötigt das lokale DLSS-SDK und eine RTX-GPU"]
    fn dlss_stabilises_both_edges_of_a_stationary_sign() {
        let mut scene = Mesh::default();
        scene.cuboid(Vec3::ZERO, Vec3::new(12., 7., 0.05), 0., 0x030303);
        scene.cuboid(
            Vec3::new(0., 0., 0.1),
            Vec3::new(2., 1., 0.05),
            0.,
            0x01ffffff,
        );
        let mut renderer = Renderer::new(&Gpu::new(true), None, [1280, 720], &scene).unwrap();
        let image = renderer.canvas();
        let output = image.create_view(&Default::default());
        let mut x = Vec::new();
        let mut y = Vec::new();
        for i in 0..36 {
            let view = View {
                eye: Vec3::Z * 4.,
                target: Vec3::ZERO,
                fov: 0.96,
            };
            let enc = renderer.draw(&output, view, &Mesh::default(), None);
            assert!(renderer.dlss_active());
            if i < 18 {
                renderer.queue.submit([enc.finish()]);
                continue;
            }
            let bytes = read_frame(&renderer, enc, &image, "dlss-kanten");
            let value = |x: usize, y: usize| f32::from(bytes[4 * (1280 * y + x)]);
            // Den Helligkeitsübergang interpolieren. Die Helligkeit des
            // Lichtscheins auf der Wand zählt dabei nicht zur Schildbreite.
            fn edge(lo: usize, at: impl Fn(usize) -> f32) -> f32 {
                let i = (lo..lo + 40).find(|&p| at(p) >= 160.).unwrap();
                let dark = at(i - 1);
                (i - 1) as f32 + (160. - dark) / (at(i) - dark)
            }
            x.push(edge(440, |p| value(p, 360)));
            y.push(edge(250, |p| value(640, p)));
        }
        for positions in [x, y] {
            let steps = positions.windows(2).map(|p| (p[1] - p[0]).abs());
            let mean = steps.clone().sum::<f32>() / steps.len() as f32;
            let max = steps.reduce(f32::max).unwrap();
            // Ein Pixel in 480p umfasst 1,5 Ausgabepixel. Auch bei einer
            // harten Kante soll der mittlere Schritt unter einem Viertel davon liegen.
            assert!(
                mean < 0.375 && max < 1.5,
                "Mittel {mean}, Maximum {max}: {positions:?}"
            );
        }
    }

    #[test]
    fn small_sign_casts_a_continuous_warm_halo_without_duplicate_light_dots() {
        let mut scene = Mesh::default();
        scene.cuboid(Vec3::ZERO, Vec3::new(9., 6., 0.05), 0., 0x030303);
        scene.cuboid(
            Vec3::new(0., 0., 0.1),
            Vec3::new(0.06, 0.06, 0.05),
            0.,
            0x01ff820a,
        );
        let mut renderer = Renderer::new(&instance(), None, [320, 180], &scene).unwrap();
        let image = renderer.canvas();
        let view = View {
            eye: Vec3::Z * 4.,
            target: Vec3::ZERO,
            fov: 0.96,
        };
        let enc = renderer.draw(
            &image.create_view(&Default::default()),
            view,
            &Mesh::default(),
            None,
        );
        let bytes = read_frame(&renderer, enc, &image, "leuchte");
        let halo: Vec<_> = (3..14).map(|x| bytes[4 * (320 * 90 + 160 + x)]).collect();
        assert!(
            halo[0] > halo[10] + 5 && halo.windows(2).all(|p| p[1] <= p[0] + 2),
            "{halo:?}"
        );
    }
    fn read_frame(
        renderer: &Renderer,
        enc: CommandEncoder,
        image: &Texture,
        label: &str,
    ) -> Vec<u8> {
        let path = std::env::temp_dir().join(format!("oeffi-{label}-{}.png", std::process::id()));
        renderer.save(enc, image, path.to_str().unwrap()).unwrap();
        let mut reader =
            png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()))
                .read_info()
                .unwrap();
        let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut bytes).unwrap();
        std::fs::remove_file(path).unwrap();
        bytes
    }
    #[test]
    fn adapting_the_city_preserves_the_window_and_hud_dimensions() {
        let mut renderer = Renderer::new(&instance(), None, [640, 360], &Mesh::default()).unwrap();
        renderer.rescale(0.85);
        assert_eq!(renderer.targets.internal, [544, 306]);
        renderer.rescale(0.70);
        assert_eq!(renderer.targets.internal, [448, 252]);
        assert_eq!(renderer.size, [640, 360]);
        assert_eq!(renderer.canvas().width(), 640);
        renderer.resize([960, 540]);
        assert_eq!(renderer.targets.internal, [960, 540]);
    }

    #[test]
    fn wet_street_reflects_the_scene_above_it_and_survives_resize() {
        let mut scene = Mesh::default();
        scene.quad(
            Vec3::new(-8., 0., 6.),
            Vec3::new(8., 0., 6.),
            Vec3::new(8., 0., -8.),
            Vec3::new(-8., 0., -8.),
            oeffi_arcade::mesh::ASPHALT | 0x747477,
        );
        let mut renderer = Renderer::new(&instance(), None, [320, 180], &scene).unwrap();
        renderer.resize([480, 270]);
        let mut render = |objects: &Mesh| {
            let image = renderer.canvas();
            let view = View {
                eye: Vec3::new(0., 2., 5.),
                target: Vec3::new(0., 0.5, 0.),
                fov: 0.96,
            };
            let enc = renderer.draw(&image.create_view(&Default::default()), view, objects, None);
            read_frame(&renderer, enc, &image, "wasser")
        };
        let mut m = Mesh::default();

        let dry = render(&m);
        m.cuboid(
            Vec3::new(0., 1.5, -1.),
            Vec3::new(3., 2.8, 0.2),
            0.,
            0x01ff1608,
        );
        let wet = render(&m);
        let n = (190..248)
            .flat_map(|y| (178..302).map(move |x| (y * 480 + x) * 4))
            .filter(|&i| i16::from(wet[i]) - i16::from(dry[i]) > 12 && wet[i] > wet[i + 1])
            .count();
        assert!(n > 220, "Keine rote Reflexion auf dem Boden ({n})");
    }

    #[test]
    fn canopy_has_real_gaps_for_sky_and_sunlight() {
        let mut scene = Mesh::default();
        scene.leaf_card(
            Vec3::new(-2., -2., 0.),
            Vec3::new(2., -2., 0.),
            Vec3::new(2., 2., 0.),
            Vec3::new(-2., 2., 0.),
            0x0848762a,
        );
        let mut renderer = Renderer::new(&instance(), None, [160, 160], &scene).unwrap();
        let image = renderer.canvas();
        let view = View {
            eye: Vec3::Z * 4.,
            target: Vec3::ZERO,
            fov: 0.9273,
        };
        let enc = renderer.draw(
            &image.create_view(&Default::default()),
            view,
            &Mesh::default(),
            None,
        );
        let bytes = read_frame(&renderer, enc, &image, "laub");
        let leaf = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|c| c[1] > c[2].saturating_add(12))
            .count();
        assert!((3500..20500).contains(&leaf), "{leaf} Laubpixel von 25600");
    }
    #[test]
    fn modern_fronts_have_glazed_bays_and_plants_have_leaf_detail() {
        let mut scene = Mesh::default();
        scene.facade(
            Vec3::new(-4., -2., 0.),
            Vec3::new(0., -2., 0.),
            4.,
            2.,
            2.,
            0x08dfceb9,
        );
        let wall = |x, y| Vec3::new(x, y, 0.);
        scene.quad(
            wall(0., -2.),
            wall(4., -2.),
            wall(4., 2.),
            wall(0., 2.),
            0x06528337,
        );
        let mut renderer = Renderer::new(&instance(), None, [320, 160], &scene).unwrap();
        let image = renderer.canvas();
        let view = View {
            eye: Vec3::Z * 4.,
            target: Vec3::ZERO,
            fov: 0.9273,
        };
        let enc = renderer.draw(
            &image.create_view(&Default::default()),
            view,
            &Mesh::default(),
            None,
        );
        let bytes = read_frame(&renderer, enc, &image, "wand");
        let range = |cols: std::ops::Range<usize>| {
            let colors = cols.map(|x| bytes[4 * (320 * 36 + x) + 1]);
            colors.clone().max().unwrap() - colors.min().unwrap()
        };
        assert!(
            range(4..156) > 60,
            "Moderne Fassade ohne erkennbare Fenster"
        );
        assert!(
            range(170..310) > 20,
            "Laub hat eine durchgehend flache Farbe"
        );
    }
}
