# Scene3D 三维场景

## 概述

Scene3D 是一块嵌入 UI 树的实时 **3D 渲染视口**，由 [wgpu](https://docs.rs/wgpu) 驱动，支持 GGX/Torrance-Sparrow
PBR 光照（金属度 / 粗糙度工作流）、方向光 + 环境光、深度测试与 MSAA 抗锯齿。它与其它组件一样实现 `Widget`
trait，可在 `.ui` 文件里以 `Scene3D` 标签声明，由布局容器定位尺寸，并支持 `auto-rotate` 自旋转动画。

与 2D 组件的关键区别在于渲染路径：

- **2D UI 层**仍由 tiny-skia 在 CPU 离屏光栅化为窗口 pixmap；
- **Scene3D 视口**在 `present` 阶段被单独渲染到 GPU 离屏 FBO（color + depth，MSAA 后 resolve），
  再由一个合成 pass 以矩形 quad 叠加回 swapchain，最后与 2D 层一并上屏。

因此 Scene3D 只在**桌面 + 开启 `gpu` feature** 时才真正渲染 3D。

## 前提条件：必须开启 `gpu` feature

Scene3D 的 3D 渲染完全由 `huiyu-gui-core` 的 `gpu` feature（`dep:wgpu` + `dep:pollster` + `dep:glam`）门控。

```bash
# 开启 gpu：显示真实旋转的 PBR 立方体 / 球体
cargo run -p huiyu-gui-example --features gpu

# 关闭 gpu（默认）：Scene3D 区域绘制占位提示「Scene3D: 需要启用 gpu feature」
cargo run -p huiyu-gui-example
```

::: warning 平台限制
`gpu` 仅对桌面目标（Windows / macOS / Linux）生效——iOS / Android / Web 没有对应的 wgpu swapchain 呈现表面，
Scene3D 在这些平台恒定显示占位提示。设备创建失败（无 GPU / 驱动异常 / 远程桌面）时，`WgpuSurface` 会整体
回退到 softbuffer 呈现，此时同样无 3D 上下文，Scene3D 显示占位。
:::

## 在 UI 中声明

```qml
VLayout {
    Scene3D {
        id: s3d_cube
        mesh: "cube"
        width: 320px
        height: 240px
        color: #409EFF
        metallic: 0.9
        roughness: 0.25
        auto-rotate: true
        rotation-speed: 0.02
        camera-distance: 4.0
    }
}
```

## DSL 属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| mesh | 网格类型 | string | `cube` / `sphere` / `plane` | `cube` |
| color | 基础色（albedo） | string | 颜色值（`#RRGGBB` 等） | `#408CFF` |
| metallic | 金属度 | number | 0.0 ~ 1.0 | 0.3 |
| roughness | 粗糙度 | number | 0.0（镜面）~ 1.0（全漫散） | 0.7 |
| camera-fov | 相机视场角 | number (度) | — | 45.0 |
| camera-distance | 相机到场景原点距离 | number | — | 4.0 |
| auto-rotate | 是否自动旋转 | bool | `true` / `false` | `true` |
| rotation-speed | 自旋转速度（弧度/帧） | number | — | 0.02 |
| light-direction | 方向光方向（光源指向场景，归一化） | string | `"x,y,z"` | `"-0.5,-1.0,-0.3"` |
| light-intensity | 方向光强度 | number | — | 1.0 |
| ambient-intensity | 环境光强度 | number | — | 0.3 |
| visible | 是否可见 | bool | `true` / `false` | `true` |

> 标准 `width` / `height` / `id` 由布局系统消费；`light-direction` 含逗号，务必用引号包裹。

## 网格类型

| mesh | 几何 | 说明 |
|------|------|------|
| `cube` | 边长 2、中心在原点的立方体 | 每面独立顶点（法线不同），24 顶点 + 36 索引 |
| `sphere` | UV 球体 | 默认 32×32 经纬分段，顶点法线即单位位置向量 |
| `plane` | XZ 平面 | 尺寸 4×4，法线朝 +Y，可用于地面参照 |

三种网格均由 `render3d::primitives` 程序化生成，首次渲染时按 `mesh` 类型惰性注册进 `GpuContext` 的网格缓存，
同类型的多个实例共享同一份 GPU 缓冲。

## 光照模型

片元着色器实现 **Cook-Torrance BRDF 简化版**：

- **法线分布** D：GGX / Torrance-Sparrow；
- **几何遮蔽** G：Smith（Schlick-GGX 近似）；
- **菲涅尔** F：Schlick 近似，`F0 = mix(0.04, albedo, metallic)`；
- **单方向光 + 环境光**叠加，Reinhard 色调映射 + γ(1/2.2) 校色后输出。

粗糙度会被钳制到最小 0.043 以避免除零高光爆炸。当前每个视口使用 `lights` 里的首个方向光。

## Rust API 动态操作

Scene3D 的材质 / 相机 / 光照参数都是 `pub` 字段，可在构造后直接赋值，或经 `set_attr` 以字符串设置
（与 DSL 解析入口同一套）：

```rust
use huiyu_gui_core::component::widget::scene3d::Scene3D;

let mut s3d = Scene3D::new(0.0, 0.0, 320.0, 240.0);

// 直接改公共字段
s3d.mesh_type = "sphere".to_string();
s3d.metallic = 1.0;
s3d.roughness = 0.1;
s3d.camera_distance = 3.0;

// 或经 set_attr（字符串，等价于 DSL 属性写法）
s3d.set_attr("color", "#E6A23C");
s3d.set_attr("light-direction", "-0.4,-1.0,-0.5");
s3d.set_attr("auto-rotate", "true");
```

自旋转由动画 tick 驱动：`auto-rotate: true` 时，每帧 `tick()` 递增 `rotation_angle` 并把组件标脏，
触发 `present` 重新渲染 3D 视口。关闭 `auto-rotate` 后场景静止，材质 / 相机属性变化时仍需让组件重新标脏
（`Application::request_redraw` / 属性绑定刷新）才会重绘。

> 运行时定位某个已渲染的 Scene3D 实例并改其字段，可沿用框架为各组件提供的按 `id` / 按类型分发通道
> （与 [Canvas](canvas.md) 的 `update_all_canvases` 同构）；本页示例仅演示可写字段与取值语义。

## 渲染管线内部（进阶）

一个 `present` 帧的时序：

1. `begin_3d_frame()` 清空上一帧视口收集器；
2. `render_to_rgba` 光栅化 2D 层，期间每个 Scene3D 的 `render()` 把自身视口数据
   （相机 / 光源 / 材质 / model 矩阵 / 屏幕矩形）推入全局 `VIEWPORT_COLLECTOR`；
3. 上传 2D pixmap 到 base 纹理；
4. `drain_3d_viewports()` 取出本帧视口；
5. 2D blit pass 以 `LoadOp::Clear` 起帧把 UI 层写入 swapchain；
6. `GpuContext::render_viewports`：逐视口渲染 PBR 到各自离屏 FBO（MSAA + resolve），
   再以单个合成 pass（`LoadOp::Load` 保留 2D 层）把每个视口的 3D 结果作为矩形 quad 覆盖到 swapchain；
7. `submit` + `present`。

相关源码位于 `huiyu-gui-core/src/render3d/`（`types` / `uniforms` / `primitives` / `pipeline` / `texture` / `mod`），
组件位于 `huiyu-gui-core/src/component/widget/scene3d.rs`，合成接入位于 `huiyu-gui-core/src/window/wgpu_surface.rs`。
