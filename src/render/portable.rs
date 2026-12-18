// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Ohne das NVIDIA-SDK bleiben die normalen Vulkan-Pfade verfügbar.
pub struct Gpu {
    pub instance: Instance,
}

impl Gpu {
    pub fn new(_enable: bool) -> Self {
        Self {
            instance: Instance::new(&super::descriptor()),
        }
    }
    pub fn device(&self, adapter: &Adapter) -> Result<(Device, Queue, Upscaler)> {
        let (device, queue) =
            pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))?;
        Ok((device, queue, Upscaler))
    }
}
pub struct Upscaler;
impl Upscaler {
    pub fn available(&self, _size: [u32; 2]) -> bool {
        false
    }
    pub fn configure(&mut self, _device: &Device, _queue: &Queue, _size: [u32; 2], _enabled: bool) {
    }
    pub fn resolution(&self) -> Option<[u32; 2]> {
        None
    }
    pub fn jitter(&self, _frame: u32, _size: [u32; 2]) -> [f32; 2] {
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
        false
    }
}
