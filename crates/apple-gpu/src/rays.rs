// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use objc2_foundation::{NSArray, NSString};
use objc2_metal::*;
use std::ptr::NonNull;

type Command = ProtocolObject<dyn MTLCommandBuffer>;
struct Geometry {
    vertices: Retained<ProtocolObject<dyn MTLBuffer>>,
    tree: Retained<ProtocolObject<dyn MTLAccelerationStructure>>,
}

impl Geometry {
    fn build(cmd: &Command, data: &[[u32; 4]], moving: bool) -> Option<Self> {
        if data.is_empty() || !data.len().is_multiple_of(3) || !cmd.retainedReferences() {
            return None;
        }
        let gpu = cmd.device();
        // SAFETY: Metal kopiert genau die Bytes des geliehenen Slices. Das
        // vierte Wort jedes 16-Byte-Vertex enthält die gepackte Farbe.
        let vertices = unsafe {
            gpu.newBufferWithBytes_length_options(
                NonNull::from(data).cast(),
                size_of_val(data),
                MTLResourceOptions::StorageModeShared,
            )
        }?;
        let triangles = MTLAccelerationStructureTriangleGeometryDescriptor::descriptor();
        triangles.setVertexBuffer(Some(&vertices));
        triangles.setVertexStride(16);
        triangles.setVertexFormat(MTLAttributeFormat::Float3);
        triangles.setTriangleCount(data.len() / 3);
        triangles.setOpaque(true);
        let desc = MTLPrimitiveAccelerationStructureDescriptor::descriptor();
        desc.setGeometryDescriptors(Some(
            &NSArray::<MTLAccelerationStructureGeometryDescriptor>::from_slice(&[&triangles]),
        ));
        if moving {
            desc.setUsage(MTLAccelerationStructureUsage::PreferFastBuild);
        }
        let sizes = gpu.accelerationStructureSizesWithDescriptor(&desc);
        let tree = gpu.newAccelerationStructureWithSize(sizes.accelerationStructureSize)?;
        let scratch = gpu.newBufferWithLength_options(
            sizes.buildScratchBufferSize,
            MTLResourceOptions::StorageModePrivate,
        )?;
        let encoder = cmd.accelerationStructureCommandEncoder()?;
        encoder.buildAccelerationStructure_descriptor_scratchBuffer_scratchBufferOffset(
            &tree, &desc, &scratch, 0,
        );
        encoder.endEncoding();
        Some(Self { vertices, tree })
    }
}

pub struct Rays {
    city: Geometry,
    pipeline: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    device: Device,
    queue: Queue,
}
impl Rays {
    pub fn new(device: &Device, queue: &Queue, vertices: &[[u32; 4]]) -> Option<Self> {
        let mut encoder = device.create_command_encoder(&Default::default());
        // SAFETY: Der separate Encoder wird nur nativ beschrieben und einzig
        // von wgpu abgeschlossen. Der Command Buffer hält die Ressourcen.
        let rays = unsafe {
            encoder.as_hal_mut::<Metal, _, _>(|e| {
                let cmd = e?.raw_command_buffer()?;
                let gpu = cmd.device();
                if !gpu.supportsRaytracing() {
                    return None;
                }
                let source = NSString::from_str(include_str!("reflections.metal"));
                let library = gpu
                    .newLibraryWithSource_options_error(&source, None)
                    .inspect_err(|e| eprintln!("Metal-Shader: {e}"))
                    .ok()?;
                let kernel = library.newFunctionWithName(&NSString::from_str("reflectStreet"))?;
                let pipeline = gpu
                    .newComputePipelineStateWithFunction_error(&kernel)
                    .inspect_err(|e| eprintln!("Metal-Pipeline: {e}"))
                    .ok()?;
                let city = Geometry::build(cmd, vertices, false)?;
                Some(Self {
                    city,
                    pipeline,
                    device: device.clone(),
                    queue: queue.clone(),
                })
            })
        }?;
        queue.submit([encoder.finish()]);
        Some(rays)
    }

    pub fn trace(
        &mut self,
        target: &TextureView,
        objects: &[[u32; 4]],
        camera: &[[f32; 4]; 6],
    ) -> bool {
        let t = target.texture();
        if t.format() != TextureFormat::Rgba16Float
            || !t.usage().contains(TextureUsages::STORAGE_BINDING)
            || t.sample_count() != 1
            || t.depth_or_array_layers() != 1
        {
            return false;
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // SAFETY: Der HAL-Guard schützt das Ziel während der Aufnahme.
        // Die Bindungen entsprechen reflectStreet. Die 96 Kamerabytes werden
        // sofort kopiert, Geräte und Texturformat vor der Verwendung geprüft.
        let ok = unsafe {
            let Some(texture) = t.as_hal::<Metal>() else {
                return false;
            };
            let output = texture.raw_handle();
            encoder.as_hal_mut::<Metal, _, _>(|e| {
                let Some(cmd) = e.and_then(|e| e.raw_command_buffer()) else {
                    return false;
                };
                if !cmd.retainedReferences() || !std::ptr::eq(&*cmd.device(), &*output.device()) {
                    return false;
                }
                let dynamic = if objects.is_empty() {
                    None
                } else {
                    let Some(g) = Geometry::build(cmd, objects, true) else {
                        return false;
                    };
                    Some(g)
                };
                let Some(pass) = cmd.computeCommandEncoder() else {
                    return false;
                };
                pass.setComputePipelineState(&self.pipeline);
                for (i, g) in [&self.city, dynamic.as_ref().unwrap_or(&self.city)]
                    .into_iter()
                    .enumerate()
                {
                    pass.setAccelerationStructure_atBufferIndex(Some(&g.tree), i);
                    pass.setBuffer_offset_atIndex(Some(&g.vertices), 0, i + 2);
                }
                pass.setBytes_length_atIndex(NonNull::from(camera).cast(), size_of_val(camera), 4);
                pass.setTexture_atIndex(Some(output), 0);
                pass.dispatchThreads_threadsPerThreadgroup(
                    MTLSize {
                        width: output.width(),
                        height: output.height(),
                        depth: 1,
                    },
                    MTLSize {
                        width: 8,
                        height: 8,
                        depth: 1,
                    },
                );
                pass.endEncoding();
                true
            })
        };
        if ok {
            self.queue.submit([encoder.finish()]);
        }
        ok
    }
}
