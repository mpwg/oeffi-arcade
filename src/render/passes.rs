// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;

pub(super) struct Passes {
    pub samples: u32,
    pub mobile: bool,
    pub materials: TextureView,
    pub repeat: Sampler,
    pub cast: CameraPass,
    pub scene: RenderPipeline,
    pub moving: Option<RenderPipeline>,
    pub mirror: Option<CameraPass>,
    pub sky: CameraPass,
    pub post: RenderPipeline,
    pub bloom: Option<RenderPipeline>,
}

/// Kamera und Oberflächen bleiben bei Größenänderungen gültig.
pub(super) struct CameraPass {
    pipeline: RenderPipeline,
    camera: BindGroup,
}

impl CameraPass {
    pub fn bind(&self, pass: &mut RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.camera, &[]);
    }
}

impl Passes {
    pub fn new(
        device: &Device,
        format: TextureFormat,
        settings: Quality,
        effects: Effects,
        uniform: &Buffer,
        temporal: bool,
        materials: &TextureView,
    ) -> Self {
        let samples = if temporal { 1 } else { effects.samples };
        let mobile =
            cfg!(target_os = "android") && settings == Quality::Tablet && effects.mirror == 0;
        let shader = device.create_shader_module(include_wgsl!("../city.wgsl"));
        let layout = VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Uint32,3=>Float32x2],
        };
        let last = VertexBufferLayout {
            array_stride: 12,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![4=>Float32x3],
        };
        let pipeline = |vs: &str, fs: &str, sky: bool, main: bool| {
            let mut targets = vec![];
            if vs != "shadow_depth" {
                targets.push(Some(ColorTargetState::from(if main && mobile {
                    TextureFormat::Rgba8Unorm
                } else {
                    HDR
                })));
                if main && temporal {
                    targets.push(Some(ColorTargetState::from(TextureFormat::Rg16Float)));
                }
            }
            let mut buffers = vec![];
            if !sky {
                buffers.push(Some(layout.clone()));
            }
            if vs == "moving" {
                buffers.push(Some(last.clone()));
            }
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout: None,
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                primitive: Default::default(),
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(!sky),
                    depth_compare: Some(if main && mobile {
                        CompareFunction::GreaterEqual
                    } else {
                        CompareFunction::LessEqual
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: MultisampleState {
                    count: if main { samples } else { 1 },
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        };
        let (vs, fs) = if mobile && effects.shadow == 0 {
            ("vertex_tablet", "pixel_tablet")
        } else if mobile {
            ("vertex", "pixel_mobile")
        } else if temporal {
            ("vertex", "pixel_temporal")
        } else {
            ("vertex", "pixel")
        };
        let scene = pipeline(vs, fs, false, true);
        let moving = temporal.then(|| pipeline("moving", "pixel_temporal", false, true));
        let sky = pipeline(
            if mobile {
                "sky_vertex_tablet"
            } else {
                "sky_vertex"
            },
            if mobile {
                "sky_mobile"
            } else if temporal {
                "sky_temporal"
            } else {
                "sky"
            },
            true,
            true,
        );
        let mirror =
            (effects.mirror != 0).then(|| pipeline("mirror", "mirror_pixel", false, false));
        let cast = pipeline("shadow_depth", "cutout", false, false);
        let post_shader = device.create_shader_module(include_wgsl!("../finish.wgsl"));
        let fullscreen = |name: &str, format: TextureFormat| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(name),
                layout: None,
                vertex: VertexState {
                    module: &post_shader,
                    entry_point: Some("fullscreen"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(FragmentState {
                    module: &post_shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState::from(format))],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let repeat = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp: if settings == Quality::Ultra {
                8
            } else if settings == Quality::Hoch {
                4
            } else {
                1
            },
            ..Default::default()
        });
        let with_material = |pipeline| CameraPass {
            camera: group(
                device,
                &pipeline,
                &[
                    uniform.as_entire_binding(),
                    BindingResource::TextureView(materials),
                    BindingResource::Sampler(&repeat),
                ],
            ),
            pipeline,
        };
        let with_camera = |pipeline| CameraPass {
            camera: group(device, &pipeline, &[uniform.as_entire_binding()]),
            pipeline,
        };
        Self {
            samples,
            mobile,
            cast: with_material(cast),
            scene,
            moving,
            mirror: mirror.map(with_material),
            materials: materials.clone(),
            repeat,
            sky: with_camera(sky),
            post: fullscreen(
                if mobile {
                    "mobile"
                } else if settings == Quality::Tablet {
                    "portable"
                } else {
                    "cinema"
                },
                format,
            ),
            bloom: (settings != Quality::Tablet).then(|| fullscreen("highlights", HDR)),
        }
    }
}

pub(super) fn group(
    device: &Device,
    pipe: &RenderPipeline,
    resources: &[BindingResource<'_>],
) -> BindGroup {
    let entries = resources
        .iter()
        .enumerate()
        .map(|(i, r)| BindGroupEntry {
            binding: i as u32,
            resource: r.clone(),
        })
        .collect::<Vec<_>>();
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &entries,
    })
}

pub(super) fn attachment<'a>(
    view: &'a TextureView,
    resolve: Option<&'a TextureView>,
) -> Option<RenderPassColorAttachment<'a>> {
    Some(RenderPassColorAttachment {
        view,
        resolve_target: resolve,
        ops: Operations {
            load: LoadOp::Clear(Color::TRANSPARENT),
            store: if resolve.is_some() {
                StoreOp::Discard
            } else {
                StoreOp::Store
            },
        },
        depth_slice: None,
    })
}
pub(super) fn depth(
    view: &TextureView,
    read: bool,
    clear: f32,
) -> Option<RenderPassDepthStencilAttachment<'_>> {
    Some(RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations {
            load: LoadOp::Clear(clear),
            store: if read {
                StoreOp::Store
            } else {
                StoreOp::Discard
            },
        }),
        stencil_ops: None,
    })
}
