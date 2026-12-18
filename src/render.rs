mod visibility;
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use oeffi_arcade::{
    game::StopZone,
    mesh::{Mesh, Vertex},
};
use wgpu::{util::DeviceExt, *};

const MSAA: u32 = 4;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
type SceneUniform = [[f32; 4]; 16];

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
    uniform: Buffer,
    scene: RenderPipeline,
    sky: RenderPipeline,
    cast: RenderPipeline,
    camera: BindGroup,
    light: BindGroup,
    sun_map: TextureView,
    color: TextureView,
    depth: TextureView,
    city: Batch,
    indices: Buffer,
    blocks: Vec<visibility::Block>,
    objects: Batch,
    pub size: [u32; 2],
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

fn attachment(device: &Device, size: [u32; 2], format: TextureFormat) -> TextureView {
    texture(device, size, format, MSAA, TextureUsages::empty()).create_view(&Default::default())
}

pub fn instance() -> Instance {
    Instance::new(&InstanceDescriptor {
        backends: Backends::VULKAN,
        ..Default::default()
    })
}
impl Renderer {
    pub fn new(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
        size: [u32; 2],
        city: &Mesh,
    ) -> Result<Self> {
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .context("Kein passendes Vulkan-Gerät gefunden")?;
        let info = adapter.get_info();
        println!("Öffi Arcade · {} · {:?}", info.name, info.backend);
        let format = match surface {
            None => TextureFormat::Rgba8Unorm,
            Some(s) => s
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
                .context("Kein 8-Bit-Fensterformat")?,
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))?;
        let shader = device.create_shader_module(include_wgsl!("city.wgsl"));
        let layout = VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Uint32,3=>Float32x2],
        };
        let pipeline = |vs: &str, fs: Option<&str>, sky: bool| {
            let targets = [Some(ColorTargetState::from(format))];
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout: None,
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: if sky {
                        &[]
                    } else {
                        std::slice::from_ref(&layout)
                    },
                },
                fragment: fs.map(|name| FragmentState {
                    module: &shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: if vs == "shadow_depth" { &[] } else { &targets },
                }),
                primitive: Default::default(),
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: !sky,
                    depth_compare: CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: MultisampleState {
                    count: if vs != "shadow_depth" { MSAA } else { 1 },
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        };
        let scene = pipeline("vertex", Some("pixel"), false);
        let sky = pipeline("sky_vertex", Some("sky"), true);
        let cast = pipeline("shadow_depth", Some("cutout"), false);
        let uniform = device.create_buffer(&BufferDescriptor {
            label: None,
            size: size_of::<SceneUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sun_map = texture(
            &device,
            [2048, 2048],
            DEPTH,
            1,
            TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let u = BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        };
        let light = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &cast.get_bind_group_layout(0),
            entries: std::slice::from_ref(&u),
        });
        let camera = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &scene.get_bind_group_layout(0),
            entries: &[
                u,
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&sun_map),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let color = attachment(&device, size, format);
        let depth = attachment(&device, size, DEPTH);
        let (indices, blocks) = visibility::partition(city);
        let indices = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Stadtblöcke"),
            contents: bytemuck::cast_slice(&indices),
            usage: BufferUsages::INDEX,
        });
        let city = Batch::new(&device, city);
        let objects = Batch::new(&device, &Mesh::default());
        Ok(Self {
            hud: crate::hud::Hud::new(&device, format),
            device,
            queue,
            format,
            uniform,
            scene,
            sky,
            cast,
            camera,
            light,
            sun_map,
            color,
            depth,
            city,
            indices,
            blocks,
            objects,
            size,
        })
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size != self.size {
            self.color = attachment(&self.device, size, self.format);
            self.depth = attachment(&self.device, size, DEPTH);
            self.size = size;
        }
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
        let [w, h] = self.size;
        let vp = Mat4::perspective_rh(view.fov, w as f32 / h as f32, 0.07, 400.)
            * Mat4::look_at_rh(view.eye, view.target, Vec3::Y);
        let sun = Vec3::new(-0.45, 0.87, -0.23).normalize();
        let focus = view.target.with_y(0.);
        let shadow = Mat4::orthographic_rh(-78., 78., -78., 78., 1., 250.)
            * Mat4::look_at_rh(focus + sun * 116., focus, Vec3::Y);
        let mut matrix = SceneUniform::default();
        matrix[0..4].copy_from_slice(&vp.to_cols_array_2d());
        matrix[4..8].copy_from_slice(&vp.inverse().to_cols_array_2d());
        matrix[8..12].copy_from_slice(&shadow.to_cols_array_2d());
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
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&matrix));
        let sun_vp = shadow;
        for shadow in [true, false] {
            let colors = [Some(RenderPassColorAttachment {
                view: &self.color,
                resolve_target: Some(output),
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Discard,
                },
                depth_slice: None,
            })];
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: if shadow { &[] } else { &colors },
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: if shadow { &self.sun_map } else { &self.depth },
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(if shadow { &self.cast } else { &self.scene });
            pass.set_bind_group(0, if shadow { &self.light } else { &self.camera }, &[]);
            pass.set_vertex_buffer(0, self.city.vertices.slice(..));
            pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
            for block in &self.blocks {
                if block.visible(if shadow { sun_vp } else { vp }) {
                    pass.draw_indexed(block.range.clone(), 0, 0..1);
                }
            }
            self.objects.draw(&mut pass);
            if !shadow {
                pass.set_pipeline(&self.sky);
                let sky_group = self.device.create_bind_group(&BindGroupDescriptor {
                    label: None,
                    layout: &self.sky.get_bind_group_layout(0),
                    entries: &[BindGroupEntry {
                        binding: 0,
                        resource: self.uniform.as_entire_binding(),
                    }],
                });
                pass.set_bind_group(0, &sky_group, &[]);
                pass.draw(0..3, 0..1);
            }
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
        let path = std::env::temp_dir().join(format!("oeffi-laub-{}.png", std::process::id()));
        renderer.save(enc, &image, path.to_str().unwrap()).unwrap();
        let mut reader =
            png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()))
                .read_info()
                .unwrap();
        let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut bytes).unwrap();
        std::fs::remove_file(path).unwrap();
        let leaf = bytes
            .chunks_exact(4)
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
        let path = std::env::temp_dir().join(format!("oeffi-wand-{}.png", std::process::id()));
        renderer.save(enc, &image, path.to_str().unwrap()).unwrap();
        let mut reader =
            png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()))
                .read_info()
                .unwrap();
        let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut bytes).unwrap();
        std::fs::remove_file(path).unwrap();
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
