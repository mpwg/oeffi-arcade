// SPDX-License-Identifier: AGPL-3.0-or-later
mod materials;
mod passes;
mod quality;
#[cfg(any(test, target_os = "android"))]
mod tablet;
#[cfg(target_os = "android")]
pub use tablet::TabletBudget;
#[cfg(any(test, all(target_os = "android", feature = "android-messfahrt")))]
pub use tablet::target_fps;
mod targets;
#[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
mod upscale;
#[cfg(not(all(feature = "dlss", target_os = "linux", target_arch = "x86_64")))]
#[path = "render/portable.rs"]
mod upscale;
use passes::{Passes, attachment, depth};
pub(super) use quality::Effects;
#[cfg(target_os = "macos")]
pub use quality::MetalBudget;
pub use quality::{Details, Distance, FrameBudget, Quality, Reflections, Shadows};
use targets::Targets;
pub use upscale::Gpu;
use upscale::Upscaler;
mod visibility;
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use oeffi_arcade::{
    game::StopZone,
    mesh::{Mesh, Vertex},
    route::Route,
};
use wgpu::{util::DeviceExt, *};

const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
type SceneUniform = [[f32; 4]; 32];

pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov: f32,
}

impl View {
    fn projection(&self, aspect: f32, distance: u32, reverse_depth: bool) -> (Vec3, Mat4) {
        let axis = (self.target - self.eye).normalize();
        // Umgekehrte Tiefenwerte erhalten auch in der Ferne den Abstand
        // zwischen Fassade, Fensterrahmen und Ladenschrift im Float-Puffer.
        let (near, far) = if reverse_depth {
            (distance as f32, 0.12)
        } else {
            (0.12, distance as f32)
        };
        let relative = glam::camera::rh::proj::directx::perspective(self.fov, aspect, near, far)
            * glam::camera::rh::view::look_to_mat4(Vec3::ZERO, axis, Vec3::Y);
        (axis, relative)
    }

    #[cfg(any(target_os = "android", test))]
    fn tablet_view(
        &self,
        size: [u32; 2],
        effects: Effects,
    ) -> Option<oeffi_arcade::mesh::MeshView> {
        use oeffi_arcade::mesh::{Frustum, MeshView};
        // Verdeckte Objekte können in Schattenkarten und Spiegelungen sichtbar sein.
        if effects.shadow != 0 || effects.mirror != 0 {
            return None;
        }
        let [w, h] = size.map(|n| n as f32);
        let (_, relative) = self.projection(w / h, effects.distance, true);
        Some(MeshView {
            frustum: Frustum::new(relative * Mat4::from_translation(-self.eye)),
            eye: self.eye,
            lod_scale: quality::Platform::current().actor_lod_scale(),
        })
    }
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
            self.vertices = device.create_buffer(&BufferDescriptor {
                label: Some("Bewegliche Objekte"),
                size: (data.len() as u64).next_power_of_two(),
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.vertices, 0, data);
        self.count = mesh.vertices.len() as u32;
    }
    fn draw(&self, pass: &mut RenderPass<'_>) {
        if self.count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
    }
}

struct City {
    vertices: Vec<Buffer>,
    #[cfg(target_os = "android")]
    indices: Vec<Buffer>,
    count: u32,
    page_size: u32,
    blocks: Vec<visibility::Block>,
    #[cfg(target_os = "macos")]
    rays: Option<apple_gpu::Rays>,
}

pub struct Renderer {
    pub hud: super::hud::Hud,
    pub device: Device,
    pub queue: Queue,
    pub format: TextureFormat,
    pub size: [u32; 2],
    pub quality: Quality,
    #[cfg(target_os = "macos")]
    ray_tracing: bool,
    pub(super) effects: Effects,
    adapter: Adapter,
    uniform: Buffer,
    pipes: Passes,
    targets: Targets,
    sun: TextureView,
    materials: TextureView,
    lighting: materials::Light,
    pub(super) scene_time: f32,
    city: City,
    pub(super) detail_radius: f32,
    alternate_city: Option<City>,
    objects: Batch,
    pub(crate) frame_mesh: Mesh,
    up: Upscaler,
    dlss_requested: bool,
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
        backends: if cfg!(target_os = "macos") {
            Backends::METAL
        } else {
            Backends::VULKAN
        },
        ..InstanceDescriptor::new_without_display_handle()
    }
}
#[cfg(test)]
pub fn instance() -> Gpu {
    Gpu::new(false)
}

fn city_mesh(route: &Route, quality: Quality) -> Mesh {
    use super::world::{self, CityDetail};
    match quality.city_detail(quality::Platform::current()) {
        CityDetail::Light => world::city_light(route),
        CityDetail::Full => world::city(route),
        detail => world::build(route, detail),
    }
}

#[cfg(target_os = "macos")]
fn ray_vertices(mesh: &Mesh) -> Vec<[u32; 4]> {
    mesh.vertices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|face| {
            !matches!(face[0].color >> 24, 2 | 3 | 7 | 16)
                && face.iter().any(|v| v.position[1] > 0.03)
        })
        .flat_map(|face| {
            face.iter().map(|v| {
                [
                    v.position[0].to_bits(),
                    v.position[1].to_bits(),
                    v.position[2].to_bits(),
                    v.color,
                ]
            })
        })
        .collect()
}

fn city_buffers(device: &Device, _queue: &Queue, mesh: &Mesh, _rays: bool) -> City {
    let (order, blocks) = visibility::partition(mesh);
    // Die Bereiche der Stadtblöcke beziehen sich auf die ursprüngliche
    // Dreiecksfolge, auch wenn auf Android mehrere Ecken einen Vertex teilen.
    let budget = device.limits().max_buffer_size.min(32 * 1024 * 1024);
    let page_size = (budget / size_of::<[Vertex; 3]>() as u64) as u32 * 3;
    #[cfg(target_os = "android")]
    let page_size = page_size.min(visibility::INDEX_PAGE_SIZE);
    #[cfg(target_os = "android")]
    let (mut indices, mut local) = (Vec::new(), Vec::new());
    let mut vertices = Vec::new();
    let mut ordered = Vec::with_capacity(order.len().min(page_size as usize));
    for page in order.chunks(page_size as usize) {
        ordered.clear();
        ordered.extend(page.iter().map(|&index| mesh.vertices[index as usize]));
        #[cfg(target_os = "android")]
        {
            visibility::index_page(&mut ordered, &mut local);
            indices.push(device.create_buffer_init(&util::BufferInitDescriptor {
                label: Some("Stadtblöcke · Indizes"),
                contents: bytemuck::cast_slice(&local),
                usage: BufferUsages::INDEX,
            }));
        }
        vertices.push(device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Stadtblöcke"),
            contents: bytemuck::cast_slice(&ordered),
            usage: BufferUsages::VERTEX,
        }));
    }
    drop(ordered);
    drop(order);
    City {
        vertices,
        #[cfg(target_os = "android")]
        indices,
        count: mesh.vertices.len() as u32,
        page_size,
        blocks,
        #[cfg(target_os = "macos")]
        rays: if _rays {
            apple_gpu::Rays::new(device, _queue, &ray_vertices(mesh))
        } else {
            None
        },
    }
}

fn shadow_map(device: &Device, size: u32) -> TextureView {
    texture(
        device,
        [size.max(1); 2],
        DEPTH,
        1,
        TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default())
}

impl Renderer {
    #[cfg(test)]
    pub fn new(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        city: &Mesh,
    ) -> Result<Self> {
        Self::create(
            gpu,
            surface,
            size,
            Some(Quality::Hoch),
            true,
            Details::default(),
            |_| city,
        )
    }

    #[cfg(not(target_os = "android"))]
    pub fn for_route(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        route: &Route,
        quality: Option<Quality>,
    ) -> Result<Self> {
        Self::create(gpu, surface, size, quality, true, Details::default(), |q| {
            city_mesh(route, q)
        })
    }

    pub fn for_window(
        gpu: &Gpu,
        surface: &Surface<'_>,
        size: [u32; 2],
        route: &Route,
        quality: Option<Quality>,
        dlss: bool,
        details: Details,
    ) -> Result<Self> {
        Self::create(gpu, Some(surface), size, quality, dlss, details, |q| {
            city_mesh(route, q)
        })
    }

    fn create<T: std::borrow::Borrow<Mesh>>(
        gpu: &Gpu,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        quality: Option<Quality>,
        dlss: bool,
        details: Details,
        make_city: impl FnOnce(Quality) -> T,
    ) -> Result<Self> {
        let adapter = pollster::block_on(gpu.instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .context("Kein passendes Grafikgerät gefunden")?;
        let info = adapter.get_info();
        let quality = quality.unwrap_or_else(|| {
            if cfg!(target_os = "macos") && info.name == "Apple M4 Pro" && surface.is_some() {
                Quality::Ultra
            } else {
                Quality::automatic(info.device_type)
            }
        });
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
        let dlss_requested = quality == Quality::Hoch && dlss;
        up.configure(&device, &queue, size, dlss_requested);
        let uniform = device.create_buffer(&BufferDescriptor {
            label: Some("Kamera und Licht"),
            size: size_of::<SceneUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let effects = details.resolve(quality);
        let sun = shadow_map(&device, effects.shadow);
        let resolution = up.resolution();
        let active = resolution.is_some();
        let lighting = materials::Light::load()?;
        let materials = materials::upload(&device, &queue)?;
        let pipes = Passes::new(
            &device, format, quality, effects, &uniform, active, &materials,
        );
        let targets = Targets::new(
            &device,
            &pipes,
            &uniform,
            &sun,
            effects,
            size,
            resolution.unwrap_or_else(|| quality.internal(size)),
        );
        let city = city_buffers(
            &device,
            &queue,
            make_city(quality).borrow(),
            surface.is_some() && quality != Quality::Tablet,
        );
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
            #[cfg(target_os = "macos")]
            ray_tracing: city.rays.is_some() && quality.reflect() && effects.mirror > 0,
            hud: super::hud::Hud::new(&device, format),
            device,
            queue,
            format,
            size,
            quality,
            effects,
            adapter,
            uniform,
            pipes,
            targets,
            sun,
            materials,
            lighting,
            scene_time: 0.,
            city,
            detail_radius: 120.,
            alternate_city: None,
            objects,
            frame_mesh: Mesh::default(),
            up,
            dlss_requested,
            previous: None,
            motion: Motion::default(),
            frame: 0,
        })
    }

    pub fn tracing(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.ray_tracing && self.pipes.mirror.is_some()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    #[cfg(target_os = "macos")]
    pub fn set_rays(&mut self, enable: bool) {
        self.ray_tracing =
            enable && self.quality.reflect() && self.effects.mirror > 0 && self.city.rays.is_some();
    }

    #[cfg(all(test, target_os = "macos"))]
    pub fn enable_rays(&mut self, route: &Route) {
        if self.city.rays.is_none() {
            self.city.rays = apple_gpu::Rays::new(
                &self.device,
                &self.queue,
                &ray_vertices(&city_mesh(route, self.quality)),
            );
        }
        self.ray_tracing = self.city.rays.is_some();
    }
    pub fn temporal_active(&self) -> bool {
        self.up.resolution().is_some()
    }
    pub fn dlss_active(&self) -> bool {
        !cfg!(target_os = "macos") && self.temporal_active()
    }

    pub fn dlss_available(&self) -> bool {
        // Bei einer fehlgeschlagenen Aktivierung erst nach einer Änderung erneut anbieten.
        self.up.available(self.size) && (!self.dlss_requested || self.dlss_active())
    }

    pub fn internal_size(&self) -> [u32; 2] {
        self.targets.internal
    }

    #[cfg(target_os = "android")]
    pub fn actor_view(&self, view: &View) -> Option<oeffi_arcade::mesh::MeshView> {
        if self.quality == Quality::Tablet {
            view.tablet_view(self.internal_size(), self.effects)
        } else {
            None
        }
    }

    pub fn replace_city(&mut self, route: &Route) {
        self.alternate_city = None;
        self.city = city_buffers(
            &self.device,
            &self.queue,
            &city_mesh(route, self.quality),
            self.quality != Quality::Tablet,
        );
        #[cfg(target_os = "macos")]
        self.set_rays(true);
    }

    pub fn apply_graphics(
        &mut self,
        route: &Route,
        quality: Quality,
        dlss: bool,
        details: Details,
    ) {
        let platform = quality::Platform::current();
        if quality.city_detail(platform) != self.quality.city_detail(platform) {
            if let Some(alternate) = &mut self.alternate_city {
                std::mem::swap(&mut self.city, alternate);
            } else {
                let next = city_buffers(
                    &self.device,
                    &self.queue,
                    &city_mesh(route, quality),
                    quality != Quality::Tablet,
                );
                let old = std::mem::replace(&mut self.city, next);
                if Quality::automatic(self.adapter.get_info().device_type) == Quality::Hoch {
                    self.alternate_city = Some(old);
                }
            }
        }
        self.configure(self.size, quality, dlss, details.resolve(quality));
        #[cfg(target_os = "macos")]
        self.set_rays(true);
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.configure(size, self.quality, self.dlss_requested, self.effects);
    }

    fn configure(&mut self, size: [u32; 2], quality: Quality, dlss: bool, effects: Effects) {
        let resized = self.size != size;
        let profile_changed = self.quality != quality;
        let requested = quality == Quality::Hoch && dlss;
        if resized
            || requested != self.dlss_requested
            || (cfg!(target_os = "macos") && profile_changed)
        {
            self.size = size;
            self.dlss_requested = requested;
            self.up
                .configure(&self.device, &self.queue, size, requested);
        }
        let before = std::mem::replace(&mut self.effects, effects);
        self.quality = quality;
        if before.shadow != effects.shadow {
            self.sun = shadow_map(&self.device, effects.shadow);
        }
        let resolution = self.up.resolution();
        let active = resolution.is_some();
        let temporal_changed = self.pipes.moving.is_some() != active;
        let rebuild_pipes = profile_changed
            || temporal_changed
            || (self.pipes.mobile && (before.shadow == 0) != (effects.shadow == 0))
            || (!active && before.samples != effects.samples)
            || (before.mirror == 0) != (effects.mirror == 0);
        if rebuild_pipes {
            self.pipes = Passes::new(
                &self.device,
                self.format,
                quality,
                effects,
                &self.uniform,
                active,
                &self.materials,
            );
        }
        if resized || rebuild_pipes || before != effects {
            self.previous = None;
        }
        // Sichtweite und Schattenfilter stecken in den Kameradaten. Bei
        // Detailänderungen die dynamisch gewählte Auflösung beibehalten.
        if resized
            || profile_changed
            || temporal_changed
            || resolution.is_some_and(|r| r != self.targets.internal)
        {
            self.rebuild_targets(resolution.unwrap_or_else(|| quality.internal(size)));
        } else if rebuild_pipes
            || before.shadow != effects.shadow
            || before.mirror != effects.mirror
        {
            self.rebuild_targets(self.targets.internal);
        }
    }

    // Projektion und Nebel lesen den Wert pro Bild. Kein Umbau der Renderziele.
    #[cfg(target_os = "android")]
    pub fn set_view_distance(&mut self, metres: u32) {
        self.effects.distance = metres;
    }

    #[cfg(all(target_os = "android", feature = "android-messfahrt"))]
    pub fn view_distance(&self) -> u32 {
        self.effects.distance
    }

    #[cfg(target_os = "macos")]
    pub fn adapt_ultra(&mut self, details: Details, limit: f32, level: u8) {
        let mut fx = details.resolve(Quality::Ultra);
        // Weniger Strahlen, bevor die gesamte Szene an Schärfe verliert.
        if level >= 1 && fx.mirror != 0 {
            fx.mirror = 4;
        }
        fx.particles &= level < 4;
        fx.relief &= level < 4;
        fx.models &= level < 5;
        let changed = self.effects.mirror != fx.mirror;
        self.effects = fx;
        let scale = limit.min([1., 1., 0.83, 0.74, 0.62, 0.5][level as usize]);
        let before = self.targets.internal;
        self.rescale(scale);
        if changed && before == self.targets.internal {
            self.rebuild_targets(before);
        }
    }
    pub fn rescale(&mut self, factor: f32) {
        self.scale_world(factor, false);
    }

    pub fn scale_world(&mut self, factor: f32, temporal: bool) {
        #[cfg(not(target_os = "macos"))]
        let _ = temporal;
        if self.dlss_active() {
            return;
        }
        let internal = self
            .quality
            .internal(self.size)
            .map(|n| ((n as f32 * factor).round() as u32).max(1));
        #[cfg(target_os = "macos")]
        {
            let use_fx = temporal && self.quality.reflect() && (0.5..1.).contains(&factor);
            if use_fx != self.up.metal.is_some() || (use_fx && internal != self.targets.internal) {
                self.up.metal = if use_fx {
                    apple_gpu::Temporal::new(&self.device, &self.queue, internal, self.size)
                } else {
                    None
                };
                self.previous = None;
                self.configure(self.size, self.quality, self.dlss_requested, self.effects);
            }
        }
        if internal != self.targets.internal {
            self.rebuild_targets(internal);
        }
    }

    fn rebuild_targets(&mut self, internal: [u32; 2]) {
        self.targets = Targets::new(
            &self.device,
            &self.pipes,
            &self.uniform,
            &self.sun,
            self.effects,
            self.size,
            internal,
        );
    }

    fn geometry(&self, pass: &mut RenderPass<'_>, vp: Mat4, eye: Vec3, main: bool) {
        let mut current = None;
        // Mittel und Hoch verwenden bei gemeinsamem Puffer immer die Nahmodelle.
        let radius = if self.quality == Quality::Tablet {
            self.detail_radius
        } else {
            f32::INFINITY
        };
        for span in visibility::visible_ranges(&self.city.blocks, vp, eye, radius) {
            for (page, range) in visibility::pages(span, self.city.page_size) {
                if current != Some(page) {
                    pass.set_vertex_buffer(0, self.city.vertices[page].slice(..));
                    #[cfg(target_os = "android")]
                    pass.set_index_buffer(self.city.indices[page].slice(..), IndexFormat::Uint16);
                    current = Some(page);
                }
                #[cfg(target_os = "android")]
                pass.draw_indexed(range, 0, 0..1);
                #[cfg(not(target_os = "android"))]
                pass.draw(range, 0..1);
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
        // Für Details im Millimeterbereich (Linienanzeige und Halteschild)
        // erst relativ zum Auge rechnen, auch kilometerweit vom Kartenursprung.
        let (axis, relative) = view.projection(w / h, self.effects.distance, self.pipes.mobile);
        // Die Sichtprüfung der Stadtblöcke arbeitet weiter in Weltkoordinaten.
        let vp = relative * Mat4::from_translation(-view.eye);
        let (last, reset) = match self.previous {
            Some((prior, eye, f)) if eye.distance(view.eye) <= 4. && f.dot(axis) >= 0.85 => {
                (prior * Mat4::from_translation(view.eye - eye), false)
            }
            _ => (relative, true),
        };
        self.previous = Some((relative, view.eye, axis));
        if self.targets.temporal.is_some() {
            self.motion
                .upload(&self.device, &self.queue, objects, reset);
        }
        let shift = Vec3::new(2. * jitter[0] / w, -2. * jitter[1] / h, 0.);
        let render_vp = Mat4::from_translation(shift) * relative;
        let sun = self.lighting.sun;
        let focus = view.target.with_y(0.) + Vec3::new(axis.x, 0., axis.z) * 13.;
        let radius = if self.effects.shadow <= 768 { 39. } else { 66. };
        let light = glam::camera::rh::proj::directx::orthographic(
            -radius, radius, -radius, radius, 1., 250.,
        ) * glam::camera::rh::view::look_at_mat4(focus + sun * 116., focus, Vec3::Y);
        // Das Schattenraster bei langsamer Fahrt an festen Weltpixeln ausrichten.
        let unit = 2. / self.effects.shadow.max(1) as f32;
        let offset = (light.w_axis.truncate() / unit).round() * unit - light.w_axis.truncate();
        let light = Mat4::from_translation(offset.with_z(0.)) * light;
        let mut matrix = SceneUniform::default();
        matrix[0..4].copy_from_slice(&render_vp.to_cols_array_2d());
        matrix[4..8].copy_from_slice(&render_vp.inverse().to_cols_array_2d());
        matrix[8..12].copy_from_slice(&light.to_cols_array_2d());
        matrix[12] = view.eye.extend(1.).to_array();
        matrix[13] = sun
            .extend(f32::from(self.effects.contact_shadows))
            .to_array();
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
            f32::from(self.effects.mirror != 0),
            f32::from(self.effects.shadow <= 768),
            if self.effects.shadow == 0 {
                0.
            } else {
                unit / 2.
            },
            self.effects.distance as f32,
        ];
        matrix[22..31].copy_from_slice(&self.lighting.uniforms(self.quality == Quality::Ultra));
        if self.effects.relief {
            matrix[30][3] = self.lighting.depth;
            matrix[31] = self.lighting.sway.extend(self.scene_time).to_array();
            for (row, v) in [23, 24, 27]
                .into_iter()
                .zip(self.lighting.fine_relief.to_array())
            {
                matrix[row][3] = v;
            }
        }
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&matrix));
        let t = &self.targets;
        if self.effects.shadow != 0 {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Sonne"),
                depth_stencil_attachment: depth(&self.sun, true, 1.),
                ..Default::default()
            });
            self.pipes.cast.bind(&mut pass);
            self.geometry(&mut pass, light, view.eye, false);
        }
        #[cfg(target_os = "macos")]
        if self.ray_tracing && self.pipes.mirror.is_some() {
            if !t.mirror_ready.replace(true) {
                let mut init = self.device.create_command_encoder(&Default::default());
                drop(init.begin_render_pass(&RenderPassDescriptor {
                    color_attachments: &[attachment(&t.mirror, None)],
                    ..Default::default()
                }));
                self.queue.submit([init.finish()]);
            }
            let camera = [
                matrix[4],
                matrix[5],
                matrix[6],
                matrix[7],
                view.eye.extend(self.effects.distance as f32).to_array(),
                matrix[13],
            ];
            self.ray_tracing = self
                .city
                .rays
                .as_mut()
                .is_some_and(|r| r.trace(&t.mirror, &ray_vertices(objects), &camera));
        }
        if let Some(mirror) = &self.pipes.mirror
            && !self.tracing()
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Spiegelung"),
                color_attachments: &[attachment(&t.mirror, None)],
                depth_stencil_attachment: depth(&t.mirror_depth, false, 1.),
                ..Default::default()
            });
            mirror.bind(&mut pass);
            self.geometry(
                &mut pass,
                vp * Mat4::from_scale(Vec3::new(1., -1., 1.)),
                view.eye,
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
                depth_stencil_attachment: depth(
                    &t.depth,
                    t.temporal.is_some(),
                    if self.pipes.mobile { 0. } else { 1. },
                ),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.scene);
            pass.set_bind_group(0, &t.scene, &[]);
            self.geometry(&mut pass, vp, view.eye, true);
            self.pipes.sky.bind(&mut pass);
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
        // Bei einem Upscaler-Fehler zeigt dieses Bild direkt die HDR-Szene.
        // Ab dem nächsten Bild wieder die normale Auflösung und MSAA verwenden.
        if t.temporal.is_some() && stable.is_none() {
            self.configure(self.size, self.quality, self.dlss_requested, self.effects);
        }
        encoder
    }
    #[cfg(not(target_os = "android"))]
    pub fn canvas(&self) -> Texture {
        texture(
            &self.device,
            self.size,
            self.format,
            1,
            TextureUsages::COPY_SRC,
        )
    }

    #[cfg(not(target_os = "android"))]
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
        let map = buf.slice(..).get_mapped_range()?;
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
    fn tablet_depth_distinguishes_millimetres_at_two_hundred_metres() {
        let view = View {
            eye: Vec3::ZERO,
            target: Vec3::NEG_Z,
            fov: 1.,
        };
        let (_, projection) = view.projection(1.6, 400, true);
        let depth = |z: f32| projection.project_point3(Vec3::NEG_Z * z).z;
        assert!((depth(0.12) - 1.).abs() < 1e-5);
        assert!(depth(400.).abs() < 1e-6);
        assert!(depth(200.) > depth(200.001));
    }

    #[test]
    fn tablet_culls_only_when_the_main_view_is_sufficient() {
        let view = View {
            eye: Vec3::ZERO,
            target: Vec3::NEG_Z,
            fov: 1.,
        };
        let mut fx = Details {
            shadows: Some(Shadows::Off),
            ..Details::default()
        }
        .resolve(Quality::Tablet);
        let camera = view.tablet_view([864, 540], fx).unwrap();
        assert!(camera.frustum.intersects(Vec3::NEG_Z * 390., Vec3::ONE));
        assert!(!camera.frustum.intersects(Vec3::NEG_Z * 410., Vec3::ONE));
        fx.distance = 240;
        let camera = view.tablet_view([864, 540], fx).unwrap();
        assert!(!camera.frustum.intersects(Vec3::NEG_Z * 260., Vec3::ONE));
        fx.shadow = 768;
        assert!(view.tablet_view([864, 540], fx).is_none());
        fx.shadow = 0;
        fx.mirror = 2;
        assert!(view.tablet_view([864, 540], fx).is_none());
    }

    #[test]
    fn distant_signs_fade_to_the_sky_before_the_far_plane() {
        let mut scene = Mesh::default();
        scene.cuboid(
            Vec3::new(0., 2., -79.95),
            Vec3::new(20., 20., 0.01),
            0.,
            0x01ff0000,
        );
        let mut gfx = Renderer::new(&instance(), None, [320, 180], &scene).unwrap();
        let route = Route::vienna();
        let mut center = |distance| {
            gfx.apply_graphics(
                &route,
                Quality::Hoch,
                false,
                Details {
                    distance: Some(distance),
                    ..Default::default()
                },
            );
            let image = gfx.canvas();
            let view = View {
                eye: Vec3::Y * 2.,
                target: Vec3::Y * 2. - Vec3::Z,
                fov: 1.,
            };
            let enc = gfx.draw(
                &image.create_view(&Default::default()),
                view,
                &Mesh::default(),
                None,
            );
            let bytes = read_frame(&gfx, enc, &image, "sichtweite");
            let i = (90 * 320 + 160) * 4;
            (bytes[i], bytes[i + 2])
        };
        let (r, b) = center(Distance::M400);
        assert!(r > b.saturating_add(100));
        let (r, b) = center(Distance::M80);
        assert!(r.abs_diff(b) < 45, "Harte Fernkante {r} / {b}");
    }

    #[test]
    fn disabled_shadows_leave_a_sunlit_front_bright() {
        let mut scene = Mesh::default();
        scene.cuboid(Vec3::ZERO, Vec3::new(8., 8., 0.1), 0., 0x999999);
        let mut gfx = Renderer::new(&instance(), None, [320, 180], &scene).unwrap();
        gfx.apply_graphics(
            &Route::vienna(),
            Quality::Hoch,
            false,
            Details {
                shadows: Some(Shadows::Off),
                ..Default::default()
            },
        );
        let image = gfx.canvas();
        let view = View {
            eye: Vec3::Z * 4.,
            target: Vec3::ZERO,
            fov: 1.,
        };
        let enc = gfx.draw(
            &image.create_view(&Default::default()),
            view,
            &Mesh::default(),
            None,
        );
        let bytes = read_frame(&gfx, enc, &image, "sonne");
        let red = bytes[(90 * 320 + 160) * 4];
        assert!(
            red > 180,
            "Fassade bei abgeschalteten Schatten zu dunkel ({red})"
        );
    }
    #[test]
    fn individual_effects_change_the_rendered_picture_without_reloading_the_city() {
        let play = crate::Play::new(false, true);
        let route = &play.route;
        let mut gfx =
            Renderer::for_route(&instance(), None, [960, 540], route, Some(Quality::Hoch)).unwrap();
        let image = gfx.canvas();
        let output = image.create_view(&Default::default());
        let draw = |gfx: &mut Renderer| {
            let encoder = play.draw(gfx, &output);
            read_frame(gfx, encoder, &image, "effekte")
        };
        let original = draw(&mut gfx);
        let city = gfx.city.vertices.clone();
        for d in [
            Details {
                shadows: Some(Shadows::Off),
                ..Details::default()
            },
            Details {
                reflections: Some(Reflections::Off),
                ..Details::default()
            },
            Details {
                msaa: Some(false),
                ..Details::default()
            },
            Details {
                distance: Some(Distance::M80),
                ..Details::default()
            },
        ] {
            gfx.apply_graphics(route, Quality::Hoch, false, d);
            let fx = d.resolve(Quality::Hoch);
            assert_eq!(gfx.sun.texture().width(), fx.shadow.max(1));
            assert_eq!(gfx.pipes.mirror.is_some(), fx.mirror > 0);
            assert_eq!(gfx.pipes.samples, fx.samples);
            assert_eq!(gfx.city.vertices, city);
            let pixels = draw(&mut gfx);
            let changed = original
                .iter()
                .zip(pixels)
                .filter(|(a, b)| a.abs_diff(*b) > 10)
                .count();
            assert!(
                changed > 800,
                "Kein sichtbarer Unterschied bei {d:?} ({changed})"
            );
        }
        gfx.apply_graphics(route, Quality::Hoch, false, Details::default());
        let restored = draw(&mut gfx);
        assert_eq!(original.len(), restored.len());
        // Metal rundet vereinzelt um eine 8-Bit-Stufe anders.
        let tolerance = u8::from(cfg!(target_os = "macos"));
        assert!(
            original
                .iter()
                .zip(restored)
                .all(|(a, b)| a.abs_diff(b) <= tolerance)
        );
        let d = Details {
            shadows: Some(Shadows::High),
            reflections: Some(Reflections::Quarter),
            msaa: Some(true),
            distance: Some(Distance::M160),
            ..Default::default()
        };
        gfx.apply_graphics(route, Quality::Tablet, false, d);
        gfx.resize([1280, 720]);
        assert_eq!(gfx.targets.mirror.texture().width(), 240);
        assert_eq!(gfx.pipes.samples, 4);
        assert_eq!(gfx.sun.texture().width(), 2048);
        assert_eq!(gfx.effects.distance, 160);
        let out = gfx.canvas().create_view(&Default::default());
        let cmd = play.draw(&mut gfx, &out);
        gfx.queue.submit([cmd.finish()]);
        gfx.device.poll(PollType::wait_indefinitely()).unwrap();
    }

    #[test]
    fn large_city_uploads_are_bounded_and_keep_every_triangle() {
        let play = crate::Play::line(false, true);
        let gfx = Renderer::for_route(
            &instance(),
            None,
            [320, 180],
            &play.route,
            Some(Quality::Hoch),
        )
        .unwrap();
        let buffers = &gfx.city.vertices;
        let bytes = size_of::<Vertex>() as u64;
        assert!(
            buffers
                .iter()
                .all(|b| b.size() <= 32 * 1024 * 1024 && b.size() % (3 * bytes) == 0),
            "Stadtpuffer über 32 MiB oder geteiltes Dreieck"
        );
        assert_eq!(
            buffers.iter().map(|b| b.size()).sum::<u64>(),
            u64::from(gfx.city.count) * bytes
        );
    }

    #[test]
    fn switching_lines_discards_cached_graphics_and_renders_the_new_city() {
        let mut play = crate::Play::line(false, true);
        let mut gfx = Renderer::for_route(
            &instance(),
            None,
            [800, 450],
            &play.route,
            Some(Quality::Tablet),
        )
        .unwrap();
        let original = gfx.city.count;
        let image = gfx.canvas();
        use crate::menu::{Action, Line};
        for line in [
            Line::Essling,
            Line::Wegmayersiedlung,
            Line::Seestadt,
            Line::Hauptbahnhof,
        ] {
            play.activate(Action::SelectLine(line));
            play.activate(Action::StartTrip);
            gfx.replace_city(&play.route);
            assert!(gfx.alternate_city.is_none());
            assert_eq!(gfx.city.count == original, line == Line::Hauptbahnhof);
            let encoder = play.draw(&mut gfx, &image.create_view(&Default::default()));
            read_frame(&gfx, encoder, &image, "linienwechsel");
        }
    }

    #[test]
    fn changing_profiles_rebuilds_the_city_and_renders_to_the_same_texture() {
        let play = crate::Play::new(false, true);
        let mut gfx = Renderer::for_route(
            &instance(),
            None,
            [800, 450],
            &play.route,
            Some(Quality::Hoch),
        )
        .unwrap();
        let image = gfx.canvas();
        let output = image.create_view(&Default::default());
        let draw = |gfx: &mut Renderer| {
            let encoder = play.draw(gfx, &output);
            read_frame(gfx, encoder, &image, "profilwechsel")
        };
        let full = gfx.city.count;
        let detailed_vertices = gfx.city.vertices.clone();
        // Der erste Frame initialisiert HUD und Grafikpipelines. Auch ohne
        // Profilwechsel kann er auf Metal um eine Farbstufe abweichen.
        // Auf beiden Seiten den zweiten Frame weiterhin bytegenau prüfen.
        draw(&mut gfx);
        let initial = draw(&mut gfx);
        gfx.apply_graphics(&play.route, Quality::Mittel, false, Details::default());
        assert_eq!(gfx.internal_size(), [704, 396]);
        assert_eq!(gfx.city.count, full);
        assert_eq!(gfx.sun.texture().width(), 1280);
        assert!(draw(&mut gfx) != initial);

        gfx.apply_graphics(&play.route, Quality::Tablet, false, Details::default());
        assert_eq!(gfx.internal_size(), [600, 338]);
        assert!(gfx.city.count < full / 2);
        assert_eq!(gfx.sun.texture().width(), 768);
        assert!(draw(&mut gfx) != initial);

        gfx.resize([640, 360]);
        assert_eq!(gfx.internal_size(), [480, 270]);
        gfx.resize([800, 450]);
        gfx.apply_graphics(&play.route, Quality::Hoch, false, Details::default());
        assert_eq!(gfx.internal_size(), [800, 450]);
        assert_eq!(gfx.city.count, full);
        assert_eq!(gfx.sun.texture().width(), 2048);
        if Quality::automatic(gfx.adapter.get_info().device_type) == Quality::Hoch {
            assert_eq!(
                gfx.city.vertices, detailed_vertices,
                "Beim Zurückwechseln am PC soll der vorhandene Stadtpuffer wiederverwendet werden"
            );
        }
        draw(&mut gfx);
        assert!(
            draw(&mut gfx) == initial,
            "Profil Hoch nicht wiederhergestellt"
        );
    }

    #[test]
    fn unavailable_dlss_does_not_reset_the_current_scale() {
        let route = Route::vienna();
        let mut gfx = Renderer::new(&instance(), None, [800, 450], &Mesh::default()).unwrap();
        gfx.rescale(0.7);
        assert!(!gfx.dlss_available());
        for requested in [false, true, false] {
            gfx.apply_graphics(&route, Quality::Hoch, requested, Details::default());
            assert!(!gfx.dlss_active());
            assert_eq!(gfx.internal_size(), [560, 315]);
        }
    }

    #[test]
    #[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
    #[ignore = "benötigt das lokale DLSS-SDK und eine RTX-GPU"]
    fn losing_the_dlss_context_restores_native_rendering_on_the_next_frame() {
        let _sdk = upscale::DLSS_TEST.lock().unwrap();
        let play = crate::Play::new(false, true);
        let mut gfx = Renderer::for_route(
            &Gpu::new(true),
            None,
            [960, 540],
            &play.route,
            Some(Quality::Hoch),
        )
        .unwrap();
        assert!(gfx.dlss_active());
        // Den echten Kontext freigeben, während die DLSS-Pipeline noch aktiv ist.
        gfx.up.configure(&gfx.device, &gfx.queue, gfx.size, false);
        let output = gfx.canvas().create_view(&Default::default());
        for _ in 0..2 {
            let encoder = play.draw(&mut gfx, &output);
            gfx.queue.submit([encoder.finish()]);
        }
        gfx.device.poll(PollType::wait_indefinitely()).unwrap();
        assert!(!gfx.dlss_active());
        assert!(!gfx.dlss_available());
        assert_eq!(gfx.internal_size(), gfx.size);
        assert_eq!(gfx.targets.depth.texture().sample_count(), 4);
    }

    #[test]
    #[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
    #[ignore = "benötigt das lokale DLSS-SDK und eine RTX-GPU"]
    fn dlss_can_be_enabled_and_disabled_across_resizes_and_profiles() {
        let _sdk = upscale::DLSS_TEST.lock().unwrap();
        let play = crate::Play::new(false, true);
        let mut gfx = Renderer::create(
            &Gpu::new(true),
            None,
            [1280, 720],
            Some(Quality::Hoch),
            false,
            Details::default(),
            |_| crate::world::city(&play.route),
        )
        .unwrap();
        let draw = |gfx: &mut Renderer| {
            let output = gfx.canvas().create_view(&Default::default());
            let encoder = play.draw(gfx, &output);
            gfx.queue.submit([encoder.finish()]);
            gfx.device.poll(PollType::wait_indefinitely()).unwrap();
        };
        assert!(gfx.dlss_available());
        assert!(!gfx.dlss_active());
        gfx.resize([960, 540]);
        assert!(!gfx.dlss_active());
        gfx.apply_graphics(&play.route, Quality::Hoch, true, Details::default());
        draw(&mut gfx);
        assert!(gfx.dlss_active());
        assert!(gfx.internal_size()[0] < 960);
        let custom = Details {
            msaa: Some(true),
            shadows: Some(Shadows::Off),
            reflections: Some(Reflections::Quarter),
            distance: Some(Distance::M160),
            ..Default::default()
        };
        gfx.apply_graphics(&play.route, Quality::Hoch, true, custom);
        draw(&mut gfx);
        assert!(gfx.dlss_active());
        assert_eq!(gfx.pipes.samples, 1);
        assert_eq!(gfx.sun.texture().width(), 1);
        assert_eq!(
            gfx.targets.mirror.texture().width(),
            gfx.internal_size()[0] / 4
        );
        gfx.resize([512, 288]);
        assert!(!gfx.dlss_available());
        assert!(!gfx.dlss_active());
        assert_eq!(gfx.pipes.samples, 4);
        assert_eq!(gfx.effects.distance, 160);
        draw(&mut gfx);
        gfx.resize([1280, 720]);
        draw(&mut gfx);
        assert!(gfx.dlss_active());
        gfx.apply_graphics(&play.route, Quality::Mittel, true, Details::default());
        assert!(gfx.dlss_available());
        assert!(!gfx.dlss_active());
        draw(&mut gfx);
        gfx.apply_graphics(&play.route, Quality::Hoch, true, Details::default());
        draw(&mut gfx);
        assert!(gfx.dlss_active());
        gfx.apply_graphics(&play.route, Quality::Hoch, false, Details::default());
        gfx.resize([960, 540]);
        draw(&mut gfx);
        assert!(!gfx.dlss_active());
        assert_eq!(gfx.internal_size(), [960, 540]);
    }

    #[test]
    #[cfg(all(feature = "dlss", target_os = "linux", target_arch = "x86_64"))]
    #[ignore = "benötigt das lokale DLSS-SDK und eine RTX-GPU"]
    fn dlss_stabilises_both_edges_of_a_stationary_sign() {
        let _sdk = upscale::DLSS_TEST.lock().unwrap();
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
    #[test]
    fn paint_stays_stable_during_parallel_camera_motion() {
        // Kamera und lackierte Flächen bewegen sich gemeinsam. Nur der Ort in
        // der Welt ändert sich, nicht der Einfallswinkel der fernen Lichtquelle.
        let mut bus = crate::Play::new(false, true).game.bus;
        bus.heading = 0.;
        bus.rear_heading = 0.;
        let mut paint = Mesh::default();
        let mut previous: Option<Vec<u8>> = None;
        let mut jumps = 0;
        let mut samples = 0;
        let mut gfx = Renderer::create(
            &instance(),
            None,
            [480, 270],
            Some(Quality::Ultra),
            false,
            Details {
                shadows: Some(Shadows::Off),
                reflections: Some(Reflections::Off),
                ..Default::default()
            },
            |_| Mesh::default(),
        )
        .unwrap();
        let image = gfx.canvas();
        let output = image.create_view(&Default::default());
        for frame in 0..24 {
            bus.pos = glam::vec2(frame as f32 * 0.1, 0.);
            paint.vertices.clear();
            crate::vehicle::draw(&mut paint, &bus, 0., false, false, 0.);
            paint.vertices.retain(|v| matches!(v.color >> 24, 9 | 10));
            assert!(paint.vertices.len() > 300);
            let target = Vec3::new(bus.pos.x, 1.9, 14.);
            let view = View {
                eye: target + Vec3::new(2.2, 0.3, 4.2),
                target,
                fov: 50_f32.to_radians(),
            };
            let encoder = gfx.draw(&output, view, &paint, None);
            let pixels = read_frame(&gfx, encoder, &image, "lack");
            if let Some(last) = previous {
                for (a, b) in pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(last.as_chunks::<4>().0)
                {
                    jumps += usize::from((0..3).any(|k| a[k].abs_diff(b[k]) > 1));
                    samples += 1;
                }
            }
            previous = Some(pixels);
        }
        println!("{jumps}/{samples} deutliche Helligkeitssprünge");
        assert!(jumps * 1000 < samples);
    }
    #[test]
    fn roof_filter_suppresses_subpixel_flicker() {
        use crate::vehicle::{Appearance, Suspension};
        // Kamera um einen Bruchteil eines Pixels bewegen. Innenfläche und
        // Gehäuse getrennt auswerten, auch nach einem Wechsel der Auflösung.
        for (width, height, half_w, half_h, shift) in
            [(480, 270, 10, 15, 0.008), (1280, 720, 76, 45, 0.003)]
        {
            let mut bus = crate::Play::new(false, true).game.bus;
            bus.heading = 0.;
            bus.rear_heading = 0.;
            let mut roof = Mesh::default();
            let mut previous: Option<Vec<u8>> = None;
            let mut jumps = 0;
            let mut samples = 0;
            let mut gfx = Renderer::create(
                &instance(),
                None,
                [width, height],
                Some(Quality::Ultra),
                false,
                Details {
                    shadows: Some(if width == 480 {
                        Shadows::Off
                    } else {
                        Shadows::High
                    }),
                    reflections: Some(Reflections::Off),
                    ..Default::default()
                },
                |_| Mesh::default(),
            )
            .unwrap();
            let image = gfx.canvas();
            let output = image.create_view(&Default::default());
            for frame in 0..24 {
                bus.pos = glam::vec2(frame as f32 * 0.1, 0.);
                if width > 480 && (frame == 8 || frame == 16) {
                    gfx.rescale(if frame == 8 { 0.83 } else { 1. });
                }
                roof.vertices.clear();
                Suspension::default().render(
                    &mut roof,
                    &bus,
                    Appearance {
                        fine: true,
                        ..Default::default()
                    },
                );

                assert!(roof.vertices.len() > 300);
                let target = Vec3::new(bus.pos.x + (frame % 2) as f32 * shift, 3.25, 10.56);
                let view = View {
                    eye: target + Vec3::new(0., 4.4, 7.),
                    target,
                    fov: 50_f32.to_radians(),
                };
                let encoder = gfx.draw(&output, view, &roof, None);
                let pixels = read_frame(&gfx, encoder, &image, "dach");
                if let Some(last) = previous {
                    for (i, (a, b)) in pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(last.as_chunks::<4>().0)
                        .enumerate()
                    {
                        let (w, h) = (width as usize, height as usize);
                        if (i % w).abs_diff(w / 2) >= half_w || (i / w).abs_diff(h / 2) >= half_h {
                            continue;
                        }
                        jumps += usize::from((0..3).any(|k| a[k].abs_diff(b[k]) > 16));
                        samples += 1;
                    }
                }
                previous = Some(pixels);
            }
            println!("{jumps}/{samples} deutliche Helligkeitssprünge");
            assert!(jumps * 100 < samples);
        }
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
    #[cfg(target_os = "macos")]
    #[test]
    fn metalfx_preserves_output_across_a_camera_cut_and_resize() {
        let play = crate::Play::new(false, true);
        let mut gfx = Renderer::for_route(
            &instance(),
            None,
            [1280, 720],
            &play.route,
            Some(Quality::Hoch),
        )
        .unwrap();
        for size in [[1280, 720], [960, 540]] {
            gfx.resize(size);
            gfx.scale_world(0.75, true);
            assert!(!gfx.dlss_active());
            assert!(gfx.targets.temporal.is_some());
            let image = gfx.canvas();
            for frame in 0..4 {
                if frame == 2 {
                    gfx.previous = None;
                }
                let enc = play.draw(&mut gfx, &image.create_view(&Default::default()));
                let pixels = read_frame(&gfx, enc, &image, "metalfx");
                assert!(gfx.up.metal.is_some());
                assert!(
                    pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| p[1] > 40)
                        .count()
                        > pixels.len() / 40
                );
            }
            gfx.rescale(1.);
            assert!(gfx.targets.temporal.is_none());
            assert_eq!(gfx.pipes.samples, 4);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn native_reflections_change_the_street_and_switch_back() {
        let play = crate::Play::new(false, true);
        let mut gfx = Renderer::for_route(
            &instance(),
            None,
            [960, 540],
            &play.route,
            Some(Quality::Hoch),
        )
        .unwrap();
        let image = gfx.canvas();
        let draw = |g: &mut Renderer| {
            let enc = play.draw(g, &image.create_view(&Default::default()));
            read_frame(g, enc, &image, "rays")
        };
        let raster = draw(&mut gfx);
        gfx.enable_rays(&play.route);
        let traced = draw(&mut gfx);
        assert!(gfx.tracing());
        assert!(
            raster
                .iter()
                .zip(traced)
                .filter(|(a, b)| a.abs_diff(*b) > 3)
                .count()
                > 100
        );
        gfx.set_rays(false);
        let restored = draw(&mut gfx);
        assert!(raster.iter().zip(restored).all(|(a, b)| a.abs_diff(b) <= 1));
    }

    #[test]
    fn adapting_the_city_preserves_the_window_and_hud_dimensions() {
        let mut renderer = Renderer::new(&instance(), None, [640, 360], &Mesh::default()).unwrap();
        renderer.rescale(0.85);
        assert_eq!(renderer.targets.internal, [544, 306]);
        renderer.rescale(0.70);
        assert_eq!(renderer.targets.internal, [448, 252]);
        let target = renderer.targets.hdr.clone();
        renderer.rescale(0.70);
        assert_eq!(renderer.targets.hdr, target);
        assert_eq!(renderer.size, [640, 360]);
        assert_eq!(renderer.canvas().width(), 640);
        renderer.resize([960, 540]);
        assert_eq!(renderer.targets.internal, [960, 540]);
    }

    #[test]
    fn relief_modulates_sunlight_without_a_mirror() {
        let mut road = Mesh::default();
        road.quad(
            Vec3::new(-8., 0., 6.),
            Vec3::new(8., 0., 6.),
            Vec3::new(8., 0., -8.),
            Vec3::new(-8., 0., -8.),
            16 << 24 | 0x888888,
        );
        let mut gfx = Renderer::new(&instance(), None, [320, 180], &road).unwrap();
        gfx.apply_graphics(
            &Route::vienna(),
            Quality::Hoch,
            false,
            Details {
                reflections: Some(Reflections::Off),
                ..Default::default()
            },
        );
        assert_eq!(gfx.effects.mirror, 0);
        let image = gfx.canvas();
        let mut draw = |relief| {
            gfx.lighting.relief = relief;
            let enc = gfx.draw(
                &image.create_view(&Default::default()),
                View {
                    eye: Vec3::new(0., 2., 3.),
                    target: Vec3::ZERO,
                    fov: 0.96,
                },
                &Mesh::default(),
                None,
            );
            read_frame(&gfx, enc, &image, "relief")
        };
        let flat = draw(Vec3::ZERO);
        let lit = draw(Vec3::ONE);
        let different = flat
            .as_chunks::<4>()
            .0
            .iter()
            .zip(lit.as_chunks::<4>().0)
            .filter(|(a, b)| a[1].abs_diff(b[1]) >= 2)
            .count();
        assert!(
            different > 500,
            "Flacher Granit, nur {different} veränderte Pixel"
        );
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
    #[test]
    fn halt_changes_from_yellow_to_green_on_both_road_surfaces() {
        for material in [2, 16] {
            let mut road = Mesh::default();
            road.quad(
                Vec3::new(-8., 0., 12.),
                Vec3::new(8., 0., 12.),
                Vec3::new(8., 0., -12.),
                Vec3::new(-8., 0., -12.),
                (material << 24) | 0x747477,
            );
            let mut renderer = Renderer::new(&instance(), None, [320, 240], &road).unwrap();
            let image = renderer.canvas();
            let mut draw = |inside| {
                let view = View {
                    eye: Vec3::new(0., 15., 7.),
                    target: Vec3::ZERO,
                    fov: 1.,
                };
                let zone = StopZone {
                    center: glam::Vec2::ZERO,
                    forward: glam::Vec2::NEG_Y,
                };
                let encoder = renderer.draw(
                    &image.create_view(&Default::default()),
                    view,
                    &Mesh::default(),
                    Some((zone, inside)),
                );
                read_frame(&renderer, encoder, &image, "haltezone")
            };
            let (before, after) = (draw(false), draw(true));
            let changed = before
                .as_chunks::<4>()
                .0
                .iter()
                .zip(after.as_chunks::<4>().0)
                .filter(|(a, b)| a[0] > a[1] && b[1] > b[0].saturating_add(35))
                .count();
            assert!(
                changed > 1400,
                "Belag {material}, nur {changed} Markierungspixel"
            );
        }
    }
}
