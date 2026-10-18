//! M8·D3：3D 拾取（ray casting）——纯 CPU 数学，无需 GPU/回读即可单测钉死。
//!
//! 给定屏幕像素点与相机，生成世界空间射线（`view_proj` 逆矩阵 unproject），
//! 对每个实体的 CPU 侧三角几何做 Möller–Trumbore 求交，返回最近命中实体下标。
//! 几何取自 [`primitives::primitive_cpu_mesh`]（与 GPU 上传同一事实源）或
//! [`gltf_loader::cpu_mesh`]，保证拾取面与光栅面逐三角一致。

use glam::{Vec3, Vec4};

use crate::render3d::gltf_loader;
use crate::render3d::primitives;
use crate::render3d::types::{Camera, Entity3DData};

/// 屏幕点 → 世界空间射线 (origin, 归一化方向)。
///
/// `rect` 为视口逻辑坐标 (x, y, w, h)，`(sx, sy)` 为同坐标系下的屏幕点（y 向下）。
/// NDC 生成：x∈[-1,1] 左→右、y∈[-1,1] **上→下翻转**（屏幕 y 向下、NDC y 向上）。
/// 用 `view_proj` 逆矩阵在近平面(z=0)与远平面(z=1)各 unproject 一点，连线即视线方向。
/// 尺寸非法（w/h ≤ 0）返回 None。
pub fn screen_ray(camera: &Camera, rect: [f32; 4], sx: f32, sy: f32) -> Option<(Vec3, Vec3)> {
    let (rx, ry, rw, rh) = (rect[0], rect[1], rect[2], rect[3]);
    if rw <= 0.0 || rh <= 0.0 {
        return None;
    }
    let ndc_x = (sx - rx) / rw * 2.0 - 1.0;
    let ndc_y = 1.0 - (sy - ry) / rh * 2.0;
    let inv = camera.view_proj().inverse();
    // 近平面与远平面各取一点，perspective divide 后连线为射线
    let near = unproject(&inv, ndc_x, ndc_y, 0.0);
    let far = unproject(&inv, ndc_x, ndc_y, 1.0);
    let dir = (far - near).normalize_or_zero();
    if dir.length_squared() < 1e-8 {
        return None;
    }
    Some((near, dir))
}

/// clip→world：逆矩阵乘齐次坐标后除以 w（perspective divide）。
fn unproject(inv: &glam::Mat4, x: f32, y: f32, z: f32) -> Vec3 {
    let v = *inv * Vec4::new(x, y, z, 1.0);
    if v.w.abs() < 1e-9 {
        return Vec3::new(v.x, v.y, v.z);
    }
    v.truncate() / v.w
}

/// Möller–Trumbore 射线-三角求交。命中返回沿射线的距离 `t`（>ε），否则 None。
/// 不做背面剔除（正反面均可命中），拾取语义上希望双面可点。
pub fn ray_triangle(origin: Vec3, dir: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    const EPS: f32 = 1e-6;
    let edge1 = v1 - v0;
    let edge2 = v2 - v0;
    let h = dir.cross(edge2);
    let a = edge1.dot(h);
    if a.abs() < EPS {
        return None; // 射线与三角平面平行
    }
    let f = 1.0 / a;
    let s = origin - v0;
    let u = f * s.dot(h);
    if u < -EPS || u > 1.0 + EPS {
        return None;
    }
    let q = s.cross(edge1);
    let v = f * dir.dot(q);
    if v < -EPS || u + v > 1.0 + EPS {
        return None;
    }
    let t = f * edge2.dot(q);
    if t > EPS {
        Some(t)
    } else {
        None // 三角在射线反方向或过近
    }
}

/// 取实体的 CPU 侧几何（顶点 + 索引）；gltf 走 gltf_loader、程序化走 primitive_cpu_mesh。
fn entity_cpu_geometry(entity: &Entity3DData) -> Option<(Vec<[f32; 3]>, Vec<u32>)> {
    let (verts, indices) = if entity.mesh_type == "gltf" {
        let cpu = gltf_loader::cpu_mesh(entity.mesh_key.as_deref()?)?;
        (
            cpu.vertices.iter().map(|v| v.position).collect::<Vec<[f32; 3]>>(),
            cpu.indices.clone(),
        )
    } else {
        let (v, i) = primitives::primitive_cpu_mesh(&entity.mesh_type)?;
        (v.iter().map(|p| p.position).collect::<Vec<[f32; 3]>>(), i)
    };
    Some((verts, indices))
}

/// 单实体拾取：局部三角经 model_matrix 变换到世界，逐三角求交取最小 `t`。
/// 返回射线命中该实体的最近距离（None = 未命中）。
pub fn ray_entity(entity: &Entity3DData, origin: Vec3, dir: Vec3) -> Option<f32> {
    let (verts, indices) = entity_cpu_geometry(entity)?;
    let m = entity.model_matrix;
    let mut best: Option<f32> = None;
    for tri in indices.chunks(3) {
        if tri.len() < 3 {
            continue;
        }
        // 越界索引防御（自定义网格数据异常时不 panic）
        let (Some(&i0), Some(&i1), Some(&i2)) =
            (tri.get(0), tri.get(1), tri.get(2))
        else {
            continue;
        };
        let (Some(p0), Some(p1), Some(p2)) = (verts.get(i0 as usize), verts.get(i1 as usize), verts.get(i2 as usize)) else {
            continue;
        };
        let w0 = m.project_point3(Vec3::from_array(*p0));
        let w1 = m.project_point3(Vec3::from_array(*p1));
        let w2 = m.project_point3(Vec3::from_array(*p2));
        if let Some(t) = ray_triangle(origin, dir, w0, w1, w2) {
            if best.map_or(true, |b| t < b) {
                best = Some(t);
            }
        }
    }
    best
}

/// 主入口：屏幕点 → 射线 → 遍历实体取最近命中的实体下标（未命中 None）。
/// 遍历顺序即 entities 顺序，返回首个达到全局最小 `t` 的下标。
pub fn pick_entity(
    camera: &Camera,
    rect: [f32; 4],
    sx: f32,
    sy: f32,
    entities: &[Entity3DData],
) -> Option<usize> {
    let (origin, dir) = screen_ray(camera, rect, sx, sy)?;
    let mut best: Option<(f32, usize)> = None;
    for (idx, e) in entities.iter().enumerate() {
        if let Some(t) = ray_entity(e, origin, dir) {
            if best.map_or(true, |(bt, _)| t < bt) {
                best = Some((t, idx));
            }
        }
    }
    best.map(|(_, idx)| idx)
}

// ============ 单测（纯 CPU，无需 GPU） ============

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render3d::types::PbrMaterial;
    use glam::Mat4;

    fn front_camera() -> Camera {
        // 位于 +Z 看向原点（与 Scene3D 默认机位惯例一致）
        Camera {
            position: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fov_deg: 45.0,
            near: 0.1,
            far: 100.0,
            aspect: 1.0,
        }
    }

    fn entity_at(mesh_type: &str, translation: Vec3) -> Entity3DData {
        Entity3DData {
            name: String::new(),
            mesh_type: mesh_type.to_string(),
            mesh_id: 0,
            mesh_key: None,
            texture_path: None,
            normal_texture_path: None,
            mr_texture_path: None,
            material: PbrMaterial::default(),
            model_matrix: Mat4::from_translation(translation),
        }
    }

    #[test]
    fn ray_triangle_hits_and_misses() {
        // z=0 平面上一个三角形，射线自 (0.5,0.5,1) 沿 -Z → t=1 命中
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(2.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 2.0, 0.0);
        let hit = ray_triangle(Vec3::new(0.5, 0.5, 1.0), Vec3::new(0.0, 0.0, -1.0), v0, v1, v2);
        assert!(hit.is_some() && (hit.unwrap() - 1.0).abs() < 1e-4, "应命中 t=1，实得 {hit:?}");
        // 平面外（三角形重心坐标 >1）不命中
        assert!(ray_triangle(Vec3::new(5.0, 5.0, 1.0), Vec3::new(0.0, 0.0, -1.0), v0, v1, v2).is_none());
        // 平行不命中
        assert!(ray_triangle(Vec3::new(0.5, 0.5, 1.0), Vec3::new(1.0, 0.0, 0.0), v0, v1, v2).is_none());
        // 反方向（三角在射线背后）不命中
        assert!(ray_triangle(Vec3::new(0.5, 0.5, -1.0), Vec3::new(0.0, 0.0, -1.0), v0, v1, v2).is_none());
    }

    #[test]
    fn screen_ray_center_points_back_at_target() {
        let cam = front_camera();
        let rect = [0.0, 0.0, 200.0, 200.0];
        let (origin, dir) = screen_ray(&cam, rect, 100.0, 100.0).unwrap();
        // 中心像素射线应近似 -Z（朝原点方向）
        assert!(dir.dot(Vec3::new(0.0, 0.0, -1.0)) > 0.99, "中心射线方向应≈-Z，实得 {dir}");
        assert!(origin.z > 0.0, "近平面起点应在相机与原点之间（z>0），实得 {origin}");
    }

    #[test]
    fn screen_ray_degenerate_rect_is_none() {
        let cam = front_camera();
        assert!(screen_ray(&cam, [0.0, 0.0, 0.0, 100.0], 0.0, 0.0).is_none());
    }

    #[test]
    fn pick_center_hits_front_entity() {
        let cam = front_camera();
        let rect = [0.0, 0.0, 200.0, 200.0];
        let entities = vec![entity_at("cube", Vec3::ZERO)];
        assert_eq!(pick_entity(&cam, rect, 100.0, 100.0, &entities), Some(0));
    }

    #[test]
    fn pick_empty_corner_misses() {
        let cam = front_camera();
        let rect = [0.0, 0.0, 200.0, 200.0];
        // 原点单一 cube（边长 2）：角落像素视线在世界前平面偏出 ±1 之外，不命中
        let entities = vec![entity_at("cube", Vec3::ZERO)];
        assert_eq!(pick_entity(&cam, rect, 1.0, 1.0, &entities), None);
    }

    #[test]
    fn pick_returns_nearest_on_overlap() {
        let cam = front_camera();
        let rect = [0.0, 0.0, 200.0, 200.0];
        // B 在远端(z=-2)、A 在近端(z=+2)，中心点击两者重叠 → 应取更近的 A(下标 1)
        let entities = vec![
            entity_at("cube", Vec3::new(0.0, 0.0, -2.0)),
            entity_at("cube", Vec3::new(0.0, 0.0, 2.0)),
        ];
        assert_eq!(pick_entity(&cam, rect, 100.0, 100.0, &entities), Some(1));
    }

    #[test]
    fn pick_sphere_ignores_gltf_without_key() {
        let cam = front_camera();
        let rect = [0.0, 0.0, 200.0, 200.0];
        // 球在原点可命中；gltf 无 mesh_key 应被安全跳过（不 panic、不误命中）
        let mut gltf = entity_at("gltf", Vec3::ZERO);
        gltf.mesh_key = None;
        let entities = vec![entity_at("sphere", Vec3::ZERO), gltf];
        assert_eq!(pick_entity(&cam, rect, 100.0, 100.0, &entities), Some(0));
    }
}
