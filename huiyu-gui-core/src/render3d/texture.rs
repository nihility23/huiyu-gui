//! 纹理工厂（feature "gpu" 门控）。
//!
//! 提供 TextureHandle 封装与创建辅助：纯色纹理、棋盘格（验证 UV）、RGBA 字节导入。

/// 纹理句柄：封装 wgpu::Texture + TextureView。
pub struct TextureHandle {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

impl TextureHandle {
    /// 从 RGBA 字节创建 2D 纹理。
    pub fn from_rgba(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("texture-handle"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // 非 sRGB：PBR shader 内部自行做 gamma 校正，且需以 Float{filterable} 采样类型
            // 绑定到 model bind group（sRGB 纹理的 SampleType 与之不兼容）。
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self { texture, view }
    }

    /// 创建纯色 1x1 纹理（无贴图时默认绑定）。
    pub fn solid_color(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        r: u8,
        g: u8,
        b: u8,
        a: u8,
    ) -> Self {
        Self::from_rgba(device, queue, 1, 1, &[r, g, b, a])
    }

    /// 创建棋盘格纹理（验证 UV 映射正确性）。
    pub fn checkerboard(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: u32,
        cells: u32,
    ) -> Self {
        let cell_size = size / cells;
        let mut data = vec![0u8; (size * size * 4) as usize];
        for y in 0..size {
            for x in 0..size {
                let ix = ((x / cell_size) + (y / cell_size)) % 2;
                let (r, g, b) = if ix == 0 { (255u8, 255, 255) } else { (40, 40, 40) };
                let idx = ((y * size + x) * 4) as usize;
                data[idx] = r;
                data[idx + 1] = g;
                data[idx + 2] = b;
                data[idx + 3] = 255;
            }
        }
        Self::from_rgba(device, queue, size, size, &data)
    }
}
