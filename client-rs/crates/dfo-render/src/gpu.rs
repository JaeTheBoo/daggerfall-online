//! The device: one wgpu adapter, device and queue, opened headless (for offscreen frames and tests) or for a window's
//! surface. The JS has one WebGL2 context a page; this is its stand-in.

/// The colour format of offscreen frames. Not sRGB: a WebGL2 canvas writes the shader's output bytes as they are, and
/// the JS's textures upload as plain RGBA8, so the same maths gives the same bytes.
pub const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

#[derive(Debug)]
pub struct GpuError(pub String);
impl std::fmt::Display for GpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GpuError {}

impl Gpu {
    /// A device with no window. Falls back to a software adapter (lavapipe) when there is no GPU.
    pub fn headless() -> Result<Gpu, GpuError> {
        Self::open(wgpu::Instance::default(), None)
    }

    /// A device that can present to `surface`, made from the same `instance`.
    pub fn for_surface(
        instance: wgpu::Instance,
        surface: &wgpu::Surface<'_>,
    ) -> Result<Gpu, GpuError> {
        Self::open(instance, Some(surface))
    }

    fn open(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<Gpu, GpuError> {
        pollster::block_on(async {
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: surface,
                    force_fallback_adapter: false,
                    apply_limit_buckets: false,
                })
                .await
                .map_err(|e| GpuError(format!("no GPU adapter: {e}")))?;
            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor {
                    label: Some("dfo-render"),
                    ..Default::default()
                })
                .await
                .map_err(|e| GpuError(format!("no GPU device: {e}")))?;
            Ok(Gpu {
                instance,
                adapter,
                device,
                queue,
            })
        })
    }
}
