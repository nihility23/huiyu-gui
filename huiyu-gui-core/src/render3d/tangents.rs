//! M8·B3：CPU 侧平滑顶点切线生成（法线贴图的 TBN 基底，纯函数可单测）。
//!
//! 算法为角度加权法（MikkTSpace 等价实现）：逐三角求常切线/常副切线
//! （UV 边向量经 [edge1|edge2] 基的 2×2 线性系，Möller 1997），按三角内角
//! 加权累积到顶点；再对法线做 Gram–Schmidt 投影切掉法向分量并归一化，
//! 得单位切线；手性 `w = sign(N · (T × B))` 随顶点输出（着色器按
//! `B' = N × T × w` 还原副切线）。
//!
//! 退化场景（UV 常量/面积为零/孤立顶点）输出零向量 [0,0,0,0] 作为
//! 「无切线」哨兵——着色器据此回退几何法线，拾取与其他通路不受影响。

use bytemuck::{Pod, Zeroable};

use crate::render3d::types::Vertex;

/// 每顶点切线（xyz=单位切线，已投影掉法向分量；w=手性 ±1）。
/// 同时作为第二顶点缓冲的 GPU 布局（location 3, Float32x4, stride 16）。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct VertexTangent(pub [f32; 4]);

impl VertexTangent {
    /// 第二顶点缓冲的 wgpu 布局（location 3, Float32x4, stride 16）。
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        use std::mem;
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<VertexTangent>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

/// 生成与 `vertices` 等长的平滑顶点切线数组。
///
/// 契约：
/// - 输入为「位置+法线+UV」网格（`primitive_cpu_mesh` / gltf 加载产物同一类型）；
/// - 输出 `[0,0,0,0]` 的顶点视为无切线（退化 UV 或未被任何有效三角覆盖）；
/// - 有效顶点的切线满足 `dot(T, N) ≈ 0`、`|T| = 1`（法线退化时除外）。
pub fn generate_tangents(vertices: &[Vertex], indices: &[u32]) -> Vec<VertexTangent> {
    let n = vertices.len();
    // 每顶点累积器：切线方向（角度加权）与副切线方向（用于手性判定）
    let mut acc_t = vec![[0.0f32; 3]; n];
    let mut acc_b = vec![[0.0f32; 3]; n];

    for tri in indices.chunks(3) {
        if tri.len() < 3 {
            continue;
        }
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let (Some(p0), Some(p1), Some(p2)) = (vertices.get(i0), vertices.get(i1), vertices.get(i2)) else {
            continue;
        };
        let edge1 = sub(p1.position, p0.position);
        let edge2 = sub(p2.position, p0.position);
        let duv1 = [p1.uv[0] - p0.uv[0], p1.uv[1] - p0.uv[1]];
        let duv2 = [p2.uv[0] - p0.uv[0], p2.uv[1] - p0.uv[1]];

        // det = duv1.x*duv2.y - duv2.x*duv1.y；≈0 表示 UV 退化（折叠/常量），跳过
        let det = duv1[0] * duv2[1] - duv2[0] * duv1[1];
        if det.abs() < 1e-12 {
            continue;
        }
        let inv = 1.0 / det;
        // Möller 常切线/常副切线
        let t = scale(
            [
                edge1[0] * duv2[1] - edge2[0] * duv1[1],
                edge1[1] * duv2[1] - edge2[1] * duv1[1],
                edge1[2] * duv2[1] - edge2[2] * duv1[1],
            ],
            inv,
        );
        let b = scale(
            [
                edge2[0] * duv1[0] - edge1[0] * duv2[0],
                edge2[1] * duv1[0] - edge1[1] * duv2[0],
                edge2[2] * duv1[0] - edge1[2] * duv2[0],
            ],
            inv,
        );

        // 三角形内角（对边余弦定理，退化边长时角记 0 权重）
        let angles = [
            vertex_angle(p0.position, p1.position, p2.position),
            vertex_angle(p1.position, p2.position, p0.position),
            vertex_angle(p2.position, p0.position, p1.position),
        ];
        for (vi, a) in [(i0, angles[0]), (i1, angles[1]), (i2, angles[2])] {
            if a <= 0.0 {
                continue;
            }
            for (acc, v) in [(&mut acc_t, t), (&mut acc_b, b)] {
                let dst = &mut acc[vi];
                dst[0] += v[0] * a;
                dst[1] += v[1] * a;
                dst[2] += v[2] * a;
            }
        }
    }

    (0..n)
        .map(|i| {
            let nrm = vertices[i].normal;
            let t = acc_t[i];
            // Gram–Schmidt：T ← normalize(t − N·(N·t))
            let proj = dot(nrm, t);
            let orth = [t[0] - nrm[0] * proj, t[1] - nrm[1] * proj, t[2] - nrm[2] * proj];
            let len = vec_len(orth);
            if len < 1e-8 {
                return VertexTangent([0.0; 4]);
            }
            let t = scale(orth, 1.0 / len);
            // 手性：w = sign(N · (T × B))，B 用累积副切线判定
            let cross = cross(t, acc_b[i]);
            let w = if dot(nrm, cross) < 0.0 { -1.0 } else { 1.0 };
            VertexTangent([t[0], t[1], t[2], w])
        })
        .collect()
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn vec_len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

/// 顶点 a 处的内角（弧度）：b、c 为另外两顶点（两边向量的夹角）。
/// 取 acos 真实角度作累积权重（MikkTSpace 惯例）；退化边长记 0。
fn vertex_angle(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let l1 = vec_len(e1);
    let l2 = vec_len(e2);
    if l1 < 1e-12 || l2 < 1e-12 {
        return 0.0;
    }
    (dot(e1, e2) / (l1 * l2)).clamp(-1.0, 1.0).acos()
}

// ============ 单测（纯 CPU） ============

#[cfg(test)]
mod tests {
    use super::*;

    fn v(position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> Vertex {
        Vertex { position, normal, uv }
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    /// 单个 UV 平面三角（z=0 面朝 +Z，UV 与 XY 同向）：切线应沿 +X、手性 +1。
    #[test]
    fn single_triangle_tangent_follows_uv_direction() {
        let verts = [
            v([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0]),
            v([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0]),
            v([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0]),
        ];
        let idx = [0u32, 1, 2];
        let tan = generate_tangents(&verts, &idx);
        assert_eq!(tan.len(), 3);
        for t in &tan {
            // 单位长、沿 +X（UV.s 增长方向）、与法线正交、w=+1
            assert!(approx(t.0[0], 1.0), "切线应沿 +X，实得 {:?}", t.0);
            assert!(approx(t.0[2], 0.0));
            assert!(approx(t.0[3], 1.0), "手性应为 +1，实得 {:?}", t.0);
        }
    }

    ///  mirrored UV（s 翻转）→ 切线反向（-X），验证 UV 驱动方向。
    #[test]
    fn flipped_u_s_gives_negative_tangent() {
        let verts = [
            v([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0]),
            v([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0]),
            v([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0]),
        ];
        let tan = generate_tangents(&verts, &[0, 1, 2]);
        assert!(approx(tan[0].0[0], -1.0), "s 翻转后切线应沿 -X，实得 {:?}", tan[0].0);
    }

    /// 程序化平面（create_plane 导出）：所有顶点切线有效且与法线 (+Y 或 -Y) 正交。
    #[test]
    fn plane_primitives_get_valid_smooth_tangents() {
        let (verts, idx) = crate::render3d::primitives::create_plane(4.0);
        let tan = generate_tangents(&verts, &idx);
        assert_eq!(tan.len(), verts.len());
        let valid = tan
            .iter()
            .zip(&verts)
            .filter(|t| t.1.normal[1] != 0.0)
            .filter(|(t, _)| t.0 != [0.0; 4])
            .count();
        assert!(valid > 0, "平面应生成有效切线，实得全零");
        for (t, vv) in tan.iter().zip(&verts) {
            if t.0 == [0.0; 4] {
                continue;
            }
            let d = t.0[0] * vv.normal[0] + t.0[1] * vv.normal[1] + t.0[2] * vv.normal[2];
            assert!(d.abs() < 1e-4, "切线应与法线正交，dot={d}");
            assert!(approx(t.0[3], 1.0) || approx(t.0[3], -1.0), "w 只允许 ±1");
        }
    }

    /// 球体：法线即径向，切线必须处处与法线正交且单位长（无 NaN）。
    #[test]
    fn sphere_tangents_orthogonal_and_unit() {
        let (verts, idx) = crate::render3d::primitives::create_sphere(12, 12);
        let tan = generate_tangents(&verts, &idx);
        assert_eq!(tan.len(), verts.len());
        let mut valid = 0;
        for (t, vv) in tan.iter().zip(&verts) {
            assert!(t.0.iter().all(|c| c.is_finite()), "切线含 NaN: {:?}", t.0);
            if t.0 == [0.0; 4] {
                continue;
            }
            valid += 1;
            let d = t.0[0] * vv.normal[0] + t.0[1] * vv.normal[1] + t.0[2] * vv.normal[2];
            assert!(d.abs() < 1e-4, "球面切线应与法线正交，dot={d}");
            let len = (t.0[0] * t.0[0] + t.0[1] * t.0[1] + t.0[2] * t.0[2]).sqrt();
            assert!(approx(len, 1.0), "切线应单位化，len={len}");
        }
        assert!(valid > verts.len() / 2, "绝大多数顶点应有有效切线");
    }

    /// UV 全常量（det≈0）：无法定义方向，全部退化为哨兵零向量、不 NaN。
    #[test]
    fn constant_uvs_degrade_to_zero() {
        let verts = [
            v([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.5, 0.5]),
            v([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.5, 0.5]),
            v([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.5, 0.5]),
        ];
        let tan = generate_tangents(&verts, &[0, 1, 2]);
        assert_eq!(tan.iter().map(|t| t.0).collect::<Vec<_>>(), vec![[0.0; 4]; 3]);
    }

    /// 孤立顶点（不被任何三角引用）→ 零哨兵。
    #[test]
    fn unreferenced_vertex_is_zero() {
        let verts = [
            v([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0]),
            v([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0]),
            v([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0]),
            v([9.0, 9.0, 9.0], [0.0, 1.0, 0.0], [0.0, 0.0]),
        ];
        let tan = generate_tangents(&verts, &[0, 1, 2]);
        assert_eq!(tan[3].0, [0.0; 4]);
    }

    /// 退化索引（越界/不足三个）不 panic。
    #[test]
    fn malformed_indices_are_skipped() {
        let verts = [
            v([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0]),
            v([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0]),
        ];
        // 越界索引 + 尾部零头
        let tan = generate_tangents(&verts, &[0, 1, 99, 0]);
        assert_eq!(tan.len(), 2);
        assert!(tan.iter().all(|t| t.0.iter().all(|c| c.is_finite())));
    }
}
