//! 程序化几何体生成（feature "gpu" 门控）。
//!
//! 提供 cube / sphere / plane / cylinder / cone / torus / capsule 基础网格的
//! 顶点和索引数据（M8·A1 图元扩充）。所有图元包围尺寸≈ 2，与相机默认取景适配。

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

/// 创建圆柱（半径 1，高 2，中心在原点，轴沿 Y）。侧面平滑法线 + 平盖。
pub fn create_cylinder(segments: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let pi = std::f32::consts::PI;
    let half_h = 1.0;

    // 侧面：每环 segments+1 个顶点（UV 接缝处重复），两环
    for ring in 0..2 {
        let y = if ring == 0 { -half_h } else { half_h };
        for i in 0..=segments {
            let a = 2.0 * pi * i as f32 / segments as f32;
            let (s, c) = a.sin_cos();
            vertices.push(Vertex {
                position: [s, y, c],
                normal: [s, 0.0, c],
                uv: [i as f32 / segments as f32, ring as f32],
            });
        }
    }
    for i in 0..segments {
        let a = i;                       // 下环左
        let b = i + 1;                   // 下环右
        let c = segments + 1 + i;        // 上环左
        let d = segments + 2 + i;        // 上环右
        indices.extend_from_slice(&[a, c, b, b, c, d]);
    }

    // 顶/底盖：中心 + 边缘扇
    for &sign in &[1.0f32, -1.0] {
        let base = vertices.len() as u32;
        let (ny, winding) = if sign > 0.0 { (1.0, (1, 2)) } else { (-1.0, (2, 1)) };
        vertices.push(Vertex { position: [0.0, sign * half_h, 0.0], normal: [0.0, ny, 0.0], uv: [0.5, 0.5] });
        for i in 0..segments {
            let a = 2.0 * pi * i as f32 / segments as f32;
            let (s, c) = a.sin_cos();
            vertices.push(Vertex { position: [s, sign * half_h, c], normal: [0.0, ny, 0.0], uv: [0.5 + 0.5 * s, 0.5 + 0.5 * c] });
        }
        for i in 0..segments {
            let (l, r) = (base + 1 + i, base + 1 + (i + 1) % segments);
            indices.extend_from_slice(&[base, if winding.0 == 1 { l } else { r }, if winding.0 == 1 { r } else { l }]);
        }
    }
    (vertices, indices)
}

/// 创建圆锥（底面半径 1，高 2，底心在原点下方 y=-1，顶点 y=+1，轴沿 Y）。
pub fn create_cone(segments: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let pi = std::f32::consts::PI;
    let (r, half_h) = (1.0f32, 1.0f32);
    // 斜面外法线：normalize(水平分量×高、r)，推导自底圆切向与母线叉积
    let nl = (r * r + half_h * half_h).sqrt();
    let (nh, nv) = (half_h / nl, r / nl);

    // 侧面：顶点（法线按角度平滑）+ 底缘环
    for i in 0..=segments {
        let a = 2.0 * pi * i as f32 / segments as f32;
        let (s, c) = a.sin_cos();
        vertices.push(Vertex { position: [0.0, 1.0, 0.0], normal: [s * nh, nv, c * nh], uv: [i as f32 / segments as f32, 0.0] });
        vertices.push(Vertex { position: [s * r, -half_h, c * r], normal: [s * nh, nv, c * nh], uv: [i as f32 / segments as f32, 1.0] });
    }
    for i in 0..segments {
        let tip = 2 * i;
        indices.extend_from_slice(&[tip, tip + 1, tip + 3]);
    }

    // 底盖（法线 -Y）
    let base = vertices.len() as u32;
    vertices.push(Vertex { position: [0.0, -half_h, 0.0], normal: [0.0, -1.0, 0.0], uv: [0.5, 0.5] });
    for i in 0..segments {
        let a = 2.0 * pi * i as f32 / segments as f32;
        let (s, c) = a.sin_cos();
        vertices.push(Vertex { position: [s * r, -half_h, c * r], normal: [0.0, -1.0, 0.0], uv: [0.5 + 0.5 * s, 0.5 + 0.5 * c] });
    }
    for i in 0..segments {
        let l = base + 1 + i;
        let rr = base + 1 + (i + 1) % segments;
        indices.extend_from_slice(&[base, rr, l]);
    }
    (vertices, indices)
}

/// 创建圆环（主半径 1.4，管半径 0.5，环面在 XZ 平面，与默认相机取景适配）。
pub fn create_torus(seg_major: u32, seg_minor: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let pi = std::f32::consts::PI;
    let (major, minor) = (1.4f32, 0.5f32);

    for im in 0..=seg_major {
        let u = 2.0 * pi * im as f32 / seg_major as f32;
        let (su, cu) = u.sin_cos();
        for ino in 0..=seg_minor {
            let v = 2.0 * pi * ino as f32 / seg_minor as f32;
            let (sv, cv) = v.sin_cos();
            // 管截面圆心沿主环移动，截面法线 = 点坐标减截面圆心
            let nx = cv * cu;
            let ny = sv;
            let nz = cv * su;
            vertices.push(Vertex {
                position: [(major + minor * cv) * cu, minor * sv, (major + minor * cv) * su],
                normal: [nx, ny, nz],
                uv: [im as f32 / seg_major as f32, ino as f32 / seg_minor as f32],
            });
        }
    }
    let row = seg_minor + 1;
    for im in 0..seg_major {
        for ino in 0..seg_minor {
            let a = im * row + ino;
            let b = a + row;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    (vertices, indices)
}

/// 创建胶囊体（半径 0.7，中间圆柱段半高 0.6，轴沿 Y，中心在原点）。
/// 统一参数式：行角 t∈[0,π]，截面中心 y = half_body·sign(cos t)，截面半径 = r·sin t，
/// 点 y = 中心 + r·cos t，法线 = (sin t·cos p, cos t, sin t·sin p)（处处连续、已单位化）。
pub fn create_capsule(seg_lat: u32, seg_lon: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let pi = std::f32::consts::PI;
    let r = 0.7f32;
    let half_body = 0.6f32;
    let rows = seg_lat * 2 + 1;
    for ilat in 0..=rows {
        let t = pi * ilat as f32 / rows as f32;
        let (st, ct) = t.sin_cos();
        let yc = if ct >= 0.0 { half_body } else { -half_body };
        let y = yc + r * ct;
        let ring_r = (r * st).max(0.0);
        for ilon in 0..=seg_lon {
            let p = 2.0 * pi * ilon as f32 / seg_lon as f32;
            let (sp, cp) = p.sin_cos();
            vertices.push(Vertex {
                position: [ring_r * cp, y, ring_r * sp],
                normal: [st * cp, ct, st * sp],
                uv: [ilon as f32 / seg_lon as f32, ilat as f32 / rows as f32],
            });
        }
    }
    let row = seg_lon + 1;
    for ilat in 0..rows {
        for ilon in 0..seg_lon {
            let a = ilat * row + ilon;
            let b = a + row;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    (vertices, indices)
}

/// mesh_type → 程序化几何的**单一事实源**：GPU 上传（`ensure_mesh`）与 CPU 拾取
/// （M8·D3 ray casting）都走此处，保证求交三角与光栅几何一致（分段数不得漂移）。
/// `"gltf"` 返回 `None`（自定义网格由 gltf_loader 供给，不走程序化生成）。
pub fn primitive_cpu_mesh(mesh_type: &str) -> Option<(Vec<Vertex>, Vec<u32>)> {
    let g = match mesh_type {
        "sphere" => create_sphere(32, 32),
        "plane" => create_plane(4.0),
        "cylinder" => create_cylinder(32),
        "cone" => create_cone(32),
        "torus" => create_torus(32, 16),
        "capsule" => create_capsule(12, 24),
        "gltf" => return None,
        _ => create_cube(), // 默认 cube
    };
    Some(g)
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

    #[test]
    fn cylinder_counts_and_unit_normals() {
        let (v, i) = create_cylinder(16);
        // 侧面 2×17 + 两盖各 (1+16) = 68
        assert_eq!(v.len(), 2 * 17 + 2 * 17);
        assert_eq!(i.len(), 16 * 6 + 16 * 3 * 2);
        // 所有法线应为单位长（光栅正确性前提）
        for vert in &v {
            let n = glam::Vec3::from_array(vert.normal);
            assert!((n.length() - 1.0).abs() < 1e-3, "bad normal {:?}", vert.normal);
        }
    }

    #[test]
    fn cone_torus_capsule_indices_valid() {
        // 索引不得越界（否则 GPU 拾取到未定义顶点）
        for (v, i) in [create_cone(16), create_torus(24, 12), create_capsule(8, 16)] {
            assert!(!v.is_empty() && !i.is_empty());
            assert!(i.iter().all(|&x| (x as usize) < v.len()));
        }
    }
}
