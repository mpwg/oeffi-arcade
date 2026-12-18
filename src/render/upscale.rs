// SPDX-License-Identifier: AGPL-3.0-or-later
//! Optionaler Zugang zum NVIDIA-SDK über die sichere Schnittstelle von dlss_wgpu.
use anyhow::Result;
use dlss_wgpu::{
    DlssFeatureFlags as Flags, DlssPerfQualityMode, DlssSdk, FeatureSupport,
    super_resolution::{
        DlssSuperResolution, DlssSuperResolutionExposure, DlssSuperResolutionRenderParameters,
    },
};
use std::sync::{Arc, Mutex};
use wgpu::{Adapter, CommandEncoder, Device, Instance, Queue, TextureView};
const PROJECT: uuid::Uuid = uuid::uuid!("c9373514-3ab3-46c1-992b-ac88e22ee36b");

pub struct Gpu {
    pub instance: Instance,
    support: Option<FeatureSupport>,
}

impl Gpu {
    pub fn new(enable: bool) -> Self {
        let desc = super::descriptor();
        if enable {
            let mut support = FeatureSupport::default();
            match dlss_wgpu::create_instance(PROJECT, &desc, &mut support) {
                Ok(instance) => {
                    return Self {
                        instance,
                        support: Some(support),
                    };
                }
                Err(e) => eprintln!("DLSS-Initialisierung fehlgeschlagen: {e:?}"),
            }
        }
        Self {
            instance: Instance::new(desc),
            support: None,
        }
    }

    pub fn device(&self, adapter: &Adapter) -> Result<(Device, Queue, Upscaler)> {
        let desc = wgpu::DeviceDescriptor::default();
        if let Some(s) = &self.support
            && s.super_resolution_supported
            && adapter.get_info().vendor == 0x10de
        {
            let mut support = FeatureSupport::default();
            match dlss_wgpu::request_device(PROJECT, adapter, &desc, &mut support, None) {
                Ok((device, queue)) => {
                    let mut up = Upscaler::default();
                    if support.super_resolution_supported {
                        match DlssSdk::new(PROJECT, device.clone()) {
                            Ok(sdk) => up.sdk = Some(sdk),
                            Err(e) => eprintln!("DLSS nicht verfügbar: {e:?}"),
                        }
                    }
                    return Ok((device, queue, up));
                }
                Err(e) => eprintln!("DLSS-Gerät nicht verfügbar: {e:?}"),
            }
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&desc))?;
        Ok((device, queue, Upscaler::default()))
    }
}

#[derive(Default)]
pub struct Upscaler {
    context: Option<DlssSuperResolution>,
    device: Option<Device>,
    queue: Option<Queue>,
    sdk: Option<Arc<Mutex<DlssSdk>>>,
}
impl Upscaler {
    pub fn available(&self, [width, height]: [u32; 2]) -> bool {
        self.sdk.is_some() && width >= 640 && height >= 360
    }
    pub fn configure(&mut self, device: &Device, queue: &Queue, size: [u32; 2], enabled: bool) {
        self.context = None;
        if !enabled || !self.available(size) {
            return;
        }
        let Some(sdk) = &self.sdk else { return };
        let flags =
            Flags::LowResolutionMotionVectors | Flags::HighDynamicRange | Flags::AutoExposure;
        match DlssSuperResolution::new(
            size,
            DlssPerfQualityMode::Quality,
            flags,
            Arc::clone(sdk),
            device,
            queue,
        ) {
            Ok(c) => {
                self.device = Some(device.clone());
                self.queue = Some(queue.clone());
                self.context = Some(c)
            }
            Err(e) => eprintln!("DLSS für {size:?} nicht verfügbar: {e:?}"),
        }
    }
    pub fn resolution(&self) -> Option<[u32; 2]> {
        let ctx = self.context.as_ref()?;
        let range = ctx.render_resolution_range();
        let size = ctx.upscaled_resolution();
        Some(std::array::from_fn(|i| {
            (size[i] * 2 / 3).clamp(range.start()[i], range.end()[i])
        }))
    }
    // Reduzierter Versatz begrenzt das Flimmern kontrastreicher Schilder mit DLSS 310.9.
    pub fn jitter(&self, frame: u32, size: [u32; 2]) -> [f32; 2] {
        self.context.as_ref().map_or([0.; 2], |ctx| {
            ctx.suggested_jitter(frame, size).map(|v| v * 0.625)
        })
    }
    pub fn apply(
        &mut self,
        encoder: &mut CommandEncoder,
        adapter: &Adapter,
        inputs: [&TextureView; 4],
        jitter: [f32; 2],
        reset: bool,
    ) -> bool {
        let size = self.resolution();
        let Some(context) = &mut self.context else {
            return false;
        };
        let [color, depth, motion_vectors, dlss_output] = inputs;
        let p = DlssSuperResolutionRenderParameters {
            color,
            depth,
            motion_vectors,
            dlss_output,
            reset,
            exposure: DlssSuperResolutionExposure::Automatic,
            bias: None,
            // Der Renderer verschiebt das projizierte Bild. Die Abtastposition
            // der Kamera liegt um denselben Betrag in der Gegenrichtung.
            jitter_offset: jitter.map(|v| -v),
            motion_vector_scale: None,
            partial_texture_size: size,
        };
        match context.render(p, encoder, adapter) {
            Ok(dlss) => {
                let next = self
                    .device
                    .as_ref()
                    .unwrap()
                    .create_command_encoder(&Default::default());
                self.queue
                    .as_ref()
                    .unwrap()
                    .submit([std::mem::replace(encoder, next).finish(), dlss]);
            }
            Err(e) => {
                eprintln!("DLSS deaktiviert: {e:?}");
                self.context = None;
                return false;
            }
        }
        true
    }
}
// Das NVIDIA-SDK ist pro Prozess global. Die GPU-Tests dürfen es nur nacheinander starten.
#[cfg(test)]
pub(super) static DLSS_TEST: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "benötigt das lokale DLSS-SDK und eine RTX-GPU"]
    fn creates_a_real_dlss_quality_context() {
        let _sdk = DLSS_TEST.lock().unwrap();
        let gpu = Gpu::new(true);
        let adapter =
            pollster::block_on(gpu.instance.request_adapter(&Default::default())).unwrap();
        let (device, queue, mut upscaler) = gpu.device(&adapter).unwrap();
        upscaler.configure(&device, &queue, [1920, 1080], true);
        let [w, h] = upscaler.resolution().expect("DLSS ist nicht aktiv");
        assert!(w < 1920 && h < 1080 && w >= 960 && h >= 540);
    }
}
