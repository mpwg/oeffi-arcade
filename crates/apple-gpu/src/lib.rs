// SPDX-License-Identifier: AGPL-3.0-or-later
//! Native Metal-Aufrufe bleiben hinter der sicheren Schnittstelle dieses Crates.
#![cfg(target_os = "macos")]

use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal::{MTLPixelFormat as Format, MTLTexture};
use objc2_metal_fx::{
    MTLFXTemporalScaler, MTLFXTemporalScalerBase, MTLFXTemporalScalerDescriptor as Descriptor,
};
use wgpu::{hal::api::Metal, *};

pub struct Temporal {
    scaler: Retained<ProtocolObject<dyn MTLFXTemporalScaler>>,
    input: [u32; 2],
    output: [u32; 2],
    device: Device,
    queue: Queue,
}

impl Temporal {
    pub fn new(device: &Device, queue: &Queue, input: [u32; 2], output: [u32; 2]) -> Option<Self> {
        if input.contains(&0)
            || (0..2).any(|i| input[i] > output[i] || output[i] > input[i].saturating_mul(2))
        {
            return None;
        }
        // SAFETY: Das Gerät bleibt während der Erzeugung ausgeliehen. MetalFX
        // übernimmt keine Eigentümerschaft an den wgpu-Handles.
        let scaler = unsafe {
            let hal = device.as_hal::<Metal>()?;
            let gpu = hal.raw_device();
            if !Descriptor::supportsDevice(gpu) {
                return None;
            }
            let d = Descriptor::new();
            d.setInputWidth(input[0] as _);
            d.setInputHeight(input[1] as _);
            d.setOutputWidth(output[0] as _);
            d.setOutputHeight(output[1] as _);
            d.setColorTextureFormat(Format::RGBA16Float);
            d.setOutputTextureFormat(Format::RGBA16Float);
            d.setDepthTextureFormat(Format::Depth32Float);
            d.setMotionTextureFormat(Format::RG16Float);
            d.setAutoExposureEnabled(true);
            d.newTemporalScalerWithDevice(gpu)?
        };
        Some(Self {
            scaler,
            input,
            output,
            device: device.clone(),
            queue: queue.clone(),
        })
    }
    pub fn input(&self) -> [u32; 2] {
        self.input
    }

    pub fn encode(
        &mut self,
        scene: &mut CommandEncoder,
        views: [&TextureView; 4],
        jitter: [f32; 2],
        reset: bool,
    ) -> bool {
        let textures = views.map(|v| v.texture());
        let formats = [
            TextureFormat::Rgba16Float,
            TextureFormat::Depth32Float,
            TextureFormat::Rg16Float,
            TextureFormat::Rgba16Float,
        ];
        for (i, t) in textures.iter().enumerate() {
            let size = if i == 3 { self.output } else { self.input };
            if t.format() != formats[i]
                || [t.width(), t.height()] != size
                || t.sample_count() != 1
                || t.depth_or_array_layers() != 1
            {
                return false;
            }
        }
        if textures[0] == textures[3] {
            return false;
        }
        let mut native = self.device.create_command_encoder(&Default::default());
        let s = &self.scaler;
        // SAFETY: Pro Textur jeweils nur eine HAL-Sperre halten. Die eigenen
        // Metal-Referenzen leben bis zur Aufnahme. Keine wgpu-Ressource wird
        // zerstört. Der separate Encoder wird nur von MetalFX beschrieben.
        let ok = unsafe {
            let [Some(a), Some(b), Some(c), Some(d)] = textures.map(|t| {
                let hal = t.as_hal::<Metal>()?;
                Some(objc2::Message::retain(hal.raw_handle()))
            }) else {
                return false;
            };
            let [color, depth, motion, out] = [&*a, &*b, &*c, &*d];
            if !color.usage().contains(s.colorTextureUsage())
                || !depth.usage().contains(s.depthTextureUsage())
                || !motion.usage().contains(s.motionTextureUsage())
                || !out.usage().contains(s.outputTextureUsage())
            {
                return false;
            }
            native.as_hal_mut::<Metal, _, _>(|hal| {
                let Some(cmd) = hal.and_then(|e| e.raw_command_buffer()) else {
                    return false;
                };
                s.setColorTexture(Some(color));
                s.setDepthTexture(Some(depth));
                s.setMotionTexture(Some(motion));
                s.setOutputTexture(Some(out));
                s.setInputContentWidth(self.input[0] as _);
                s.setInputContentHeight(self.input[1] as _);
                s.setMotionVectorScaleX(1.);
                s.setMotionVectorScaleY(1.);
                s.setDepthReversed(false);
                s.setReset(reset);
                s.setJitterOffsetX(-jitter[0]);
                s.setJitterOffsetY(-jitter[1]);
                s.encodeToCommandBuffer(cmd);
                true
            })
        };
        if !ok {
            return false;
        }
        // wgpu verfolgt die nativen Zugriffe nicht. Daher Ausgabe vor dem
        // ersten Lesen initialisieren und die Abfolge explizit festlegen.
        if reset {
            let _clear = scene.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: views[3],
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        scene.transition_resources(
            std::iter::empty(),
            textures
                .into_iter()
                .enumerate()
                .map(|(i, texture)| TextureTransition {
                    texture,
                    selector: None,
                    state: if i == 3 {
                        TextureUses::STORAGE_READ_WRITE
                    } else {
                        TextureUses::RESOURCE
                    },
                }),
        );
        let next = self.device.create_command_encoder(&Default::default());
        self.queue
            .submit([std::mem::replace(scene, next).finish(), native.finish()]);
        true
    }
}

mod rays;
pub use rays::Rays;
