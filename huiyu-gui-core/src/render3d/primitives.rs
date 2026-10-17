//! 程序化几何体生成（feature "gpu" 门控）。
//!
//! 提供 cube / sphere / plane 三种基础网格的顶点和索引数据。

use crate::render3d::types::Vertex;

/// 创建立方体（边长 2，中心在原点）。
/// 每面独立顶点（法线方向不同），共 24 顶点 + 36 索引。
pub fn create_cube() -> (Vec<Vertex>, Vec<u32>) {
    let vertices = vec![
        // Front face (z = +1)
        Vertex { position: [-1.0, -1.0,  1.0], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] },
        Vertex { position: [ 1.0, -1.0,  1.0], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0] },
        Vertex { position: [ 1.0,  1.0,  1.0], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0] },
        Vertex { position: [-1.0,  1.0,  1.0], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0] },
        // Back face (z = -1)
        Vertex { position: [ 1.0, -1.0, -1.0], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0] },
        Vertex { position: [-1.0, -1.0, -1.0], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0] },
        Vertex { position: [-1.0,  1.0, -1.0], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0] },
        Vertex { position: [ 1.0,  1.0, -1.0], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0] },
        // Top face (y = +1)
        Vertex { position: [-1.0,  1.0,  1.0], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ 1.0,  1.0,  1.0], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ 1.0,  1.0, -1.0], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-1.0,  1.0, -1.0], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
        // Bottom face (y = -1)
        Vertex { position: [-1.0, -1.0, -1.0], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ 1.0, -1.0, -1.0], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ 1.0, -1.0,  1.0], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-1.0, -1.0,  1.0], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0] },
        // Right face (x = +1)
        Vertex { position: [ 1.0, -1.0,  1.0], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ 1.0, -1.0, -1.0], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ 1.0,  1.0, -1.0], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [ 1.0,  1.0,  1.0], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0] },
        // Left face (x = -1)
        Vertex { position: [-1.0, -1.0, -1.0], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [-1.0, -1.0,  1.0], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [-1.0,  1.0,  1.0], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-1.0,  1.0, -1.0], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0] },
    ];
    let indices: Vec<u32> = (0..6).flat_map(|face| {
        let i = face * 4;
        [i, i + 1, i + 2, i, i + 2, i + 3]
    }).collect();
    (vertices, indices)
}

/// 创建 UV 球体（指定经纬分段数）。
pub fn create_sphere(segments_lat: u32, segments_lon: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let pi = std::f32::consts::PI;

    for ilat in 0..=segments_lat {
        let theta = pi * ilat as f32 / segments_lat as f32;
        let (sin_t, cos_t) = (theta.sin(), theta.cos());
        for ilon in 0..=segments_lon {
            let phi = 2.0 * pi * ilon as f32 / segments_lon as f32;
            let (sin_p, cos_p) = (phi.sin(), phi.cos());
            let nx = sin_t * cos_p;
            let ny = cos_t;
            let nz = sin_t * sin_p;
            vertices.push(Vertex {
                position: [nx, ny, nz],
                normal: [nx, ny, nz],
                uv: [ilon as f32 / segments_lon as f32, ilat as f32 / segments_lat as f32],
            });
        }
    }

    let lon_count = segments_lon + 1;
    for ilat in 0..segments_lat {
        for ilon in 0..segments_lon {
            let a = ilat * lon_count + ilon;
            let b = a + lon_count;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    (vertices, indices)
}

/// 创建平面（XZ 平面，默认 2x2 大小，法线朝 Y+）。
pub fn create_plane(size: f32) -> (Vec<Vertex>, Vec<u32>) {
    let h = size / 2.0;
    let vertices = vec![
        Vertex { position: [-h, 0.0, -h], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ h, 0.0, -h], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ h, 0.0,  h], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-h, 0.0,  h], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
    ];
    let indices = vec![0, 2, 1, 0, 3, 2];
    (vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_has_24_vertices_36_indices() {
        let (v, i) = create_cube();
        assert_eq!(v.len(), 24);
        assert_eq!(i.len(), 36);
    }

    #[test]
    fn sphere_vertex_count() {
        let (v, i) = create_sphere(16, 16);
        assert_eq!(v.len(), 17 * 17);
        assert_eq!(i.len(), 16 * 16 * 6);
    }

    #[test]
    fn plane_has_4_vertices() {
        let (v, i) = create_plane(2.0);
        assert_eq!(v.len(), 4);
        assert_eq!(i.len(), 6);
    }
}
