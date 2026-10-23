//! glTF 2.0 模型加载（feature "3d" 门控，M8·A2）。
//!
//! 经 [`huiyu_gui_common::asset::AssetProvider`] 读取字节（桌面直读文件、Web/Android
//! 走内嵌资源），用 `gltf` crate 解析内嵌缓冲/base64 的 .glb/.gltf，把**第一个 mesh 的
//! 全部 primitive** 合并为单个 CPU 网格（位置/法线/UV0/索引），按路径全局缓存。
//!
//! 范围说明（分档交付）：
//! - 不支持节点层级变换与多 mesh（常见导出器会把场景合并为单 mesh，覆盖主要用例）；
//! - 不支持 glTF 内嵌贴图/材质（PBR 参数与贴图由 Scene3D 自身属性提供）；
//! - 骨架动画（蒙皮数据）解析后丢弃，见 Roadmap「E3 不做」。
//!
//! GPU 缓冲的构建由 [`GpuContext`](crate::render3d::GpuContext) 在首次渲染时从
//! [`cpu_mesh`] 惰性完成，本模块不触碰 wgpu 资源（Scene3D 组件所在阶段无 device）。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use once_cell::sync::Lazy;

use crate::render3d::types::Vertex;

/// 解析后的 CPU 网格数据。
pub struct CpuMeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

static GLTF_CACHE: Lazy<Mutex<HashMap<String, Option<Arc<CpuMeshData>>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 按资源路径加载 glTF 网格（进程级缓存；加载失败缓存 None，不反复重试磁盘）。
pub fn cpu_mesh(path: &str) -> Option<Arc<CpuMeshData>> {
    if let Some(hit) = GLTF_CACHE.lock().ok()?.get(path).cloned() {
        return hit;
    }
    let loaded = load_gltf_inner(path);
    if loaded.is_none() {
        tracing::warn!("glTF 模型加载失败: {path}");
    }
    GLTF_CACHE.lock().ok()?.insert(path.to_string(), loaded.clone());
    loaded
}

fn load_gltf_inner(path: &str) -> Option<Arc<CpuMeshData>> {
    let bytes = huiyu_gui_common::asset::global_provider()
        .load(path)
        .map_err(|e| tracing::warn!("glTF 读取失败 '{path}': {e}"))
        .ok()?;
    let (doc, blobs, _json) = gltf::import_slice(&bytes).ok()?;

    let mesh = doc.meshes().next()?;
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for prim in mesh.primitives() {
        let reader = prim.reader(|buffer| Some(&blobs[buffer.index()]));
        let positions: Vec<[f32; 3]> = reader
            .read_positions()?
            .collect();
        let normals: Vec<[f32; 3]> = reader
            .read_normals()
            .map(|it| it.collect())
            .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
        let uvs: Vec<[f32; 2]> = reader
            .read_tex_coords(0)
            .map(|it| it.into_f32().collect())
            .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);
        let prim_indices: Vec<u32> = match reader.read_indices() {
            Some(it) => it.into_u32().collect(),
            // 无索引 primitive：按顺序绘制
            None => (0..positions.len() as u32).collect(),
        };

        // 法线缺失或非归一化顶点统一处理，避免着色器 normalize(0) NaN
        let base = vertices.len() as u32;
        for i in 0..positions.len() {
            let n = glam::Vec3::from_array(normals[i]);
            let n = if n.length_squared() > 1e-8 { n.normalize() } else { glam::Vec3::Y };
            let uv = uvs.get(i).copied().unwrap_or([0.0, 0.0]);
            vertices.push(Vertex {
                position: positions[i],
                normal: n.to_array(),
                uv,
            });
        }
        indices.extend(prim_indices.iter().map(|&x| x + base));
    }

    if vertices.is_empty() || indices.is_empty() {
        return None;
    }
    tracing::info!("glTF 加载成功 '{path}': {} 顶点 / {} 索引", vertices.len(), indices.len());
    Some(Arc::new(CpuMeshData { vertices, indices }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手工构造最小合法 GLB：单个三角形 mesh（POSITION u32×3 + u16 索引），
    /// 内嵌 BIN 缓冲。验证 accessor 读取、法线/UV 兜底与缓存路径。
    fn build_test_glb() -> Vec<u8> {
        let json = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
"nodes":[{"mesh":0}],
"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}],
"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[-1.0,-1.0,0.0],"max":[1.0,1.0,0.0]},{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}],
"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":6}],
"buffers":[{"byteLength":42}]}"#;
        let mut json_bytes = json.as_bytes().to_vec();
        while json_bytes.len() % 4 != 0 {
            json_bytes.push(b' ');
        }
        // BIN：9 个 f32 (3 顶点) + 3 个 u16 索引 = 42 字节，补零到 4 对齐
        let mut bin: Vec<u8> = Vec::new();
        for p in [[-1.0f32, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]] {
            for v in p {
                bin.extend_from_slice(&v.to_le_bytes());
            }
        }
        for i in [0u16, 1, 2] {
            bin.extend_from_slice(&i.to_le_bytes());
        }
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let total = 12 + 8 + json_bytes.len() + 8 + bin.len();
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(&0x46546C67u32.to_le_bytes()); // "glTF"
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(total as u32).to_le_bytes());
        out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // "JSON"
        out.extend_from_slice(&json_bytes);
        out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x004E4942u32.to_le_bytes()); // "BIN\0"
        out.extend_from_slice(&bin);
        out
    }

    #[test]
    fn parse_glb_triangle_bytes() {
        // 直接测内层解析：把 GLB 字节喂 import_slice（跳过 AssetProvider 文件路径）。
        let glb = build_test_glb();
        let (doc, blobs, _json) = gltf::import_slice(&glb).expect("import_slice");
        let mesh = doc.meshes().next().expect("one mesh");
        let prim = mesh.primitives().next().expect("one primitive");
        let reader = prim.reader(|buffer| Some(&blobs[buffer.index()]));
        let positions: Vec<[f32; 3]> = reader.read_positions().expect("positions").collect();
        assert_eq!(positions.len(), 3);
        assert_eq!(positions[2], [0.0, 1.0, 0.0]);
        let idx: Vec<u32> = reader.read_indices().expect("indices").into_u32().collect();
        assert_eq!(idx, vec![0, 1, 2]);
        // 无 NORMAL / TEXCOORD_0 → 加载器兜底路径存在
        assert!(reader.read_normals().is_none());
    }

    #[test]
    fn missing_file_returns_none_and_caches() {
        assert!(cpu_mesh("__definitely_missing_model__.glb").is_none());
        // 二次调用命中负缓存，仍为 None 且不 panic
        assert!(cpu_mesh("__definitely_missing_model__.glb").is_none());
    }
}
