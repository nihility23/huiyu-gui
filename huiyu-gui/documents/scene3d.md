# Scene3D 三维场景

## 概述

Scene3D 是一块嵌入 UI 树的实时 **3D 渲染视口**，由 [wgpu](https://docs.rs/wgpu) 驱动，支持
GGX/Torrance-Sparrow PBR 光照（金属度 / 粗糙度工作流）、**多光源**（方向光 + 点光，单视口最多 4 盏）、
**三贴图通道**（albedo 基础色 + normal 法线 + metallic-roughness，共用 UV 平铺/偏移、切空间 TBN 采样）、
自发光、unlit 无光照模式、glTF 模型、自旋转动画、CPU 射线**拾取 + 实体级 `@click`** 与
**orbit 轨道交互相机**（视口内拖拽公转旋转、滚轮缩放）。它与其它组件一样实现 `Widget` trait，
可在 `.ui` 文件里以 `Scene3D` 标签声明，由布局容器定位尺寸；放入 `ScrollView` 时合成画面
会随滚动被容器视口正确裁剪。

与 2D 组件的关键区别在于渲染路径：

- **2D UI 层**仍由 tiny-skia 在 CPU 离屏光栅化为窗口 pixmap；
- **Scene3D 视口**在 `present` 阶段被单独渲染到 GPU 离屏 FBO（color + depth），
  再由合成 quad 以矩形区域叠加回 swapchain，与 2D 层一并上屏。

因此 Scene3D 只在**桌面 + 开启 `3d` feature** 时才真正渲染 3D。

## 前提条件：必须开启 `3d` feature

Scene3D 的组件本体与 3D 渲染完全由 `huiyu-gui-core` 的 `3d` feature
（自动开启 `gpu`，即 `3d = ["gpu", "dep:glam", "dep:gltf"]`）门控。

```bash
# 开启 3d：显示真实旋转的 PBR 场景
cargo run -p huiyu-gui-example --features 3d

# 关闭 3d（默认，含仅开 gpu）：Scene3D 标签按未知控件跳过，不创建组件、区域不显示
cargo run -p huiyu-gui-example
```

::: warning 平台限制
`3d` 仅对桌面目标（Windows / macOS / Linux）生效——iOS / Android / Web 没有对应的 wgpu swapchain
呈现表面。设备创建失败（无 GPU / 驱动异常 / 远程桌面）时，`WgpuSurface` 会整体回退到 softbuffer
呈现，此时同样无 3D 上下文。
:::

## 在 UI 中声明

单实体（顶层属性直接驱动唯一实体，写法与旧版完全兼容）：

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

多实体 + 多光源（`<Entity3D>` / `<Light>` 子标签）：

```qml
Scene3D {
    width: 480px
    height: 260px
    camera-distance: 7.0
    background: #10182a
    Entity3D { mesh: "cube"   position: "-2.6,0,0" color: #409EFF metallic: 0.8 roughness: 0.25 }
    Entity3D { mesh: "torus"  position: "0,0,0"    color: #E6A23C rotation-offset: 60 }
    Entity3D { mesh: "sphere" position: "2.6,0,0"  color: #F56C6C emissive: "#2a0505" }
    Light { type: "directional" direction: "-0.4,-1.0,-0.5" intensity: 1.0 }
    Light { type: "point" position: "0,2.5,2.5" color: "#FF8833" intensity: 2.0 range: 9.0 }
}
```

> 存在 `<Entity3D>` 子标签时，未被顶层属性定制过的隐式默认实体自动移除；顶层实体级属性
> （`mesh`/`color`/`texture` 等）在无子标签时作用于唯一隐式实体，有子标签时广播给全部实体（统一换肤）。

## Scene3D 顶层属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| mesh | 网格类型 | string | 见「网格类型」表 | `cube` |
| model | glTF 模型路径（设置后 mesh 自动为 `gltf`） | string | `assets/xx.glb` | — |
| texture | albedo 贴图路径 | string | `assets/image/x.png` | — |
| normal-texture | 法线贴图路径（切空间，RGB→[-1,1]；未设置时绑中性贴图，几何法线不变） | string | `assets/image/n.png` | — |
| mr-texture | metallic-roughness 贴图路径（glTF 打包：g=粗糙度、b=金属度；未设置时沿用 metallic/roughness 标量） | string | `assets/image/mr.png` | — |
| color | 基础色（albedo，与贴图相乘） | string | 颜色值（`#RRGGBB`/`#RRGGBBAA`） | `#408CFF` |
| metallic | 金属度 | number | 0.0 ~ 1.0 | 0.3 |
| roughness | 粗糙度 | number | 0.0（镜面）~ 1.0（全漫散） | 0.7 |
| emissive | 自发光色（不受光照影响） | string | 颜色值 | 无 |
| unlit | 无光照模式（直接输出基础色×贴图） | bool | `true` / `false` | `false` |
| uv-tiling | 贴图 UV 平铺（sampler 为 Repeat 寻址） | string | `"x,y"` | `"1,1"` |
| uv-offset | 贴图 UV 偏移 | string | `"x,y"` | `"0,0"` |
| camera-fov | 相机视场角 | number (度) | — | 45.0 |
| camera-distance | 相机距离（写入 camera-position 的 z） | number | — | 4.0 |
| camera-position | 相机位置 | string | `"x,y,z"` | `"0,1,4"` |
| camera-target | 相机注视点（orbit 开启时亦为公转中心） | string | `"x,y,z"` | `"0,0,0"` |
| camera-near / camera-far | 近/远裁剪面 | number | — | 0.1 / 100.0 |
| orbit | 轨道交互相机：视口内拖拽旋转、滚轮缩放（见下） | bool | `true` / `false` | `false` |
| auto-rotate | 是否自动旋转（场景总开关） | bool | `true` / `false` | `true` |
| rotation-speed | 自旋转速度（弧度/帧） | number | — | 0.02 |
| rotation-axis | 自转转轴（无需归一化） | string | `"x,y,z"` | `"0,1,0"` |
| background | 视口背景（同时驱动 2D 占位底色与离屏清屏色；AA 通道 <255 时与 2D 底层透明合成） | string | `#RRGGBB` / `#RRGGBBAA` | `#1A1A26` |
| light-direction | （单灯简写）方向光方向 | string | `"x,y,z"` | `"-0.5,-1.0,-0.3"` |
| light-intensity | （单灯简写）方向光强度 | number | — | 1.0 |
| ambient-intensity | 环境光强度（RGB 均等） | number | — | 0.3 |
| env-top / env-horizon / env-ground | 渐变天空三段色：天顶/地平线/地面（sRGB 转线性后入 IBL） | string | 颜色值 | `#6EA8DC` / `#C8CBD8` / `#4A423A` |
| env-intensity | 渐变天空 IBL 强度（0=完全关闭，既有页面零回归；>0 点亮金属/环境反照） | number | — | 0.0 |
| shadow | 方向光阴影映射（shadow map 1024² + 3×3 PCF；仅第一盏方向光投影，false=跳过 shadow pass 零开销） | bool | `true` / `false` | `false` |
| msaa | 可选多重采样抗锯齿：`1`=关闭，`4`=4x MSAA（离屏 4x color/depth + resolve 到单采样纹理再合成；设备/格式不支持 4x 时自动降级 1x；`true`/`false` 为别名） | number / bool | `1` / `4` | `1` |
| z-order | 3D 层级：`above`=合成于 2D 之上，`below`=3D 在 2D 之下、其自身矩形内在 2D 层打透明洞使 3D 穿透（重叠 2D 控件仍正常遮盖） | string | `above` / `below` | `above` |
| visible | 是否可见 | bool | `true` / `false` | `true` |

> 标准 `width` / `height` / `id` 由布局系统消费；含逗号的值务必用引号包裹。
> 颜色值解析为 sRGB 后转线性空间进入 PBR 运算，输出端 shader 做 γ(1/2.2) 还原，观感与 2D 层一致。

## `<Entity3D>` 子标签属性

| 参数 | 说明 | 默认值 |
|------|------|--------|
| name / id | 实体名（M8·D3 拾取命中后作为 `@click` 事件 value；留空回退为实体下标字符串） | 空 |
| mesh / model | 网格类型 / glTF 模型路径 | `cube` |
| texture | albedo 贴图路径 | — |
| normal-texture | 法线贴图路径（切空间） | — |
| mr-texture | metallic-roughness 贴图路径（g=粗糙度、b=金属度） | — |
| color / metallic / roughness / emissive / unlit | 材质（同顶层） | 同顶层 |
| uv-tiling / uv-offset | 贴图 UV 变换 | `"1,1"` / `"0,0"` |
| position | 实体位置（世界坐标） | `"0,0,0"` |
| scale | 均匀缩放 | 1.0 |
| rotation-offset | 初始欧拉角（度，绕场景 rotation-axis） | 0 |
| auto-rotate | 该实体是否参与自转（顶层为总开关） | `true` |

实体变换按 `T(position) × R(rotation-axis, rotation-offset°+自转角) × S(scale)` 组装。

## `<Light>` 子标签属性

| 参数 | 说明 | 默认值 |
|------|------|--------|
| type | `directional`（direction 为传播方向）/ `point`（position 为光源位置） | `directional` |
| direction | 方向光方向 `"x,y,z"` | `"-0.5,-1.0,-0.3"` |
| position | 点光位置 `"x,y,z"` | — |
| color | 光色 | `#FFFFFF` |
| intensity | 强度 | 1.0 |
| range | 点光衰减半径（smooth 窗口衰减，0 = 不衰减） | 0 |

单视口最多 **4 盏**（`MAX_LIGHTS`），超出部分渲染时截断。

## 网格类型

| mesh | 几何 | 说明 |
|------|------|------|
| `cube` | 立方体 | 24 顶点（每面独立法线）+ 36 索引 |
| `sphere` | UV 球体 | 32×32 经纬分段 |
| `plane` | XZ 平面 | 尺寸 4×4，法线朝 +Y |
| `cylinder` | 圆柱 | 32 段侧面 + 上下封盖 |
| `cone` | 圆锥 | 32 段侧面 + 底面封盖 |
| `torus` | 圆环 | 32×16 分段，管半径 0.5 |
| `capsule` | 胶囊 | 圆柱体 + 两端半球，法线处处连续 |
| `gltf` | glTF 模型 | 由 `model` 属性指定路径（见下） |

程序化网格由 `render3d::primitives` 生成，首次渲染时按类型惰性注册进 `GpuContext` 网格缓存，
同类型多实例共享同一份 GPU 缓冲。

## glTF 模型加载（`model` 属性）

`model: "assets/model/xx.glb"`（`.gltf` 需内嵌缓冲）经 `gltf` crate 在 CPU 侧解析：
取**第一个 mesh 的全部 primitive** 合并为单网格（位置/法线/UV0/索引），按路径全局缓存（加载失败
有负缓存，不反复重试）；GPU 缓冲由 `GpuContext` 首次渲染时惰性上传。

当前范围限制（Roadmap M8·A2/A3 分档交付）：

- 不支持节点层级变换与多 mesh 场景（常见导出器会合并为单 mesh）；
- 不支持 glTF 内嵌贴图/材质（PBR 参数与贴图由 Scene3D 属性提供）；
- 骨架动画（蒙皮数据）解析后丢弃（Roadmap「E3 不做」）。

## 光照模型

片元着色器实现 **Cook-Torrance BRDF 简化版**：

- **法线分布** D：GGX / Torrance-Sparrow；
- **几何遮蔽** G：Smith（Schlick-GGX 近似）；
- **菲涅尔** F：Schlick 近似，`f0 = mix(0.04, base, metallic)`，漫反射色 `diffuse = base × (1−metallic)`
  （两者均由基础色独立导出，符合 glTF 规范）；
- **多光源循环**：方向光统一方向；点光按表面→光源距离 smooth 窗口衰减 `clamp(1−d/r, 0, 1)²`；
- **环境光** `ambient × diffuse × 0.1`、**自发光** emissive 在色调映射前叠加；
- **渐变天空 IBL**（M8·C4，`env-intensity > 0` 时启用）：解析式 three-color sky 按方向采样
  （天顶→地平线→地面 `sqrt|dir.y|` 插值，不建 cubemap/额外 pass）；
  漫反射项 `sky(N) × diffuse × (1−F)`，镜面项 `sky(粗化反射方向) × F`（反射方向按
  `roughness²` 向法线混合的 Karis 经验近似，高粗糙度反照变宽变柔）；
  `env-intensity = 0`（默认）时着色器完全跳过该支路，与无此特性行为逐位一致；
- **方向光阴影**（M8·C3，`shadow: true` 时启用）：每帧先跑 depth-only shadow pass 把全部实体渲进
  1024² Depth32Float shadow map（光空间正交投影 ±8 视锥，光向近竖直时 up 轴自动切 Z 防退化），
  片元内对第一盏方向光做 3×3 PCF（`textureLoad` 整数纹素显式采样，避开 GL 后端 comparison sampler
  与 naga 对 depth+sampleLevel 组合的限制）；法线偏移 0.03 + 深度 bias 0.0025 抗自遮蔽/条纹；
  光覆盖范围外、点光、其余方向光均不受影；`shadow: false`（默认）不分配 shadow map、着色器
  完全跳过采样支路，与无此特性行为逐位一致；
- **unlit 模式**（`unlit: true`）：跳过全部光照，直接输出 `base_color × 贴图`（仅 γ 校正）；
- Reinhard 色调映射 + γ(1/2.2) 校色后输出。

粗糙度钳制到最小 0.043 以避免除零高光爆炸。

> **材质选型提示**：`metallic: 1.0` 时漫反射与环境光项整体归零（二者均乘 `(1−metallic)`），
> 若不开 `env-intensity`，高金属度 + 低粗糙度曲面只剩针尖状 GGX 高光，视觉接近全黑——
> 这是物理正确的 PBR 行为而非渲染缺陷。纯金属受光现由 **渐变天空 IBL**（M8·C4）提供：
> 配 `env-intensity: 1.0`（可叠加自定义 `env-top/env-horizon/env-ground` 三色）即可用镜面环境项
> 反照天光点亮金属面（headless 回读测试 `metallic_entity_lit_by_env_ibl` 钉住该行为）；
> 不想要环境反照的旧页面保持默认 `env-intensity: 0` 即可，另可用 `emissive` 补亮。

## Rust API 动态操作

Scene3D 的实体/光源/相机/背景均为 `pub` 字段（`entities: Vec<EntityDesc>`、`lights: Vec<LightDesc>` 等），
可在构造后直接赋值、`add_entity` / `add_light` 追加，或经 `set_attr` / `apply_attr` 以字符串设置
（与 DSL 解析同一入口）：

```rust
use huiyu_gui_core::component::widget::scene3d::{Scene3D, EntityDesc, LightDesc};

let mut s3d = Scene3D::new(0.0, 0.0, 320.0, 240.0);

// 场景级与隐式实体属性（字符串，等价 DSL 写法）
s3d.apply_attr("color", "#E6A23C");
s3d.apply_attr("rotation-axis", "1,0.5,0");
s3d.apply_attr("background", "#10182a");

// 追加实体与点光源
let mut e = EntityDesc::default();
e.set_attr("mesh", "torus");
e.set_attr("position", "2.0,0,0");
s3d.add_entity(e);

let mut l = LightDesc::default();
l.set_attr("type", "point");
l.set_attr("position", "0,2.5,2.5");
l.set_attr("color", "#FF8833");
s3d.add_light(l);
```

自旋转由动画 tick 驱动：`auto-rotate: true` 时，每帧 `tick()` 递增各实体转角并把组件标脏，
触发 `present` 重新渲染 3D 视口。关闭后场景静止，属性变化需让组件重新标脏才会重绘。

## 命令式 API 与数据绑定（M8·F4）

### DSL 属性绑定（顶层）

与 2D 组件同一套 `{{field}}` 机制：Scene3D **顶层属性**可直接绑定 View 字段，事件回调后
`apply_attr_bindings → set_widget_attr → apply_attr` 自动推送。推送到实体级属性（`color`/`metallic`/
`roughness`/`emissive`/`texture`/`unlit`/`uv-tiling` 等）时，`apply_attr` 的 `_ =>` 分支会**广播到全部实体**，\n适合“统一换肤”；推送到场景级属性（`camera-*`/`auto-rotate`/`background`/`env-*`/`shadow`/`orbit`）时，
仅更新 Scene3D 自身字段、不触及实体。

```qml
Scene3D {
    id: main_scene
    color: {{accent}}           // 广播到所有实体的基础色
    metallic: {{metallic}}
    rotation-speed: {{spin}}
    env-intensity: {{env}}
    Entity3D { name: "cube"  mesh: "cube"   position: "-2.6,0,0" }
    Entity3D { name: "torus" mesh: "torus"  position: "2.6,0,0" }
}
```

> 回调里 `self.accent = "#FF6600".into();` 后，框架自动推送使两个实体同时变为橙色。

**已知限制**：`<Entity3D>` 子标签内部的属性 (`position` / `name` 等) **尚不支持 `{{field}}` 绑定**（工厂 `attr_to_text`
不识别 Interpolation，需为子实体建立独立 widget_id 穿透机制，属后续批次）；现阶段子标签内一律静态声明，
动态属性走下面“命令式 API”。

### 命令式实体增删

工厂从 DSL `id: "…"` 写入 `Scene3D.id`，业务侧按字符串 id 定位实例并闭包修改；命中后框架自动
`mark_dirty`，下帧 present 重新收集视口合成（与 Tree/List/MenuBar 同惯例）。方法链：

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::scene3d::EntityDesc;

// 新增一个实体
global_api::with_scene3d_by_id("main_scene", |s| {
    let mut e = EntityDesc::default();
    e.name = "new".into();
    e.mesh_type = "sphere".into();
    e.position = [2.0, 0.0, 0.0];
    s.add_entity(e);
});

// 命中名字定向改属性（不新建）
global_api::with_scene3d_by_id("main_scene", |s| {
    s.set_entity_attr_by_name("new", "color", "#F56C6C");
});

// 删除
global_api::with_scene3d_by_id("main_scene", |s| {
    s.remove_by_name("new");       // 命中名字删除一个
    // s.remove_entity(0);         // 下标删除
    // s.clear_entities();         // 清空（下帧 3D 区域仅背景清屏）
});
```

**可用方法一览**（均 `pub`）：

| 方法 | 行为 |
|------|------|
| `entity_count()` | 当前实体数量 |
| `find_by_name(name)` | 首次命中的下标（空串永远 None） |
| `add_entity(EntityDesc)` | 追加；隐式默认实体未被定制过时自动丢弃 |
| `remove_entity(index)` | 按下标删除，越界返回 None |
| `remove_by_name(name)` | 按名删除，不命中返回 false |
| `clear_entities()` | 清空全部（幂等） |
| `set_entity_attr_by_name(name, key, value)` | 命中单实体定向写属性（与 DSL 同 set_attr入口） |
| `set_entity_attr_by_index(index, key, value)` | 按下标定向写属性 |

定位入口三层同名转发：`global_api::with_scene3d_by_id`（公开门面）→ `WidgetFactory::with_scene3d_by_id`
（core 内部，遍历所有视图注册表、首个命中即返回）→ `WidgetRegistry::with_scene3d_by_id`（仅在单个视图注册表内查找）；
均仅 `3d` feature 下存在，命中后自动标脏。

## 实体变换动画（M8·E1）

直接复用 `PropertyAnimation` 非可视组件——扩展 `AnimatableProperty` 枚举新增 5 个 3D 变体，
路由侧旁路 Widget 几何 API（`set_position/set_size/anim_rects`）直写实体字段，
避免与“绝对坐标语义”相互干扰。

### DSL 写法

```qml
Scene3D { id: "main_scene"
    Entity3D { name: "ball"  mesh: "sphere" position: "0,-3,0" }
    Entity3D { name: "box"   mesh: "cube"   position: "2,0,0" }
}

// 弹跳：ball 实体沿世界 Y 轴从 -3 到 3 循环
PropertyAnimation {
    target: "main_scene"      // Scene3D 的 DSL id
    entity: "ball"             // 目标实体 name（不写时回退到隐式 index 0）
    property: "position-y"    // 可选：position-x/position-y/position-z/scale/rotate
    from: -3.0
    to: 3.0
    duration: 1500
    easing: "ease-in-out"
    loop: true
    auto-start: true
}

// 旋转 + 缩放：box 实体 45°/s 自转 + 呼吸缩放
PropertyAnimation {
    target: "main_scene"; entity: "box"; property: "rotate"
    from: 0; to: 360; duration: 8000; loop: true; auto-start: true
}
PropertyAnimation {
    target: "main_scene"; entity: "box"; property: "scale"
    from: 0.8; to: 1.2; duration: 2000; easing: "ease-in-out"
    loop: true; reverse: true; auto-start: true
}
```

**属性名映射**（`AnimatableProperty::from_str`）：

| DSL 属性名 | 枚举变体 | 写入字段 | 单位 |
|-----------|-----------|-----------|------|
| `position-x` / `position_x` / `px` | `PositionX` | `EntityDesc::position[0]` | 世界坐标 |
| `position-y` / `position_y` / `py` | `PositionY` | `EntityDesc::position[1]` | 世界坐标 |
| `position-z` / `position_z` / `pz` | `PositionZ` | `EntityDesc::position[2]` | 世界坐标 |
| `scale` | `Scale` | `EntityDesc::scale` | 均匀缩放因子 |
| `rotate` / `rotation` / `rotation-offset` / `rotation_offset` | `Rotate` | `EntityDesc::rotation_offset` | 欧拉角（度） |

### 行为要点

- **写入目标**：`target` 定位 Scene3D，`entity` 定位实体（未写或空串时回退 index 0，与
  无子标签隐式单实体旧页面自然兼容）；名字不存在时 `apply_entity3d_transform` 返回 false，
  不会隐式新建也不影响其它实体。
- **与 auto-rotate 共存**：`rotate` 动画写 `rotation_offset`（固定欧拉初值），`auto-rotate` tick
  累加 `angle`（自转角），两个字段互不干扰，渲染侧将叠加一同一转轴上。
- **不走 `anim_rects`**：Scene3D 本体屏幕几何不变（仅实体字段刷新），不需“渲染循环
  set_position 被后续渲染复位”的覆盖矩形机制；Scene3D `render()` 每帧从 `entities` 重新采集
  → `present` 按 `viewport_id` MERGE 合成新姿态（与 D3/B3/F4 同一链）。
- **顶层 + ScrollView 内双路径**：顶层 `tick_loading_widgets` 命中后 `dirty_widgets.insert(scene_id)`；
  ScrollView 内 `tick_animations` 旁路命中后 `needs_full_redraw=true`（带动子树 Scene3D 重新 render），
  与既有 `anim_rects` 2D 路径隔离。

### Rust 侧入口

`PropertyAnimation` 新增字段 `pub entity: Option<String>`；`AnimatableProperty` 新增 5 个变体与
`is_entity3d()` 判定。`Scene3D` 提供集中式写入入口：

```rust
pub fn apply_entity3d_transform(
    &mut self,
    entity: Option<&str>,
    prop: AnimatableProperty,
    value: f32,
) -> bool
```

非 实体变换属性（传入 X/Y/W/H/Opacity）返回 false；`entity` 名字不命中也返回 false（不新建）；
命中时写对应字段并返回 true。业务侧可搭 `with_scene3d_by_id` 手动推一帧（与动画 tick 无差异），
也可在回调里直接写 `entities[i].position/scale/rotation_offset` 后标脏。

## z-order 层级控制（M8·F2）

默认 Scene3D 的 3D 画面合成于 2D UI **之上**（`z-order: "above"`）。设为 `"below"` 后，
该视口的 3D 先于 2D 层合成，其**自身矩形**在 2D 层被擦为透明（打洞），于是 3D 从洞中穿透显示，
而与它重叠的其它 2D 控件仍按正常绘制顺序**盖在 3D 之上**——实现「2D 浮于 3D 背景之上」的分层观感。

```qml
Scene3D {
    id: scene_bg
    width: 640px
    height: 360px
    z-order: "below"          // 3D 作背景层，2D 控件覆盖其上
    mesh: "sphere"
    background: "#0b1020"
}
```

**实现要点**（均限于 `3d` feature，`above` 默认与旧行为逐位一致、零回归）：

- 2D 呈现路径的 blit 管线由「强制不透明 + 无混合」改为**预乘 alpha 混合**
  （`ONE / ONE_MINUS_SRC_ALPHA`，base 纹理本就是 tiny-skia 预乘像素）。不透明像素
  （alpha=255）混合结果与旧写法逐位一致，仅透明洞区让位给下方 3D，故对纯 2D/无 3D 页面零回归；
- `z-order: "below"` 时 Scene3D 的 `render()` 不再铺不透明背景占位矩形，改调用
  `Render::punch_transparent` 在 base 把自身矩形擦为全透明（预乘 RGBA 全 0）；
- `present()` 的**单个** swapchain pass 内按 `Viewport3DEntry::z_below` 分流：
  `Clear → composite(below 3D) → 2D blit → composite(above 3D)`；分流列表携带视口在缓存中的
  原始下标，保证与 `render_offscreen` 的离屏槽位 key 对齐；
- `Render::punch_transparent` 默认 no-op：不支持透明打洞的渲染器（含 softbuffer 回退）中
  `below` 退化为被 2D 遮盖，不影响其它。

::: warning 使用边界
`below` 依赖 2D 层在该矩形内**除 Scene3D 自身占位外无其它不透明绘制**。若父容器在其之下铺了
不透明底色，会被该底色遮住（打洞发生在 Scene3D 绘制时、晚于父容器）；典型用法是把 `below` 的
Scene3D 作为页面背景层、其上再叠不放不透明底的透明控件。观感待实机确认，已由 Scene3D 层
`z_below` 解析与视口采集单测钉住行为。
:::

## 轨道交互相机（`orbit: true`）

`orbit` 开启后相机完全由球坐标驱动（yaw/pitch/距离，中心为 `camera-target`），交互惯例：

- **拖拽旋转**：按住视口内任意位置拖动，「抓取场景随动」——右拖视角左移、下拖视角上仰；
  pitch 钳制 ±85° 防万向锁翻转，yaw 无限累计（内部 wrap 防精度漂移）；
- **滚轮缩放**：向上滚拉近、向下滚推远，指数映射（缩放速率与当前距离成正比），
  距离钳制 `0.5 – 50`；orbit 开启且命中视口时滚轮被**独占**，不会连带滚动外层页面；
- **初始姿态不跳变**：`orbit` 开启瞬间从当前 `camera-position/camera-target` 反推球坐标；
  开启后再改 `camera-position` / `camera-distance` / `camera-target` 会重新同步反推，
  「先用 camera-* 定机位、后开 orbit」的既有页面行为不变；
- 顶层与 `ScrollView` 内的 Scene3D 均支持；拖拽/滚轮事件由所在容器正确路由（内容空间坐标，
  与滚动偏移复合）。

Rust 侧可编程控制：`set_orbit_enabled(on)`、直接赋值 `orbit_yaw/orbit_pitch/orbit_distance`
（均为 `pub` 字段），或 `apply_attr("orbit", "true")`。

## 法线贴图与 metallic-roughness 贴图（M8·B3）

三张贴图（albedo / normal / mr）共用一套 UV（`uv-tiling`/`uv-offset`）与同一个 sampler
（线性过滤 + Repeat 寻址，避免新增绑定）；`model_pool` 键已扩至
`(视口序号, 实体序号, 网格, albedo, normal, mr)` 六元组，任一贴图路径变化自动重建绑定组。

- **`normal-texture`**：切空间法线贴图（常见 OpenGL 约定：+Y 向上；DirectX 贴图需自行翻转 G 通道）。
  CPU 侧由 `render3d::tangents::generate_tangents` 按角度加权（MikkTSpace 等价）生成顶点切线/手性，
  随网格上传为独立第二顶点缓冲（`VertexTangent`：location 3 / `vec4<f32>` / stride 16，
  xyz=world 归一化切线 T、w=手性 ±1；`Vertex` 布局保持 32B 不变，shadow pipeline 不消费切线）。
  片元内先解出 TBN：`T = normalize(tangent.xyz)`、`B = cross(N,T) * tangent.w`、
  `nts = textureSample(normal_tex, uv).xyz * 2.0 - 1.0`，最终 `normal = normalize(T*nts.x + B*nts.y + N*nts.z)`。
  未设置时 `default_normal_texture` 绑中性 `(0.5,0.5,1,1)` 1×1 → 结果 ≈ 几何法线，**零回归**；
  退化三角（孤立顶点/零面积 UV）输出零切线，`length(tangent) < 0.0001` 哨兵自动回退几何法线。
- **`mr-texture`**：glTF 规范的 metallicRoughnessTexture——按 R/G/B 打包，本项目只采样
  **g=roughness、b=metallic**（R 通道的 occlusion 未实现）。启用由路径是否非空决定
  （`ModelUniform.mr_enabled` 复用原 `_pad` 位置，uniform 大小仍 128 不变）；
  未启用时沿用 `metallic`/`roughness` 标量属性，**零回归**。默认绑 1×1 `(0,0,0,255)` 占位。

```qml
Entity3D {
    mesh: "plane"
    texture: "assets/image/wall.png"           // albedo
    normal-texture: "assets/image/wall_n.png"  // 切空间法线（+Y 向上）
    mr-texture: "assets/image/wall_mr.png"     // g=粗糙度、b=金属度
    uv-tiling: "4,4"
}
```

Headless 回读端到端测试两个（`render3d::readback_tests::*`）通过
`register_dynamic_asset` 注入内存 PNG 钉住行为：
`normal_map_inverted_darkens_front_face`（正向中性基线均亮 130 vs 反转发线 (128,128,0) 翻暗至 0，
正面 n·l 归零），`mr_texture_metallic_darkens_front_face`（基线 130 vs MR (0,255,255) 拉满金属度
使 diffuse 归零压暗至 71），信号差异均 ≥ 20 灰阶；凹凸细节与金属观感待实机确认。

## 实体拾取与 `@click`（`orbit: false` 时生效）

M8·D3 提供 CPU 侧射线拾取（ray casting）：点击视口时从屏幕点生成世界空间射线
（`view_proj` 逆矩阵 unproject），对每个实体的三角几何做 Möller–Trumbore 求交，取**最近命中**
实体（双面均可命中、天然处理遮挡）。几何与 GPU 上传同一事实源（`primitives::primitive_cpu_mesh`
程序化图元 / `gltf_loader::cpu_mesh` 模型），保证拾取面与光栅面逐三角一致。

**事件语义**（与 `MouseArea` 同惯例：按下记录、抬起派发，QML `onClicked` 语义）：

- 仅在 **`orbit` 关闭态**接线拾取——`orbit: true` 时按下被轨道拖拽消费，不触发 `@click`（避免扰动旋转交互）；
- 一次「按下—抬起」均落在视口矩形内才拾取；命中实体后向该 Scene3D 派发 `@click`，
  事件 value = 命中实体 `name`（未命名回退为实体下标字符串）；点击空白区无实体命中则不派发；
- `ScrollView` 内嵌套 Scene3D 的拾取（内容空间坐标路由）待后续批次接线，当前仅顶层视口生效。

```qml
Scene3D {
    id: scene
    width: 480px
    height: 260px
    auto-rotate: false
    @click: "on_entity_clicked"   // 回调参数 = 命中实体名
    Entity3D { name: "red"   mesh: "cube"   position: "-2.6,0,0" color: #F56C6C }
    Entity3D { name: "blue"  mesh: "sphere" position: "2.6,0,0"  color: #409EFF }
}
```

Rust 侧纯函数/方法（均可无头单测）：`render3d::pick::pick_entity(camera, rect, sx, sy, &entities)`
返回最近命中实体下标；组件层 `Scene3D::pick_at(sx, sy) -> Option<usize>`、
`pick_entity_name(sx, sy) -> Option<String>`（未命名回退下标）、`note_pick_press(x, y)`。

## ScrollView 内的视口裁剪

Scene3D 放入 `ScrollView` 时，合成画面按「视口矩形 ∩ 容器可见裁剪窗 ∩ 屏幕」scissor 裁剪：

- **部分滚出**：3D 只贴在可见窗内，不覆盖表头/容器外区域；离屏仍按全视口渲染，透视不畸变；
- **滚动跟随**：每帧重新收集滚动后的屏幕位置，3D 画面随内容同步平移；
- **完全滚出**：合成自动清位，不留旧姿态残影；滚回来时姿态保持（相机球坐标不随滚动变化）；
- 条带增量重绘（双缓冲滚动）路径下同样正确：容器会临时换用内容区完整裁剪重绘 Scene3D，
  避免合成 scissor 拿到窄条带而把 3D 贴成一条；
- **嵌套容器**：Scene3D 位于 `ScrollView` 套 `ScrollView` 的内层时，外层宿主每帧递归驱动内层
  动画并重收集内层视口（内层子件不在顶层注册表集合中）；内层整体滚出外层视口时，其内部
  全部 Scene3D 逐个注册 hidden 清位，不会残留旧姿态画面。

## 渲染管线内部（进阶）

一个 `present` 帧的时序（见 `window::wgpu_surface`）：

1. 2D 树渲染阶段，每个 Scene3D 的 `render()` 画背景占位矩形（`z-order: "below"` 时改打透明洞）
   并把视口数据（相机 / 光源数组 / 实体数组 / 背景 / 屏幕矩形 / 宿主裁剪窗 `clip` /
   `z_below`）连同**所属窗口 id**（取自 `render.window_id()`）推入全局 `VIEWPORT_COLLECTOR`
   （条目键为 `(u64, Viewport3DEntry)`，M8·F5 多窗口按窗口分桶）；
2. `present()` 开头 `drain_3d_viewports_for(window_id)`（`window_id` 即本 surface 收到之
   `render.window_id()`，位于 damage 早返回**之前**）——**只摘除本窗口**的视口条目，其它窗口的
   待合成视口原样留在收集器里，供各自的 `present()` 后续取用（M8·F5 多窗口隔离）；整树渲染标志
   同样按窗口维护（`mark_full_tree_render`/`take_full_tree_render` 携 `window_id`），一窗切页整体替换
   不影响另一窗的增量判定；视口缓存维护：
   整树帧用收集结果**整体替换**（顺带清理切页后已不在页的旧视口）；增量帧按视口 `id`
   （Scene3D 实例序号）**合并**——同 id 覆盖为新姿态、新 id 追加、hidden 清位项并入后即剔除，
   本帧未被重收集的视口保持上帧姿态继续合成（避免部分重收集帧丢掉其它区域 3D 造成闪烁）；
   收集器为空且本帧未跑整树渲染时沿用缓存（防 hover 闪烁）；
3. `GpuContext::render_offscreen`：逐视口渲染 PBR 到各自离屏目标（按 `(视口序号,宽,高,采样数)` 缓存复用），
   背景按 `background` 属性清屏；`shadow: true` 且第一盏为方向光时，PBR pass 前先跑 depth-only
   shadow pass 写进按视口槽位缓存的 shadow map（注意：同一张深度纹理不可在单 pass 内既写又采样，
   shadow pass 绑 1×1 占位图的独立绑定组）；
   `msaa: 4` 且设备/格式支持 4x 时（`GpuContext::pipeline_msaa4` 非空），color/depth 用 4x 多重采样，
   PBR pass 通过 `resolve_target` 把结果解到单采样 resolve 纹理再供合成采样；能力不足时自动
   降为 1x（配置环境变量 `HYGUI_DISABLE_MSAA=1` 可整体强制关闭——GL 后端 resolve 不稳时的逃生阀）；
4. **单个** swapchain render pass 内（M8·F2 按 z-order 分流）：`LoadOp::Clear` →
   先合成 `z_below` 组 quad → 2D blit（预乘 alpha 混合，不透明区覆盖、透明洞保留下方 3D）
   → 再合成 `above`（默认）组 quad。`composite_into_pass` 把每个视口的离屏结果作为矩形 quad
   （straight alpha 混合）叠加，逐视口按 `rect ∩ clip ∩ 屏幕` 设 scissor（hidden/零尺寸/空交集视口直接跳过）；
   逻辑→物理按 `window.get_scale_factor()` 折算：离屏尺寸 `(宽×scale, 高×scale)` 截断取整，scissor
   原点向下取整、右/下边界向上取整并夹到目标边界，1.25/1.5 等分数缩放与高 DPI 下同样对齐且不越界；
   分流列表携带视口原始下标，与步骤 3 的离屏槽位 key 对齐；
5. `submit` + `present`。

性能（M8·G1）：场景/模型/quad 的 uniform 缓冲与绑定组均按稳定 key 池化
（`scene_pool` / `model_pool` / `quad_pool`），每帧仅 `write_buffer` 更新数据，
贴图/网格/尺寸/采样数变化换 key 自动重建；网格、贴图、离屏目标、shadow map 跨帧缓存。
其中 `scene_pool` 键含阴影绑定态 `(视口序号, shadow_on)`：开关切换时绑定的深度纹理不同
（真 shadow map vs 1×1 默认图），换 key 重建防旧绑定冻结；`quad_pool` 键含采样数
`(视口序号,宽,高,采样数)`：msaa 动态切换时绑定的视图不同（`color_view` vs `resolve_view`），
复用旧组会采到未 resolve 的纹理。

相关源码位于 `huiyu-gui-render-wgpu/src/render3d/`（`types` / `uniforms` / `primitives` / `tangents` / `pipeline` /
`texture` / `gltf_loader` / `pick` / `collector` / `mod`=GpuContext），组件位于
`huiyu-gui-core/src/component/widget/scene3d.rs`，合成接入位于 `huiyu-gui-render-wgpu/src/gpu_present.rs`。

## 相关组件

- [Surface 渲染面板](surface.md)
- [Canvas 画布](canvas.md)
- [Image 图片](image.md)
- [Camera 摄像头采集](camera.md)
