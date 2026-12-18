// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;

/// Gemeinsamer Gerätestart für Builds ohne NVIDIA-SDK.
pub struct Gpu {
    pub instance: Instance,
}

impl Gpu {
    pub fn new(_enable: bool) -> Self {
        Self {
            instance: Instance::new(super::descriptor()),
        }
    }
    pub fn device(&self, adapter: &Adapter) -> Result<(Device, Queue, Upscaler)> {
        let descriptor = DeviceDescriptor {
            #[cfg(target_os = "android")]
            required_limits: Limits::default().or_worse_values_from(&adapter.limits()),
            #[cfg(target_os = "android")]
            memory_hints: MemoryHints::MemoryUsage,
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor))?;
        Ok((device, queue, Upscaler::default()))
    }
}
#[derive(Default)]
pub struct Upscaler {
    #[cfg(target_os = "macos")]
    pub metal: Option<apple_gpu::Temporal>,
}
impl Upscaler {
    pub fn available(&self, _size: [u32; 2]) -> bool {
        false
    }
    pub fn configure(&mut self, _device: &Device, _queue: &Queue, _size: [u32; 2], _enabled: bool) {
        *self = Self::default();
    }
    pub fn resolution(&self) -> Option<[u32; 2]> {
        #[cfg(target_os = "macos")]
        if let Some(s) = &self.metal {
            return Some(s.input());
        }
        None
    }
    pub fn jitter(&self, _frame: u32, _size: [u32; 2]) -> [f32; 2] {
        #[cfg(target_os = "macos")]
        if self.metal.is_some() {
            // Halton-Abtastung ohne das Nullglied am Pixelrand.
            let halton = |base: u32| {
                let mut n = 1 + _frame % 16;
                let mut f = 1.;
                let mut x = 0.;
                while n > 0 {
                    f /= base as f32;
                    x += f * (n % base) as f32;
                    n /= base;
                }
                x - 0.5
            };
            return [halton(2), halton(3)];
        }
        [0.; 2]
    }
    pub fn apply(
        &mut self,
        _encoder: &mut CommandEncoder,
        _adapter: &Adapter,
        _inputs: [&TextureView; 4],
        _jitter: [f32; 2],
        _reset: bool,
    ) -> bool {
        #[cfg(target_os = "macos")]
        if let Some(s) = &mut self.metal {
            if s.encode(_encoder, _inputs, _jitter, _reset) {
                return true;
            }
            eprintln!("MetalFX nicht verfügbar, wechsle zur normalen Kantenglättung");
            self.metal = None;
        }
        false
    }
}
