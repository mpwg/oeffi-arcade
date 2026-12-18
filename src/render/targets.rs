use super::*;
use passes::{Passes, group};

/// Nur beim Wechsel der Auflösung oder des Upscalers neu erzeugen.
pub(super) struct Targets {
    pub internal: [u32; 2],
    pub hdr: TextureView,
    pub multi: Option<TextureView>,
    pub depth: TextureView,
    pub temporal: Option<Temporal>,
    pub mirror: TextureView,
    pub mirror_depth: TextureView,
    pub scene: BindGroup,
    pub finish: BindGroup,
}

pub(super) struct Temporal {
    pub velocity: TextureView,
    pub output: TextureView,
    pub moving: BindGroup,
    pub finish: BindGroup,
}

impl Targets {
    pub fn new(
        device: &Device,
        p: &Passes,
        uniform: &Buffer,
        sun: &TextureView,
        settings: Quality,
        size: [u32; 2],
        dlss: Option<[u32; 2]>,
    ) -> Self {
        let internal = dlss.unwrap_or_else(|| settings.internal(size));
        let samples = if dlss.is_some() {
            1
        } else {
            settings.samples()
        };
        let sampled = TextureUsages::TEXTURE_BINDING;
        let view = |size, fmt, samples, extra| {
            texture(device, size, fmt, samples, extra).create_view(&Default::default())
        };
        let hdr = view(internal, HDR, 1, sampled);
        let multi = (samples > 1).then(|| view(internal, HDR, samples, TextureUsages::empty()));
        let depth = view(
            internal,
            DEPTH,
            samples,
            if dlss.is_some() {
                sampled
            } else {
                TextureUsages::empty()
            },
        );
        let small = if settings.reflect() {
            internal.map(|x| (x / 2).max(1))
        } else {
            [1, 1]
        };
        let mirror = view(small, HDR, 1, sampled);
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
            group(
                device,
                pipe,
                &[
                    uniform.as_entire_binding(),
                    BindingResource::TextureView(sun),
                    BindingResource::Sampler(&shadow),
                    BindingResource::TextureView(&mirror),
                    BindingResource::Sampler(&linear),
                ],
            )
        };
        let scene = scene_group(&p.scene);
        let finish_group = |input: &TextureView| {
            let resources = [
                BindingResource::TextureView(input),
                BindingResource::Sampler(&linear),
                BindingResource::TextureView(&hdr),
            ];
            group(
                device,
                &p.post,
                &resources[..if settings == Quality::Tablet { 2 } else { 3 }],
            )
        };
        let finish = finish_group(&hdr);
        let temporal = p.moving.as_ref().map(|moving| {
            let velocity = view(internal, TextureFormat::Rg16Float, 1, sampled);
            let output = view(size, HDR, 1, sampled | TextureUsages::STORAGE_BINDING);
            let finish = finish_group(&output);
            Temporal {
                velocity,
                output,
                moving: scene_group(moving),
                finish,
            }
        });
        Self {
            internal,
            hdr,
            multi,
            depth,
            temporal,
            mirror,
            mirror_depth,
            scene,
            finish,
        }
    }
}
