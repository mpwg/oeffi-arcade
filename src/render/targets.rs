// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use passes::{Passes, group};

/// Nur beim Wechsel von Profil, Auflösung oder Upscaler neu erzeugen.
pub(super) struct Targets {
    pub internal: [u32; 2],
    pub highlights: Option<(TextureView, BindGroup)>,
    pub hdr: TextureView,
    pub multi: Option<TextureView>,
    pub depth: TextureView,
    pub temporal: Option<Temporal>,
    #[cfg(target_os = "macos")]
    pub mirror_ready: std::cell::Cell<bool>,
    pub mirror: TextureView,
    pub mirror_depth: TextureView,
    pub scene: BindGroup,
    pub finish: BindGroup,
}

pub(super) struct Temporal {
    pub velocity: TextureView,
    pub output: TextureView,
    pub moving: BindGroup,
    pub bloom: BindGroup,
    pub finish: BindGroup,
}

impl Targets {
    pub fn new(
        device: &Device,
        p: &Passes,
        uniform: &Buffer,
        sun: &TextureView,
        effects: Effects,
        size: [u32; 2],
        internal: [u32; 2],
    ) -> Self {
        let temporal = p.moving.is_some();
        let samples = p.samples;
        let sampled = TextureUsages::TEXTURE_BINDING;
        let view = |size, fmt, samples, extra| {
            texture(device, size, fmt, samples, extra).create_view(&Default::default())
        };
        let scene_format = if p.mobile {
            TextureFormat::Rgba8Unorm
        } else {
            HDR
        };
        let hdr = view(internal, scene_format, 1, sampled);
        let multi =
            (samples > 1).then(|| view(internal, scene_format, samples, TextureUsages::empty()));
        let depth = view(
            internal,
            DEPTH,
            samples,
            if temporal {
                sampled
            } else {
                TextureUsages::empty()
            },
        );
        let small = effects.mirror_size(internal).unwrap_or([1, 1]);
        let mirror = view(
            small,
            HDR,
            1,
            if cfg!(target_os = "macos") {
                sampled | TextureUsages::STORAGE_BINDING
            } else {
                sampled
            },
        );
        // Der native Metal-Pass schreibt außerhalb von wgpu. Das Ziel muss
        // vor seinem ersten Einsatz als initialisiert gelten.
        #[cfg(target_os = "macos")]
        let mirror_ready = std::cell::Cell::new(false);
        let mirror_depth = view(small, DEPTH, 1, TextureUsages::empty());
        let linear = device.create_sampler(&SamplerDescriptor {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let shadow = device.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let scene_group = |pipe: &RenderPipeline| {
            let resources = [
                uniform.as_entire_binding(),
                BindingResource::TextureView(&p.materials),
                BindingResource::Sampler(&p.repeat),
                BindingResource::TextureView(sun),
                BindingResource::Sampler(&shadow),
                BindingResource::TextureView(&mirror),
                BindingResource::Sampler(&linear),
            ];
            let bindings = if !p.mobile {
                7
            } else if effects.shadow != 0 {
                5
            } else {
                3
            };
            group(device, pipe, &resources[..bindings])
        };
        let scene = scene_group(&p.scene);
        let bloom_group = |pipeline: &RenderPipeline, input: &TextureView| {
            group(
                device,
                pipeline,
                &[
                    BindingResource::TextureView(input),
                    BindingResource::Sampler(&linear),
                ],
            )
        };
        let highlights = p.bloom.as_ref().map(|pipeline| {
            let source = if temporal { size } else { internal };
            let buffer = view(source.map(|x| x.div_ceil(4)), HDR, 1, sampled);
            (buffer, bloom_group(pipeline, &hdr))
        });
        let finish_group = |input: &TextureView| {
            let mut resources = vec![
                BindingResource::TextureView(input),
                BindingResource::Sampler(&linear),
            ];
            if let Some((bright, _)) = &highlights {
                resources.push(BindingResource::TextureView(&hdr));
                resources.push(BindingResource::TextureView(bright));
                resources.push(uniform.as_entire_binding());
            }
            group(device, &p.post, &resources)
        };
        let finish = finish_group(&hdr);
        let temporal = p.moving.as_ref().map(|moving| {
            let velocity = view(internal, TextureFormat::Rg16Float, 1, sampled);
            let output = view(size, HDR, 1, sampled | TextureUsages::STORAGE_BINDING);
            let finish = finish_group(&output);
            let bloom = bloom_group(
                p.bloom.as_ref().expect("DLSS benötigt Profil Hoch"),
                &output,
            );
            Temporal {
                velocity,
                output,
                moving: scene_group(moving),
                bloom,
                finish,
            }
        });
        Self {
            internal,
            highlights,
            hdr,
            multi,
            depth,
            temporal,
            #[cfg(target_os = "macos")]
            mirror_ready,
            mirror,
            mirror_depth,
            scene,
            finish,
        }
    }
}
