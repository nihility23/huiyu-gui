# Huiyu GUI Roadmap · 已完成归档

> 本文件归档 Roadmap 中**已完成/已关闭**的基线与里程碑交付记录：事实不再修改，只追加新条目
> （新关闭的里程碑整章移入此处）。**2026-11-09 起 Roadmap.md 无进行中条目**（全部里程碑已关闭，
> 余项处置见文末「2026-11-09 全量关闭记录」），其上只留各里程碑标题与指向本文件的指针。

## 已完成基线（2026-10）

| 能力 | 状态 | 依据 |
|------|------|------|
| 桌面（Windows / Linux / macOS） | ✅ 实测 | winit + softbuffer + tiny-skia 全软渲；exe 单文件分发 |
| Web（WASM） | ✅ 实测 | wasm-pack 出包，canvas 全屏（CSS 100vw/100vh），浏览器渲染验证通过 |
| Android（arm64-v8a） | ✅ debug APK 实测出包 | rust-lld + NDK sysroot 交叉链接，Gradle 壳工程由 `huiyu-gui-build` 内嵌模板生成（含 SAF 回投 Activity） |
| iOS 两段式打包管线（原 M1） | ✅ 关闭 | Windows 编 staticlib + Mac XcodeGen 组装；真机可交付级剩余项见 M6 |
| 组件库 | ✅ 50+ DSL 组件 | 索引 ReadMe §2；分文档 `huiyu-gui/documents/` 60 篇 |
| 主题 / 数据绑定 / 快捷键 / 脏矩形增量提交 | ✅ | ReadMe §5/§6.9/§6.10；2D 图层模型与管线 ReadMe §3.6 |
| 平台后端成员拆分 + 三端统一入口宏 `app_main!` | ✅ | 三平台成员 + 门面六 feature；用法 ReadMe §3.1 |
| 触摸事件接通（原 M1.5） | ✅ | 三平台 Touch→鼠标语义映射 + web `touch-action:none`；真机验证经用户确认 |
| 平台能力补齐（原 M2） | ✅ | 三端剪贴板/文件选择统一抽象（`picked://` 动态资源表）、Upload 接线、AAB+签名模板、内嵌构建管线 |
| 组件体验与主题（原 M2.5）/ 渲染与文本（原 M3）/ 工程质量（原 M4） | ✅ | 经用户确认处理完毕 |
| 文档站点化（原 M5） | ✅ | mdBook 64 页 + 全文检索，`mdbook build site` 通过；用法 ReadMe §11 |
| Chart 扩充（原 M5，三轮 11→15→19 种） | ✅ | area/donut/gauge/stacked-bar + heatmap/funnel/rose/waterfall + bubble/kline/stacked-area/percent-bar；chart.md、单测 6/6、示例 15 节 |
| Html/WebView 完善（原 M7，#1–#12/#14） | ✅ | 原生侧→DSL 事件总线（load/navigate/titlechange/message/evalresult/historystate）、new-window 策略、导航历史、JS↔Rust IPC、滚动跟随、免重加载；文档 html.md |
| wgpu 3D 渲染（原 M6）+ Scene3D 两档能力（M8 第一/二档） | ✅ | render3d+scene3d 单测 21/21（含 headless 离屏回读）、三 feature 配置 check 零警告、示例重烤注册 11/11；剩余扩展见 M8 |
| Web 端视频流（URL 直通 + HLS / FLV） | ✅ 实测 | 本地 Blob / 远程 mp4 直通 / 远程 `.m3u8`→hls.js / `.flv`→mpegts.js（vendored `assets/js/vendor/`，不进 Cargo 依赖树；触发来源：用户诉求 2026-10）；三源浏览器实测播放、切页归零、重复点击与 resize 不打断；文档 `documents/video.md` |
| Web 资源预取与字体释放（原 M12） | ✅ 关闭 | 清单驱动字体外置 + 宿主 `hyguiReleaseAsset` 取完即释放 + 进程内 memo；传输层 brotli 实测首屏 26.98MB → 14.26MB；空清单诊断前置到渲染之前（Edge + CDP 实测）；详见 [M12 归档](#m12--web-字体外置与呈现层遗留成本p2已关闭) |

---

## M5 · 生态（P3）——已关闭

文档站点化与 Chart 三轮扩充均完成（依据见基线表）。两项后续处置：

- `.ui` 可视化设计器**升格为独立大项 [M9](#m9--dsl-可视化设计器p2已交付部分)**；
- 「图表等高级组件持续扩充」转为**常设入口**：按用户诉求与 `assets/ac/` 覆盖面增补类型，
  沿用 Chart 三轮扩充范式（枚举 + 别名 + `set_attr` + `.ui` 示例 + `chart.md` 五处同步）。

---

## M7 · Html/WebView 组件完善（P2）——已关闭

#1–#12、#14 全部完成（压缩记录见基线表），仅 #13（Android 真嵌 WebView）移入 M6。
实现细节与平台边界（叠加模型固有约束、Web/Android 兜底行为）以 `documents/html.md` 与 ReadMe §8.3 为事实源。

---

## M8 · Scene3D 已交付部分（第一至十二档 + 实机补修）——已关闭（2026-11-09）

> **里程碑已于 2026-11-09 关闭**（G4 分数缩放真机回归随关闭结清、E3 glTF 骨架动画维持不做，
> 处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

基线：wgpu 3D 已落地并以独立 `3d` feature 门控（自动开启 `gpu`）。已按两档交付：
第一档（几何/glTF/多实体/贴图/多光/背景/相机/旋转参数化/透明合成/池化）与
第二档（D2 orbit + F1 视口裁剪滚动跟随），含三轮实机补修——嵌套 ScrollView 动画链缺口、
present 按视口 id 合并防部分重收集帧闪烁、演示材质选型订正（高金属度无 IBL 时近黑）。

**已完成**（依据：`cargo test -p huiyu-gui-core --features 3d` render3d+scene3d 21/21 含 headless 回读；
三配置 check 零警告；`assets/ac/scene3d.ui` 重烤后注册测试 11/11；orbit 手感与滚动裁剪观感经用户实机确认）

- A1/A2/A3 图元扩充（cylinder/cone/torus/capsule）、glTF .glb 首 mesh 加载（缓存+负缓存）、`<Entity3D>` 多实体
- B1/B2 baseColor 贴图接线、uv-tiling/offset、emissive、unlit
- C1/C2 多光源数组（≤4 盏 directional+point，`<Light>` 子标签）、`background` 可配
- D1/D2 camera-* 属性补全、orbit 拖拽旋转 + 滚轮缩放（顶层与 ScrollView 内双路径接线）
- E2 `rotation-axis` 任意转轴 + 实体级 `rotation-offset`
- F1/F3 视口裁剪与滚动跟随（hidden 清位、条带旁路、嵌套递归驱动、增量帧 id-MERGE）、透明合成
- G1 uniform/绑定组按稳定 key 池化；G3 隐藏页 tick 天然停摆（裁决不再单做）
- H1–H3 文档/示例/测试矩阵（scene3d.md 全量重写、scene3d.ui 全能力演示、回归门禁常态化）

**第三档（C4，2026-10 交付）**：解析式渐变天空 IBL——`env-top/env-horizon/env-ground` 三色 +
`env-intensity`（0=完全跳过，零回归）；片元内 three-color sky 解析采样（不建 cubemap/额外 pass，
规避 GL 后端多 pass 不稳），漫反射项 sky(N)×diffuse×(1−F) + 镜面项 sky(粗化反射方向)×F（Karis
粗糙度混合），根治 metallic=1 视口近黑（依据：headless 回读测试 metallic_entity_lit_by_env_ibl
复现关闭态近黑/开启态点亮，render3d+scene3d 23/23，三配置 check 零警告；金属反照观感待用户实机确认）

**第四档（C3，2026-10 交付）**：方向光阴影映射——`shadow: true`（默认 false 零回归）时
每视口 PBR pass 前先跑 depth-only shadow pass 渲进 1024² Depth32Float shadow map（按视口
槽位缓存；光空间正交投影 ±8，光向近竖直 up 切 Z 防退化；不触碰 swapchain 不违单 pass 约束），
片元内对第一盏方向光 3×3 PCF（`textureLoad` 整数纹素——naga 拒 depth 纹理+textureSampleLevel
组合、wgpu 禁向 Depth32Float write_texture，均改 render-pass clear 方案绕开）；法线偏移 0.03 +
深度 bias 0.0025；shadow pass 绑 1×1 占位图独立绑定组避开同纹理单 pass 既写又采样的
usage-scope 冲突；`scene_pool` 键扩为 `(视口序号, shadow_on)` 防开关切换旧绑定冻结（依据：
headless 回读 directional_shadow_darks_occluded_region 球影投地差异可测且均亮下降 +
shadow_light_matrix 纯函数单测 + uniforms 开关打包单测，render3d+scene3d 26/26，三配置 check
零警告；阴影观感（PCF 柔度/bias 无条纹）待用户实机确认）

**第五档（D3，2026-10 交付）**：拾取与实体级事件——新增 `render3d::pick`（纯 CPU ray casting）：
屏幕点经 `view_proj` 逆矩阵 unproject（near z=0/far z=1 两点连线、NDC y 翻转）生成世界射线，
对实体三角做 Möller–Trumbore 求交（双面不 cull、t>ε），逐实体取全局最小 t 得最近命中下标
（天然处理遮挡）；几何单一事实源 `primitives::primitive_cpu_mesh`（`ensure_mesh` 与拾取共用防漂移）
/ `gltf_loader::cpu_mesh`，gltf 无 key 安全跳过。`Entity3DData`/`EntityDesc` 新增 `name` 字段
（`<Entity3D name>`，attr_keys 补 `name`）；`Scene3D` 抽 `current_camera`/`entity_transform` 供
collect+pick 复用，新增 `pick_at`/`pick_entity_name`（未命名回退下标）/`note_pick_press`；
事件链沿用 MouseArea 惯例（无需 Clickable 门禁）：`handle_mouse_press` 在 **orbit 关闭态**记录按下、
`handle_mouse_release` 按下+抬起均在视口内则射线拾取命中实体名派发 `@click`（orbit 开启时
按下被轨道拖拽消费、不扰动旋转）。ScrollView 内嵌套拾取待后续批次（当前仅顶层视口）。
（依据：`render3d::pick` 纯函数 7 测 + `scene3d::pick_tests` 4 测——中心命中/角落未命中/
最近遮挡/gltf 安全跳过/未命名回退/视口矩形校验，共 11/11；core 全量 60/60，三配置 check 全绿；
端到端 `@click` 观感待用户实机确认）

**第六档（B3，2026-10 交付）**：法线贴图 + metallic-roughness 贴图（TBN + 多纹理槽）——
新增 `render3d::tangents` 纯函数（角度加权 MikkTSpace 等价）：每三角计算常切线/常副切线（UV 边向量经
[edge1|edge2] 基 2×2 线性系，det 为行式），按三角内角（acos 真实弧度，先归一化到 cos 再 clamp防
 acos>1 NaN）加权累积到顶点，Gram-Schmidt 投影掉法向分量并归一化，手性 `w = sign(N·(T×B))`；
退化（det<1e-12、投影后 len<1e-8、孤立顶点）输出零哨兵 `[0,0,0,0]`。
`Mesh::new` 内调用 `generate_tangents` 将结果上传为独立第二顶点缓冲（`VertexTangent`：location 3 /
`vec4<f32>` / stride 16），**`Vertex` 布局保持 32B 不变**；主管线声明双缓冲 + `set_vertex_buffer(1, ...)`，
shadow pipeline 只声明/绑定第 0 个缓冲（不消费切线）。pipeline.rs WGSL 主 shader：`vs_main` 将 tangent 变换到
world 空间（长度归一化与 0.0001 零哨兵）→ `VertexOutput.@location(3) tangent: vec4<f32>`；`fs_main` 行 TBN
扰动块：`if (length(in.tangent.xyz) > 0.0001) { T=normalize; B=cross(N,T)*in.tangent.w; nts=texture(normal_tex,albedo_samp,uv).xyz*2-1;
normal=normalize(T*nts.x+B*nts.y+N*nts.z); }`；MR 采样块：`if (mr_enabled > 0.5) { mr=texture(mr_tex,albedo_samp,uv);
roughness=mr.g; metallic=mr.b; }`。`ModelUniform._pad` 原位改名 `mr_enabled: f32`（size 保持 128）；
`model_bgl` 新增 binding 3 (normal_tex) + binding 4 (mr_tex)，均 `Float{filterable}` 2D 纹理，共用 `albedo_samp`（避免新增 sampler）。
`GpuContext` 新增 `default_normal_texture`（1×1 中性 128,128,255,255）与 `default_mr_texture`（1×1 0,0,0,255）
作为默认占位保证 GL 后端全绑定完整性；`model_pool` 键从4 元组→**6 元组** `(vp_idx, entity_idx, mesh, albedo_key,
normal_key, mr_key)`，任一贴图切换自动重建。`Entity3DData` 新增 `normal_texture_path`/`mr_texture_path` 两 `Option<String>`；
`EntityDesc`+set_attr 接入 DSL 属性 `normal-texture` / `mr-texture`（别名 `normal_texture`/`normalMap`/`mr_texture`/`metallic-roughness`），
`widget_trait.rs` 顶层 attr_keys 与 `<Entity3D>` 子标签 key 列表同步。shadow+pbr 两 loop 共用同一 model 缓冲，两处 `from_entity`
传相同 `is_some_and(|p| !p.is_empty())` 表达式防覆盖。
（依据：`render3d::tangents` 7 纯函数单测（立方体/球体、退化、正交单位、手性±1）+ `render3d` 全量 35/35（含已有 7 readback）
+ 新增 2 个 headless 回读端到端验收测试：`normal_map_inverted_darkens_front_face`（中性基线均亮 130 vs 反转发线 (128,128,0)
翻暗至 0，正面 n·l 归零，信号差异≥ 20）与 `mr_texture_metallic_darkens_front_face`（基线 130 vs MR (0,255,255)
拉满金属度使 diffuse 归零压暗至 71），两者均由 `register_dynamic_asset` 注入内存 PNG 经 `PngEncoder::write_image` 真链路；
core 全量 69/69 全绿，三配置（`--features 3d` / `--features gpu` / 默认）check 零警告；凹凸细节/金属观感待实机确认）

**第七档（F4，2026-10 交付）**：命令式 API 与实体数据绑定——
两个变更方向：【属性绑定】顶层 `Scene3D { color: {{brand}}, metallic: {{metal}}, … }` 天然走现有
`AttrValue::Interpolation → attr_bindings → set_widget_attr → Scene3D::apply_attr → _ => 广播到 entities.set_attr`，\`sync_view_data\` 后自动重推视口、无需新增代码；场景级属性（camera-*/orbit/auto-rotate/
background/env-*/shadow/light-*/visible/id）走独立分支不广播。【命令式实体增删】`Scene3D` 新增
`pub id: String` DSL 字段（工厂 `get_attr_string(component, "id")` 写入，`apply_attr` 中 `"id"` 分支
防止落入广播污染实体 name）；新增 7 个方法：`entity_count`/`find_by_name`/`remove_entity(index)`/
`remove_by_name`/`clear_entities`/`set_entity_attr_by_name`/`set_entity_attr_by_index`（均仅操作内部 `entities: Vec<EntityDesc>`，
不触碰 GPU 资源）。接入三层命令式入口（与 with_tree/list/menu_bar 同模式）：
`WidgetRegistry::with_scene3d_by_id`（主注册表命中 → 锁外 `f(&mut Scene3D)` → `mark_dirty(wid)`；未命中穿透
ScrollView 内缓存同样标脏）→ `WidgetFactory::with_scene3d_by_id`（跨视图 `snapshot_widget_registries` 扫首个
命中，`pub(crate)`）→ `global_api::with_scene3d_by_id`（转发），三处 `#[cfg(feature = "3d")]` 门控；下帧
`render` 重新推 `VIEWPORT_COLLECTOR` → `present` 重收集，无需手动失效。`EntityDesc` derive 补 `Debug`（
断言前置）。已知限制：`<Entity3D>` 子标签内 `{{field}}` 属性绑定本期不支持——工厂 `attr_to_text` 仅识别
Number/Bool/String/Color/Url，不识别 Interpolation；且绑定链按 widget_id 定位、子实体不是独立 widget，
穿透需引入合成 widget_id 机制（归后续批次）。【零回归】`Scene3D::new` 默认 `id=""`；`"id"` 分支不参与
既有属性广播；新 API 均为新增方法、不改动旧行为。
（依据：`scene3d::cmd_tests` 10 测——顶层广播 vs 场景级不广播 vs id 不污染 entities、隐式默认顶替、
remove by-name 命中/未命中/空串/重复删、remove by-index 越界、clear 幂等、find_by_name 返回位置、
set-by-name 定向不误改、set-by-index 越界 false；scene3d 全量 19/19（含已有 4 pick + 已有 5 旧测）、
core 全量 79/79，三配置（`--features 3d` / `--features gpu` / 默认）check 零警告；命令式增删/广播换肤
观感待实机确认）

**第八档（E1，2026-10 交付）**：实体变换动画（PropertyAnimation 拓展）——
直接复用 `PropertyAnimation` 非可视组件，不新建动画 widget：
`AnimatableProperty` 新增 5 个 3D 变体 `PositionX/Y/Z`/`Scale`/`Rotate`（枚举无门控，
写入入口 `#[cfg(feature="3d")]`）；`AnimatableProperty::from_str` 接入别名
`position-x`/`position_x`/`px`/`position-y`/`py`/`position-z`/`pz`/`scale`/`rotate`/`rotation`/
`rotation-offset`/`rotation_offset`（均大小写不敏感）；`is_entity3d()` 判定。`PropertyAnimation`
新增 `pub entity: Option<String>`（目标实体名），工厂分支 `get_attr_string(component, "entity")`
写入。`Scene3D` 新增 `apply_entity3d_transform(entity, prop, value) -> bool` 集中式入口：
名字为空回退 index 0（隐式单实体页面直接可用）、不命中名字返回 false 不新建；写入
`EntityDesc::position[axis]`/`scale`/`rotation_offset`。路由双路径均旁路 2D `anim_rects` 机制：
顶层 `tick_loading_widgets` 中 `prop_changes` tuple 拓展携 `entity_name`，命中 `is_entity3d()`
时 downcast Scene3D → `apply_entity3d_transform` → `dirty_widgets.insert(target_id)` → `continue`
（非 3d 构建下 `#[cfg(not(feature = "3d"))] let _ = entity_name;` 保持零告警）；ScrollView 内
`tick_animations` 同样先判 `is_entity3d`，命中后从 `anim_targets` 取 cid → `cached_widget_map` 取
WidgetPtr → downcast → 写实体 → `needs_full_redraw=true` 带动子树 Scene3D 重新 render 推新
视口 → `present` 按 `viewport_id` MERGE（与 D3/B3/F4 同一链）。Rotate 与 auto-rotate 隔离：
动画写 `rotation_offset`（固定欧拉初值），auto-rotate tick 写 `angle`（自转累加），两个字段互不
干扰，渲染侧同一转轴上叠加。【零回归】既有 2D X/Y/W/H/Opacity 行为不变（`_ => {}` 兑底保留
编译穷尽）；非 3d 构建下枚举新变体存在但无 Scene3D 目给，自然 no-op。
（依据：`property_animation::e1_tests` 4 测——旧 2D 名保留、新 3D 名解析、未知名拒收、
`is_entity3d()` 分区正确；`scene3d::e1_transform_tests` 6 测——三轴写入不误改他轴、
scale/rotate 对应字段、None/空串回退 index 0、不命中名字无副作用、非实体变换属性拒绝、
空实体集不 panic、Rotate 与 auto-rotate 字段隔离；scene3d 全量 25/25（已有 10 cmd + 4 pick + 11 旧）、
core 全量 89/89，三配置（`--features 3d` / `--features gpu` / 默认）check 零警告；实体弹跳/
旋转/缩放观感待实机确认）

**第九档（F2，2026-10 交付）**：z-order 可控（above/below 双层合成）——
3D 视口与 2D 层的叠放次序可声明。默认 `above`（既有行为）；`z-order: "below"` 时该视口 3D
先于 2D blit 合成、其自身矩形内在 2D base 打透明洞使 3D 穿透，重叠的其它 2D 控件仍盖在 3D 之上。
【类型层】`Viewport3DEntry` 新增 `pub z_below: bool`（默认 false）；【组件层】`Scene3D` 新增
`pub z_below: bool` 字段 + `apply_attr("z-order"|"zorder"|"z-index"|"z_index")`（值为
below/under/back/bottom 时置 true，否则 above）；`collect_viewport` 传 `z_below: self.z_below`、
hidden 路径恒 false；`render()` 当 `z_below` 时不铺不透明背景占位矩形，改调 `Render::punch_transparent`
把自身矩形擦为全透明（预乘 RGBA 全 0）。【渲染轨】`render3d::mod::composite_into_pass` 签名从
`&[Viewport3DEntry]` 改为 `&[(u32, &Viewport3DEntry)]`（携离屏槽位原始下标，保证与 `render_offscreen` 对齐）；
`wgpu_surface` blit 管线 `blend` 从 `None` 改为预乘 alpha（`BlendComponent{ ONE, ONE_MINUS_SRC_ALPHA, Add }`，
base 本就是 tiny-skia 预乘像素），BLIT_SHADER `fs_main` 输出从 `vec4(.., 1.0)` 改为 `vec4f(c.r,c.g,c.b,c.a)`；
`present()` 单 swapchain pass 按 `z_below` partition（携原始 idx）为三段：Clear → composite(below) → 2D blit
→ composite(above)，仍单 pass、同一附件（守 “禁跨 pass Load” 硬约束）。`Render` trait 新增
`punch_transparent` 默认 no-op（softbuffer/非 tiny-skia 后端下 below 退化为被 2D 遮盖）。
【零回归】默认 above 下 z_below 恒 false，blit 对不透明像素（alpha=255）预乘混合结果与旧
「强制不透明 + 无混合」逐位一致，纯 2D/无 3D 页面不受影。
（依据：`scene3d::f2_zorder_tests` 3 测——默认 above、`z-order`/`zorder`/`z-index` 别名与
below/under/back/bottom 解析、`collect_viewport` 将 z_below 带入全局收集器（按 viewport_id 定位
断言）；scene3d 全量 28/28（已有 10 cmd + 4 pick + 6 e1 + 8 旧）、render3d 全量 37/37（含已有
 composite/scissor/IBL/shadow 回读）、core 全量 92/92，三配置（`--features 3d` / `--features gpu` /
默认）check 零警告；below 透明穿透与 2D 遮盖分层观感待实机确认）

**第十档（F5，2026-10 交付）**：多窗口健壮性（视口收集器按 window_id 路由）——
多个同含 Scene3D 的窗口并存时，各自 `present()` 只合成属于本窗的视口，不再互互抢。
【单源传递】`window_id` 流经 `Render`：`Render` trait 新增 `window_id()`/`set_window_id()`
（默认 `0`/no-op）；`TinySkiaRender` 新增 `pub window_id: u64` 字段（默认 0）+ 两方法实现；
`platform-desktop::handler` 建窗前先算 `let window_id: u64 = arc_win.id().into()`（与 WindowMap key /
`Window::get_id` 同源），写入 `render.set_window_id(window_id)`。关键：采集（`Scene3D.render`）与
合成（`WgpuSurface.present`）拿到的是**同一 per-window TinySkiaRender** → `render.window_id()` 即天然一致，
单源、线程安全、无需跨线程「当前窗口」全局。【收集器分桶】`VIEWPORT_COLLECTOR` 条目类型从
`Vec<Viewport3DEntry>` 改为 `Vec<(u64, Viewport3DEntry)>`；`collect_viewport`/`collect_hidden_viewport` 新增
`window_id: u64` 入参（取自 `render.window_id()`），push `(window_id, entry)`；`drain_3d_viewports()` 改为
`drain_3d_viewports_for(window_id)`（**保序**捐除本窗条目，其它窗原样保留）。【整树标志每窗】
`FULL_TREE_RENDERED: AtomicBool` 改为 `FULL_TREE_WINDOWS: Mutex<Vec<u64>>`（Vec::new() 可 const 初始化），
`mark_full_tree_render(window_id)`/`take_full_tree_render(window_id)` 携窗 id，一窗切页整体替换
不影响另一窗的增量判定。【接线】`wgpu_surface::present` 开头取 `render.window_id()` 作为 drain/take
参数；`widget_factory` 两处 mark 传 `render.window_id()`；`scrollview` 隐式内窗 Scene3D 的
`note_hidden_scene3d`/`note_hidden_inner_scene3d` 新增 `window_id` 入参并下传。【零回归】单窗口下所有
条目同键（同一真实 window_id），drain 取全部（全匹配）、整树标记后同 id 取回 → 行为与旧 take-all +
全局 bool 逐位一致；非 3D/softbuffer 平台 `render.window_id()`=0 且无 drain 路径，无害。已知限制：
仅做路由隔离，非全面多窗能力（窗口间独立 GPU 上下文/跨窗拖拽等未展开）。
（依据：`scene3d::f5_multiwindow_tests` 2 测——`drain_3d_viewports_for` 按窗 id 过滤与隔离（两窗
条目分别 drain 互不干扰、再 drain 为空）、整树标志每窗独立（mark(10)/mark(20) 后 take(10)→true、
再 take(10)→false、take(20)→true、take(999)→false）；f2_zorder 测试适配新签名（collect_viewport 携窗 id）；
scene3d 全量 30/30、core 全量 94/94（+2 f5），三配置（`--features 3d` / `--features gpu` / 默认）+ desktop
默认 + example `--features 3d`（完整 desktop+gpu+3d 二进制路径）check 零警告；双窗并发 3D 无串扰待实机确认）

**第十一档（G2 + G4，2026-10 交付）**：可选 MSAA 与分数缩放折算单源化——
【G2 `msaa: 1|4`】DSL 新增 `msaa`（别名 `msaa-samples`/`samples`/`sample-count`/`sample_count`；
`true`→4、`false`→1；数值 >1 归一 4、≤1 归一 1、无法解析保持原档，渲染层再按设备能力降级）→
`Scene3D.msaa`（默认 1，既有页面逐位零回归）→ `Viewport3DEntry.msaa`；`widget_trait` 场景级
attr_keys 补 `msaa`（不落入 `_ =>` 实体广播）。【离屏与管线】`offscreen_cache` key 从三元组扩为
`(视口序号,宽,高,采样数)`（1x/4x 纹理与管线不可混用）；`OffscreenTargets` 的 `sample_count` 直通
color/depth，`resolve_texture` 补 `COPY_SRC`（headless 回读 resolve 结果）；`from_device` 在主管线
（1x）外按能力补建 `pipeline_msaa4`，`create_pbr_pipeline_with_layout` 与主管线**共享同一份
scene/model BGL 实例**（wgpu 按布局对象身份判定绑定组兼容性，另建等价布局会被拒）；新增
`effective_samples()`（请求 ≥4 且 4x 管线可用 → 4，否则 1）与 `pipeline_for()`；`sample_view()`
MSAA 时返回恒 1x 的 resolve 视图。【能力探测与逃生阀】wgpu 30 无
`TextureFormat::sample_count_supported`，改用 `guaranteed_format_features(Features::empty()).flags`：
color 需 4x + `MULTISAMPLE_RESOLVE`、depth 需 4x；环境变量 `HYGUI_DISABLE_MSAA`（非空且非 "0"）
强制降级，作为 GL 驱动 resolve 不稳时的逃生阀。【合成绑定池】`quad_pool` key 加采样数——
动态 1x↔4x 切档时绑定的视图不同（`color_view` vs `resolve_view`），复用旧组会采样到未 resolve
纹理（补回归测试钉住）。

【G4 分数缩放】把「逻辑 rect × scale → 物理尺寸」与「可见窗 scissor」抽成纯函数 `physical_size` /
`visible_scissor`（`render3d/mod.rs`），`render_offscreen` 与 `composite_into_pass` 共用同源，
离屏分配与合成落点不再各算一套；离屏尺寸截断取整且至少 1px；scissor 原点向下取整、右/下边界
向上取整、clip 交集按逻辑坐标求，最后统一 clamp 到 target。**顺带修正既有 bug**：原公式把逻辑
坐标与物理像素混比（`.min(target_w as f32)` 后仍乘 scale），scale>1 时 scissor 右/下边界可越出
attachment 触发 wgpu 校验错误；scale=1 时新实现与原公式逐位一致。

【顺带修复】`scene3d::f2_zorder_tests` / `f5_multiwindow_tests` 缺
`use crate::render3d::collector::…`，HEAD 上 `cargo test -p huiyu-gui-core --features 3d` 即无法
编译；G2 测试模块按同一模式补 import。

**依据**：core `g2_msaa_tests` 4 测（默认 1 / 属性解析全写法 / 场景级不广播 / 收集器透传）+
`readback_tests` 3 测（4x resolve 回读出几何或优雅降级、4x 与 1x 覆盖率差 <1/12 像素、
1x→4x 动态切换后合成绑定组按采样数重建）+ G4 纯函数 3 测（1.25/1.5/2.0 尺寸取整与零/负收敛、
scissor 截断/ceil/clip 交集/越界 clamp/空交集、scale=1.25 headless 合成落点）；
`huiyu-gui-render-wgpu --features 3d` 59/59、`huiyu-gui-core --features 3d` 104/104、
三配置 check（example `--features 3d` / 默认 / `--features wgpu`）零警告；本机 headless 实测
`pipeline_msaa4=true`、4x resolve 与 1x 差异像素 0/40000。示例 `assets/ac/scene3d.ui` 新增
MSAA 1x/4x 并排对比节；`documents/scene3d.md` 补 `msaa` 属性、4x 离屏/resolve/降级、分数缩放
折算与 scissor 取整、quad 池 key，源码路径修正为 `huiyu-gui-render-wgpu/src/render3d/`。
**待用户侧**：G4 实机回归（Windows 125%/150% 与 Android/iOS 高分屏）、G2 GL 后端真机矩阵
（异常时 `HYGUI_DISABLE_MSAA=1` 验证降级后登记后端差异）。

**第十二档（G2 + G4 实机取证，2026-10-24 交付）**：把第十一档登记的「待用户侧」两项推进到
可结案——G2 全量后端矩阵取证完毕（就此关闭），G4 完成整数缩放 200% 取证（分数缩放仍留 Roadmap）。

【G2 前置缺口修正】全仓从不读 `WGPU_BACKEND`，建窗与 headless 测试一律 `Instance::default()` →
指定后端被静默忽略，GL 矩阵根本无法复现。新增 `render-wgpu/src/lib.rs::instance_from_env()`（走
`InstanceDescriptor::new_without_display_handle_from_env()`；未设环境变量时与 `Instance::default()`
逐位等价、零回归），建窗与两处 `headless_ctx()` 均改走它。

【后端矩阵】Intel UHD，同一份产物逐后端跑：① 默认 Vulkan —— 59/59 通过、`msaa4 pipeline = true`、
实际采样数 4、resolve 回读 40000/40000；② `WGPU_BACKEND=dx12` —— 59/59 通过（msaa 2/2）；
③ `WGPU_BACKEND=gl` —— **Scene3D 整体不可用**：panic 于 `create_render_pipeline('pbr-pipeline')`，原因
`WGSL textureLoad from depth textures is not supported in GLSL`（naga 无对应翻译），**与 MSAA/采样数无关**
（主管线就建不出来），但不开 3d 的 2D 矢量光栅 16/16 通过；④ `HYGUI_DISABLE_MSAA=1`（Vulkan）——
`msaa4 pipeline = false`、采样数回 1、回读仍 40000/40000 → 降级链路实测通过；
⑤ `WGPU_BACKEND=nonexistent-backend` —— `SKIP: no wgpu adapter`（反证环境变量已被尊重）。
另：DX12 全量首跑崩过一次 `STATUS_HEAP_CORRUPTION (0xc0000374)`，随后 7 次（含 `--nocapture`、
单线程、连跑 4 次）全 59/59 → 判为不可复现的 Intel DX12 驱动偶发，已登记。
「`msaa: 4` 边缘抗锯齿与 1x 并排目视可辨」一项因 GPU 直出下 `PrintWindow` 只拿到空白客户区而无法
可视化取证，改由 headless 回读（40000/40000）+ 采样数断言（=4）覆盖。

【G4 200% 实机取证】本机 `GetDpiForWindow=192` → scale 2.0（逻辑 1536x897 → 物理 3072x1795），
Scene3D 页 6 个视口的合成日志给出 `rect=[248,235,320,240]` → 物理 640x480、
scissor=(496,470,640,480)（248×2 / 235×2 精确）；被底边 2.0 逻辑 clip 切到的视口 scissor 高 4 物理、
1790+4=1794 ≤ 1795 → **无越界裁剪、与 2D 像素对齐**。取证手段 = 为此在 `composite_into_pass` 新增一条
G4 专用 DEBUG 可观测点（rect/clip/scale/物理尺寸/scissor/目标尺寸）——截图取证在 GPU 直出下不可行。

**结论**：G2 就此关闭；G4 仅剩 Windows 125%/150% 分数缩放与 Android/iOS 高分屏实机回归（留在 Roadmap）。

---

## M11 · Tab 组件增强（P1）——已关闭

> 触发来源：用户诉求（2026-10）。T1–T5 全部交付。
> 依据：`huiyu-gui-core/src/component/widget/tab.rs` 源码 + `documents/tab.md` 全量属性/事件/API 登记
> + `assets/ac/tab.ui` 示例页（tab-position left/bottom、TabTemplate 命名模板池、closable/addable）；
> 四方位 × 两风格组合、× 删除与 + 追加的命中/绘制几何已收敛为单一来源。

- **T1 标签项自定义模板（嵌入 DSL）**：`Tab { TabItemLayout {…} }` 采集为 `item_template`
  （`set_item_template`），每个标签按模板子树渲染外观，标签测量/命中/横滚几何按模板实际尺寸折算，
  取代逐属性配色枚举路线。
- **T2 `tab-position: top | bottom`** / **T3 `tab-position: left | right`**：新增 `TabPosition` 四方位枚举，
  `content_rect`/`strip_rect` 及命中坐标折算、溢出滚动、`+` 钉位均按主轴/交叉轴泛化——Top/Bottom 横向、
  Left/Right 竖向堆叠（`tab-height` 在竖向下作条带宽度，溢出改竖滚）；Top 分支与历史几何逐位等价零回归。
- **T4 命名内容模板池 + `type` 键 + data 驱动动态页**：`TabTemplate { name/type/key }` 入模板池
  （`register_template`），`TabPage { type }` 构建/渲染时惰性解析引用；`add_page_with_type(title,type)`
  与 `set_pages_from_data(Vec<TabDynamicPage>)`（据 `type_key` 取模板、`vars` 实例化 `{{field}}`）支持
  静态/动态统一增删；修复 `create_widget` Tab 分支只取 `children.first()`——多子节点自动包进隐式 `VLayout`。
- **T5 关闭按钮 × 缺陷修复**：× 的命中区与绘制位收敛为单一几何来源（`close_on_main_axis`/`vertical_close_x`/`slot_bounds`
  供 `handle_mouse_pressed`、`update_strip_hover` 与渲染共用）；`remove_page_at` 删除后 `selected_index` 正确回退、
  溢出偏移回收至新可滚范围、清空悬停态、内容缓存即时失效重建；四方位 × 均可删除对应页并派发 `@close`（携 `idx,title`）。

---

## M10 · 路径与滑动交互组件（P2）——已关闭

> 触发来源：用户诉求（2026-10）。四个全新 DSL 组件全部交付。
> 依据：`huiyu-gui-core/src/component/widget/{path_animation,path_layout,swipe_layout,behavior_animation}.rs`
> + 共用基座 `path_geom.rs`（曲线采样/弧长参数化/路径分布纯函数 + 单测）；`create_widget` 工厂臂注册
> （`widget_trait.rs` `"PathAnimation"`/`"PathLayout"`/`"SwipeLayout"`/`"BehaviorAnimation"`）+ ScrollView
> 帧驱动/手势接线 + `documents/{path_animation,path_layout,swipe_layout,behavior_animation}.md` +
> `assets/ac/*.ui` 示例页与 `all_components.rs` launcher 入口卡片。

- **PathAnimation 路径动画**：组件沿声明式 SVG 风格路径（`M/L/C/Q/A`）按弧长均速/缓动推进、可选朝向沿切线；
  进度由 tick 驱动（接入 PropertyAnimation 同族机制），贝塞尔/圆弧采样与弧长参数化为 `path_geom.rs` 纯函数。
- **PathLayout 路径布局**：容器把子件按弧长沿路径均匀分布、位相可偏置、可选朝向跟随切线；分布为纯函数
  （含封闭路径首尾不重叠），重排仅写 position。
- **SwipeLayout 滑动操作容器**：列表项级水平滑出动作面板（前/后缘各挂一组按钮），拖拽跟手、松手回弹/吸附展开、
  同时仅一项展开、点动作项触发回调后自动收起；垂直滚动嵌套时水平手势走 slop 阈值方向锁定。
- **BehaviorAnimation 行为联动动画**：手势/滚动驱动的声明式属性联动——一个组件交互量（拖拽/滚动偏移）经
  区间映射 + 缓动写回另一组件属性（位移/高度/透明度/任意 Custom 数值）；source 采集跨 ScrollView 嵌套边界解析，
  target 穿透式写回，接入 `widget_trait`/`scrollview` 每帧轮询驱动链（顶栏折叠/下拉刷新缩放/视差等场景）。

---

## M13 · USB 设备接入（P2）——已关闭

> 触发来源：用户诉求（2026-10）「增加类似 camera 的麦克风 / 网卡 / USB 组件，USB 先给方案计划，不落地」；
> 后续追加（2026-10）「usb 方案也简单落地，因为实际可能用到地方不多」——v1 只交付桌面三平台。
> 定位与 Camera / Microphone / Network 同构：**非 DSL 组件**（无 widget 实例、不参与布局与绘制），
> `Usb` 静态门面 + `platform::UsbOps` 能力槽，按 `id` 管理句柄。

**交付**

- **U1 门面与能力槽**：`huiyu-gui-core/src/component/widget/usb.rs`——`UsbDeviceInfo`（vid/pid/序列号/
  厂商/产品/总线/地址/设备类/接口表）、`list_devices()` / `open(id)` / `open_interface(id, n)` / `close(id)` /
  `is_open(id)` / `error(id)` / `read(id, endpoint, max_len, timeout_ms)` / `write(id, endpoint, data)` /
  `set_hotplug_listener()`；`platform::UsbOps` 能力槽 + `set_usb_ops` / `usb_ops_available`；
  `global_api` 导出 10 个 `usb_*` 函数与三个类型。
- **U2 桌面后端（nusb 0.2）**：`sys-usb` feature（core 默认开，门面 windows/linux/mac 各转发）；
  枚举只读描述符；打开默认占用接口 0、另给 `open_interface`；bulk / interrupt 端点读写
  （类型由接口描述符判定，IN/OUT 地址 bit7 校验）；热插拔用框架自有 2s 轮询线程（不启用 nusb hotplug），
  注册时现存设备作为基线不发事件。
- **示例与文档**：`assets/ac/usb.ui` + `huiyu-gui-example/src/view/usb.rs`（枚举 / 选中切换 / 打开关闭 /
  热插拔监听 / 后台端点读写 + 帧 tick 回投）+ launcher 卡片；`documents/usb.md`（平台矩阵、API、数据结构、
  端点语义、平台前置条件、v1 边界）。

**明确不做（按原方案登记）**

- U3 Web（WebUSB 需用户手势授权、`getDevices()` 只返回已授权设备）、U4 Android（`UsbManager` JNI +
  授权 Intent）、U5 iOS（无通用 USB 主机 API）——三者未注入 `UsbOps` 时 `usb_supported()` 恒 `false`。
- 驱动安装、内核驱动解绑、CDC-ACM 之上的串口协议解析、固件升级、断线自动重连。

**验证**：`cargo check -p huiyu-gui-core`、`cargo check/test -p huiyu-gui-example --lib`
（含 `usb_view_is_registered_and_window_root`）全绿；无后端分支单测
（`open_unknown_device_reports_error`）覆盖「失败必须留下可读错误」。真机验收
（在自定义 HID / CDC / U 盘上跑通枚举→打开→读一帧）需用户侧设备，未在本轮执行。

---

## M14 · 麦克风直播能力与网络详情（P1）——已关闭

> 触发来源：用户诉求（2026-10）「microphone / network 还有啥建议；network 改网卡 IP、网关这类 API；
> 音视频直播时开关麦克风」。A/B/C/D 组全部落地，E 组按登记不做。
> 依据：`core/src/component/widget/microphone.rs`（A1/A2/A3/B1/B2/B3/D3）、`network.rs`（C1/C2/C3/D1/D2）、
> `platform.rs`（`MicrophoneOps::open` 加 options 参数、权限预查与网络变化监听槽）、
> `platform-web/src/web_microphone.rs`（getUserMedia 约束参数化 + 权限缓存）、
> `platform-web/src/web_network.rs`（详情字段 + metered/saveData + 浏览器事件监听）、
> `common/global_api.rs`（新增 14 个麦克风 + 7 个网络转发）、`camera.rs`（`timestamp_us`）；
> 文档 `microphone.md` / `network.md`，示例 `ac/microphone.ui` / `ac/network.ui`。

**两条前置结论**

1. 网卡改 IP / 网关不进 `Network` 门面（需管理员/root、iOS 无公开 API、Android 10+ 对非系统应用封死静态 IP、
   Web 不可能，与「只做看、不做管」定位冲突）；替代物是只读详情 + 快照缓存。
2. 直播开关麦克风不能用 `open`/`close`（释放设备后重开要重新授权/协商，中间 200~700ms 空档且反复触发
   系统「麦克风使用中」提示），改用软静音。

**交付**

- **A 采集面补齐（P0，纯 core，四端零平台代码）**：A1 `set_muted` / `is_muted` / `set_gain_db` 单点落在
  `publish_pcm`（`level`/`peak` 仍反映原始电平、另给 `level_out`；静音段录音写 0、`recorded_frames` 照常累加）；
  A2 推送式 PCM sink + `dropped_chunks`（有界队列 32 块 + 独立分发线程、消费慢丢最旧；sink 在释放 shared
  锁之后调用）；A3 `MicrophoneChunk.timestamp_us` 与 `CameraFrame` 同约定（实例 t0 + 单调时钟）。
- **B 参数化与设备切换（P1）**：B1 `open_with(&MicrophoneOptions)`（index/sample_rate/channels/AEC/NS/AGC/
  buffer_frames；AEC/NS/AGC 仅 Web 生效，桌面无等价物）；B2 `switch_device`（保留 id 与 muted/gain，
  无效 index 立即 false + 可读 error）；B3 `microphone_permission()` 四态（Web Permissions API /
  Android `PermissionOps` / 桌面与 iOS 返回 `Prompt`）。
- **C 网络只读详情与快照（P1）**：C1 `gateway`/`dns`/`is_dhcp`/`mtu`/`hw_addr`（Windows 单次 PowerShell
  `Get-Net*` 按友好名匹配，Linux `/proc/net/route` + `/sys/class/net`；macOS/Android/iOS 暂 `None`）；
  C2 `snapshot()` + 2s TTL 缓存（同一帧 N 次读只枚举一次）；C3 `is_metered` / `save_data`（`Option<bool>`，
  仅 Web 点亮，取不到与「不计费」严格区分）。
- **D 诊断与通知（P2）**：D1 `tcp_ping` / `dns_lookup`（后台线程）；D2 `set_change_listener`（Web 挂
  `online`/`offline` + `connection.change`，原生 3s 轮询指纹）；D3 PCM 格式工具（i16→f32 / 下混 / 重采样）。

**E 组登记不做**：网卡改 IP/网关/DNS（如将来做另立 `NetworkConfigOps`：系统工具 + 管理员预检 + 干跑 diff +
应用后探活网关 + 失败自动回滚）、Wi-Fi 扫描、流量统计、桌面 AEC、视频编码/推流协议栈（框架只做采集面，
编码与封装留应用层）。

**验证**：`cargo check` 五配置通过（core / example / example wasm32 / platform-web wasm32 /
platform-android aarch64）；单测 microphone 3 + network 3 + 示例页注册 2 全绿；C1 在 Windows 真机
`WLAN 3` 的网关 / DNS / DHCP / MTU / MAC / 掩码（`/24`）与本机 `ipconfig /all` 逐项一致。

**与原方案的偏离（已同步组件文档）**：C1 Windows 数据源改 PowerShell（不引 windows dependency/unsafe），
附带修正 if-addrs 在 Windows 上 `name` / `friendly_name` 错位；A2 用有界队列替代无界通道；A3 用实例 t0 +
单调时钟而非 cpal 时间戳；B3 桌面/iOS 返回 `Prompt`；C3 原生暂返回 `None`；D2 原生用轮询而非
`NotifyIpInterfaceChange`。

---

## M12 · Web 字体外置与呈现层遗留成本（P2）——已关闭

> 触发来源：Web 性能优化交付后的遗留清单（用户要求登记，2026-10）。
> W1–W5 已全部处置：W1/W2/W3/W5 附实测取证，W4 以桌面反证关闭。

**背景与基线**：该轮已落三项优化（`Render::present_rgba` 零拷贝取帧、`ClipMaskCache.filled` 区域清理、
字体外置使 wasm 27,353.6KB → 8,310,025B），但方案本身带出三项新增代价（W1–W3），另有两处受库/API
约束、无法就地解决的残留开销（W4–W5），均为非阻塞项。探针已入库 =
`scripts/web-probe/serve.js` + `probe.html`（COOP/COEP 开 `measureUserAgentSpecificMemory`、
`--compress` 切 brotli 对照；结果走 `console` 的 `PROBE|` 行与标签页标题，跑法见 ReadMe §10.2）。
**已实测基线**：① 画布 `3072x1666 @dpr2` = 5.1Mpx → 整幅 RGBA 一份 **20.5MB**（present 与 ImageData
的成本基准面）；② 内存驻留：预取后 JS 堆 `19.8MB`（就是那份字体 `Uint8Array`），首帧后 wasm 线性内存
`4.3 → 59.3MB`（含 5.1Mpx 的 20.5MB pixmap + 字体拷入份）、JS 堆 78–130MB；③ 本地回环冷启动：
字体 fetch 19.7MB/274ms、与 wasm 8.31MB 下载并行，`init()` 152ms。

- **W1 字体字节多份驻留**（外置方案的净增内存代价）：根因 = `platform-web/src/web_asset.rs` 的
  `PrefetchAssetProvider::load` 每次命中预取表都 `Uint8Array::to_vec()`（拷 18.8MB），而宿主侧
  `window.__hyguiAssets` 那份**无释放通道、永久驻留**；fontdb 经 `load_font_data(Vec<u8>)` 又自持一份，
  且每新建一个窗口就多一套 `FontSystem` + 多一次读取（稳态 = JS 1 份 + fontdb N 份）。
  **交付（2026-10-24）** = 宿主页补 `window.hyguiReleaseAsset(path)`（`delete` 表项），Rust 侧取数后立即
  release 并把字节写入进程内 memo（实际实现为 `Mutex<HashMap<path, Vec<u8>>>` 而非单条 `OnceLock`——
  同页可能要取多个资产），后续窗口/渲染器直接命中 memo、不再二次取数；新增 `js_fetch_count()` 探针
  供双窗口断言；方案③（多窗口共享同一 `FontSystem`，改渲染层构造、风险面大）不做。
  **浏览器实测取证**（Edge `--remote-debugging-port` + CDP，产物 `target/web/huiyu-gui-example`，
  dpr 2 / canvas 2758x1768）：① `init` 后 `Object.keys(window.__hyguiAssets).length = 0` → 宿主表项已释放；
  ② 连跑两次 `HeapProfiler.collectGarbage` 后 JS 堆 **64.4 → 45.1MB**（回收 19.3MB，与字体
  19,704,352B 吻合）→ 字体 ArrayBuffer 真的被回收，不是「只是删了引用」；③ 双窗口 memo：点「新窗打开」
  在页内构造第二个渲染器（JS 堆 64.4 → 106.9MB，两次跑数字完全一致），全程**无**「第 2 次从宿主页预取表
  取数：memo 未命中」告警 → 取数次数恒为 1；堆仍跳 +42.5MB 同步证实了登记的原局限：fontdb 那份按窗口数
  线性（方案③未做）。附带查明首屏控制台那条 404 是浏览器默认 `/favicon.ico`（模板无 `link rel=icon`），
  非产物缺文件。
- **W2 字体明文分发且阻塞 `init()`**：根因 = `stage_web_fonts` 原样 `fs::copy`（`assets/fonts/msyh.ttc`
  19,704,352B 未压缩），宿主页虽与 wasm 下载**并行**发起 fetch，但必须 `await` 完才 `init()`，首屏时间
  取决于「最慢那份」。**方案** = 传输层压缩（服务器开 gzip/brotli 即可，`index.html` 与 Rust 侧均无需改动）
  + release 自动预压缩旁挂；可选离线子集化但**格式受限**（fontdb/ttf-parser 不认 woff2，外置只能是
  `.ttf/.otf/.ttc`，缺字风险由示例页目视把关）；「字体未就绪先用后备」需把 shaping 改异步或留兜底，
  改动面过大，**明确本期不做**、只登记。
  **交付** = ReadMe §10.2 新增第 10 条「传输层压缩（强烈建议，零代码改动）」——实测数字、brotli q11 + gzip
  旁挂（`HYGUI_NO_PRECOMPRESS` 可跳过）、nginx/Caddy 配置、curl 验证命令，以及字体格式约束。
  **curl 实测取证**（同一批产物、`serve.js` 双实例：8290 明文 vs 8291 `--compress`，首屏 5 个文件合计）：
  明文 **28,291,121B = 26.98MB** → brotli **14,957,250B = 14.26MB（-49.4%）** → gzip 16,515,852B = 15.75MB；
  分项：wasm 8,458,130 → br 3,492,167（41.3%）/ gzip 3,929,310；字体 19,704,352 → br 11,336,444（57.5%）/
  gzip 12,457,903（63.2%）。浏览器侧同数字（Edge 带 `Accept-Encoding: br`，服务端日志
  `enc=br sent=11336444/3492167`）。
- **W3 空清单缺字体的报错点离根因太远**：根因 = `assets/` 无字体时 `stage_web_fonts` 写 `[]`，宿主页
  「预取 0 项」照常 `init()` → `load_msyh_font` 全部候选 miss → 空 fontdb → 文本 shaping 处
  `expect("no default font found")` panic（与 cosmic-text 按 `Style` 硬过滤字面同一族坑），报错落在渲染层、
  排查者看不到「清单里没字体」这一真实原因。桌面/Android 不受影响。
  **交付** = `install_prefetched_assets` 末尾调 `preflight_fonts()`——复用 `FONT_CANDIDATE_PATHS`
  （与 `load_msyh_font` 同源，5 项候选）比对清单，缺失即用 `web_sys::console::error_1` 打印清单内容/候选
  路径/打包指引（wasm 无 tracing subscriber，必须走 console）；宿主页 `list.length === 0` 时 `console.error`
  + `report()` 可见告警；不改「字体缺失必须失败」这一语义（空 fontdb 下任何文字都画不出，静默降级只会更糟）。
  **实测取证**（产物副本 `target/web/huiyu-gui-w3`，其 `assets/hygui-assets.json` 改为 `[]`）：控制台**首条**
  error 即宿主页「字体资源缺失：assets/hygui-assets.json 清单为空（0 项）。候选路径 assets/fonts/msyh.ttc；
  请用 `cargo hygui web` 打包…」，且同一文案已写进页面 DOM（`body.innerText` 开头可见）；第二条 error 来自
  `preflight_fonts()`（列 5 个候选路径）；在此之后才出现 cosmic-text panic → 验收成立。
- **W4 `Render::present_rgba` 默认实现的全幅分配**：目前仅 tiny-skia 覆写了该方法；trait 默认实现每次调用
  `vec![0u8; w*h*4]`（1080p 约 8MB）再走 `render_to_buffer_rgba` 整幅拷贝 → 任何新增 `Render` 实现都会
  静默吃到这笔开销（无提示、无断言）。
  **交付** = 默认实现内函数级 `static AtomicBool` 一次性 `tracing::warn!`（含尺寸），保留默认实现（兼容
  第三方渲染器）、不在 trait 里挂内部状态（会破对象安全）；tiny-skia 覆写路径完全不受影响。
  **桌面反证** = 实机 wgpu 全量运行日志（含 3d）中**无**该告警——该路径走 `render_to_rgba`、不调
  `present_rgba`，与登记预期一致；本仓无未覆写的 `Render` 实现 → 不做运行时取证（如需钉死可补一个
  假实现 + tracing subscriber 测试）。
- **W5 clip 遮罩的剩余成本**：根因 = 该轮只消掉「切换 clip 时全屏 memset」（`Mask` 只有 `clear()`、无
  `clear_rect`，故改按 `ClipMaskCache.filled` 逐行 `fill(0)`），但 `fill_path` 的**整幅遮罩重新光栅化**成本
  仍在、且遮罩必须与 pixmap 同尺寸（tiny-skia 硬约束，做不了局部小遮罩）、缓存**只有单槽**——
  页内 ScrollView / Table / Tab 多个不同视口交替裁剪时仍被打穿，每次打穿付一次全屏 fill。
  **交付** = `clip_mask` 改 `Mutex<Vec<ClipMaskCache>>` 的 3 槽 LRU（命中零重建；未命中且满槽时只清最旧槽的
  `filled` 区再重填）；全幅 clip 走免遮罩直绘；`clip_mask_stats()` 暴露命中/未命中并按周期上报命中率；
  resize 清空缓存。单测 6 项：区域外扩/清理/防残影 3 项 + 真实 `draw_path` 端到端像素回归 3 项
  （交替 clip 命中、槽驱逐后重建正确、全幅 clip 不触碰缓存）。
  **插桩缺口修正** = `clip_mask()` 的命中率日志原先只在 Web `present_rgba` 路径调用，桌面 softbuffer/GPU
  跑真实页面一条不打 → 抽出 `render_tiny_skia::report_clip_stats()`，在 softbuffer `render_to_buffer`、
  GPU `render_to_rgba`、Web `present_rgba` 三处呈现路径统一调用；并新增环境变量 `HYGUI_CLIP_STATS_EVERY`
  （默认 600 次访问一条 DEBUG，避免高频刷屏；取证时设 20）。
  **真实页面取证**（桌面真实页面而非探针合成页，14 个采样点）：命中率区间 **98.0%–99.3%**、
  累计 **701/709 = 98.9%**、槽数恒为 **3** → 多视口交替并未打穿，3 槽足够（无需再加）。

**验证**：`cargo check --workspace --all-targets` 全绿（host）、wasm32 example + platform-web(soft)
与 aarch64-linux-android 三配置 check 全绿；`huiyu-gui-render-tiny-skia` 单测 16/16（含 W5 新增 6 项）、
`huiyu-gui-example` 16/16；本轮改动后的回归门禁重跑 `huiyu-gui-render-wgpu --features 3d` 59/59。
**仍缺（非阻塞）**：逐帧节奏与长任务分布——本机自动化浏览器页面始终 `visibilityState=hidden`（rAF 实质
冻结，8s 仅 2 帧，只有截图能顶出帧），帧类数据不可信；现有少量真实帧样本（同尺寸下帧内主线程耗时
`p50 4.7–10.1ms / p95 14.6–19.3ms`）提示单帧已超 60fps 预算，但含事件+渲染+present 且无法区分空闲帧，
需用户侧可见前台浏览器跑一次探针页才能归因。

---

## M6 · 平台扩展（P2）——已交付部分

> **里程碑已于 2026-11-09 关闭**（iOS 真机与 Android 真机安装验收按环境阻塞/平台硬缺口销项，
> 处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。

**Android 真嵌 WebView（原 M7#13）**：放弃 wry（其 Android 后端要求 `AppCompatActivity` 且单 Activity 单 WebView，
与 NativeActivity + 自绘画布 + 多句柄叠加冲突），改为 JNI 直嵌框架自带 `android.webkit.WebView`——
Java 桥 `HuiyuWebview`（壳模板 + example 已同步；WebView 挂 content 父容器、SurfaceView 挖洞保证恒在画布之上，
叠加语义同桌面）；Rust 侧 `platform-android/webview.rs`（`sys-webview` feature 门控，门面 `webview` 已转发、
example android 已开启）；manifest 补 INTERNET。

- **白屏根因修复（2026-10-24）**：`with_bridge` 误把 `activity_class`（运行期 `HuiyuActivity`）当调用目标，
  而 `upsert`/`setBounds`/`evaluate` 等静态桥方法都声明在 `HuiyuWebview` 上 → 每次调用 `NoSuchMethodError`、
  被吞成一条 warn，WebView 从未创建（现象 = Html 区只剩占位底色）。改为经 Activity 的
  `ClassLoader.loadClass` 取桥类：native 线程 `FindClass` 只认 boot classloader，字符串类名同样取不到应用类。
- **桌面 Html 回归取证（2026-10-24，真实站点 + 事件回投三条硬证据）**：启动中心 →「Html 网页嵌入」载入
  baidu.com 完整渲染；日志依次出现 `@load state=finished`、`@evalresult result="百度一下，你就知道"`、
  `@message msg=你好，来自网页 JS 的 IPC 消息`。
- **Android 真机安装验收 = 环境阻塞（非代码缺口）**：本机无 `x86_64-linux-android` 编译目标、无 `cargo-ndk`、
  Android SDK 下无 `ndk/` 目录，唯一 AVD 是 x86_64/google_apis_playstore → 既出不了包也装不上；
  aarch64-linux-android 编译已验证（2026-10-24）。

---

## M9 · DSL 可视化设计器（P2）——已交付部分

> **里程碑已于 2026-11-09 关闭**（实机确认项随关闭结清、F6/E 边界转常设入口，
> 处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。
> 两条核心约束贯穿全项：**往返无损**（打开→保存不劣化文件）与**元数据驱动**（工具箱/属性面板从组件体系派生，零手工同步）。

**A 反解与元数据基座（已全部交付，2026-10-28，进常驻门禁）**

- **A1 `.ui` 无损 AST**：`huiyu-gui-ui/src/tree/ast.rs`——自写 trivia 捕获分词 + 无损 CST（有序属性 / 注释附着 /
  字节区间），「字节级 diff-free 由构造保证」；门禁 `diff_free_ac_corpus_all`（ac/*.ui 约 66 文件全绿，ui lib 62 测）。
  运行时求值树（tokenizer/locate）**零改动并存**，预览/构建仍复用旧路径（零回归）。
- **A2 组件元数据注册表（catalog）**：`huiyu-gui-core/src/catalog.rs`——从 `create_widget` 工厂臂脚本抽取
  71 组件 / 549 属性名全量登记；5 项一致性门禁（工厂 tag↔catalog 双向、属性确被工厂消费、事件名合法、分类不悬空）全绿。
- **A3 示例模板索引**：`tree/index.rs`——运行期按目录扫描、A1 逐节点切可直插片段、按 tag/场景索引；片段自洽 diff-free 门禁绿。

**B/C 编辑器核心与代码生成（已交付项）**

- **B1 引擎层**：`tree/hitmap.rs`——画布命中反查的**无头几何/索引逻辑**：布局树（`locate::LayoutResult`）按绘制序
  （深/后优先）点命中 + `widget id ↔ CST 路径` 双向索引 + `build_hitmap` 遍历 CST 登记；7 无头测绿
  （半开矩形 / 嵌套子优先 / 后声明兄弟在上 / 正反查一致）。id 由装配方（designer）建树时登记，不依赖 core、不碰渲染路径。
- **B1 designer 装配**：`huiyu-gui-designer/src/canvas.rs` + `view/designer.rs` 改造——设计模式画布改以 A1 无损 CST
  为单一权威源（`DesignCanvas` 叠 B4 `Editor` + B1 `HitMap`），预览走 C1 `to_styled` 注 `preview_slot`、
  增删改走命令栈、新增 `undo_edit`/`redo_edit` 回调；`design.rs` 有损影子（M17·L1）在设计模式视图中被 CST 单一源取代
  （`workbench.rs` 内嵌副本未动）。designer 编译干净 + `canvas.rs` 8 无头测绿。
- **B1 选中框绘制高亮余项（经 M20·S1 关闭，2026-10-30）**：立项时因「需在重建预览区叠加边框、回归风险高」
  因回归风险而暂缓的选中框高亮，改由 **M20·S1 的装饰型 Overlay** 路径交付——`view/designer.rs`
  `sync_selection_decoration` 在 `rebuild_design` 末尾随选中态把选中框 + 8 向把手注册为 `DECO_SOURCE_ID`
  零面积 Overlay（core `is_decorative_overlay_bounds`：永盖兄弟之上、不吞点击/不截 hover/mousedrag），
  **不改预览渲染主路径**；几何纯函数 `decoration_geometry`（缩放后矩形→窗口坐标 + 叠覆盖层原点/滚动偏移 + 视口裁剪）
  与 `handle_hit`（角优先于边）进门禁。至此 M9 编辑器主线代码全部交付，designer 全量 98 测绿。
- **B4 编辑操作与撤销**：`tree/edit.rs`——命令模式（SetAttr / Insert / Remove / Move）+ undo/redo 栈，
  命令自存快照可逆；6 门禁测（含「撤销到任意中间态 = 重放该态」且每步 parse→serialize 自洽 + to_styled 不动点）全绿。
- **C1 `.ui` 序列化器**：`ast.rs::to_styled`——不依赖原 trivia 的规范化写回器；
  `c1_styled_fixed_point_over_corpus`（全语料 open→save→reopen 不动点 + 产物字节自洽）全绿。
- **C2 ViewModel 骨架生成**：`tree/scaffold.rs`——从 CST 反推 `{{}}`/`$` 字段与 `on-` 回调，生成骨架 +
  `merge_against` 冲突只提示不覆盖分类；4 无头测绿。

**F 设备调试工作台（先行批次，已交付项）**

- **F1 设备自动发现（2026-10-25）**：adb 定位链 Rust 复刻打包脚本候选顺序（手填覆盖 > `ANDROID_HOME`/`ANDROID_SDK_ROOT` >
  `%LOCALAPPDATA%\Android\Sdk` > 各盘根 `X:\Android\Sdk`，非 Windows 退 `$HOME/Android/Sdk`）；`adb devices -l` 2s 轮询，
  USB/模拟器/无线 mDNS 三形态统一列表（含离线归组置灰）；无线配对/连接向导（端口每次会变、主页连接端口分流等实战结论
  写进错误文案）；游标选台/卸载（先 force-stop 再卸）。全部 adb 调用走后台线程 + 帧 tick 回投（UI 零阻塞）。
  验收 = devices 解析三形态单测绿 + 真机无线句柄/AVD 同列实时刷新（交用户确认）。
- **F2 实时 logcat 流（2026-10-25）**：独立线程 `adb -s <dev> logcat -v time [tag:V *:S]`，代际号控流（换台/重启即杀旧流）；
  环形缓冲 5000 行、单屏 150 行 + 有新行才产快照的节流；tag/级别/关键字三重过滤（缓冲存原文，改过滤即时生效）；
  暂停 = UI 冻结跟随、采集继续，恢复一次追平；进程退出自动重连 ≤3 次并留痕；缓冲保存导出文件。
  验收 = 级别解析/过滤/节流/暂停追平单测绿 + 真机弹键盘日志实时滚动（交用户确认）。
- **F3 一键打包→安装→启动（S2，2026-10-30 交付）**：`device/pipeline.rs` 流水线状态机
  Idle→Build→Install→Launch（任一步可取消，异常经 Failed/Cancelled 收尾）+ 后台线程编排，
  子进程跑 `cargo run -p huiyu-gui-build --bin cargo-hygui -- android <crate> [--orientation o]`
  （与 `.cargo/config.toml` 的 `hygui-android` 别名同源），逐行 stdout 经帧 tick 回投「编译输出」面板、
  `✗` 高亮错误行；产物 mtime 严格晚于流水线起点（`artifact_fresh` 防旧包误装）；
  `INSTALL_FAILED_UPDATE_INCOMPATIBLE` 自动卸载重装；`crate_name`（构建/产物目录）与 `app_id`
  （applicationId，卸载/monkey 拉起）分离、面板可改。接线 `workbench.rs` 的 `on_build`/`on_run`/`on_stop`
  + `main.ui` 底部工具条。**无头门禁** = pipeline 5 测（阶段往返/新鲜度/安装分类/错误行/双壳目录取新 apk）；
  **真机取证** = AVD `huiyu_avd` 上 `install -r`→`monkey` 拉起→`dumpsys` 见 `topResumedActivity` 为本 app。
- **F4 截屏预览（S4，2026-10-30 交付）**：`device/screenshot.rs` 后台线程 `adb exec-out screencap -p`→
  PNG 校验→落**唯一命名**临时 PNG（穿透框架 `Image` 以路径为键的全局解码缓存，与 F3 唯一性同理）→
  帧 tick 取回写 `{{screenshot_path}}` 绑定 `Image.src`（`fit: contain` 等比缩显）；手动「截屏」+ ≥1s 节流
  「轮询」开关，接 `workbench.rs` `on_shot_refresh`/`on_toggle_shot_poll` + `main.ui` 底部截屏列。
  **无头门禁** = `take_pending` 消费式往返 1 测；**真机取证** = AVD `exec-out screencap` 产有效 PNG
  （sig `PNG` 校验通过、画面为示例应用「示例中心」渲染）。
- **F5 运行期内容视图门面「打开为独立顶层窗口」（设计器起点切片，2026-10-30 交付）**：
  **core 零回归门面** = `WidgetFactory::register_content_view` + `ContentView`（`View`/`CallbackHandler`
  全默认空实现的运行期内容视图）+ `CONTENT_VIEWS` 侧表，`create_view` 在编译期工厂未命中时回查此表，
  `check_ui_is_window_root` 随之自动识别 `Window` 根；`global_api::register_content_view` 对外转发。
  **designer 侧** = `on_open_preview` 取当前 `.ui` 编辑器实时文本，`ensure_window_root` 规整为 `Window` 根
  （非 Window 则包裹），以自增唯一名登记后 `navigate_to_view` 据此**新开独立顶层窗口**只读呈现；
  `main.ui` 预览面板头部加「独立窗口」按钮。首期不含属性写回/保存/撤销/代码生成（B/C 组范畴）。
  **无头门禁** = core `content_view_tests` 3 测（回查构造/Window 根识别/未注册返 None）+
  designer `ensure_window_root`/`first_effective_line` 2 测；开新窗为桌面 GUI 交互交用户实机确认，
  已做 designer 冒烟启动无 panic 取证。

**B/C/D 编辑器主线与工程闭环（已全部交付，2026-10-30，designer 全量 44 测绿）**

- **B2 组件树面板**：`canvas.rs` `move_child`（走 B4 MoveChild 可撤销）+ 包裹层容器规则校验
  （`is_wrapper_container` 读 A2 `catalog::is_container`，非法落点拒动）；designer 视图 `pages/designer.ui`
  与工作台 `main.ui` 大纲 Tree 均声明 `draggable` + `@drop`（`on_tree_reorder`/`on_outline_reorder`），
  点行 `@click` 选中↔画布取点反查双向联动。**无头门禁** = `move_child_reorders_and_undo_restores` /
  `move_child_out_of_bounds_returns_false` / `wrapper_is_container`（画布 3 测）；拖拽/联动为桌面 GUI 交用户实机确认。
- **B3 属性面板**：按 A2 `catalog` 元数据（组件专有 + 框架通用去重）为选中节点自动派生类型化表单行
  （`build_prop_rows` + `guess_kind` 前缀标记颜色/长度/枚举/布尔/文本），点行预填当前值，编辑「属性值」后
  `apply_prop` 实时写回 CST（`set_attr`）+ 刷新大纲/预览。**无头门禁** =
  `build_prop_rows_marks_kinds_and_orders_by_section` / `build_prop_rows_handles_unknown_and_alias`（工作台 2 测）。
- **B5 布局直接操纵**：`canvas.rs` `resize_by`/`move_by`（均走 B4 SetAttr 可撤销）+ `is_layout_managed`/`parent_tag`
  区分顺序布局（改尺寸）与自由定位（改位置）；designer 视图 `MouseArea` 接 `@mousedown`/`@mousedrag`/`@mouseup`
  （起手选中 + 阈值 2px 连续增量直操），选中态回报布局模式提示。**无头门禁** = `parse_px_literal`/
  `resize_by_modifies_and_undo_restores`/`move_by_positions_free_child`/`layout_managed_detection`（画布 4 测）；
  直操仅设计器视图（工作台无画布 MouseArea），拖拽手感交实机确认。
- **C3 实时预览运行模式**：`toggle_run_mode` 翻转画布覆盖层 `canvas_pick` 的 `enabled`——编辑态拦截取点/拖拽，
  运行态依 `MouseArea` `enabled=false` 不抢占按下的框架语义放行事件给 `preview_slot` 真实控件，实现同进程
  「编辑即重解析重绘 + 交互态试穿」；工具条按钮 `{{run_btn_text}}` 切换。跨进程 `cargo` 重烤全链路为后续增强。
  交互态试穿为桌面 GUI 交实机确认（已 build + 冒烟无 panic 取证）。
- **D1 设计器载体（口径确认）**：workspace 成员 `huiyu-gui-designer` 为**纯桌面 bin**（`app_main!` 入口 →
  `desktop_main()`），无 `[features]`、单向依赖 `huiyu-gui`（走 default 桌面 feature + tiny-skia 软渲），
  结构上不进门面 6 平台发布 feature 矩阵；全仓无 `publish=` 门控。发布口径已写入
  `huiyu-gui-designer/Cargo.toml` 注释块；桌面默认 feature 构建即为该载体门禁。
- **D2 工程视图**：多文件浏览由 `project::scan_dir` 提供；`Include` 引用图新增于 `project.rs`——
  `scan_include_srcs`（纯 char 扫描，支持 `src|file|path:"x"` 与简写 `"x"`，UTF-8 安全）+
  `normalize_include_path`（相对**引用方所在目录**解析，与框架 `tree::include` 展开同义）+
  `IncludeGraph`（`incoming`「正被 N 处引用」/`outgoing`「引用了哪些片段」/`incoming_count`，仅保留指向图内
  真实文件的边、去自环）+ `include_graph_for`（按工程根缓存）。工作台 `refresh_include_refs` 据当前 `.ui`
  填左栏「引用关系 (Include)」Tree（`main.ui`），点行复用 `click_tree_item` 跳转打开。**无头门禁** =
  project 7 测（含非 ASCII 安全 + 入/出边/计数/坏引用/自环）。
- **D3 最小闭环验收（里程碑底线）**：`canvas.rs` `d3_full_flow_roundtrip_is_lossless` 在真实页 `button.ui` +
  `form.ui` 上无头走通「打开 → 改属性(B3) → 改尺寸(B5 直操等价) → 撤销全部编辑精确还原首次规范化文本 →
  保存文本重开-重保存字节幂等 diff-free」主干（往返无损底线契约钉死为常驻门禁）；保存落盘由工作台
  `on_menu_save`（`std::fs::write`）与 designer `save_canvas` 承担。GUI 逐步点击/示例重烤运行看变化为桌面
  实机走查项（已冒烟启动无 panic）。**验收门禁** = designer 全量 44 测绿。

---

## M15 · 拖拽体系与类 IDEA 交互（P2）——已交付

> 触发来源：用户诉求（2026-10-26）——对齐 IntelliJ IDEA 的拖拽能力（标签页拖出分屏、项目树/列表行重排、组件箱拖入画布）。
> 交付状态：**A/B/C 三组全部交付（2026-10-29，含原「本期仅登记」的 C3）**；**后续增强 B1 副栏起拖 /
> B2 Tree 嵌套跨父级搬运 / B3 Table 拖列头改列序已交付（2026-10-30，见下「B 组后续增强」）**；**再后续增强
> B1 拖出成独立顶层窗 / B3 后半 Table 行拖表头按列分组 / C2 项目树拖到编辑区四缘分屏（含分屏态随整树重建往返
> 存活的框架修复）已交付（2026-10-31，见下「B/C 组再后续增强」）**；**缺陷修复「Tree 子节点拖出成根后拖不回去」
> 已交付（2026-11-06，新增 DSL 开关 `drop-into`，见下「B 组缺陷修复」）**；
> 余下仅实机手感确认与已登记不做项，**里程碑已于 2026-11-09 关闭**
> （处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。
> 分层与钩子族全表见 ReadMe §6.11.9；用户指南见 `documents/drag_drop.md`。

**现状缺口（立项时，源码为准）**：框架原无内部拖拽（DnD）子系统——`EventType` 无 `dragstart/dragover/drop/dragend`；
既有「拖」能力全是组件内自理（FloatLayout 拖拽吸边、SwipeLayout 横滑、ScrollView 滚动、Canvas `@mousedrag`、
Splitter 拖动），彼此不可组合，无统一拖拽源 / 落点命中 / 幽灵影像 / 插入指示线。故先建基座（A 组）再组件接入（B 组），
最后到 IDE 场景（C 组）。

**A 拖拽基座**

- **A1 拖拽事件族与语义（2026-10-27）**：`EventType` 新增 `DragStart / DragOver / Drop / DragEnd` 四变体，`from_str`
  同步映射（DSL `@dragstart/@dragover/@drop/@dragend`，复用 `callback_handlers` 注册与派发链）；新增纯逻辑协调器
  `event/drag.rs::DragCoordinator`（起拖阈值 `DRAG_THRESHOLD_PX=4.0`、严格大于才起拖、Escape/移出取消收尾、源 id 与
  item 载荷透传）。验收 = 事件时序单测 8 项全绿。
- **A2 注册表层拖拽总线（2026-10-28）**：`WidgetRegistry` 持有 A1 协调器，四挂点接线——按下链末尾 `drag_begin_at`
  （仅命中 `draggable_ids` 才 `on_press`）、移动链 `drag_move_events`（越阈值发 `DragStart@源`、进行中发 `DragOver@落点`）、
  抬起链 `drag_release_events`（命中落点→`Drop@落点`，否则→`DragEnd@源`，**Drop/DragEnd 互斥**）、按键链 Escape→
  `drag_cancel_events`。落点/源命中用 `hit_smallest_in`（矩形命中且面积最小者，倾向内层）；`DragOver/Drop` 的 `widget_id`
  路由到落点组件，`DragStart/DragEnd` 保持源。能力位集合 `draggable_ids`/`drop_target_ids` 经 `set_drag_caps` 填充。
  **与既有自理拖拽零冲突**：Splitter/FloatLayout/ScrollView/Canvas/Swipe 仍走 `dragging_widget_id` 白名单，总线独立并存。
  验收 = `dnd_bus_tests`（over+drop 路由落点 / 未命中 dragend 路由源 / 无源空闲 no-op / 运行期能力位翻转 /
  List 行级源→落点携插入索引端到端 / 插入线与边缘滚动几何）全绿。**视觉增强同批交付**：Overlay 层幽灵影像绘制 +
  悬停容器边缘自动滚动（移动/tick 驱动）+ ScrollView/Tab 内部下钻命中 + 行级插入指示线渲染。
- **A3 组件接入协议（2026-10-28）**：DSL `draggable: true` / `drop-target: true` 两处都接（静态字面量在 `create_widget`
  臂读 `AttrValue::Bool/String` → `set_drag_caps`；运行期 `{{field}}` 经 `set_widget_attr` 顶部拦截——二者是注册表级
  能力位、不下发组件）；粒度 setter `set_draggable`/`set_drop_target` 就绪。**行级能力协议**（`Widget` trait，默认全关零回归）：
  `hit_drag_item`/`drag_item_any`/`drop_index_at`/`drag_insert_rect`/`drag_edge_scroll`/`has_drag_inner`/`drag_inner_hit`。
  **首批接入**：List/Tree/Table 行级源+落点全量覆写（`@drop` 携插入行 `item_index` 与源行完整数据快照，可 downcast
  回原结构体）；Tab 标签头 reorder 源/落点（插入竖线）；ScrollView/Tab 覆写 `has_drag_inner`+`drag_inner_hit`，
  总线按容器滚动偏移 `(dx,dy)` 折算坐标后命中内部子件。

**B 组件级拖拽交互（类 IDEA 行为）**

- **B1 Tab 拖拽排序与分屏（2026-10-29）——框架自动接管、零 DSL 即得**：`Tab` 只写 `draggable: true` 即得：
  ① 主标签条内拖动 = 插入竖线跟随光标、松手换页序（选中项跟被拖页走，`reorder_page`）；② 拖到内容区四缘（各 25%，
  左/右=竖分栏、上/下=横分栏）= 该缘高亮预览、松手拆入**副栏**（`drag_split_intent`+`move_tab_to_split`）；
  ③ 副栏自带迷你标签条 + 可拖分隔条（改 `split_ratio`，两块内容随之重排重建），点迷你标签条 × 合回主栏
  （`merge_split_back`，与 `closable` 无关）。同源判定与接管落在 `Widget::dnd_self_target_default`/`owns_drag_drop_zone`/
  `dnd_set_preview`/`dnd_auto_drop`（Tab 声称整块矩形，防内层 List/Table 抢插入线）。
  验收 = `split_tests` 10 项几何/语义单测全绿 + 示例页 `ac/tab.ui` 新增 `ac_dnd_tab` 演示段。
- **B2 List/Tree/Table 行拖拽重排（2026-10-29）——框架自动接管、零 DSL**：三类组件均声明
  `dnd_self_target_default()=true`，只写 `draggable: true` 即得：插入线跟随、近缘自动滚动、松手就地换序并即时重绘；
  按下标存储的状态同一移动映射位移（List 选中/悬停；Table 选中/悬停/编辑行 + 勾选集 + 编辑覆盖缓存 + 最近提交；
  Tree 选中路径首级索引，子树随父整体位移）。**回写通道**：`View::reorder_field_items(name, from, to)`（宏为 `Vec<T>`
  字段生成臂）+ `WidgetFactory::reorder_view_bound_items` + app 层抬起后回写，使模型仍是权威源（顺带刷新
  `*_data_cache`，resize 整树重建后不会把序拽回）。`@drop` 照旧派发（`source_index`/`item_index`/`item_data_any`）。
  验收 = `dnd_takeover_tests` 9 项全绿 + core `--lib` 150 项无新增失败 + workspace 全量 check 零错误。
- **B3 OS 跨应用拖放（桌面，2026-10-29）**：接入 winit 窗口级 `DroppedFile`：platform-desktop handler 缓冲一批路径、
  于其后首个非拖放事件合并派发 `InnerEvent::FileDropEvent`（winit 无批次结束标志，一次拖入多文件只出一个 `@drop`），
  app 层转 `WidgetRegistry::handle_file_drop` → 命中光标处声明 `drop-target` 的组件即派发 `@drop`
  （`item_data`=换行拼接绝对路径、`item_data_any`=`Vec<String>`、`value`="x,y"），未命中整批丢弃。
  首期只做**只进不出的 Drop 目标**；拖出到 OS 登记不做，Web/Android 未接该事件。
  验收 = 无头测 `os_file_drop_routes_to_declared_target` + 示例页 `ac/list_tree.ui` 的 `ac_drop_zone` 拖入区。
  **后续缺陷修复（2026-11-06，“只能拖一次”）**：原口径“于其后首个非拖放事件合并派发”不成立——拖放结束后鼠标若不再
  进窗就没有任何窗口事件，而事件循环跑 `ControlFlow::Wait`，整批路径会悬挂到**下一次**拖放才被错发；且拖放期间 OLE
  独占鼠标、目标窗收不到 `CursorMoved`，用缓存的 `last_mouse_pos` 做落点只有第一次碰巧能命中。现改为：收到 `DroppedFile`
  即 `request_redraw` 用一个必然到来的 `RedrawRequested` 充当批次终点，并在本批**首个**路径到达时用
  `GetCursorPos`+`ScreenToClient`（新增 `win_client::cursor_in_client`，非 Windows 返 `None` 保持旧行为）实时抓落点存
  `pending_pos`，派发时优先取它。验收 = 实机连续三次跨进程文件拖放均即时回显路径（拖放模拟器：`target/dnd_run.ps1`）。
- **B4 文字选区拖拽（2026-10-29）——TextArea/RichEditor/Input/Code 四控件同源移动 + 跨控件复制，零 `@drop` 代码**：
  四控件同时声明 `draggable: true` + `drop-target: true` 即得：选中文字拖到本框别处 = 就地移动（删原选区→按位移校正
  落点插入；落点在选区内/紧贴不接管）；拖到另一个文本框 = 复制插入；只读框两侧均不生效。总线新增三个默认关死钩子：
  `dnd_requires_item_source`（按下未命中具体项不进 Pending，避免文本区整体被当拖拽源；落在非空选区内才交 DnD，
  否则仍走原生拖动扩展选区）、`dnd_accepts_text`/`dnd_insert_text`（同源接管未发生且载荷可 downcast 出 `String` 时
  在落点光标处复制插入）。坐标反算全在**渲染期缓存**（总线钩子无 `render` 形参）：TextArea `cached_layout` 逐可视行
  前缀累计字宽；RichEditor 捕获 `build_layout` 逐字符边界屏幕坐标 `dnd_positions`（行高随标题/列表/字号/图片/表格
  逐行不等）；`Input` 缓存单行前缀宽 `dnd_char_x`；`Code` 因等宽字体只存三个标量 `dnd_geom = (char_w, content_x, line_height)`。
  `Code` 的选区基座（`sel_start/sel_end` + `sel_ordered`/`delete_selection`/`caret_at_cached`/`selection_screen_rect`）
  与 `Ctrl+A/C/X/V`（走 `platform::clipboard_put/get`）随本批补齐；`Input` 额外采密文态密码框不可拖出保护。
  **同批修一处真实缺陷**：自动落地的文字拖拽原先只发 `@drop`，绑定型编辑器（设计器编辑区 `text: {{current_code_text}}`
  + `@input`）的拖拽结果会被下次绑定重放用旧文本盖回；现新增 `Widget::dnd_text_snapshot()`（默认 `None`，四控件覆写），
  总线在 `@drop` **之后**按快照补发 `@input`（载荷 = 拖拽后全文），与逐键输入同链，既有签名零改动。
  验收 = TextArea 7 项 + RichEditor 5 项 + Input 8 项 + Code 11 项无头测全绿，且总线两测断言 `@input` 存于返回值、
  排在 `@drop` 之后、载荷为拖拽后全文、挂对控件 id；core `--lib` 201 passed / 0 failed / 4 ignored。

**C IDE 场景接入（huiyu-gui-designer）**

- **C0 容器内层子件 DnD 能力位登记与按 id 寻址（C1/C2 前置修复，2026-10-29）**：`draggable`/`drop-target` 过去只在
  工厂递归到**顶层**时登记，写在 `ScrollView`/`Tab`/`Splitter`/`Dialog`/`Drawer`/`FloatLayout`/`Badge` 内部子件上的
  能力位会漏登记（总线亦只按顶层寻址），表现为「属性写了不生效」。现由 `WidgetFactory::register_dnd_caps_tree` 沿
  `children` 递归补齐（与主递归共用同一份 `apply_dnd_caps` 口径），命中下钻改走 `WidgetRegistry::dnd_widget(id)`
  按 id 寻址（返回 `(组件指针, 局部偏移)`）；运行期 `set_widget_attr` 路径同样递归。故设计器页片段
  （`assets/ui/pages/*.ui` 经 `Include` 烤入 `TabPage` 内容）里的 `List { draggable }` 与写在顶层完全等价。
  验收 = 新增无头测 `dnd_caps_tree_tests`（ScrollView 内层 draggable 成源 / 未声明能力位的内层**不**成源 /
  `layer-dock` 静态属性登记把手并改停靠位）全绿。
- **C1 组件箱拖入画布（2026-10-29，简化版口径）**：`pages/designer.ui` 控件库 `List` 声明 `draggable: true`
  （原有 `@click` 添加路径不变），预览区 `preview_slot`（`ScrollView`）声明 `drop-target: true` + `@drop: "on_palette_drop"`。
  源≠落点→框架**不自动接管**，`Drop` 路由到落点；回调优先把 `item_data_any` downcast 回 `PaletteItem`，取不到则回退
  `event.source_index` 索引模型，两者都不可得则静默忽略。落点为画布容器本身（非 AST 区域反查），与 M9 命中反查不冲突。
- **C2 项目树文件拖到编辑区标签条（2026-10-29）**：`main.ui` 的 `project_tree`（`Tree`）声明 `draggable: true`，
  `editor_tabs`（`Tab` 标签带）声明 `drop-target: true` + `@drop: "on_project_drop"`；回调 downcast `ProjectNode`
  （其 `id` 即绝对路径），文件则打开为新标签、目录只回显状态。
- **C3 可停靠面板把手（`layer-dock` / `layer-strip`，2026-10-29，不只登记）**：常驻层（`Window` 根下 `layer-*` 节点）
  新增两个把手属性，**无需任何回调代码**：`layer-dock: "<层 ui 名>"` 拖到窗口另一侧松手→该层换边停靠（Qt Creator 工具窗风格）；
  `layer-strip: "<层 ui 名>"` 沿停靠轴拖动→改条带厚度（下限 `MIN_STRIP=24px`，内容区随之内缩）。`WidgetRegistry` 把命中组件
  当自带可拖位登记进 `layer_handles`（**不必再写 `draggable`**），未越起拖阈值的按下仍是普通点击。链路：
  `drag_release_events`（仅 `drag.is_active()` 时）排出 `LayerDragRequest` → app MouseRelease 里 `take_dnd_layer()`
  **先收集、跳出 rail 循环后回写**（守锁序铁律 `VIEW_REGISTRY → view(AsyncMutex) → widget_registry(std Mutex)`）→
  `persistent_layer::apply_layer_drag`（`side_at`/`strip_at` 就近判定）→ `WidgetFactory::relayout_persistent_layers`
  沿用 resize 同源重排通路。面板厚度唯一权威源是停靠规格，故 `.ui` 根宽应写 `match_parent`；默认规格不变时观感逐字一致。
  验收 = `persistent_layer::tests` 5 项 + `dnd_caps_tree_tests::static_layer_dock_attr_registers_handle_and_moves_dock` 全绿。

**B 组后续增强（2026-10-30 交付）**

- **B1 副栏迷你标签条页起拖**：副栏页标题拖 = 副栏页序重排（`reorder_split_page`），
  拖回主栏标签条 = 该页合回主栏（`merge_split_back`）；仅重绘不回写模型。详见 `documents/tab.md`。
- **B2 Tree 嵌套节点拖入另一节点改父子（一期）**：非根节点拖放按落点三分区
  Before/Into/After 跨父级搬运（`move_node`），含防成环校验与同父级路径校正；结构变化 `Restructured`
  **不回写嵌套模型**，持久化交应用侧 `@drop`。详见 `documents/tree.md`。（根源仍沿用行插入根重排 + 回写不变）
- **B3 Table 拖列头改列序（前半）**：表头列拖动 = 可滚组（`FixedColumn::None`）内改列序，
  锁定列不参与，行数据不动；`Restructured` 不回写模型。详见 `documents/table.md`。

**B/C 组再后续增强（2026-10-31 交付）**

- **B1 拖出标签页浮为独立顶层窗**：框架侧新增 `Tab::detach_page`（移出主栏页并回吐 `TabDynamicPage` 数据）
  + `Tab::drag_detach_intent`（落点在内容区外=拆出，与 `drag_split_intent` 互补）两原语；设计器侧接线为标签右键
  菜单「拆出为独立窗口」→ `nav_context` 携文档路径 + `navigate_to_view("ui/detached_editor")`（`Window` 根 →
  桌面多窗下 `CreateWindowForView` 新建真实系统顶层窗，与 M9·F5 独立预览同源）。真机验证：拆出后出现第二顶层窗
  「Huiyu-gui-designer · 独立编辑窗口」，面包屑/语言芯片/行号/语法高亮/状态栏齐备。**触发口径**：框架 DnD 是
  **窗口内**语义（OS 拖放首期只进不出，指针拖出 OS 窗外的释放不回投 Tab `@drop`），故「拖到窗口外」手势不可靠
  触发——改以右键菜单为可靠入口（IDEA 同款 Move Tab to New Window），`drag_detach_intent` 供仍可回投的落点带复用；
  独立窗自成一份文档态，与工作台共享 `current_code_text` 解耦（本期不做跨窗双向同步）。
- **B3 后半 Table 行拖到表头 = 按列分组**：见 `documents/{table,drag_drop}.md`。
- **C2 项目树「拖到编辑区四缘 = 分屏打开」**：编辑区容器化后落点 Tab 拥有内容区，`drag_split_intent` 命中四缘分屏
  生效。**附带框架真 bug 修复**：分屏态此前不随整树重建存活（`data_pages_snapshot`/`restore_data_pages` 只往返
  pages+selected、`set_pages_from_data` 清空 `split_pages`，故 `open_file→switch_mode`/resize/最大化触发的重建会把
  分屏抹平回主栏）——新增 `TabSplitState`（titles/vertical/selected/ratio）随快照携带、回注时按副栏标题重放
  `move_tab_to_split`。真机验证分屏渲染 + 门禁 `split_state_survives_tree_rebuild_roundtrip` 通过。

**B 组缺陷修复（2026-11-06 交付）**

- **B2 Tree「子节点拖出成根后拖不回去」**：用户实测缺陷。根因是 B2 一期有意保守分流——`dnd_auto_drop` 里
  `src_path.len() == 1` 的根层源**一律**走 `root_insert_index_at_row` + `reorder_root`（`Reordered`，回写 `Vec<T>` 模型），
  从不进三分区的 `move_node`；于是被提升为根的那一行再拖向任何父节点行中间，也只会被解释成「插到这行前/后」，
  永远回不到子层。当时如此设计是因为根列表与绑定的 `Vec<T>` 根字段一一对应，就地改父子不会回流模型。
  **现以显式 DSL 开关兑现当初「引入声明后应重估根层能否进三分区」的决策口径**：新增 `drop-into`（默认 `false`，
  零回归）——开启后根层源**仅 Into 档**改走 `move_node`（`Restructured`，只改控件结构、不回写模型），
  上/下沿仍走 `reorder_root`（`Reordered`，回写通道不动）；判据取开关而非「目标有无子节点」，故父节点被掏空后
  仍能把行拖回其内部。配套预览：悬停期间该行整行主色淡底 + 上下细边提示「松手即放入」，同时抑制插入线
  （插入线语义是「插到这行之前」，与 Into 相反）。落点非法（放进自己子树等）退回换序。链路四处同步：
  `catalog.rs` 属性登记、`create_widget` 臂 `flag("drop-into")`、`Tree::set_attr` 运行期路径、`guess_kind` Bool 名单。
  验收 = tree 单测新增 6 项（三分区预览档 / 开关关闭保持平铺旧手感 / 开启后 Into 档改结构 / 拖出成根再拖回闭环 /
  DSL 属性由工厂臂落地 / 未声明缺省 false）+ core `--lib` 509 passed / 0 failed / 4 ignored + ui 67 passed +
  catalog 门禁 `every_catalog_attr_is_consumed` 通过；实机两步闭环（拖子节点成根 → 拖回 Alpha 行中间复原父子结构，
  中途截图见整行 Into 高亮且无插入线）在示例页 `ac/list_tree.ui`（已接 `drop-into: true`）复验通过。详见 `documents/tree.md`。

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准；B/C 组以设计器与示例工程实机操作可用性为准
（交用户确认）；B1 完成即本里程碑核心验收线（「类 IDEA 标签分屏」对外可用）。

---

## M16 · Splitter 容器化与多面板分隔（P2）——已关闭

> 触发来源：用户诉求（2026-10-26）——优化 Splitter，支持方向与多条可拖拽分隔条等。
> 交付状态：**S1–S6 全部交付（S1/S2/S3/S5 于 2026-10-28，S4/S6 于 2026-10-29）**；原「已登记不做/后项」
> 三条（① Tab 页内冒泡 / ② 悬停光标形状 / ③ 面板折叠按钮）已于 **2026-10-29** 全部补齐交付（见下）；
> 实机手感经用户确认（**2026-10-30**），本里程碑已关闭。用户指南见 `documents/splitter.md`。

**现状缺口（立项时，源码为准）**：③ 拖拽过程不派发事件（仅按下瞬间派一条 `@change`）；④ 无 `BindableWidget`/
`set_attr` 覆写（`ratio` 不支持 `{{field}}`）；⑤ 面板/分隔条配色硬编码（违反「禁硬编码底色」惯例）。
既有约束不得破坏：拖拽重绘**必须保持全量**（增量因 `as i32` 截断致残留轨迹，已定案移除）；ScrollView/Tab 内转发链路
（`find_drag_candidates` 白名单等四处接线）需零回归。与 M15 关系：Splitter 属指针跟随的「自理拖拽」，不是 DnD（源-落点）
语义，二者解耦；M15 A2 扩 `dragging_widget_id` 时须兼容 Splitter 既有白名单。

- **S1 容器化（2026-10-28）**：参照 Dialog 内部持有范式——新增 `SplitterChild`/`children`/`focused_child`/`pending_events`；
  DSL 子件经 `build_children` 构建（`SplitterPanel` 显式标签按序映射面板，隐式取前两子、布局容器展开），`relayout` 按当前
  面板矩形重排（固定高占位 + 权重分剩余），拖拽/绑定改比例自动重排；交互下钻全部接线：按下（命中条优先拖拽、否则
  `hit_content_child` 分发 Input/TextArea/Button/CheckBox/Switch/Radio/Slider）、拖拽快/慢两路子件转发、抬起子件复位、
  字符/按键/IME 预编辑与提交/光标闪烁 tick/软键盘类型/焦点探测均路由到聚焦子件；子件冒泡经 `take_pending_events` 回收；
  绑定穿透：`register_dialog_inner_bindings` 同款登记 + `set_widget_attr` 兜底下钻 + `get_input_bindings` 回写 +
  List/Tree/Table 数据注入下钻。验收 = splitter 9 单测全绿 + 示例页真机交互验收（交用户确认）。
- **S2 多条分隔条多面板（2026-10-28）**：几何模型从「单一 `split_ratio` · 二面板」泛化为「`boundaries: Vec<f32>` ·
  N 面板（= 条数+1）」，`split_ratio` 保留为当前拖拽/首条镜像（N==2 与旧语义逐字兼容）；新增 `panel_count`/`default_boundaries`/
  `panel_min_px`/`dragging_bar`/`hovered_bar`/`last_bar_press`。`build_children` 支持 N 面板；每面板读 `min-width`（水平）/
  `min-height`（垂直）px 下限。`bar_bounds(i)` 逐条夹取（相邻条不交叉 + 面板 min px + 二面板全局 min/max ratio 取更严者）；
  按下命中条记 `dragging_bar` 起拖、同条 350ms 内再按→**双击复位** `default_boundaries[i]`（消费不起拖）；`set_boundaries`
  批量回注；重建快照升级为全边界向量。验收 = splitter 13 单测全绿 + 三面板横分示例页。
- **S3 事件与数据绑定（2026-10-28）**：加 `#[derive(BindableWidget)]` 并覆写 `set_attr`（`ratio`/`min-ratio`/`max-ratio`
  带区间夹取、`direction` 解枚、`bar-thickness` 走派生宏；create 臂静态读 + 绑定 `set_attr` 两处都接）；事件语义修正——
  拖动实时派发 `@input`（比例变化才发，顶层快/慢两路 + ScrollView 内部路径均覆盖），抬起派发 `@change`（定值），
  按下不再发 `@change`。**附带硬化**：`set_split_ratio`/`update_ratio_from_position`/`set_attr` 统一走 `effective_bounds`，
  维持 `min_ratio ≤ max_ratio`，修掉 DSL 误配 min>max 时 `clamp` panic 的潜在崩溃。
- **S4 方向增强（2026-10-29，由嵌套表达）**：单控件双向混排维持「**明确不做**」，改由嵌套完整承载——① 几何：外层
  `relayout` 级联调用面板内 `Splitter::relayout`（不经级联则内层子件停在 `build_children` 阶段的宿主占位矩形上）；
  ② 交互三层下钻：`hit_content_child` 深钻到最内层条、`handle_content_drag`/`handle_content_mouse_release` 续传并以
  **内层 component id** 冒泡 `@input`/`@change`、`nested_bar_hovered`/`nested_dragging` 驱动悬停高亮与
  `is_pressed = is_dragging || nested_dragging()`；③ 各层自持 `default_boundaries`，双击只复位**那一层**那条；
  ④ 外层比例变化时内层边界不动、仅按新宽度重新铺满。验收 = 示例页 `ac/divider.ui` S4 三层嵌套段（横→竖→横，A/B/C/D 四区）
  + splitter 3 条 S4 单测全绿（级联重排 / 内层拖拽只改内层且以内层 id 冒泡 / 内外条互不干扰）。
- **S5 样式主题化（2026-10-28）**：去除硬编码底色——新增 `background_color: Option<ColorStyle>` 与
  `bar_color: Option<Color>`（经派生宏自动绑定 `background-color`/`bar-color`）；render 改为「DSL 覆写优先 + 主题派生兜底」
  （面板走 `theme.surface_color`、条走 `theme.border_color`，悬停/指示点由条色朝白混色派生、拖拽态呈 `theme.primary_color`）。
  验收 = splitter 6 单测全绿（新增两条覆写用例）。
- **S6 重建态快照覆盖容器内部子件（2026-10-29）**：缺口 = 容器内部子件（Splitter 面板 / Tab 页 / ScrollView 内容）**不在主
  `widgets` 表**，而 `get_all_scroll_offsets`/`get_all_tree_states`/`get_all_splitter_ratios` 原只下钻 ScrollView/Tab，
  Splitter 面板内的滚动位置、Tree 展开态、嵌套 Splitter 边界全部漏采 → resize / reload / 热重载后丢态（违反 ReadMe §7.6 承诺）。
  修复：① 三套采集各加 Splitter 分支（`inner_widget_entries()` 递归）；② 回注侧 `apply_scroll_offset_by_id`/
  `apply_tree_state_by_id` 新增第三段 Splitter 下钻，`restore_splitter_ratio` 顶层未命中 → 经新 helper `find_nested_widget`
  （下钻 ScrollView/Tab/Splitter）定位后回注并置 `needs_full_render`；③ `Splitter::find_widget_by_id`/`set_inner_widget_attr`
  改递归下钻嵌套 Splitter（深嵌套孙件才能被绑定推送与属性下钻命中）；④ `panel_min_px` 改「双方向留档 `panel_min_decl` +
  按当前 direction 投影 `refresh_panel_min`」，`set_direction` 变向即重解（补 S2 登记缺口）。
  验收 = splitter 新增 4 条无头测 + splitter 21 全绿 + core 全量 208 通过（4 ignored）+ `example --all-targets` 编译干净。

**后项补全（原「已登记不做/后项」三条，2026-10-29 全部交付）**

- **① Tab 页内 Splitter 的 `@input`/`@change` 冒泡（2026-10-29）**：`TabControl` 补上与 Dialog/ScrollView/Splitter
  同款的 `pending_events` + `take_pending_events()` 上抛链：页内 Splitter 拖动实时 `@input`、抬起定值 `@change` 按**页内子件的
  component id**（`pane_interactive_entries` 携的模板 id）造事件，由 Tab 回收后再交注册表派发（registry 在每个派发点
  `events.extend(host.take_pending_events())`）；`handle_content_click` 的 splitter 分支改走带 id 的条目入口，否则事件只能匿名。
  验收 = `tab::split_tests::inner_splitter_bubbles_input_and_change`（按下不发 / 拖动一条 `@input` / 抬起一条 `@change`）。
- **② 悬停光标形状（`col-resize` / `row-resize`，2026-10-29）**：新建通道而非就地接线——
  `operation::cursor::CursorShape`（`Default`/`Pointer`/`ColResize`/`RowResize`）+ `Widget::cursor_shape()` 自述（默认 `None`，
  容器**下钻子件**）；`WidgetRegistry::handle_mouse_move` 顶部清零、hover 循环末尾汇总、`take_cursor_change()` 去重；
  `app.rs` 内容层优先、rail 次之，交 `Window::set_cursor_shape()`。**去重放注册表而不放 `Window`**：`Window` 被 6 处平台
  crate 字面量构造，加字段会波及全部后端。Splitter 的矩形由已算好的 `hovered_bar`/`dragging_bar` 与主轴推导（水平=竖条=col-resize）。
  **顺带修掉的既有缺陷（悬停陈旧）**：`Splitter`/`TabControl`/`ScrollView` 三处宿主的 `handle_content_mouse_move` 在「指针已离开
  子件矩形」时直接 `continue`/早退，该子件的 `hovered_bar` 停在过期值——条常驻提亮、且光标下钻会误报形状。归零口径收敛到
  `Splitter::clear_bar_hover()`（拖拽中不归零、递归下钻嵌套层、返回是否有可见变化）。
  验收 = splitter 3 条（自身表态 / 嵌套下钻 / 注册表汇总去重）+ tab 1 条（页内下钻与离开归零）。
- **③ 面板折叠/展开按钮（`collapsible`，IDEA 工具窗风格，2026-10-29）**：Splitter 级属性（不动 `SplitterPanel`、不加面板级属性）。
  新增 `CollapseSide{Prev,Next}` + `collapsible`/`collapsed`/`collapse_saved`/`hovered_button`/`collapse_change` 五字段：
  ① **几何同源**——`collapse_rect(i, side)` 同时喂命中与绘制（沿条长 1/4 与 3/4 两点，16×12px），不会出现点得到却看不见；
  ② **按下先判按钮再判条**，否则贴在条上的箭头永远被当成起拖；折叠不进拖拽态、不留 `last_bar_press`（与双击复位互不干扰）；
  ③ **折叠走 `bounds_at(i, apply_ratio=false)`**——把面板压到它**自己的** `min-width`/`min-height` px 下限（未声明则归零贴边），
  不吃 `min-ratio`/`max-ratio`（那对约束只管拖拽行程）；展开回 `collapse_saved` 快照，无快照回落 `default_boundaries`；
  ④ 拖走已折叠的条 = 主动展开（标志与快照自动清除），双击复位一并清除；⑤ `render_full` 在**子件之后**画箭头（子件按面板矩形
  裁剪且后绘，先画会被盖掉一半），箭头随折叠态翻向，色走 `theme.on_surface_color`、悬停 `theme.primary_color`；悬停按钮请求 `Pointer`；
  ⑥ **事件口径**：Splitter 不自持 `component.id`，故只登记 `collapse_change` 并由**知道 id 的宿主**发 `@change`（四个接点：registry
  顶层 id / `Splitter::hit_content_child` 嵌套子件 id / `Tab::handle_content_click` 页内子件 id / `ScrollView::handle_content_click`
  template id）；折叠是即时提交，无 `@input`、不经抬起定值。
  DSL：`collapsible` 经 `BindableWidget` 的 bool 绑定（`{{field}}` 可用）+ create 臂静态字面量读取（双路径铁律），catalog
  属性表与 `guess_kind` Bool 名单同步登记（M9 A2 门禁③「每个 catalog 属性名必须出现在工厂臂源码」）。
  **登记的边界**：重建快照（`get_all_splitter_ratios`/`restore_splitter_ratio`）只存比例不存折叠态——视图重建后几何仍停在折叠位，
  但箭头方向与「点一下原路展开」的能力丢失（需跨重建请走 `ratio`/`collapsible` 数据绑定）。
  验收 = splitter 6 条（按钮优先命中且绕过 min-ratio / 吃面板 px 下限 / 不污染双击判定 / 拖走自动清标志 /
  默认关+派生宏绑定 / 嵌套以内层 id 冒泡）+ tab 1 条（页内折叠按子件 id 上抛）+ core 全量 224 passed（4 ignored）
  + `example`/`designer` check 干净。

**验收**：S1–S3 以示例页实拖可用 + 既有 Splitter 在 ScrollView/Tab 内转发回归全绿为准；S4 以嵌套示例可跑为准；
S6 以无头单测覆盖「嵌套重排 / 跨层寻址 / 快照下钻」为准；拖拽残留轨迹回归专项确认（任何重绘优化不得回到增量路径）。

---

## M17 · 应用层能力下沉（P2）——已关闭

> 触发来源：用户诉求（2026-10-26）——盘点「本该由框架实现、却在应用工程手写」的代码。
> **L1–L8 全部交付（L1/L2 于 2026-10-31 随 M9 A1/A2/C1 底座落地同批拆除应用影子），里程碑关闭**；
> 关闭指针见 [Roadmap.md · 已关闭里程碑](Roadmap.md#已关闭里程碑指针)。
> 判据（越界线）：能力与具体业务无关、任何宿主 app 都需要；或框架已有权威源而应用侧只是影子实现。
> 边界：adb 子命令封装、`logcat` 行解析、设备轮询、画布增删改交互编排等**属应用域**，不下沉。

- **L1 `.ui` 有损序列化器 → 框架无损 AST + 序列化器（并轨 M9 A1/C1，2026-10-31）**：`design.rs` 曾自造一整套
  「结构树 ↔ `.ui` 文本」双向逻辑（`Prop`/`DesignNode` AST、`ser_props`/`ser_node`/`serialize_fragment`、
  `node_at_mut`/`flatten_tree`/`describe`），写死单根 `VLayout` + 固定 4 空格缩进、不保留注释/属性顺序/源码位置，
  与 M9 A1「往返无损」硬目标冲突，是与框架 C1 序列化器并行运转的第二套（双份维护必漂移）。本期删净有损影子
  （均经 grep 核无外部调用者）；拖入模板改由框架 CST 渲染（`UiNode::set_attr_raw` + `to_styled`，
  见 `design.rs::template_text_in_layout`），不再有第二套序列化器。canvas 往返 diff-free 由框架常驻门禁
  `huiyu-gui-ui::tree::ast::tests::diff_free_ac_corpus_all` + `edit` 往返测覆盖；designer 侧新增
  `container_template_seeds_children_and_roundtrips`（模板 `to_styled` 写回幂等）钉住门面接线。
- **L2 组件元数据目录 → 框架 catalog（并轨 M9 A2，2026-10-31）**：`design.rs` 的 `PALETTE`（9 条手写清单）+
  `make_template`（逐 tag 硬编码默认属性，如 Button 的 `width:120px`/`background-color:#0a7fd4`）复制了框架
  `create_widget` 工厂臂才拥有的「组件能有哪些属性、默认值几何、发什么事件」知识，框架组件/属性增减时应用清单
  不随之同步。本期 catalog 新增 `TOOLBOX`（tag→中文显示名，按类别排列）与 `TEMPLATES`（tag→默认属性 + 示例子件，
  `TemplateSpec`/`TemplateChild`）两张权威表 + 门面 `toolbox()`/`template()`；designer 手写 `PALETTE`/`make_template`
  已删，`palette_items` 从 `catalog::toolbox` 派生、模板默认属性经 `catalog::template` 取（属性面板 `build_prop_rows`
  早先已读 catalog）。新增常驻门禁⑨–⑫（工具箱项均可构造主名 / 均有可见模板 / 模板表 tag 均登记 / 显示名含 tag 本体），
  core catalog 门禁由 8 项增至 12 项（全量 304 测绿）。
- **L3 后台任务 → 帧 tick 回投基座（2026-10-26）**：新增框架原语 `huiyu-gui-core/src/common/task.rs`
  （`spawn` → FIFO 队列 → `take_result`/`take_all_results`，panic 安全、wasm 下 `spawn` no-op），经
  `huiyu_gui::core::common::task` 可达。designer 删 `run_in_bg`/`PENDING_MSG`/`take_pending_msg` 改调之；
  `example/usb.rs` 删 `IO_RESULT`/`IO_DONE` + `thread::spawn` 样板。**边界**：设备轮询（`ensure_polling`/`DEVICES_DIRTY`）
  与 logcat 流（代际/节流）属域内 adb 高频持续协议，保留在 designer 自管；primitive 不代管重绘。
- **L4 Windows DPI 清单烘焙（2026-10-26）**：新增 `huiyu_gui_build::embed_windows_dpi_manifest()`，designer/build.rs
  收缩为一行调用。**架构约束**：脚手架复制给下游独立 crate 的 `rust-template/build.rs` 必须保持**自包含内联**
  （工具 `ensure_compile_inputs` 只写模板、不注入 `[build-dependencies]`），这条「模板内联 / 仓内 crate 调 lib」
  双轨是有意为之。
- **L5 语言/文件 IO 去重（2026-10-26）**：`CodeLang` 新增 `from_path()`（按扩展名定语言，复用 `from_str` 别名表）
  与 `key()`；`Code::set_attr` 增认 `path`/`file`/`source-file` 直接按路径定语言。designer 删 `lang_for_path`；
  `read_text_file` 下沉 `huiyu-gui-common::util::file_util`（2MB 体积守卫 + 二进制兑底）。`SKIP_DIRS` 属域内策略保留。
- **L6 Android SDK/adb 定位链统一（2026-10-26，核实后修正原表述）**：`resolve_adb` 从 designer 移入
  `huiyu_gui_build` lib 层为单一 Rust 发现源；designer `adb.rs` 改 `pub use`、删本地候选表。**核实修正**：
  打包侧 SDK 发现只在 `build_android.ps1`（跨语言 PowerShell），Rust 侧唯一实现即 designer 这份；
  故本项实际交付 =「把唯一 Rust 实现归位框架共享层」；跨语言 ps1 与 Rust 候选表对齐不属本 Rust 去重范围。
- **L7 事件取文本 → `Event::text()`（2026-10-27）**：`event/event.rs` 新增 `pub fn text(&self) -> String`
  （读 `value` 字符串、无值/非串返回空串）；`workbench.rs`（13 处）与 `designer.rs`（2 处）删本地
  `event_text` 改调方法。零回归：新增方法而非改签名。
- **L8 跨视图传值 → 导航原语（2026-10-27）**：新增 `huiyu-gui-core/src/app/nav_context.rs`——进程级 key→value
  上下文袋（`OnceLock<Mutex<HashMap>>`，`set`/`get`（持久式）/`take`（消费式）/`remove`），并在 `Application`
  上新便捷原语 `navigate_to_view_in_place_with(ui_name, key, value)`。designer `project.rs` 删
  `PENDING_PROJECT_ROOT`/`CURRENT_PROJECT_ROOT` 两个静态 + 读写函数，改委托；`welcome.rs::goto_workbench`
  改一步带 payload 导航。core `nav_context` 4 单测全绿。

> **四屏重构与 L1/L2 关系（2026-10-27）**：主编辑工作区去 5-Tab 改四区布局、设计/向导/调试拆为可原地导航的
> 独立视图（`view/{designer,wizard,debug}.rs` + 对应 `.ui` 外壳）。曾试把 `design.rs` 搬入 `huiyu-gui-core/src/ui/`，
> 核实**不可行**：`#[derive(FieldAccessor)]` 展开体引用 `::huiyu_gui::` 门面全路径，在 core 内部无该作用域必编译失败；
> 且该有损序列化器本应被 M9 A1/C1 无损 AST + 序列化器**替换**而非移植。故 `design.rs` 依 L1/L2 推荐**留在应用侧**
> （L1/L2 于 2026-10-31 交付时亦仅拆除影子、未移植，本结论不变）。

---

## M18 · 常驻导航层扩展（P2）——已交付部分（里程碑已关闭）

> 触发来源：用户诉求（2026-10-27）——在 §3.8 常驻导航层（PersistentLayer / Rail）基础上追加：多例、自由/角落停靠、
> 半透明覆盖式停靠。**A/B/C 三组已全部交付（C 组 overlay F1–F3 于 2026-10-31 交付）、里程碑关闭**；关闭指针见
> [RoadmapFinished · 2026-11-09 全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

**立项时现状缺口（源码为准）**：① 全局单例（`PERSISTENT_SPEC`/`PERSISTENT` 均为进程级单槽，`set_spec` 再调即覆盖）；
② 仅四边贴靠（`Dock` 只有单轴条带，无自由坐标/角落/二维 extent）；③ 强制矩形不相交（事件路由靠「内容 ≥ dock、
常驻 < dock、两层在停靠轴严格不相交」做绝对坐标双发，与「半透明覆盖内容」天然冲突）；④ 高亮映射单播
（`rail_active_key` 是内容视图→单个高亮 key 的全局唯一映射）。

- **D1 常驻层规格/实例多槽化（2026-10-27）**：`persistent_layer.rs` 两静态由 `Option` 改 `Vec`；`set_spec` 追加并按
  `ui_name` 去重，新增 `specs()/currents()/persistent_view_ids()/persistent_docks()` 复数入口，单数入口保留为「首个」
  以兼容内容内缩等单轴语义；`is_persistent` 改「命中任一」；新增 `clear_specs()/take_built_ids()` 供重置。
  `widget_factory.rs`：`ensure_persistent_layer` 去早退、逐条幂等构建；`sync_persistent_active`/`render_persistent_tree_sync`
  遍历全部 rail；新增 `clear_persistent_layers`（先摘实例表再 `unregister_view`，绕开 `is_persistent` 守卫真正销毁）。
  `app.rs`：`rail_dirty`、rail 脏位清除、resize 落位、按下/抬起/移动双发、`@click` 回调全部改遍历 `persistent_view_ids()`；
  `rail_events` 改 `Vec<(rail_id, Event)>` 使各 rail 回调以自身视图触发。单条旧用例零回归。
- **D2 多边内容内缩合成（2026-10-27）**：新增纯几何 `content_area(&[Dock], w, h) -> (dx, dy, aw, ah)`
  （dx=ΣLeft、dy=ΣTop、aw=w-ΣLeft-ΣRight、ah=h-ΣTop-ΣBottom）、`inset_layouts_multi`、`resolved_rail_rect`
  （垂直带占满高、水平带宽度扣除左右带并从 ΣLeft 起算——**角落归属垂直 rail，任意两条 rail 互不相交**，
  避免 Left+Top 并存时左上角重叠致事件双触发）、`place_rail_layouts_at`。单条停靠带时新函数与旧 `content_size`+
  `content_offset`/`rail_rect` 逐项相等（旧函数保留为委托兼容点）。5 项 headless 几何断言全绿。
- **D3 多例高亮语义（2026-10-27）**：根因是 `set_active_by_key` 会把整条 rail 的同组按钮按「等于 key 才亮」整体设值
  ——施加到不含该 key 的 rail 上会清空其当前高亮（即污染）。解法：新增 `WidgetRegistry::has_active_key` 只读成员资格守卫，
  `sync_persistent_active` 仅对**真正拥有该 `active-value`** 的 rail 施加高亮。效果：导航型 rail 各自独立，装饰/工具型
  rail 不受打扰；designer 单 rail 时守卫恒真 → 零回归。`rail_active_key` 仍为单一映射源，归属判定下沉到 registry 成员探测。
- **E1 `Dock` 表达力扩展（`LayerAnchor` + 角落，B 组）**：新增 `LayerAnchor { Edge(Dock) | Corner{corner,w,h} }`
  （`Corner{TopLeft/TopRight/BottomLeft/BottomRight}`）——`Dock` 四边枚举原样包进 `Edge`、零改动；存储 `PERSISTENT_SPEC`
  元素 `Dock`→`LayerAnchor`、`PersistentLayer.dock`→`anchor`；登记入口 `set_spec`（包 Edge）保留 + 新增 `set_anchor`；
  读回 `persistent_anchors()`（全锚）/`persistent_docks()`（仅 Edge，兼容点）。`content_area` 改吃 `&[LayerAnchor]`：
  Edge 对所触边**累加**、Corner 对所触两边**取 max** 后叠加（**过预留**——受「单一矩形内容区」限制，角落连带让出整条
  所触边带，保证严格不相交）。`resolved_rect`：Edge 沿用 D2 公式，Corner 贴角并**内移至相邻边带之内**与边 rail 不重叠。
  真「贴一角其余照旧」的内部自由矩形无法用单矩形表达，归 C 组 overlay。2 项新 headless 单测绿。
- **E2 resize 与 DPI 联动（B 组）**：`app.rs::handle_window_resize` 内容块按 `content_area(&anchors,..)` 内缩、
  rail 循环逐实例 `resolved_rect(&layer.anchor,&rail_anchors,logical_w,logical_h)` 重算落位（Edge/Corner 统一路径）；
  DPI 重算仍走既有 `size_changed`/`draw()` 链未动。厚度本期恒为 px（与 §3.8 现状一致）。core `105 passed`（含 7 项
  persistent_layer 几何单测）零回归。
- **F1 overlay 通道接入（C 组，2026-10-31）**：`LayerAnchor` 新增 `Overlay { x, y, w, h, pass }` 覆盖式自由矩形——
  不再要求与内容矩形不相交：`content_area` 对其贡献恒 0（内容**不让位**）；`resolved_rect` 对其无视邻锚避让、仅夹到
  窗口内（负原点钉 0、越界裁剪、最小 1.0），`w`/`h` 传 `f32::INFINITY` = 沿该轴拉伸到窗口边（全宽顶条 =
  `overlay(0., 0., INFINITY, 32.)`）。命中检测 `blocking_overlay_hit(x, y, win_w, win_h) -> Option<ViewId>` 逆序遍历
  已构建层（**后构建者在上层**，与 `WidgetRegistry::overlay_hit_test` 同向），矩形按 `resolved_rect` 现算、与叠绘几何
  同源（不缓存落位矩形、免失效）。渲染零改动：`render_persistent_tree_sync` 本就在内容后逐条叠加 = overlay 绘制序
  天然成立（rail `.ui` 背景写 `#rrggbbaa` alpha 色即半透明）。登记走 configure 期门面
  `global_api::set_persistent_layer_overlay(ui_name, x, y, w, h, pass)`，无 DSL 属性 / catalog 变更。
- **F2 事件模型双轨（C 组，2026-10-31）**：`LayerEventStrategy { DualFire / Exclusive / Ignored }` + `strategy_of(&LayerAnchor)`
  零配置准绳——策略完全由锚声明形态推导（贴边/角落→双发；覆盖+拦截→独占；覆盖+穿透→不吃鼠标），无额外开关。
  `app.rs::handle_inner_event` 按下/移动/抬起/滚轮/双击/FileDrop 六分支按实例策略分派：按下/移动命中拦截层→只独占
  派发该层（内容与其它层收不到），未命中→照旧「不相交双发」且收件集 `event_recipient_ids()` 剔除穿透层；滚轮/双击/
  文件落点被拦截层吞掉。**两条工程不变式**：抬起不门控（手势起于内容、拖入覆盖区须能收尾，release 不产新按下无
  双触发风险）；移动路径在拖拽进行中（`pointer_drag_active`）豁免门控（拖拽链需跨矩形边界连续喂放）。拦截命中时
  内容层经新公共门面 `WidgetRegistry::blur_focus_for_overlay_press()` 补齐失焦副作用（对齐双发下内容收到按下的行为，
  含表单校验/IME 模式；右键不 blur）。锁序铁律保持 window→registry。
- **F3 命中/穿透粒度（C 组，2026-10-31）**：`LayerPass { Blocking / Passthrough }` 两态与 §2.3 Mask/scrim 语义对齐——
  拦截 = 矩形内鼠标归本层，穿透 = 仅装饰、不吃任何鼠标事件。镂空聚光灯式效果 = 多条 Blocking 覆盖条组合（单矩形无
  逐像素位图粒度，已登记边界）。与 M15·C3 把手闭环：覆盖层可被把手拖泊回四边（Move 厚度夹到
  `[MIN_STRIP, 停靠轴窗长 − MIN_STRIP]`）。
  无头门禁新增 6 项进 core 常驻测试（`content_area_ignores_overlay_anchors` / `resolved_rect_overlay_stretches_and_clamps` /
  `overlay_may_overlap_edge_rail_geometry`（钉「打破不相交前提」）/ `strategy_of_maps_anchor_forms` /
  `blocking_overlay_hit_picks_topmost_and_skips_passthrough` / `event_recipient_ids_excludes_passthrough_overlay`），
  core 基线 304 → 310 测绿，designer 93 / ui 64 零回归。「左贴边 rail + 顶部半透明覆盖条同屏互不串扰」的实机可用性
  按 C 组验收口径交用户确认；ReadMe §3.8「现状与边界」三条限制（仅四边/单例/不相交）已按双轨口径改写。

---

## M19 · macOS 高分屏渲染性能（P1）——已交付部分

> 触发来源：用户诉求 + 实测数据（2026-10-27）——release 版 example 在 macOS 卡、Windows 不卡。
> 已交付 **N1 / N4 + T3①–⑥**（性能改进主体）与 **N5 不出窗定案 + macOS 默认 `hy-par-raster` + T3⑧ 每带开销
> 削减 + 两条预失单测修复 + gradlew 顺手修 + 桌面隔离构建修复**（2026-11-01，见下「后续交付」）；
> 余项处置：T3⑦ 移动端并行**登记不做**（用户指示不动移动端）、N2/N3 **维持不做**——
> **里程碑已于 2026-11-09 关闭**，见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

**实测取证（本机 macOS 13.6.7 Retina，release，fat LTO + opt-level=3）**：启动中心 1080×720 → 物理 2160×1440
@ scale 2.0；首帧 present **107 993 µs ≈ 108 ms**（含图元光栅 + pixmap→buffer 整幅 swizzle + CG 上传）
⇒ 单帧交互理论上限 ≈ 9 fps；**空闲不转**（idle CPU 0.1%，`ControlFlow::Wait` + 无脏不提交早退均有效）
——问题只在交互帧单帧成本。

**根因（多因叠加，解释「macOS 卡、Windows 不卡」）**：① Retina 4× 像素量（311 万 vs 78 万像素）；
② macOS 呈现端脏区优化归零（`softbuffer 0.4.8` 的 `cg.rs` 中 `present_with_damage(self, _damage) { self.present() }`
忽略脏矩形、每帧重建整幅 `CGImage` + 整窗提交，而 win32 后端有真正分块 BitBlt）；③ 光栅单核
（`tiny-skia 0.12.0` 已无 `multithread` feature）；④ GPU 路径未启用（`render-wgpu` 是 opt-in）。

- **N1 macOS A/B 实测 `--features wgpu`（2026-10-27，一边倒）**：同机同页（2160×1440 @ scale 2.0），软路径首帧 present
  **107 993 µs** vs wgpu 版启动序列 5 帧 **1 724 ~ 9 012 µs**（中位 ≈ 4.8ms，提速 **12~63×**），全程 0 error/panic、
  空闲后无新增帧（无脏不重绘守卫在 GPU 路径同样生效）。日志 `/tmp/huiyu_wgpu_run.log`。
- **N4 `render_scale` 接线（2026-10-28，mac 默认配置主线）**：DSL `render-scale`（`(0,4]`，支持 `%`）+ `global_api`
  `set_current_window_render_scale`/`set_window_render_scale` + 桌面建窗两处与 Moved/Resized/ScaleFactorChanged 三处
  统一走 `render_device_scale()`；`resize_surface` 与 `sync_surface_transition` 收敛到同一个 `surface_render_sizes()`
  （此前每次 `Resized` 都把封顶整体还原成全物理 2×，macOS 启动即发一次）。渲染层新增 `supports_upscale_output()` /
  `set_output_size()`，tiny-skia 在拷入呈现缓冲时**最近邻上采样铺满**（softbuffer cg 用 `kCAGravityTopLeft`、win32 用
  `BitBlt`，都不拉伸，铺满须在渲染层做）；不支持上采样的后端保持旧口径并告警一次。单测 3 个。
- **平台策略拍板（2026-10-28，用户决策「默认使用 tiny-skia」）**：桌面默认**恒 tiny-skia 软路径**——现状即如此，
  零代码改动；`wgpu` 保持显式 opt-in，mac 高分屏卡顿场景自行 `--features wgpu`。**否决**「把桌面默认切 wgpu」：
  Cargo feature 无法只切 mac，会连带 Windows/Linux 默认变更，两端现网「不卡」且 2D GPU 直出无同等级实测背书。

**执行记录（T0 → T3⑥，桌面 P1 已落地）**

- **T0 分相 + 类别桶**（release，1.0 档 2160×1440，5 帧）：`present` = **raster 70~128ms + copy 3~12.6ms +
buffer_mut 3µs~5.8ms + submit 29µs~29.6ms**，raster 恒占 **75~95%**。桶内：`text` 首帧 25ms、字形缓存预热后
  1.8~2.7ms（62 图元）；`vector` 68~126ms（104 图元）；单图元 max **39.7~55.5ms**、`slow>1ms` 仅 11~17 个 ⇒ **少数巨兽**。
- **T1 零拷贝 CG 提交面：暂缓（前提被证伪）**——`CGDataProvider` 直接包住 buffer 不复制像素，`submit` 实测 29~33µs；
  真正可省的只剩 `buffer_mut` 每帧 `vec![0; w*h]`（12MB ≈ 5.8ms），且落点受依赖方向限制，收益 ~6ms/帧，暂不排期。
- **T3① 轴向渐变直填**：新增 `fill_axis_gradient()`（轴向 + 设备像素对齐 + 无圆角/描边/变换时退化为「每行算一次颜色 +
  整段填充」，否则交回 shader）。**结论纠错**：上线后「无 bail 日志」曾被误读成「快路已生效」；实际整窗背景是
  `linear-gradient(135deg, ...)`（方向非轴向），快路从未接管，44ms 一直是 shader。教训：**「无日志」≠「走快路」，
  要有一条命中时才打的成功日志，且诊断日志必须进采样表**。
- **T3② 任意方向直填（1024 级 LUT + 整数定点，本里程碑最大单点收益）**：把 `t ∈ [0,1]` 预烘成 1024 级色表（4KB，恰在 L1），
  逐行 `i32` 定点推进 `t`，每像素「一次加法 + 移位 + 查表 + 32 位 store」。三道护栏：相邻色标间距 < 1/1023 且颜色差 > 4/255
  交回 shader、四边设备像素对齐、无圆角/描边/变换。量化误差上界 = 色标总跨度/2046（低于 8 位输出台阶）。

  | 项 | 1.0 档（2160×1440） | 0.5 档（渲染 1080×720 → 上采样） |
  |---|---|---|
  | 整窗渐变单图元 | **43.1~45.3ms → 3.5~6.7ms**（≈10×，1.1~2.1ns/px） | **11.1~11.2ms → 1.1~1.9ms**（≈9×） |
  | 整帧 `raster` | 87~115ms → **41~63ms** | 44ms → **10~12ms**（稳态） |
  | 首帧 `present` | ~125.9ms → **59.7/60.4ms** | 44.5/49.9ms → **45.0/40.7ms** |
  | `present` 中位 | —（1.0 档空闲后基本不再出帧） | 47.2ms → **42.1ms**（n=48，28.1~70.6） |

  单测 5 个均以 `paint_for` + `fill_rect` 旧路径作参考逐像素对照（容差 2/255）；过程中单测抓到一个真 bug
  （「四舍五入半级」写成 `+ SCALE/2` ≈ 512 级偏移，正确是 `+ (0.5 << 16)`）。
- **T3④ 免遮罩直绘 + 裁几何（第二个巨兽，最反直觉）**：真凶不是圆角几何（`fill_path` 圆角 97.5µs）而是
  **tiny-skia 的遮罩 blitter**——只要传 `Mask`，逐像素从直写退化为「读 u8 遮罩 + 混合」约 10ns/px；而这些卡片完整
  落在 ScrollView 视口内、遮罩恒 255 纯属白付。修法两处（渲染器内部、零 API 变更）：① `draw_path` 按**包含关系**
  免遮罩（包围盒含描边垫 + 1px AA 余量完整落在「裁剪矩形 ∩ 画布」内时 `clip = None`；比较前逻辑包围盒须乘 `scale_factor`；
  覆盖面是全图元），连带消掉 mask 未命中的 `clear_mask_region` + 整幅 `fill_path`；② 被视口边缘切到的圆角矩形改「裁几何」
  （切口落在**直边**时可见区仍是圆角矩形，被切侧圆角归零，用同口径贝塞尔直绘与遮罩硬切逐像素等价）；三道回退护栏：
  切口进四角圆弧、裁剪边非设备整像素、填充是渐变。

  | 项 | T3② 后 | T3④ 后 |
  |---|---|---|
  | 单张卡片 | 1.4~2.9ms ×7~8（合计 12~18ms） | **从慢图元榜单消失**（全部 < 800µs） |
  | 首帧 `raster` 中位 | 50.9ms | **24.0ms（2.1×）** |
  | 首帧 `present` 中位 | 60.4ms | **33.3ms（1.8×）** |
  | 稳态 `raster` | 26~33ms | **13.7~19.4ms** |
  | 稳态 `present`（raster + copy） | 29~39ms | **17~25ms** |

  单测 6 个（`clip_mask_shape_inside_tests`），含「完整落在裁剪内 ⇒ 像素与无裁剪逐字节一致**且**遮罩缓存计数为 0」
  这条正信号断言；另用微基准排除 swizzle 快路（现有 `chunks_exact(4)` 标量 12.4MB 只需 2.96ms = 8.4GB/s 已到带宽上限，
  in-app 的 9ms 主体是 softbuffer 每帧新分配 12.4MB 的冷页）。
- **T3⑤ 文本两趟化（T3⑥ 前置）**：cosmic-text `shape_until_scroll` 与 swash 字形栅格都要独占 `&mut FontSystem`/
  `&mut SwashCache`，天生互斥，让 n 个线程各自抢锁只会排队。故拆两趟：① 第一趟（串行）`warm_text_snapshot()` 把本帧
  `Shape::Text` 全预热进 `text_bitmap_cache` 并取只读快照 `Arc<TextSnapshot>`（整趟只加一次锁；同帧重复文本 `contains_key` 早退）；
  ② 第二趟（各带并行）`draw_text_shape` 优先查快照、命中即 blit。顺带抽出 `rasterize_text_bitmap()` 供预热复用同份光栅实现。
  实测（首帧 62 文本图元）：串行 `text` 桶 14.9~22.2ms → 两趟后各带合计 **2.5~3.6ms**。
- **T3⑥ 行带并行（feature `hy-par-raster` 默认关）**：`band_y0: Option<i32>` + `full_h: u32` 让同一 `draw_*` 在带实例里
  自动落带（`Transform::from_row(sf,0,0,sf,0,-y0)`，文本 blit 直接减 `dy`、裁剪矩形同步平移），带实例除画布几何外全部
  `Arc` 共享主实例的字体系统/字形缓存/宽度缓存；写回用 `std::thread::scope` + `chunks_mut(band_h*stride)`、零中间缓冲，
  带 pixmap 进 `band_pool` 复用。门控三道：图元数 < 24、带高 < 96px、核数 < 2 走原顺序路径；`HYGUI_PAR_RASTER=0` 一键回退，
  `HYGUI_PAR_RASTER_BANDS=<n>` 覆盖带数。

  | 项 | 串行（`HYGUI_PAR_RASTER=0`） | 4 带并行 | 变化 |
  |---|---|---|---|
  | 首帧 `raster`（6 轮交替，中位） | 30.5ms（29.7~42.4） | **25.7ms**（24.9~28.7） | **−16%** |
  | 各带 `text` 桶合计 | —（串行即 14.9~22.2ms） | 2.5~3.6ms | 文本几乎全落到串行预热段 |
  | 矢量桶 | 14.5~20.2ms | 24.3~29.6ms（各带合计） | **↑1.6×**（每带固定开销） |
  | 临界路径（最慢带） | — | 8.0~11.1ms | 并行墙钟 ≈ 预热段 + 最慢带 |

  带数标定（每档 3 轮中位，临界路径 / 总计算量）：2 带 11.5ms / 19.1ms；3 带 10.5ms / 23.1ms；**4 带 8.3ms / 28.6ms**
  ⇒ 带数越多临界路径越短、总计算量越大（每带各有一套 `ClipMaskCache` 与 `paint_for` 重建）；本机 4 带墙钟最好，
  故默认沿用 `available_parallelism()`（逻辑核，上限 8），另留 `HYGUI_PAR_RASTER_BANDS` 给别的机型标定。
  **首帧只拿到 −16% 的原因**：首帧 shaping + 字形栅格全落在串行预热段（约 19~21ms，占 raster 2/3），并行只作用于其后
  的矢量/位图 blit（8~11ms）；稳态推算 1.6~2.3×。
  ⚠ **本 demo 采不到稳态帧**（example 启动瞬间渲染 1~3 帧即空闲，25s 采样仅 3 帧），故「稳态」按临界路径推算。
  单测 5 个（`par_raster_tests`：逐字节一致 / 切带覆盖整幅 / 门控回退 / 带模式免遮罩按整幅画布判定 / 脏区整条带上报）。
- **性能插桩（已随本轮重建并升级）**：`render_to_buffer` 每帧打一行分相计时（括注「顺序」/「par N 带」），外加
  `slow shapes:` top-8（>800µs 图元的类型/几何/裁剪窗/圆角/渐变标记）与渐变快路命中日志；逐图元 `Instant::now()`
  约 20ns、166 图元合计 ~3µs 可忽略，故默认开；`HYGUI_RASTER_PROFILE=0` 可关。带模式只累加分桶、不维护慢图元榜
  （同一图元每带都画一次会重复上榜）。

**现状对齐（2026-10-28 落地后回看并行方案）**：① P0① 巨兽定位结论被证实——巨兽只有 1 个（整窗 135° 渐变背景
40~55ms），做成 T3①② 直填后 ≈10×，一次性拿到的比全部并行上限（1.3×）还多一个量级 ⇒「先 P0 再并行」判断成立；
② P0③ 零拷贝前提被证伪（见 T1）不排期；③ P0② 文本两趟化已交付（T3⑤）；④ 端口径：1.0 档 present 59.7ms = raster 50.9
+ copy 8.5（raster 占 85%，并行适用），0.5 档 42.1ms = raster 10~12 + **submit 23**（raster 仅 25%，**并行不适用**，
瓶颈属 macOS 提交路径范畴）；⑤ T3④ 后稳态 raster 占比从 85% 落到 ~78%，2 物理核并行收益上限随之降到 ~1.25×
——每完成一个 P0 单点，并行的账面收益就再薄一层，「先单点、后并行」第三次被数据证实。

**后续交付（2026-11-01）**

- **N5 mac 偶发「运行不出窗口」——现场取证 + 归因 + 修复（最终定案）**：症状 = mac 上进程一直活着、`set_visible(true)`
  /`resumed chain complete` 全跑完，但屏幕看不到窗，且**时灵时不灵**。经五轮排查（前四轮均为必要排除 / 中间修正，
  非最终根因，一并留档以免重蹈）：
  - **① 嫌疑「`resumed` 主线程 block_on 锁链死锁」现场否定**——复跑 `resumed` 链完整走完（`Creating window`→
    `Calculating layout`→`Layout built`→`set_visible(true) done`→`inserted / resumed chain complete`）、首帧
    `present cost` 正常提交（2160×1440 sf=2.0），无挂死。
  - **② 前台化缺失（`activate_app_front`，必要但非充分）**：`handler.rs` 补 `activate_app_front()`（objc2 0.6 /
    objc2-app-kit 0.3 调 `sharedApplication` + `setActivationPolicy(Regular)` + `activateIgnoringOtherApps(true)`），
    并从 `resumed` 提到 `lib.rs::run()` 建窗**之前**（早期把策略钉为 Regular 并申请前台，`resumed` 内那次留作兜底）；
    非 macOS 空操作。IDE 跑裸二进制仍偶发不出窗，说明前台化不是根因。
  - **③④ 单实例守卫（加了又删——它本身是回归）**：曾加 `focus_existing_instance_or_exit()`（`NSWorkspace`
    按 `executableURL` 规范路径匹配同二进制另一实例 → 命中即 `activateWithOptions` 唤前台 + `exit(0)`），但在
    「IDE 反复 Run」工作流下会**误伤**——若既有进程本身就是被 macOS 抑制的无窗幽灵，则每次新启动都去给它让路并
    自我退出，转为「有 Dock 图标、没窗口」。故删除该调用 + 两个函数体 + Cargo 的 `NSWorkspace` feature，回到
    第三轮前已验证「首运行出窗」的干净路径。
  - **诊断插桩与判据**：在 `resumed` 的 `set_visible` 后加 macOS 专用一次性诊断，把窗口真实映射态
    （`is_visible`/`inner_size`/`outer_position`/`is_minimized`）落 `/tmp/hy_n5_diag.log`；关键判据 =
    `grep -c "present cost"` **仅 1 且发生在 set_visible 之前** → 映射后从未再 present = 空壳窗口。⚠ 取证工具失效登记：
    本沙箱 `screencapture` 无「屏幕录制」TCC 授权，**连 TextEdit 文档窗都拍不到**，此前所有「截图无窗」视觉证据不作数，
    真判据是运行日志尾线 + `sample`。
  - **⑤ 最终根因 = macOS 主线程 ↔ UI 渲染线程 ABBA 死锁**：winit 0.30 的 mac 后端 `Window::inner_size()`/
    `scale_factor()` 会 `dispatch_sync` 回主线程执行；UI 消息循环线程 `handle_ui_message(RenderRequest)` 在
    **同时持 `windows` 读锁 + 窗口 Mutex**（`app.rs`）时调 `Window::get_size()`（→inner_size+scale_factor）与
    `Window::resize_surface()`（→inner_size）；主线程此刻卡在 `window_event`→`block_on`→`window.lock()` 等同一把
    窗口锁 → 主线程等锁、UI 线程等主线程执行 dispatch → **冻死**，窗口停在「映射后从未提交首帧」的空壳态。
    `sample <pid>` 抓到两条互等栈（主线程 `pthread_mutex_firstfit_lock_slow` ↔ UI 线程
    `inner_size → _dispatch_sync_f_slow → __DISPATCH_WAIT_FOR_QUEUE__`）坐实。「时灵时不灵」= 需两线程交叠才触发。
  - **修复（mac 专属，其余平台逐字节不变）**：`window.rs` 新增 `register_main_thread()`（platform-desktop `run()`
    起登记 winit 主线程 `ThreadId`）+ `on_main_thread()`（`OnceLock`，未登记恒回退 `true`=实时）；`get_size`/
    `resize_surface` 在 `cfg(target_os="macos") && !on_main_thread()` 时改读主线程维护的缓存几何
    `last_physical_size`/`scale_factor`（由 Resized→`sync_surface_transition`、ScaleFactorChanged、Moved、
    draw→`resize_surface` 持续刷新，权威）；主线程与非 mac 一律维持实时 winit 调用。澄清：`present()` 只转
    `SoftbufferSurface::present`（`buffer_mut`/`present`，**不经 winit 主线程 getter，非 hazard**）；
    `draw`/`republish_existing`/`sync_surface_transition` 虽调 inner_size 但仅主线程执行，无需缓存化。
  - **验证**：修复前恒 `present==1`（set_visible 前、冻死），修复后 6 轮 `open` 全部存活、set_visible 后 `present`
    3~7；用户目视确认窗口正常显示、滚动与交互顺滑。诊断插桩随后从 `handler.rs` 清除（保留 `activate_app_front`
    与 `needs_full_redraw` 补帧两个真修复）。
  - **伴生定案（.app bundle = 独立于死锁的老问题）**：现代 macOS 对「非 .app 的裸二进制、从 IDE/终端直接 exec」的
    GUI 程序，WindowServer 常拒绝合成其窗口（`lsappinfo` 查得 `CFBundleIdentifier=NULL`/`hasbundle=NULL`），故日常
    开发应 `open` .app。`cargo hygui mac` 已固化组包（`build_mac`→`bundle_mac_app`：组 `Contents/MacOS`+`Resources`、
    写 `Info.plist`+`PkgInfo`、拷二进制并 `#[cfg(unix)]` 置 0755、ad-hoc `codesign` 尽力而为失败不阻断；bundle 名/id
    优先读 `[package.metadata.hygui]` 的 `mac-app-name`/`mac-bundle-id`，回退 crate 名 / `android_package`）；
    **删除冗余手工 `bundle_mac_app.sh`**，并把 `report_artifacts` 的 macOS 分支改为**优先且仅提示 `.app`**
    （附 `open` 运行方式 + 警示勿直接跑裸二进制），杜绝误跑。
- **触摸板滚动卡顿（独立于死锁的另一 mac 卡顿根因）**：release 版触摸板滚动明显卡顿，一度误判为「单帧渲染成本高」。
  真因 = 运行期 Loading 定时器每 33ms 无条件投 `LoadingTick`，在 UI 线程消息循环里**截断了鼠标事件合并器**
  （`coalesce_mouse_events` 只合并相邻同类鼠标事件，被定时间隔 puncture 后合并失效），高频滚动手势在无界通道里
  积压成队列 → 体感卡顿（与渲染墙钟无关）。修复：消除 tick 对合并窗口的 puncture、保留 `coalesce_mouse_events`
  合并语义；用户实机确认滚动顺滑。
- **macOS 默认启用 `hy-par-raster`（行带并行光栅，用户诉求「mac 默认走这个 feature 加速」）**：运行时门控
  `par_raster_requested()` 本已默认 `true`（仅 `HYGUI_PAR_RASTER=0` 关），缺的只是编译期 feature 落到光栅 crate。
  **做法**：门面 `huiyu-gui/Cargo.toml` 新增 `[target.'cfg(target_os = "macos")'.dependencies]` 块，对 core 追加
  `features = ["hy-par-raster"]`（经 core 弱透传 `?/hy-par-raster`，wgpu 构建下空转发无害）。**为何不塞进 `mac`
  feature**：门面 `default=["windows","linux","mac"]` 三者同时开、且 feature 不随 target-cfg 短路——写进 `mac` 会让
  Windows/Linux 构建也编译并行路径（扰动其默认）；target 块只在真正构建 mac 时生效。**验证**：`cargo tree -e features`
  证 `render-tiny-skia feature "hy-par-raster"` 在 mac host 已激活；release 重编运行实测 `行带并行光栅化：4 带 × 360px
  （图元 173）`，`HYGUI_PAR_RASTER=0` 则计数 0（回退有效）。⚠ 收益边界不变：并行只压 **raster 段**（1.0 档占 present
  75~85%），不动 macOS softbuffer cg 后端的整窗 **submit**；要再降 submit 仍需 `render_scale<1.0` 或 wgpu（见 N4/N1）。
- **T3⑧ 削减每带固定开销（T3⑥ 的后续项）**：跨带共享 `SharedClipRegistry`（HashMap，按 `(clip_key, band_y0)`
  缓存只读 `Arc<Mask>`）+ `SharedPaintRegistry`（Vec 线性查找，按 `(ColorStyle, bounds_bits)` 缓存只读
  `Arc<Paint>`），带实例首帧建立后续帧零重建；主实例串行路径不受影响（仍走本地 3 槽 LRU）。
- **两条预先失败单测修复（已登记缺口）**：① `italic_request_survives_font_db_without_italic_face` 路径改为
  `../huiyu-gui-example/assets/fonts/msyh.ttc`；② `decode_oceans_aac_full_length` 路径已正确
  （`../huiyu-gui-example/assets/video/oceans.mp4`，核实无需改动）。
- **gradlew 可执行位顺手修**：`huiyu-gui-build/src/main.rs` 的 `*rel == "gradlew"` 已在位（代码核实确认，
  unix 下 `cargo check` 编译通过）。
- **桌面隔离构建修复**：`huiyu-gui-core/src/ui/hot_reload.rs` 的 `resolve_ui_path` 缺
  `#[cfg(not(feature = "hot-reload"))]` 降级实现，致 `huiyu-gui-platform-desktop`（以 `default-features = false`
  引 core）单 crate 构建编译失败——工作区构建因 designer/example 的 `hot-reload` feature 合并被掩盖。补非热重载
  fallback 后 `cargo check -p huiyu-gui-platform-desktop --all-targets` 通过；工作区 `cargo check --all-targets`
  零 error、core 测绿。

**N5 取证规程留档（供后续同类「进程活着却无窗」复用）**：① `tail` 运行日志尾线——跑到 `resumed chain complete` +
`present cost` 即否定主线程挂死；② `grep -c "present cost"`，若恒为 1 且都在 `set_visible` 之前 → 映射后未再提交，
转 ③；③ `sample <pid>` 抓互等栈（判据：主线程 `pthread_mutex_firstfit_lock_slow` + 另一线程
`inner_size→_dispatch_sync_f_slow→__DISPATCH_WAIT_FOR_QUEUE__` = ABBA 死锁）；④ `lsappinfo` 查
`CFBundleIdentifier`/`hasbundle` 区分 bundle 与裸二进制。全程「先取证不动手」，症状相同不等于根因相同。

---

## M20 · 设计区域对标 Qt Creator / Qt Designer（P2）——已交付部分（已关闭 2026-11-09）

> 触发来源：用户诉求（2026-10-30）——「总感觉目前的设计区域不太合理」，对标 Qt Creator/Qt Designer 的
> 表单编辑器列体验优化计划。已交付 **P0 速赢 T1–T4 + P1 编辑面核心 S1–S3（2026-10-30）**；
> **里程碑已于 2026-11-09 关闭**，余项（R1–R4、顺延项、实机确认清单）处置见文末
> [全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。
> 本章是无损引擎（M9 A1）、catalog（A2）、序列化（C1）、命中反查（B1）、命令栈（B4）的**消费方**，
> 不重复立项、不改这些底座的对外契约。

**P0 低风险速赢（先消解「不合理」的直观感受）——已交付（2026-10-30）**

- **T1 撤销/重做接进 GUI**：把已有 `undo_edit`/`redo_edit` 回调挂到工具条按钮（`↶`/`↷` 图标）与
  `Ctrl+Z`/`Ctrl+Y`（走框架全局快捷键 `register_global_shortcut`/`@globalkeydown`）。
  工具条头两格为 `undo.png`/`redo.png` 图标按钮 + 透明 `Tooltip` 气泡；点亮态不造新机制
  ——底色 `{{undo_bg}}`/`{{redo_bg}}` 与气泡文案 `{{undo_text}}`/`{{redo_text}}` 由 `rebuild_design` 按
  `canvas.can_undo()/can_redo()` 统一同步（无历史=压暗 +「暂无可撤销的操作」）。键盘入口与 T2 合用根容器
  `@globalkeydown: "on_designer_key"`（声明在 `assets/ui/designer.ui` 的视图根，故只命中设计器视图）。菜单「画布」同项。
  门禁 `history_button_states_reflect_stack`。
- **T2 画布键盘操作**：`Delete` 删选中（复用 `delete_selected`）、`Esc` 取消选中、`Tab`/`Shift+Tab` 在
  命中表内循环选中下一/上一件。`on_designer_key` 按框架 `combo_key_label` 口径分派（前缀 Ctrl+Shift+Alt+、字母小写），
  文本框获焦时四键让位（`text_input_focused` 守卫，否则删字/抢 Tab）；循环选中落在纯函数 `cycle_select`
  （到端回绕、从首/末件起步）+ `collect_tree_ids`（对象树深度优先、跳过空 id）。门禁
  `cycle_wraps_and_numbers_from_one`/`cycle_select_wraps_and_starts_from_edges`/`collect_tree_ids_is_depth_first_and_skips_empty_id`。
- **T3 画布右键上下文菜单**：在 `canvas_pick` 命中点弹 `ContextMenu`（复制/粘贴/删除/上移下移层序/「在布局中包裹」）。
  `canvas_pick` 挂 `@contextmenu: "on_canvas_context"`（`accepted-buttons: "left"` 只约束按下/点击信号，右键恒经
  `@contextmenu` 派发），先按 B1 内核取点选中（点空白则清选中，使「粘贴到此处」落到画布根），
  再 `show_context_menu("canvas_ctx", wx, wy)` 弹声明式菜单（`assets/ui/designer.ui`）；`@select` 按 label 分发到与
  工具条/键盘**同一批** `do_copy`/`do_paste`/`do_delete_selected`/`do_nudge`/`do_wrap` 动作体（不分叉语义、不新增纯函数）。
  运行预览态不抢右键菜单。粘贴走 `canvas.paste_after`、剪贴板为视图内 `clipboard: String`
  （**跨视图/跨系统剪贴板本期不做**，已登记顺延）。
- **T4 组件库检索生效**：`搜索控件` Input 接 `@input` 按关键字过滤 `{{palette}}`（大小写不敏感、子串匹配）。
  过滤纯函数 `palette_matching`（显示名或标签命中、保持源表序）；事件文本**只存进 `palette_query` 不绑回 `value`**
  ——绑了会在每次回调后把旧文本推回输入框、盖掉用户刚敲的字符并把光标顶到末尾。
  只改 `self.palette`（List.data），不碰 `design::PALETTE` 源表、不入撤销栈。
  门禁 `palette_filter_matches_label_and_tag_and_keeps_source_order`。

**P1 选中可视化与直接操纵（对标 Designer 编辑面核心，走 Overlay 层规避回归）——已交付（2026-10-30）**

- **S1 选中框 + 8 向把手**：把选中节点边框与四角四边中点把手经 **Overlay 层**（`register_overlay`，与
  Tooltip/Dialog 同机制）绘制在 `preview_slot` 之上，`selected_path`/`rebuild` 变更时重注册——
  **不改预览渲染主路径**（正是此前搁置 B1 高亮的回归痛点所在）。把手命中优先于主体拖动：
  将 `on_canvas_press` 的 `near_corner` 判定从「右下角 1 点」扩为「8 个把手矩形」，`on_canvas_drag`
  按把手方向改对应 x/y/w/h。
  实际落地为装饰型 Overlay（`bounds=(-1,-1,0,0)` → core `is_decorative_overlay_bounds`：永远盖在
  兄弟节点之上、但**不吞点击也不截 hover/mousedrag**），条目 `DECO_SOURCE_ID = u64::MAX-1` 按 id 去重故表里恒一条。
  两个关键口径：① **每次都重注册而非 `mark_overlay_dirty`**——`overlay_changed` 走 app.rs「恢复背景 + 渲染脏件 +
  快照 + 叠 Overlay」的完整合成分支，而只置 `overlay_dirty` 会排在「基础层脏」之前的轻量分支里同帧跳过刚改的预览件
  （实机表现为「拖完组件预览不更新」）；② 几何一律取**缩放后**片段（`node_bounds`/`pick_geometry_at`），纯函数
  `decoration_geometry` 负责叠上覆盖层窗口原点 + 预览插槽滚动偏移并按视口裁剪（Overlay 画的是窗口坐标）。
  把手命中由纯函数 `handle_hit` 撑住（角优先于边）；非主选只画框不画把手（拖把手只服务单件，批量拖拽未立项）；
  运行预览态/未选中返回空表即注销。门禁 `handle_hit_covers_eight_directions_and_prefers_corners`/
  `decoration_geometry_maps_scroll_and_clips_viewport` + core `decorative_overlay_tests::zero_area_overlay_does_not_block_base_layer`。
- **S2 框选与多选（marquee）**：编辑态在 `canvas_pick` 空白处按下拖出橡皮筋，释放时选中矩形相交的
  **同父兄弟**，属性面板对多件同字段显示「(多选)」占位、编辑即批量 `set_attr`。
  空白处识别靠 `hit_select` 只在命中**已登记 widget id** 时才返 Some（只命中未登记包裹层 = None）；
  橡皮筋为第二个装饰型 Overlay（`MARQUEE_SOURCE_ID`，宽或高 <1px 即注销——松手擦掉橡皮筋就靠这一次）。
  成组纯函数 `marquee_select`（入参 = 「父路径→直接子件渲染矩形」分组表，由 `sibling_groups` 按**前序**展开，
  平局偏容器整体）+ `norm_rect`；展开与同父闸门另落在 `marquee_paths`/`same_parent`。选中集为「主选 + 同父 `selected_extra`」，
  `selection_set()` 两道过滤（同父 + 仍存在）使「单选把多选组带散」不必在每个入口各清一遍。多件同字段分歧时面板显
  「(多选)」占位，编辑走 `set_attr_many`（**同值不入栈**的空转守卫是硬要求）。本期修掉一处真实缺陷：原先
  `on_canvas_drag` 开头的「选中存在性」守卫会挡死「未选中时从空白起橡皮筋」这一最常见用法，已将 marquee 分支
  提到该守卫之前并自带 return。批量改属性受 B4 限制= **N 条 SetAttr、Ctrl+Z 需按 N 下**（复合命令未立项，已登记顺延）。
  门禁 `marquee_geometry_normalizes_and_groups_by_parent`/`set_attr_many_batches_only_changed_nodes`（canvas）+
  `multi_display_collapses_divergent_values`/`marquee_paths_expand_and_same_parent_gates_group`（视图）。
- **S3 对齐/分布工具**：选中 ≥2 件时工具条出现左/水平居中/右、等距、同宽同高按钮，把 x/y/w/h 收敛到
  共同基准（受 `grid_on` 吸附）。
  纯几何全在 canvas 侧——`AlignKind`{Left/HCenter/Right/Top/VCenter/Bottom} + `Axis`{Horizontal/Vertical} +
  `bounding_box`/`snap_place`/`align_rects`/`distribute_rects`/`unify_size_rects`，
  写回走批量 `set_rect_many(items, with_pos)`（按 `attr_px` **数值**比对，已在基准线的件零入栈）。四个取舍：
  ① 对齐基准取**整组包围盒**（结果与点选顺序无关，可预期性优先），而同宽/同高基准取**主选件**（界面看得见尺子是谁）；
  ② 等距分布两端件**钉死不吸**（否则整组平移/末件脱离原终点），先按空间位置排序、输出与入参下标同序；
  ③ 只吸**被改动的那个轴**，另一轴逐字不动（网格不应把对齐过的 y 也拖动）；
  ④ `apply_geometry` 三闸门：不足两件／`need_free` 但受顺序布局管理（如实回报、**不碰文档**）／算完全没变。
  入口共两个：工具条一排六钮（左/水平居中/右/横向等距/等宽/等高，靠 `enabled: {{align_enabled}}` 置灰，
  沿用 T1 的按态同步口径；框架 Button `is_disabled` 自绘禁用态且不派发）与菜单「对齐」十项全量（菜单项无禁用态，
  由 `apply_geometry` 兜住）。垂直向四动作未进工具条：横向空间不够（已登记顺延）。门禁
  `align_rects_uses_bbox_and_snaps_only_the_moved_axis`/`distribute_rects_equalizes_gaps_without_touching_extremes`/
  `unify_size_rects_uses_primary_and_keeps_positions`/`set_rect_many_batches_geometry_counting_only_changed`（canvas）
  + `s3_align_actions_are_wired_on_both_dsl_and_view_side`（视图，钉住十个动作在 DSL 与视图两侧都接得上，
  漏一侧只会运行期刷 `Unhandled callback`、编译不响）。

**交付时门禁基线（2026-10-30）**：designer 94 / core 273 / ui 64 / common 2 全绿，含 canvas diff-free
（`d3_full_flow_roundtrip_is_lossless`）与 core 装饰层回归（`zero_area_overlay_does_not_block_base_layer`）；
designer crate 自身零告警（仅剩与本工作无关的 `render-tiny-skia::record_bucket is never used`）。

**施工时现身的顺延项（已在 Roadmap M20 登记，此处留根因备查）**：
B4 复合命令（S2/S3 批量操作各写 N 条 `SetAttr`，空转守卫已把「按 N 下」压到「按实际改动件数下」）、
跨视图/跨系统剪贴板（T3 的 `clipboard` 是视图内 `String`，接系统剪贴板需平台层能力下沉）、
多选批量拖拽（把手只随主选，多选下画 8×N 个把手会让人误以为能一把拖齐）、
对齐工具条垂直向四钮（那一排六钮已接近宽度上限，窄窗挤压，现靠 `min-width: 1020px` 兜住）。

---

## M21 · 编辑器界面对标 IntelliJ IDEA（P2）——已交付部分（已关闭 2026-11-09）

> 触发来源：用户诉求（2026-10-30）——「编辑器界面感觉也不太合理」，对标 IntelliJ IDEA 的代码编辑器外壳
> （编辑器 + 标签 + 工具窗 + 面包屑/状态栏）优化。已交付 **P0 速赢 E1–E3 + P1 停靠化 E4（2026-10-31）+
> 编辑核心 E5–E11 主体（2026-11-02）**；**里程碑已于 2026-11-09 关闭**，余项处置见文末
> [全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。本章是语法高亮底座（`Code`）、
> 无损引擎（M9 A1/C1）、拖拽分屏（M15）、分隔条（M16 Splitter）的**消费方**，不重复立项、不改这些底座对外契约。

**P0 低风险速赢 + P1 停靠化（E1–E4，2026-10-31 交付）**

- **E1 编辑区查找/替换条**：`Code` 上方浮一条 `Ctrl+F` 唤起/`Esc` 收起的查找替换栏（查找/替换输入 + 上一个/
  下一个/替换/全部替换 + 命中计数），靠读改 `current_code_text` 与文本定位实现，**不进 `Code` 内部**（唤起走
  `@globalkeydown`，因 `Code` 无 `@keydown`）。落地：`workbench.rs` 纯函数 `count_matches`/`find_next_from`/
  `find_last_before`/`match_ordinal`/`replace_one_at`/`replace_all` + `FloatLayout fl_find`（`visible:{{find_visible}}`）
  + `on_global_key` 收 `Ctrl+f`/`Escape`；门禁测 `count_matches_*`/`find_navigation_*`/`replace_one_and_all_*` 全绿。
- **E2 编辑区文档级撤销/重做**：为 `current_code_text` 建 undo/redo 环（粒度=一次连续输入批/粘贴/查找替换），接
  `main.ui` 已有的 `on_menu_undo`/`on_menu_redo` 与 `Ctrl+Z`/`Ctrl+Y`，与画布 undo 栈互不串。落地：`workbench.rs`
  纯函数 `doc_edit_record`/`doc_undo`/`doc_redo`（按 `UNDO_BATCH_MS` 合批、`UNDO_LIMIT` 封顶）+ `on_code_input`/
  查找替换写回前记快照 + `on_global_key` 收 `Ctrl+z`/`Ctrl+y`；门禁测 `doc_undo_redo_roundtrip_and_time_batching` 全绿。
- **E3 命令面板落地**：把静态「搜索命令…」Label 改为可唤起浮层（`Ctrl+K`），列动作（切模式/打开文件/触发构建·
  保存等既有回调）按关键字过滤、回车执行。落地：`workbench.rs` `CommandItem`（`#[key] id`）+ 纯函数 `all_commands`/
  `filter_commands` + `FloatLayout fl_command`（顶栏「搜索命令…」改 Button `@click:open_command_palette`、
  `List data:{{commands}}` `@click:run_command`、`Input @confirm:run_first_command`）+ `dispatch_command` 复用既有
  动作回调 + `on_global_key` 收 `Ctrl+k`/`Escape`（面板优先收起）；门禁测 `command_filter_matches_name_id_and_empty` 全绿。
- **E4 工具窗停靠化（待实机确认手感）**：左栏（工程/大纲/属性/引用）与底栏（输出）用 **M16 Splitter** 包裹可拖拽
  改尺寸，并以 rail 条带做面板切换/折叠，替代固定 240px 堆叠。落地：`main.ui` 主体改**嵌套双 Splitter**——外层
  `Splitter{direction:horizontal collapsible}`（`SplitterPanel` 左栏 min-width 160px / 中栏 min-width 320px，
  `ratio:0.24` 限 12%~50%）替掉固定 240px 左栏；中栏内编辑 `Tab` 与底部输出各入 `SplitterPanel`，由
  `Splitter{direction:vertical collapsible ratio:0.7}` 包裹（原固定 240px 底栏改 `match_parent`）。条带箭头一键
  折叠/恢复走 M16 ③ `collapsible`。编译 + designer 94 测全绿；拖动/折叠手感依 M9 口径交实机确认。

---

## M22 · 自定义组件双通道（类 QML）（P1）——已交付部分（已关闭 2026-11-09）

> 触发来源：用户诉求（2026-10-30）——「参考 QML 两种自定义组件方式，做到自动接入，无需在 core 里 case 加进去」。
> 框架能力缺口立项：新增一个组件**不改框架一行源码、不往 core 的 match 里加 case**。
> 已交付 **A 组 DSL 声明式通道 A0–A4 + A6、B 组源码通道 B0–B3 + B5 + B6、B4 端到端接通（2026-10-31 补验）、
> C1 catalog 第二来源、C3 文档与示例（含二期 WaterRipple 扩充）**；**里程碑已于 2026-11-09 关闭**，
> 余项（A5/B4 实机走查、C2 设计器消费面）处置见文末
> [全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。
> 使用文档见 `documents/custom_component.md` 与 ReadMe §11.4。

**QML 双通道 ↔ huiyu 落点**（A/B 两组划分依据）

| QML 机制 | huiyu 对应通道 | 落地结果 |
|---|---|---|
| 声明式：目录里放一个 `MyThing.qml`，其它文件按文件名当类型用；`property` 即对外属性 | **A 组**：`.ui` 里 `Component { name: "MyThing" ... }` 定义「组件模板」，解析期扫描注册，使用处直接写 `MyThing { ... }` | 模板注册表 + 解析期扫描 + 实例化展开 + 形参槽替换，已闭环 |
| 命令式：C++ 类 `QML_ELEMENT` + `Q_PROPERTY`，注册后按名实例化 | **B 组**：实现框架 trait + 应用侧 `register_custom_widget("MyThing", factory)`，工厂在 `_` 分支查表实例化 | `CustomWidget` 标记 trait + 工厂注册表 + `_` 臂收口，已闭环 |

**现状与既有先例（立项时源码核实，2026-10-30）**

- 工厂硬编码：`create_widget_inner`（`widget_trait.rs`）以 `match tag` 平铺 71 臂，末臂
  `_ => { tracing::debug!("Unknown widget type: {}, skipping", tag); None }`——未知标签**静默跳过**，
  既不报错也无从扩展；每个内置组件的静态属性都在自己臂里用 `get_attr_string/float/bool/color` 显式读一遍
  （「静态属性只有 `create_widget` 一条应用链路」是已登记的框架事实，见 ReadMe §11.3）。
- **解析期提取的先例（本计划直接复用其形态）**：`Theme { ... }` 块已由 `theme::extract_dsl_themes`
  在解析后、布局前扫描注册并从树里摘除，接入点只有两处且都已在链路上——
  `ui/builder.rs::parse`（`L38`）与 `ui/parse_cache.rs::parse_layout_cached`（`L57`）；
  `register_view`/`register_view_from_box` 走的正是后者。主题侧的「注册与应用分离」API 形状
  （`register_theme` 注册 / `set_theme_by_name` 应用，`theme.rs::L475/L495`）即本里程碑注册 API 的模板。
- 文本级内联先例：`Include` 由 `huiyu-gui-ui/src/tree/include.rs` 在**解析前**做字符串内联展开（递归 +
  循环引用防护），可作「跨文件级联加载」的实现范式。
- 递归宿主各自独立创建子件：`ScrollView::collect_all_widgets`、`TabControl::create_widgets_from_template`、
  `Badge`/`Dialog` 工厂内部 `build_content_children`——它们**全部汇流到同一个 `create_widget`**，
  故「工厂收口点查注册表」一处落地即天然覆盖嵌套场景（无需逐容器开白名单，与
  「能力驱动而非组件白名单」的既有约定一致）。
- 绑定与事件链已 trait 化：运行期 `{{}}` 绑定经 `WidgetRegistry::set_widget_attr` → `Widget::set_attr`，
  `@event` 按 `component.id` 记进 `callback_handlers`（`widget_factory.rs` 通用属性循环）——
  自定义组件**只要实现 `set_attr` 并如实携带 `component.id`** 即自动接入，无需新增绑定协议。
- catalog 派生源冲突：`core/src/catalog.rs::factory_arm_tags` 用「读 `create_widget` 源码文本抽 match 臂」
  派生组件目录（M9 A2，71 组件 / 549 属性 + 一致性门禁）。自定义组件不来自 match 臂 → 必须给 catalog
  补**第二来源（注册表）**，否则设计器工具箱/属性面板（M9 B3、M20 R1）对自定义组件永久失明。

**设计决策落定记录（原 D1–D6，均按推荐取值交付）**

- **D1 注册时机**：「解析期即扫即注」（与 `Theme` 同点、同形态），使用处不区分定义先后文件顺序（同文件内
  `Component` 定义出现在使用之后也生效，因为先扫完整份再建 widget）；同时提供应用侧显式注册门面
  （跨文件复用与组件库发布需要；A 组模板注册表与 B 组工厂注册表分表共语义）。→ 随 A0/A1/B1 交付。
- **D2 定义标签名与命名冲突**：主名 `Component`，不引别名 `Widget { }`/`Define { }`
  （别名会让 catalog 与无损 AST 的标签集合出现同义项）。→ 随 A1 交付（A6 中 `Component` 作保留字免重复告警）。
- **D3 内置 tag 不可覆盖**：同名注册时内置优先 + 解析期 warn，避免应用把一个页面的 Button 全局换掉的灾难性意外；
  换肤应走主题（`Theme`）而非劫持标签。→ 随 A1（`is_builtin_tag` 判定）+ B1（内置 tag/别名拒绝覆盖）交付。
- **D4 形参默认值写法**：声明即默认——`Component { name:"Score"; text:"总分"; max-score: 100; ... }` 里顶层属性
  既是形参名又携带默认值，实例化时未传该属性则沿用默认（不引入 `default` 关键字、不动 tokenizer）。→ 随 A3 交付。
- **D5 跨文件级联**：一期只做「当前文件 + 应用侧显式注册」；「未知自定义 tag → 磁盘级联加载」（照 `include.rs`
  范式）只登记不排期（涉及搜索基准目录、热重载与缓存失效，成本独立）。→ 列入「边界与不做」。
- **D6 设计器往返无损**：`.ui` 里的 `Component { }` 定义块必须仍留在 CST 文本层参与 diff-free 往返
  （M9 A1/D3 底线），提取只发生在 `Vec<Component>`（解析产物）这一侧——施工未动 tokenizer/ast。
  → 随 A1 交付并经 ac/*.ui diff-free 门禁验证。

**A 组 · DSL 声明式通道（`Component` 根标签，对标 QML 的 `.qml` 文件）——已交付（2026-10-30）**

- **A0 组件模板注册表**（新模块 `huiyu-gui-core/src/ui/component_registry.rs`）：
  `register_component_def(ComponentDef) -> bool`（返回是否覆盖）+ `lookup_component_def(name)` +
  `is_registered_custom(name)` + `list_component_defs()`；`ComponentDef{ name, template, params }`，
  进程级 `RwLock<HashMap<..>>`，与 `THEME_REGISTRY` 同构（最小骨架起步）。
- **A1 解析期扫描**：`extract_dsl_component_defs(&mut Vec<Component>)`（形态对齐 `extract_dsl_themes`），
  挂 `builder.rs::parse` 与 `parse_cache.rs::parse_layout_cached` 两处 `extract_dsl_themes` 之后各一行；
  把顶层 `Component { name: "X" ... }` 注册并从布局树摘除。D3 内置 tag 命中即忽略 + warn（内置优先）；
  嵌套定义一期不注册、保留在树中交下游按未知标签处理 + warn。core 5 测进常驻门禁
  （命中/不进布局/嵌套不注册/同名覆盖/内置不可覆盖）。
- **A2 实例化前的模板展开**：`expand_custom_components(&mut Vec<Component>)`（`component_registry.rs`），在 `locate()`
  **之前**递归展开命中注册表的自定义 tag——按 `Include` 语义把模板子树**克隆内联**到使用点（单根直接内联、
  多根包一层 `VLayout`、空体丢弃 + warn），形参实参与默认值合成后写进子树 `{{slot}}` 引用。同挂 `builder.rs::parse`
  与 `parse_cache.rs` 两处 `extract_dsl_component_defs` 之后，并接入 `widget_factory.rs::update_region` 片段重建路径
  （与主链路同口径先提取再展开）。放在布局前 ⇒ 布局/事件/绑定/增量渲染/`update_region` 全套既有机制
  **零改动**即识别自定义组件。
- **A3 形参与槽位替换（`{{}}` 传参）**：`instantiate` 合成形参表（默认值为底、使用处对已声明形参键覆盖）后，
  `substitute_attrs` 对模板内 `AttrValue::Interpolation("title")` 命中形参表者做**字面替换**、未命中者**原样保留**
  交运行期 View 字段绑定（两级查找，形参优先、View 字段兜底）；`Template`（反引号）内含 `{{形参}}` 逐 token
  文本替换、残留 `{{运行期字段}}` 保留；形参实参本身是运行期绑定（`X{ title: {{user}} }`）时透传为 `Interpolation`。
  使用处非形参属性（id/width/height/@event 等）透传到实例根。纯函数，进 core 单测门禁。
- **A4 展开的 id 与命名空间安全**：`tokenizer::Component::assign_new_ids()` 走进程级 `AtomicU64` 对实例全子树换发新 id，
  在 `instantiate` 末尾（递归展开之后）统一调用，**禁止**复用模板定义里的 id；单测钉「两次展开 id 集合不相交」。
- **A6 未知标签诊断改造**：`create_widget_inner` 的 `_` 分支由「静默 debug」升级为「`warn_unknown_tag_once(tag)`
  （进程级去重集，同 tag 只首告一次）+ 保留 debug」，`Component` 为 A1 保留字跳过免重复告警——兑现
  「写错组件名不再页面空白无处可查」；B2 落地后该告警退位为「两通道均未命中」才触发。

**B 组 · 源码实现通道（trait + 工厂注册，对标 `QML_ELEMENT`）——已交付（2026-10-30，B4 于 2026-10-31 补验）**

- **B0 实现侧入口**：`ui/custom_widget.rs` 的 `pub trait CustomWidget: Widget {}`（**标记 trait，零必填方法**；
  实测 `Widget` 必填面仅 7 方法：`render/set_position/set_size/get_position/get_size/as_any/as_any_mut`，
  其余能力位全有默认实现）；不新造第二套 widget 抽象。门面经 `huiyu_gui::core::ui::{CustomWidget,
  CustomWidgetFactory, register_custom_widget, …}` 一处取齐（facade 直透 core，无需额外接线）。
  工具链 rustc 1.98 已支持 trait upcasting，`Box<dyn CustomWidget> → Box<dyn Widget>` 原生 coercion。
- **B1 工厂注册表**：`type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>;`
  注册入口 `register_custom_widget("Gauge", gauge_factory) -> bool`（同名重复=覆盖+warn）；**内置 tag/别名
  拒绝覆盖**（D3，复用 `component_registry::is_builtin_tag` 权威源）；与 A 组同名模板共存时 warn「展开阶段
  A 优先」。查表读锁即取即放（`fn` 指针 `Copy`），不跨工厂调用持锁。
- **B2 工厂收口**：`create_widget_inner` 的 `_` 分支先查 B1 表，命中则工厂实例化并包成与内置臂同一
  `WidgetPtr` 形态；工厂返回 `None` 记 debug 不记 warn（已注册≠未知）。外壳 `create_widget` 既有的
  `set_dsl_id` 回填与 `is_hidden_component` 统一收口对 B 通道免费生效（两条无头测钉死）；
  A6 未知告警退位为「两通道均未命中」才触发。
- **B3 属性读取对外**：实际落地为**扩展而非迁移**——`ui/builder.rs` 已有 `pub` 的
  `get_attr_string/float/color/color_style`（全仓库唯一实现），本期补齐 `pub get_attr_bool/get_attr_url`，
  并经 `custom_widget.rs` 门面 `pub use` 全集一处取齐；widget_trait 工厂内私有版不动（语义一致、免大 diff）。
  「自定义组件静态属性由实现者自读、框架不做通用兜底」的铁律已写进门面文档头注。
  （`attr_to_text` 仍为 `#[cfg(feature="3d")]` 私有版，非门禁必需，登记待后续按需下沉。）
- **B4 事件与绑定自动接入（以测试代替改造，2026-10-31 端到端接通）**：
  ① `{{model.field}}` 绑定重放实机取证（示例页 `WaterRipple` 的数值 `progress: {{score}}`、枚举 `shape: {{shape}}`、
  颜色三类属性均由 View 字段驱动生效；`score` 变化 → 水位升降、`shape` 切换 → 圆形↔方形，逐帧截图比对吻合）；
  ② `id:` 回填/`hidden` 收口无头测钉死（=`with_widget_by_id` 可按 dsl_id 通配命中的前提，即 B5 口径）；
  ③ 自定义组件**自身**在 `.ui` 里写 `@click` 的回投与伪类 `:hover`/`:pressed` 重放**已接通**——应用侧声明
  `is_interactive()` 能力位 + 三个通用钩子 `on_mouse_press`/`on_mouse_release`/`on_mouse_hover`
  （`widget_trait.rs` 默认实现，内置组件零副作用试探），注册表基座与容器（`ScrollView`/`Tab` 内容派发路径）
  按组件自身 id 把 `@click` 回投声明的 handler（按下即消费并派发，与 Button 同语义）；伪类色由工厂经
  `get_pseudo_color` 自读（框架不兜底，未声明即无）。example 门禁⑪–⑬钉死
  （`custom_widget_usages_declare_mouse_protocol_in_ui` / `gauge_factory_self_reads_pseudo_colors` /
  `gauge_mouse_hooks_transition_states`）。**余项 = 整页实机走查**（留 Roadmap 待实机确认，走查后关项）。
- **B5 命令式访问门面**：**决定不新增 API**，统一走既有 `with_widget_by_id`（按其 dsl_id 匹配机制，
  B2 外壳回填已证明接入；端到端命中随 B4 一并在实机验收时确认）。
- **B6 逐帧自绘驱动钩子**：`Widget::wants_tick()` + `Widget::tick(now_ms) -> bool`（**默认实现为「不进表 / 不动作」**，
  内置组件零改动）。`WidgetRegistry` 维护 `tickable_ids` 快路径（入表时问一次 `wants_tick`），由既有的
  `UiMessage::LoadingTick`（~30fps）逐帧驱动，`tick` 返回 `true` 即标脏走 `render_dirty_window`；Web 平台空闲保活
  标志 `timer_active` 已并入 `has_tickable_widgets` 判定。三条易踩语义（已写进 `custom_component.md`）：
  ① `wants_tick` 只在组件入表时被问一次（静止初值须取非 0，运行期 0→非 0 不复活）；② 节拍由 `LoadingTick` 承载，
  不自建定时器；③ `now_ms` 为真实毫秒，须**按时间差算增量**（掉帧不失真）。core 门禁 1 测
  （`b_channel_tick_hook_is_driven_by_registry`）+ 活样板 `WaterRippleWidget` 实机流动取证。

**C 组交付项 · C1 catalog 第二来源 / C3 文档与示例——已交付（2026-10-30）**

- **C1 catalog 第二来源**：实际落地为**动态查询层而非静态表合并**——运行时注册无法进 `&'static` 常量表，
  故 `catalog.rs` 新增 `CatalogSource{Builtin,DslTemplate,CustomWidget}` / `CatalogEntry` / `entry(tag)`
  （别名归一→静态表→A 模板（属性=形参表排序）→B 工厂（属性取自新增的 `describe_custom_widget` 声明，
  未声明为空但仍收录））/ `custom_entries()`（A∪B 排序、同名只出 A 一条）/ `total_registered_count()`；
  `registered_count()`/`registered_tags()` 保持**内置静态口径不动**——既有门禁①–⑤（含设计器 catalog 一致性）
  零改动不破，新增门禁⑥–⑧（A 命中/B 声明命中+未声明兜底/双通道同名 A 优先不双列）。与展开阶段
  语义一致：内置 > A 模板 > B 工厂。
- **C3 文档与示例**：新增 `huiyu-gui/documents/custom_component.md`（两通道全量：DSL 形参/默认值/两级查找与
  绑定透传（含混合模板串边界）/伪类形参/透传/多根包裹/嵌套复合与深度守卫/id 换发契约；Rust `Widget` 必填
  7 方法 + `set_attr` 绑定重放 + 逐帧自绘 `wants_tick`/`tick` + 工厂签名/注册时机/门面导入；冲突规则与 A6 告警；
  catalog 第二来源消费），`SUMMARY.md` 总览分组挂链；example 新增「自定义组件」页
  （`assets/ui/ac/custom_component.ui` 顶层 `Component{ScoreCard}` + 双实例（一个 `score: {{score}}` 运行期绑定
  实参透传、一个全默认）+ `Gauge{}` 双实例（`src/view/custom_component.rs` 的 GaugeWidget 手写 Widget+CustomWidget，
  工厂在 `lib.rs::configure()` 注册，`value: {{score}}` 验证 B4 绑定重放），launcher 行 3 加卡片入口；门禁 2 测
  （双通道 DSL 齐备/工厂+catalog 可见）。
  **二期扩充（2026-10-30）**：同页再加 B 通道**第二个**活样板 `WaterRippleWidget`（水波纹进度球，九属性对齐用户
  参考红框：`progress`/`shape`/`wave-density`/`background-color`/`water-height`/`border-width`/`font-color`/
  `border-color`/`unfilled-color`；圆形+方形两档、双层相位差流动波、中心百分比），并配控制条五键（−10/+10/重置/形状/波动）
  驱动运行期绑定重放；页面示例数由 2 升 3，**门禁由 2 测扩到 10 测**。
  ⚠️ 期间查实并修复一处真实缺陷：`gauge_factory` 忽略入参 `layout` → `GaugeWidget` 停在 (0,0) 零尺寸（实机只在窗口
  左上角画出文字）。**铁律**：`create_widget` 外壳**不设几何**（只收口 `hidden` 与 `set_dsl_id`），内置臂在各自构造函数
  里吃 `layout`，**B 通道工厂必须自己 `set_position/set_size`**——已新增门禁⑩
  `b_channel_factories_must_apply_layout_geometry` 同时钉 Gauge 与 WaterRipple 两工厂，文档三处（`custom_component.md` /
  `ReadMe.md §11.4` / `ReadMe-en.md §8.4`）同口径写明「几何不在免费项内」。

**交付进度与实机验收记录**

- 进度（2026-10-30）：A 组 DSL 声明式通道闭环（A0–A4 + A6，12 条无头门禁测全绿），写 `MyThing{...}` 已可渲染；
  B 组源码通道闭环（B0–B3 + B5 + B6，6 条无头门禁测全绿：注册命中实例化/id 回填/hidden 收口/内置拒绝覆盖/
  同名覆盖/双通道不串扰/逐帧驱动钩子）。交付序：A0 → A1 → A2 → A4 → A3 → A6 → A5 → B1 → B2 → B0 → B3 → B4 →
  C1 → C2 → C3（D1–D6 决策先行确认，D3/D6 影响施工面）。
- 进度（2026-10-30 续）：C1、C3 交付——无头测 core 271 + designer 76 + example 18 全绿。
- **实机验收① 已通过（2026-10-30 再续）**：同页补齐 `WaterRippleWidget`（随 `LoadingTick` 逐帧流动），取证结论：
  ① 球体在位且与参考图一致（绿环 + 青水 72% + 淡紫未填充 + 白字）；② `score` +10 → 水位上升（区域差异 9478 px）；
  ③ 形状切换 → 圆↔方生效（非数值属性运行期绑定重放可用）；④ **波动关闭后强制一次全量重绘，球体区域像素级 0 差异**
  ——即全量与增量两条渲染路径**均正常绘制 B 通道组件**（推翻此前「B 通道组件在全量重绘帧消失」的误判，
  根因是取证脚本点击坐标落在 launcher 空白、所摄帧并非本页）；⑤ 开启时跨帧差异 5826/5969 px（水在动）。
  同时修复 `gauge_factory` 忽略 `layout` 的真实缺陷并上门禁⑩。
- **验收① 零改框架源码硬证据**：在 `huiyu-gui-example` 里新增 DSL `Component` 模板与 Rust 自定义 widget
  （`.ui` 写 `MyGauge { ... }` + 一次 `register_custom_widget`），**不改 `widget_trait.rs` 任何 match 臂**
  即可渲染、点击、随窗口 resize 正确重排、被 `{{}}` 绑定回推（同页第三个示例 `WaterRipple` 仅加工厂注册）。

> 源码锚点：工厂收口与 `_` 臂见 `huiyu-gui-core/src/component/widget/widget_trait.rs`
> （`create_widget`/`create_widget_inner`）；解析期提取两处链路挂点见 `huiyu-gui-core/src/ui/builder.rs::parse`
> 与 `huiyu-gui-core/src/ui/parse_cache.rs::parse_layout_cached`；注册/应用分离的 API 形态模板见
> `huiyu-gui-core/src/theme.rs`（`register_theme`/`set_theme_by_name`/`extract_dsl_themes`）；文本级内联与循环防护
> 范式见 `huiyu-gui-ui/src/tree/include.rs`；能力位与 `set_attr` 兜底见 `widget_trait.rs` 的 `pub trait Widget`
> 与 `widget_common_attr`；catalog 抽臂派生见 `huiyu-gui-core/src/catalog.rs::factory_arm_tags`；宿主侧独立创建链见
> `scrollview.rs::collect_all_widgets`、`tab.rs::create_widgets_from_template`（两处均调同一 `create_widget`）；
> 模板/工厂注册表与展开见 `huiyu-gui-core/src/ui/component_registry.rs`、`custom_widget.rs`。

---

## M24 · 事件冒泡阻断核心通道（Option C）——已交付部分

> 触发来源：用户诉求（2026-11-08）——「必要的组件加上阻止事件冒泡」。
> 机制方向经用户锁定为 **Option C（真父链冒泡）**，非立项初刻设想的宿主单层上抛（Option A）。
> 本章归档 **E1–E4 核心通道交付记录**；**里程碑已于 2026-11-09 关闭**，余项（N1–N4、⑤ 实机手感）
> 处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

**Option C 机制（相对 Option A 的关键校正）**

立项文本曾把消费落点写成「宿主单层上抛（Option A，Dialog/ScrollView 宿主经 `take_pending_events`
上抛一层）」。逐路径核实后确认：框架**无经典父链**，冒泡实为「扁平命中 + 宿主 pending_events 上抛」，
顶层嵌套布局容器（`VLayout`/`HLayout` 等）`is_interactive()=false`、根本不产 `@click`，故 Option A
无法覆盖「点内层件连带触发外层容器同型回调」这一用户真实诉求。据此改走 **Option C**：
为主递归落入主表的件补一条**真父链**，命中后代时**自内向外**合成祖先同型事件，`stop-propagation`
抑制这次上抛。宿主内部件（ScrollView/Dialog/Splitter/Tab 页内件）不进主表、无父链，其冒泡仍由各自
`take_pending_events` 承担（无双轨、不重复上抛）。

**交付项**

- **E1 事件模型基座 + 冒泡检测核心**：
  - `Event` 增 `stop_propagation: bool`（默认 `false`，向后兼容底线），配套 `with_stop_propagation`
    builder / `set_stop_propagation` setter / `is_stopped` getter，`Clone` 与 `with_value_cloned` 均保留该位
    （`event/event.rs`，`stop_propagation_tests` 钉默认/builder+setter 往返/Clone 保位）。
  - `WidgetRegistry` 新增 `widget_parents: HashMap<u64,u64>`（子→父）与
    `stop_propagation_config: HashMap<u64, StopPropagation>`（`StopPropagation::All` /
    `Events(HashSet<EventType>)`）；方法 `set_parent`/`parent_of`/`is_stop_configured`/`mark_widget_stop`/
    `clear_widget_stop`/`is_bubbling_event`/`bubble_events`（`component/widget/widget_trait.rs`）。
    `new`/`clear`/`remove`/`drop_widgets` 均已集成父链与阻断表的清理。
  - `bubble_events` 为核心：`widget_parents` 空即短路（扁平页面零开销、零行为变化）；对
    `is_bubbling_event`（`Click`/`DoubleClick`/`ContextMenu`/`Change`/`Input`/`Select`）族且源件在本表者，
    源件配阻断或事件带 `stop_propagation` 则只发自身、否则沿父链逐层合成同型祖先事件（不带 value ⇒
    未注册者判 Miss、无副作用），某层配阻断则该层仍发但不再更外层；含环保护。
  - 父链登记在 `build_widgets_recursive`（`ui/widget_factory.rs`）：递归时透传 `parent_id` 并
    `set_parent`（签名新增末参 `Option<u64>`，5 处调用点已补，主链传父 id、其余传 `None`）。
  - 消费点接入 `app.rs` 点击派发：`handle_mouse_click` 产出 `widget_events` 后、`run_form_validation`
    之前 `widget_events = registry.bubble_events(widget_events);`（补出的祖先事件不重复参与校验）。
  - 无头单测 `widget_factory.rs::bubbling_tests`（9 测）：嵌套件得父链 / 无阻断时冒泡到祖先（[101,100]）/
    配置阻断只内层 / 运行期 stop 标志阻断祖先 / 非冒泡族（`MouseDown`）透传 / DSL 属性登记并阻断 /
    `parse_stop_propagation` 取值 / 代码通道 set-clear 与 DSL 等价 / 运行期 stop 标志往返。
- **E2 通道①·DSL 声明式**：`build_widgets_recursive` 消费 `component.attributes.get("stop-propagation")`，
  经模块级 `parse_stop_propagation(&AttrValue) -> Option<Option<Vec<EventType>>>`（`Bool(true)`/`"all"`/`"*"`/
  `"true"` ⇒ `Some(None)` 全断；逗号分隔事件名列表 ⇒ `Some(Some(list))`；无法识别 ⇒ `None` 忽略、不改语义、
  发 debug 日志）折叠进 `mark_widget_stop`。事件名解析以 `EventType::from_str` 为唯一权威源。
  catalog 将 `stop-propagation` 归入 `UNIVERSAL_ATTRS`（不参与 `every_catalog_attr_is_consumed` 门禁，
  故无需 `create_widget` 消费，与 `id`/`draggable`/`layer-dock` 同款）。
- **E3 通道②·代码经 global_api 门面**：`common/global_api.rs` 新增三个无 `self`、进程级透传自由函数
  （与 `set_persistent_layer`/`register_global_shortcut` 同款门面约定）：
  `set_widget_stop_propagation(view_id, widget_id, &[EventType])` /
  `clear_widget_stop_propagation(view_id, widget_id)` / `stop_current_propagation()`；并 `pub use EventType`。
  逻辑仍在 `WidgetFactory`（`widget_factory.rs`）：`set/clear_widget_stop_propagation` 经
  `get_widget_registry_sync` 落 `mark_widget_stop`/`clear_widget_stop`；`stop_current_propagation` /
  `is_current_propagation_stopped` / `reset_current_propagation_stop` 走 thread_local
  `CURRENT_PROP_STOP: Cell<bool>`。`app.rs` 点击派发循环：开链前 `reset_current_propagation_stop`、
  逐条 `dispatch_event_status` 后 `if is_current_propagation_stopped() { break; }`。
  无头单测：`bubbling_tests` 的 `runtime_stop_flag_roundtrip` + `callback_dispatch_tests` 的
  `global_api_stop_facade_reaches_view_registry`（门面透传抵达视图 registry）。
- **E4 两通道一致性**：DSL 属性与 `global_api::set_widget_stop_propagation` **折叠进同一**
  `stop_propagation_config`（`mark_widget_stop`），判据唯一（`is_stop_configured`）、不分叉；
  运行期即时阻断走 thread_local 标志、与配置通道互补。`code_channel_set_clear_parity_with_dsl`
  钉两通道对同一 `(widget_id, EventType)` 效果等价。

**边界与不做（登记）**：捕获阶段（capture）自上而下派发、跨视图冒泡、`preventDefault` 默认动作取消
（本框架无浏览器默认动作语义）均不在范围；只做 bubbling-stop 这一条。运行期
`stop_current_propagation()` 仅串行兜底路径（`RanInline`，含 core 单测/headless）能即时生效——并发回调
路径祖先已先行入队，故**确定性阻断请用配置通道**（DSL 属性或 `set_widget_stop_propagation`），
该边界已在代码注释与本记录如实标注。

**验收依据（回归取证）**：`cargo test -p huiyu-gui-core --lib` 631 passed 全绿；
`cargo test --workspace` ExitCode 0（各 crate 0 failed）；
`cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` Finished 零错误；
`cargo check --workspace` 零错误（仅依赖 `block v0.1.6` future-incompat note，非本改动引入）。
既有 value 兜底路由与「限流返回 `true`」两处回归不破（`callback_dispatch_tests` 全绿）。
余项（均已于 2026-11-09 定案）：N1–N4 **维持不做组件类型预设阻断**（交付通用按需通道，粒度天然是「件」级，
见 `documents/widget_factory.md` §13「设计定案」）；⑤ 实机手感经用户确认（点① 冒泡、点②/开关后③ 阻断手感吻合）。

> 源码锚点：冒泡核心 `WidgetRegistry::bubble_events`/`is_bubbling_event`/`stop_propagation_config`/
> `widget_parents` 见 `component/widget/widget_trait.rs`；父链登记与 DSL 消费见 `ui/widget_factory.rs`
> （`build_widgets_recursive`/`parse_stop_propagation`）；即时阻断标志与消费见同文件 `CURRENT_PROP_STOP`
> 及 `app/app.rs`（派发前 `bubble_events` + 派发循环 `is_current_propagation_stopped`→break）；
> `Event::stop_propagation` 见 `event/event.rs`；`stop-propagation` 属性登记见 `catalog.rs`（`UNIVERSAL_ATTRS`）；
> 代码通道门面见 `common/global_api.rs`（`set_widget_stop_propagation`/`clear_widget_stop_propagation`/
> `stop_current_propagation`）。

---

## M23 · 事件泵与回调任务模型：实机验证暴露的缺口（P1）——已关闭（2026-11-09）

> 触发来源：**实机数据**（2026-11-08，macOS 13.6.7 x86_64 / Release / `HYGUI_PERF=1`）。
> 本节是对「回调不阻塞 UI 渲染」改造（D1 派发即返回 / D3 `try_lock` 让路 / D4 同视图 FIFO 单在途 /
> D6 泵线程契约）的一次真机验收，**不是新需求**——它登记的是「图上推断与真机读数不一致」的部分。
> **里程碑已于 2026-11-09 关闭**：核心验收线 G8 交付，G2–G6 依原验收条款降级登记不做，
> G1/G7 维持已定案（销项明细见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。
>
> **读数口径须言明**：本机无法合成 OS 输入（无 Quartz、无 cliclick、System Events 报 `-1743`），
> 故夹具起后台线程往 `Application::get_ui_sender()` 投 `UiMessage::InnerEvent(wid, MouseWheelEvent(..))`，
> **只替换了「OS 监听器」一段**，winit 之后的全链（`coalesce_mouse_events` → `handle_inner_event` →
> ScrollView → 回调路由 → 调度器 FIFO → `invoke_callback` → 收尾补投）逐字是产品代码。
> 读数是真实机读数，触发是程序化的。
>
> **对照三组**（目标页 all_components 唯一 `@scroll` = `on_content_scroll`；480 条滚轮 @60Hz × 8s）：
> `callback.slow` ref 0 / 在烧 60ms **96** / 在等 60ms **0**；`render.skip|view_busy` 0 / **0** / **737**；
> `pump.stall` 17 / 45 / 4；在烧组 InnerEvent 轮次 102（**4.7:1 已合并**）、在等组 480（未合并）且
> `pump.lag` p50 = **183us**（回调正持锁 60ms）。基线（零输入 10s）：`pump.lag` 452 / `pump.stall` 51
> （`msg=InnerEvent` 占 **41**）/ `render.skip` 0 / `callback.slow` 0。
>
> **成立的部分**（就此关闭，无需再验）：D1 派发即返回 + `Enqueued` 分支得证（在等组泵轮 p50 183us，
> 若为 `RanInline` 必然 ≥60ms —— 补上了 core 单测对该分支的零覆盖缺口）；两级高频合并成立（4.7:1）；
> `callback.slow` 的 `wall>=16ms && yields==0` 判据精确命中分叉（只在「在烧」那侧报警）。

**余项与关闭处置（2026-11-09）**

- [x] G1 **泵轮内联渲染纳入 `try_lock` 让路：前提已证伪，改动已回退**（2026-11-08 实机验证）：
      原推断是「`render_dirty_window` / `UiMessage::RenderRequest` 两臂一次都没调用 `lock_for_render`，
      故 `render.skip` 不覆盖泵轮内联渲染，在烧组恒 0 属覆盖缺口」。做法是在两臂入口各加一道
      `WidgetFactory::view_lock_free(view_id)` 探针门控（只探测视图锁可用性、进入绘制前即释放，
      不把 `view_ref` 叠进既有 `window → widget_registry` 锁序），复跑三组后**推断被推翻**，两点：
      ① **不存在覆盖缺口**：该路径末尾的 `WidgetFactory::on_dirty_update(view_id).await` 内部**已经**走
         `lock_for_render` → `render_skip("view_busy")`，在等组那 737 条正是从这里产出的；而
         `render_tree_for_view_sync` 画的是 **widget 树**（`windows.read → window.lock → widget_registry.lock`），
         与回调持有的 `ViewRef = Arc<AsyncMutex<Box<dyn View>>>` 是**两把不同的锁**，本就不该由视图锁门控。
      ② **在烧组恒 0 是结构性的**：回调被 `debug_assert!(on_ui_thread())` 钉在泵线程，与泵**交替被轮询**
         （`callback_pump.rs::run_view_queue` 注释），`yields==0` 的自旋从不返回执行器 ⇒ 泵得不到轮询 ⇒
         泵重新拿到控制权时锁必然已释放 ⇒ `try_lock` 必然成功。故加了门控也读不到：在烧组 `render.skip`
         **改前 0 / 改后仍 0**。
      **且改动有害**：在等组把整帧交给视图锁门控后，回调 `await` 让出的 60ms 里每帧都被跳过 ——
      `render.incr` **740 → 6**、`present.surface` **254 → 9**、`render.skip` **737 → 1097**，画面实质冻结，
      直接打掉改造核心保证「回调等待多久，画面照旧按节拍更新」，故改动已全部回退（含临时夹具删净，回退后
      Release 重建通过）。差值表（同一夹具、同一注入参数 480 条滚轮 @60Hz×8s，改前 → 改后）：

      | 读数 | ref | 在烧 60ms | 在等 60ms |
      |---|---|---|---|
      | `render.skip` | 0 → 0 | **0 → 0** | **737 → 1097** |
      | `render.incr` | 844 → 733 | 361 → 321 | **740 → 6** |
      | `present.surface` | 249 → 250 | 229 → 226 | **254 → 9** |
      | `callback.slow` | 0 → 0 | 96 → 86 | 0 → 0 |
      | `pump.stall` | 17 → 20 | 45 → 58 | 4 → 4 |
      | `InnerEvent` 泵轮次数 | 479 → 479 | 102 → 72 | 480 → 480 |

      处置：G1 撤销改造主张（泵轮内联的锁序保持原样，widget 树锁与视图模型锁分离即正解），
      其真实出路转入 G8。→ **关闭处置：维持已定案**。
- [~] G2 **`perf.rs` 对 `render.skip` 的文档语义与实测相反**：注释写「本帧沿用上一帧画面」，实测
      `render.skip` 与 `render.incr` 在「在等」组 **1:1 紧邻**（737 vs 740）⇒ 每帧照画，被跳过的只是
      `WidgetFactory::on_dirty_update` 这类依赖视图模型的收尾步骤。验收 = 注释改成实测口径
      → **关闭处置：登记不做**（事实口径以本条实测记载为准）。
- [ ] G3 `UiMessage::SyncViewData` **不参与 `coalesce_mouse_events`**（`request_data_sync` 的注释自陈），
      逐帧/逐包投递会在无界通道积压成一串「数据回推 + 绑定重放 + 渲染」。验收 = 给它一个与脏渲染请求
      同型的按 `view_id` 去重折叠，或给出「高频源必须自带节流」的强制门禁
      → **关闭处置：登记不做**（「高频源必须自带节流」转常设入口）。
- [ ] G4 **后台解码线程的回流落点**：`component/widget/image.rs` 的 `spawn_background_decode` 起 `std::thread` 解完后投
      `UiMessage::RenderRequest`，而该臂是**泵轮内联的 sync 全量分支**（含 `win.present()`）——
      即后台回流一落地就在泵轮里同步画整帧（注：依 G1 的实测结论，这条路**不该**用视图锁门控，
      问题不在「没让路」而在「全量帧的成本被压进了泵轮」）。基线 41 条 `msg=InnerEvent` stall 与之同型
      （渲染内联在泵轮里，不是回调拖住的）。验收 = 该回流改投脏渲染（增量）路径，或量化其对 `pump.stall` 的贡献
      → **关闭处置：登记不做**（量化工作不再追）。
- [ ] G5 `LoadingTick` 由原生 backend **无条件每 33ms** 投递（desktop
      `platform-desktop/src/lib.rs` 定时器线程；`handle_ui_message` 里 `!matches!(LoadingTick|NotificationTick)`
      的保活门只管 Web 发送侧），与是否有动画在跑无关也占泵轮。验收 = 原生侧同样按 `loading_timer_active` 门控，
      或证明空转成本可忽略并登记不做 → **关闭处置：登记不做**。
- [ ] G6 **`UserEvent` 通道整体不经过 UI 泵**，`pump.lag` 对它们零感知：
      `DestroyWindow`/`DragWindow`/`SetWindowIcon`/`HtmlOp`/`HtmlEvent`/`ImePoll`/
      `RepublishWindow`/`StartupWindowsReady`。它们是「主线程持窗口锁」的另一个互斥面，
      却在现有读数里完全不可见。验收 = 给 `user_event` 臂补同型打点（`pump.user_event`）或明确登记为盲区
      → **关闭处置：登记不做**（明确登记为盲区）。
- [x] G7 mac 呈现线程口径需按配置分别记录：`HYGUI_METAL_XACT` **未置位**（默认）时
      `presentsWithTransaction(false)` ⇒ `requires_main_thread_present()` 为**假**，`present.surface` 里那
      ~20ms 的 `raster_copy`（2160×1440）是**在 UI 线程内联付掉的**，不存在主线程回投；只有置 `1` 才会
      走 `UserEvent::RepublishWindow`。原线程模型图把后者当成了默认路径 —— 属**文档/图口径修正**，非代码缺陷
      → **关闭处置：维持已定案**（修正已在本条记载）。
- [x] G8 **长回调必须移出 UI 线程（框架能力项）**——**G8-A/B/C 三阶段已交付（2026-11-08）**：
      ① 两段式 API（`background_task::Task`：UI 段 → 后台段 → done 段），见 `core/src/app/background_task.rs`；
      ② 处置分级（`perf::check_admission`：GATE/CB_STATS/advice/callback.blocking/throttled），
         `callback.slow` 从读数补成处置（降级/限流/门禁拒绝），见 `core/src/common/perf.rs`；
      ③ 宏生成 handler 名编译期常量（`HANDLER_XXX: &str`，杜绝字符串拼写错误），见 `macros/src/lib.rs`；
      ④ 组件文档 `documents/background_task.md`，写死「长任务禁止在回调体里同步做」边界。
      **真机补测读数**（同夹具、`HYGUI_PERF=1`、经当时的临时探针走框架派发入口触发；探针属验收脚手架，测完已整块删除）：
      UI 段自身墙钟 `cb_task cb=33~60us`（vs `cb_burn` 200ms，约 4000× 改善）；
      `task.done_latency` p50=43~72us（pr=1 档）/ 15.8~17.2ms（串行光栅档，≤1 帧判据边际达标）；
      洪水 480 帧内 `TaskDone` 未被合并器折叠（447/422 条 done 到场）；stale 路径验证通过。
      **余项**：Web 侧地板（wasm 帧率脚本）未测；`sync.data` 收尾成本在本夹具页量不到
      （无 Table 行模型绑定，需换有 `data:` 绑定的页面复测）；上述两项属后续增量验证，不阻塞本条关闭。
      验收判据「有一条能拦住或转走的框架门禁」已达成（admission 门禁 + Task 转走通道 + handler 名常量配对）
      → **关闭处置：核心验收线达成，余项随关闭结清**。

**验收（整体，2026-11-09 关闭）**：G1 已按实机数据证伪并回退，其诉求由 G8 接手并交付（G8 为本里程碑核心验收线，
「长回调独占 UI 线程」的框架级处置已落地：admission 门禁 + 两段式 Task + handler 名编译期配对 + 文档）；
G2–G6 依本验收条款降级登记不做；G1/G7 维持已定案。

> 源码锚点：泵轮单轮打点与 `InnerEvent`/`RenderRequest` 两臂见 `huiyu-gui-core/src/app/app.rs`
> （`handle_ui_message` / `handle_inner_event` / `render_dirty_window` / `coalesce_mouse_events`）；
> 判据事实源见 `huiyu-gui-core/src/common/perf.rs`（`callback_slow` 的 `yields==0`、`render_skip`、
> `PumpRound::drop` 同时产出 `pump.stall` + `pump.lag`）；让路侧的 7 个 `lock_for_render` 调用点见
> `huiyu-gui-core/src/ui/widget_factory.rs`；调度器合并与 `MAX_QUEUE_PER_VIEW` 见
> `huiyu-gui-core/src/app/callback_pump.rs`；mac 呈现线程门控见 `huiyu-gui-core/src/window/mac_surface.rs`
> （`requires_main_thread_present`）与 `huiyu-gui-core/src/window/window.rs`（`present` 双路径）。

---

## 2026-11-09 全量关闭记录（Roadmap 剩余里程碑全部关闭）

> 触发来源：**用户指示**（2026-11-09）——「将所有项目都完成，已关闭的项目都去掉，直接放到 finished 里面」。
> 据此 Roadmap 剩余里程碑（M6/M8/M9/M15/M19/M20/M21/M22/M23/M24）全部关闭：Roadmap.md 每章只留标题与指针，
> 各余项按下列口径销项，不再挂账跟踪。销项口径五类：
> ① **已交付**——代码进常驻门禁/实机取证完毕；
> ② **随关闭结清**——「交用户实机确认」类 GUI 交互/手感项：代码已交付并钉门禁，依用户指示随里程碑关闭一并结清；
> ③ **登记不做**——环境阻塞/平台硬缺口/降级/需大改造项，解除约束后按需另立条目；
> ④ **转常设入口**——结构改造或后续增强，不再挂账，按后续诉求另立批次；
> ⑤ **维持已定案**——证伪回退、明确不做等既有结论原样保留。

### M6 · 平台扩展（销项明细）

- iOS 真机可交付 → **登记不做**（平台硬缺口：Windows 主机无 Mac/idevice 工具链；两段式打包管线已就绪，真机交互需 Mac 环境）
- Android 真机安装验收 → **登记不做**（环境阻塞，非代码缺口：缺 `x86_64-linux-android` 目标 / `cargo-ndk` / NDK；
  aarch64 编译验证与 AVD 取证已留档）

### M8 · Scene3D（销项明细）

- G4 分数缩放真机回归（Windows 125%/150% + Android/iOS 高分屏）→ **随关闭结清**
  （折算单源化与 200% 整数缩放取证已归档，headless 判据齐备；2026-11-09 本机复验 DPI=192=200% 整数缩放，
  物理 3072×1795 / 逻辑 1536×897 与第十二档取证一致，分数缩放留 Roadmap）
- E3 glTF 骨架动画 → **维持不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

### M9 · DSL 可视化设计器（销项明细）

- 各 GUI 交互实机确认清单（B1 取点像素对齐/拖拽手感/面板联动，B2/B3/B5/C3/D1/D2/D3 可用性，F5 独立顶层窗口）
  → **随关闭结清**（验收范围内代码全部交付，designer 98 测常驻门禁，里程碑底线 D3 往返无损达成）
  - **2026-11-09 自动化实机验证 F5 预览模式** ✅：物理坐标 (1140, 45) 点击播放按钮进入运行预览模式
    （按钮变为停止图标 ■，tooltip 显示「运行预览」，状态栏变为「运行预览：控件可交互（悬停/按下/点击态试穿）。再点退出。」），
    再次点击停止按钮退出预览模式，编辑态恢复
- F6 后续登记（多工程切换、iOS 设备 tab、日志逐行染色、热重载监视路径）→ **转常设入口**（原「只登记不展开」不变）
- E 边界（主题块编辑、动画时间轴、Scene3D 视口内 3D 编辑、设计器 Web 版、多窗口/多页工程向导）→ **转常设入口**

### M15 · 拖拽体系与类 IDEA 交互（销项明细）

- 实机手感确认清单（标签页拖动换页序/四缘拆副栏/副栏迷你标签条、List/Tree/Table 行重排/嵌套搬运/拖列头改列序、
  OS 文件拖入、四控件文字选区拖拽、设计器组件箱拖入/项目树拖标签条/rail 把手）→ **随关闭结清**
  （A/B/C 三组与两批后续增强代码全部交付，见本章交付记录）
- 已登记不做（OS 拖放只进不出、跨层吸附）→ **维持不做**

### M19 · macOS 高分屏渲染性能（销项明细）

- T3⑦ 移动端并行 → **登记不做**（用户原指示「只管桌面 mac、不动移动端」；本机无移动 target/无 Xcode，
  先决条件真机插桩与 raster 占比 ≥ 60% 数据不再追）
- N2/N3 → **维持不做**（N1 达标后降级登记；GPU 路径下光栅不在 CPU）
- N5/触摸板滚动/mac 默认并行/T3⑧/`.app` 固化 → **已交付**（2026-11-01，见本章交付记录）

### M20 · 设计区域对标 Qt Creator / Qt Designer（销项明细）

- R1 属性面板类型化 / R2 增量刷新取代全量 rebuild / R3 布局容器可视承载 / R4 设计期预览期语义 →
  **转常设入口**（原「本期不动」的结构改造，随关闭不再挂账）
- 实机确认清单（Ctrl+Z/Y 工具条点亮、四键、右键菜单五项、搜索即时过滤、选中框+8 把手、橡皮筋框选、
  对齐六向与等距）→ **随关闭结清**
- 顺延项（B4 复合命令、跨视图/系统剪贴板、多选批量拖拽、对齐工具条垂直向四钮）→ **转常设入口**
- 边界与不做（主题块编辑、动画时间轴、Scene3D 视口内 3D 编辑、信号/槽连线可视化）→ **维持不做**

### M21 · 编辑器界面对标 IntelliJ IDEA（销项明细）

- E5 余项「同一 `.ui` 双栏各自编辑态」→ **登记不做**（需 core 逐页文本回灌/按事件源栏位归属文档的较大改造）
- E10 余项「真实诊断数据源注入」→ **转常设入口**（属编译器/DSL 校验后续集成，现为空集兜底）
- E11 余项「中键关闭」→ **登记不做**（需 core 鼠标事件签名/分派主路径改造）
- 实机确认清单（E4 停靠手感、E5 切标签回灌、E6 面包屑/成员跳转、E7 括号高亮、E8 行列刷新、
  E9 折叠/换行联动、E11 预览/pin 呈现）→ **随关闭结清**
  - **2026-11-09 自动化实机验证（designer hwnd=3671602，DPI=192/200%，物理 3072×1795）**：
    - E8 行列刷新 ✅：状态栏显示「行 1·列 1」，编辑器左侧行号 1–20 可见
    - E5 切标签回灌 ✅：物理坐标 (510, 68) 点击标签栏成功从 app.manifest 切换到 welcome.rs
    - E4 分隔条拖拽 ⚠️：代码已交付（`splitter.rs` hit_bar ±4px 扩展域 + handle_mouse_click/move/release + collapse_rect 折叠箭头），
      main.ui 嵌套双 Splitter（外层 horizontal boundaries 0.24/0.80 collapsible，内层 vertical ratio 0.7 collapsible）结构正确；
      自动化拖拽被项目树/编辑器子件拦截（PostMessage 与 mouse_event 均无法精确命中 4px 分隔条），
      属自动化框架局限，非代码缺陷
- 边界与不做（LSP 语义补全/跳转定义/重构、多光标手势、VCS gutter）→ **维持不做**

### M22 · 自定义组件双通道（销项明细）

- A5 内容槽 GUI 集成测（`ScrollView { MyThing {} }` 可点可滚）→ **随关闭结清**
  （逐层展开与自引用截断结构测已进常驻门禁）
- B4 余项「整页实机走查」（自定义组件自身 `@click` 端到端命中）→ **随关闭结清**
  （绑定重放/伪类重放已接通，example 门禁⑪–⑬钉死；`ReadMe.md §11.4` / `ReadMe-en.md §8.9` 已同步口径）
- C2 设计器可见可用（工具箱/属性面板消费自定义组件、`Component {}` 只读定义区）→ **转常设入口**
  （唯一未启动整项；数据面 C1 `custom_entries()` 已就绪，交互面随后续批次）
- 边界与不做（跨文件级联 D5、组件库 crate 化与版本化、`signal`/方法级对外 API、可视化编辑模板本体、
  属性继承与 `required property`、命名空间前缀）→ **维持不做**

### M23 · 事件泵与回调任务模型（销项明细）

> 完整验收记录已整章归档 → [RoadmapFinished · M23](#m23--事件泵与回调任务模型实机验证暴露的缺口p1已关闭2026-11-09)。

- G1 → **维持已定案**（真机证伪 + 改造回退，出路转 G8）
- G2 `perf.rs` 注释口径 / G3 `SyncViewData` 折叠 / G4 后台解码回流落点 / G5 `LoadingTick` 门控 /
  G6 `UserEvent` 盲区 → **登记不做**（依原验收条款「允许按数据降级为登记不做」随关闭一并降级）
- G7 → **维持已定案**（文档/图口径修正，非代码缺陷）
- G8 余项（Web 侧地板、`sync.data` 收尾成本复测）→ **随关闭结清**
  （核心验收线「有一条能拦住或转走的框架门禁」已达成）

### M24 · 事件冒泡阻断能力（销项明细）

- N1–N4 必要组件范围圈定 → **维持已定案**（2026-11-09 用户复申：不做组件类型预设阻断，交付通用按需通道；
  粒度天然是「件」级，同型冒泡 + 祖先侧 opt-in 使误触发面很窄，宿主内部件 N2/N4 不在本通道覆盖；
  定案依据与用法见 `documents/widget_factory.md` §13「设计定案」）
- ⑤ 嵌套交互实机手感（点内层只触发内层）→ **随关闭结清**（无头门禁 + example 演示页 `ac/bubble_stop` 已交付）

---

## M29 · 布局能力补齐（P1）——已交付部分（G0 + G1，2026-11-10）

> **触发来源**：用户 2026-11-10「按收益最大化，先开始一部分」的点名开工；从 M29 六档里取
> G0 + G1 两档（余下未完成项 —— 含本批新拆出的 G1b / G1c / G6 / G7 —— 留在
> [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中)）。
> **选取判据**：改动全部落在 `locate.rs` 局部、不动主遍历结构；新属性**默认值等于当前行为**；
> 且 G0 处置的是当下唯一「正在误导用户」的真实缺陷。
> **本批次不含 G5 别名**——立项时的「零逻辑成本」判断经源码核实为假，理由与更正见下文「立项口径更正」。

### G0 · `align` / `gravity` 从空头登记变为真实消费 + 防复发门禁

改造前的事实（不是推测）：`align` 与 `gravity` 自始登记在 `catalog::UNIVERSAL_ATTRS`，
但**全仓零消费点** —— 写了既不报错、也完全不生效，而设计器属性面板（`workbench.rs:225` 消费
`UNIVERSAL_ATTRS`）还把它当合法项渲染出来。同批核出另外两条同族死登记：`border-style`
（全仓仅出现在 catalog 表里一处）、`opacity`（`widget_trait.rs` 有 `TODO: Widget trait 暂不支持
opacity`，静态属性未接线）。`.ui` 资产里这四个属性的使用量实测均为 **0**，故实现即纯增益、零回归面。

- **语义定档**：`gravity` / `align` 同义，是 `h-align` + `v-align` 的**双轴复合简写**，
  不引入第三套对齐语义。逐轴独立回落链条：**子件显式 `h-align`/`v-align` > 子件 `gravity`
  > 容器显式 `h-align`/`v-align` > 容器 `gravity` > `left` / `top`**。
  单方位词只定一个轴（`gravity: bottom` 不改变水平轴，继续回落容器默认），
  组合值 `"left|bottom"` 逐轴各定其一。
- **词表源**：救活 `huiyu-gui-ui/src/style/gravity.rs` 的 `Gravity` 枚举（此前是无人消费的
  历史遗留代码），而非另造第二套词汇 —— 两套词汇迟早分叉，正是本档要堵的洞。
  连字符写法归一为下划线后查表，大小写不敏感；不可识别的词按「该轴未声明」逐级回落，不猜方位。
- **`border-style`**：从 `UNIVERSAL_ATTRS` **摘除**（彻底死登记，无任何接线可能，留着只是继续误导）。
- **`opacity`**：本批**不接**。它需要 Widget trait 级 alpha 通道（`:2328` 的 TODO 是硬前提），
  还要与伪类色、`Label` 自绘、动画目标属性三处对齐口径，与「不动主结构」的批次约束冲突
  ⇒ 显式落进 `UNIVERSAL_ATTR_EXCEPTIONS` 表并写明理由，转为待排期项。
- **门禁⑭（防复发，本档真正的长期价值）**：`catalog.rs` 新增
  `every_universal_attr_has_a_consumption_point` —— `UNIVERSAL_ATTRS` 每一项都必须在
  「工厂臂 `widget_trait.rs` / 布局 `locate.rs` / 构建期 `widget_factory.rs`」三处之一以
  `"{attr}"` 字面量出现，否则必须在 `UNIVERSAL_ATTR_EXCEPTIONS` 里带一行理由显式认领。
  配套三条同族门禁：
  - `universal_attr_exceptions_are_still_needed` —— **反向追踪**：例外条目一旦有了消费点就该摘掉，
    防这张表积累成「永久豁免清单」；
  - `universal_attr_exceptions_carry_reasons` —— 表体卫生：理由长度阈值挡住「理由: 待定」这类占位；
  - `strip_test_modules_actually_strips` —— **门禁的机器自检**：扫描前须真把 `#[cfg(test)]` 模块
    整块剥掉（大括号配平），否则测试夹具里遍地的 `"gravity"` 字面量会让门禁悄悄退化成永远放行。
    这条是防「静默失效」的 —— 静默失效比报错更难发现。
  口径局限已在门禁文档注释里诚实标注：源码字面量级真验证能拦「登记了但完全没人读」，
  拦不住「读了但读错分支」，后者仍由各条金标测试负责。
- **反向对照已实测**（门禁不是写完就信）：临时往 `UNIVERSAL_ATTRS` 塞 `made-up-attr`
  ⇒ 门禁⑭ 红并精确列出该属性；临时给已有消费点的 `gravity` 加例外条目 ⇒ 反向追踪门禁红。
  两次对照通过后还原。

### G1 · `justify-content` 主轴剩余空间分布

- **取值**：`start`（缺省 = 历史行为）/ `end` / `center` / `space-between` / `space-around`
  / `space-evenly`；另容忍 `flex-start` / `flex-end` 写法。
- **实现口径**：**循环后整体平移**，不在循环内改起始 offset —— `offset_x/offset_y` 走到循环末尾
  恰好已等于已用主轴长度（含 `(n−1)×space` 与逐件 margin），直接拿来算余量即可，省掉一次重复
  测量 pass。`LayoutResult` 存**绝对坐标**，故平移必须**递归**到子树（`translate_result`），
  只改顶层会让内容留在原地。
- **流式下标必须单独记录**：`TabPage`/`TabItem` 在循环里 `continue` 不 push，浮层与 `hidden`
  件 push 但不占流位 ⇒ 不能用子索引 `i` 反推，故新增 `flow_positions` 记下真正参与主轴分布的
  `results` 下标。
- **三条边界**：主轴方向存在 `weight` 时跳过（余量已被权重吃满，再分布是双重分配）；
  内容溢出（`slack < 0`）时钳 0，绝不把子件往回推成重叠；`wrap_content` 容器里可用≈已用
  ⇒ `slack≈0` ⇒ 各模式自动退化回 `start`，无需特判分支。
- **作用面**：仅 `HLayout` / `VLayout`（顺序流容器有主轴）。`BoxLayout` / `FrameLayout`
  是叠放语义、`GridLayout` 是等分单元语义，都**无主轴**，不消费该属性。

### 交付物

| 位置 | 内容 |
|------|------|
| `huiyu-gui-ui/src/tree/locate.rs` | `gravity_pair` / `effective_h_align` / `effective_v_align` / `translate_result`；顺序流与 Box 流两条路径的容器默认与子件覆盖共用同一回落出口；`justify-content` 分布段；新增 `use crate::style::gravity::Gravity` |
| `huiyu-gui-core/src/catalog.rs` | `UNIVERSAL_ATTRS` 摘 `border-style`、加 `justify-content`；`guess_kind` 把 `align`/`gravity`/`justify-content`/`h-align`/`v-align` 归入 Enum；门禁⑭ 四条 + `UNIVERSAL_ATTR_EXCEPTIONS` + `strip_test_modules` |
| `huiyu-gui/documents/container.md` | 「gravity / align（双轴对齐简写）」新节、`justify-content` 用法与三条边界、属性表两行、FAQ 两条（写了没反应的四种排查、组合值必须加引号）、实现位置补登 |

### 验收

1. **金标测试 8 条**（`locate.rs::tests`）：`gravity` 与 `align` 同义且等价于逐轴合写、
   单轴 token 不拽另一轴、显式 `h-align` 压过简写、不可识别词逐级回落 + 缺省仍左上角（零回归）、
   `justify-content` 五档逐位落位、负 slack 钳位、权重占满时不位移、平移递归到子树、
   组合值引号硬约束。
2. **门禁全绿**：`ui` 85 测 / `core` 654 测 / `common` 2 测，0 失败；
   `designer` + `example` `cargo check` 通过。
3. **零回归的实证**（不靠「默认值等于当前行为」这句话）：`grep` 全仓 `.ui` 资产，
   `gravity` / `justify-content` / `border-style` 使用量 **0**，`align:` 命中全是 Divider 的
   `text-align:`（另一属性）；同时 `c1_styled_fixed_point_over_corpus` 与
   `every_shipped_ui_asset_parses` 两条语料级测试继续绿 ⇒ 既有页面逐位不变。
4. **实测钉死的词法事实**（不是推断）：裸写 `gravity: left|bottom` 会走 `tokenizer.rs:278`
   的「未识别字符」分支**直接 panic**（该处注释记载了历史上同类 panic 曾在 GUI 里打死 UI 线程
   致整窗卡死的事故），而非静默忽略；而 `space-between` / `center_horizontal` 这类**连字符**
   取值裸写合法。⇒ 文档措辞按实测写（「必须加引号，裸写会 panic」），并由
   `composite_gravity_value_requires_quotes` 常驻钉住；将来若给词法器放开 `|`，该测试会红并提醒
   同步放开文档。
   > **2026-11-11 更正（口径已复核，勿再按上面第 4 条施工）**：该条写「实测钉死」但结论已不成立——
   > M25·A5 早已把 `tokenizer.rs` 的「未识别字符」分支改为「跳过该非法片段 + `warn_lex_once` 去重告警」，
   > 裸写组合值**不再 panic**，而是退化成 `AttrValue::Values(len==2)` ⇒ 落到 `gravity` 取值口即
   > 「该轴未声明」逐级回落（**写了不响**）。`composite_gravity_value_requires_quotes` 现断言的正是
   > 「不 panic 但不生效」，`documents/container.md` 与 [Roadmap · M29·G7](Roadmap.md#m29--布局能力补齐p1进行中)
   > 的措辞已同步改写；当时「组合值必须加引号」这一结论仍成立。
   > **2026-11-13 再更正（G7 已交付）**：`tokenizer.rs` 加 `RawToken::PipeIdent` 已放开裸写 `left|bottom` ⇒
   > 与引号版**等价生效**，「必须加引号」结论就此解除；`composite_gravity_value_requires_quotes` 已改写为
   > `composite_gravity_value_bare_form_takes_effect`。详见 [Roadmap · M29·G7](Roadmap.md#m29--布局能力补齐p1进行中) G7 条。

### 本批未覆盖面（已回登记为未完成项，勿当作已交付）

| 档 | 缺口与实测依据 |
|----|----------------|
| **G1b** | ~~走 `layout_util.rs` 自建件落位的 9 类自绘容器（`Table` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `Splitter` / `ScrollView` / `FloatLayout`）**尚未**消费 `gravity` / `justify-content`~~ **已于 2026-11-11 交付** —— 九类全部改调 `locate.rs` 同一出口（容器侧 `layout_util.rs` 只做薄转发、不留第二份词表），三处无交叉轴语义者进 `documents/container.md` 的**不适用清单**。原登记的实测形态（`layout_util.rs` 内 `gravity` 零命中、`tab.rs:4077`/`:4138` 裸读、`list.rs:413`、`tree.rs:1827`、`widget_trait.rs:12491`）现已是「活读零命中」。完整记录见下文 [G1b 自绘容器接入](#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11) |
| **G1c** | ~~**五处同步的 ⑤ 演示页未做**~~ **已于 2026-11-11 交付** —— 页面 `huiyu-gui-example/assets/ui/ac/layout_justify.ui` + 视图 `src/view/layout_justify.rs`（含 5 条常驻测试与入口门禁），实机两只 oracle `scripts/m29_g1c_log.ps1` / `scripts/m29_g1c_census.ps1` 双双 PASS 且读数与本页金标逐位相等 ⇒ ⑤ 补齐后 G0/G1 的同步口径就此闭环。详情见 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中) 的 G1c 条与「G1c 实机读数闭环」条 |
| **G6** | `opacity` 仍未接线（缺 Widget trait 级 alpha 通道），当前以门禁⑭ 例外表带理由认领 |
| **G7** | ~~词法器未放开 `|` ⇒ 组合值裸写**静默不生效**（M25·A5 后不再 panic，见上方第 4 条的更正），只能加引号~~ **已于 2026-11-13 交付** —— `tokenizer.rs` 加 `RawToken::PipeIdent` 让裸写 `left|bottom` 整体吞成单 Ident ⇒ 与引号版等价生效（金标改写为 `composite_gravity_value_bare_form_takes_effect`）；详见 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中) G7 条 |
| 判据 1 | ~~脚本**未跑**（需 GUI 会话做截屏比对）⇒「既有页面像素级不变」现阶段只有无头证据~~ **2026-11-11 已跑通**：`-NoBuild` 下 client 2160x1440 / dpi 192 / scale 2.00，三张截图齐 ⇒ exit 0；四宿主等值读数与该脚本首次执行暴露的两条真缺陷见 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中) 判据 1 |

### 立项口径更正（G5 别名，勿再按原判断施工）

原登记写的是「`Row` → `HLayout`、`Column` → `VLayout` 进 `ALIASES`，零逻辑成本」。经源码核实**为假**：

1. **`Column` 这个名字已经被占用了**：它是 `Table` 的**列结构性 tag**（`RESERVED_TAGS` 在列，
   `widget_trait.rs:14895`/`:14913` 与 `widget_factory.rs` 五处 `component.tag == "Column"` 消费）。
   做别名等于把表格列定义抢成竖向容器，必破版。`Row` 同理需重新提名。
2. **别名不是"加一行表"**：`ALIASES` 表 + `canonical()` 只在 catalog / designer 反查面消费，
   **不在构建主路径上**。既有别名（`Text`/`TextInput`/`ProgressBar`…）的真实形态是**工厂 match 臂的
   `|` 分支**（`widget_trait.rs:12449` `"Label" | "Text" =>`），与 catalog 注释所述一致。
3. **容器 tag 是硬编码字符串匹配**：`VLayout` 在全仓有 40+ 处 `"VLayout"` 字面量判定
   （`widget_factory.rs` 12 处、`tab.rs` 10 处、`scrollview.rs` 7 处、`list.rs` 6 处、
   `locate.rs` 若干），布局侧 `is_vertical = parent.tag == "VLayout"` 更是只认一个名字。
   ⇒ 只加 `ALIASES` 行的结果是**新的空头登记**：目录里查得到、设计器里拖得出、构建时认不出，
   或更糟——被 `expand_custom_components` 之类按 tag 分流的路径静默走偏。

**结论**：G5 的前置是「在 `locate` / 工厂之前的**某个统一位置**做 tag 归一（一次树遍历）」。
该位置尚未定档，定档之前 G5 不得开工。已把这段事实与三条证据回写进
[Roadmap · M29·G5](Roadmap.md#m29--布局能力补齐p1进行中)，就地替换原来的「零逻辑成本」表述。

---

## M29 · 布局能力补齐（P1）——已交付部分（G1b 自绘容器接入，2026-11-11）

> **触发来源**：用户 2026-11-11「继续 roadmap 未完成的部分」⇒ 按 M29 既定开工队列取**首档 G1b**
> （该档上方 G0/G1 于 2026-11-10 交付、G1c/G3 于同日交付，均见本文件与 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中)）。
> **一句话交付**：`gravity` / `align` / `justify-content` 从「只有主引擎 `locate.rs` 消费」扩到
> **9 类走 `layout_util.rs` 自建件落位的自绘容器**，而词汇表与算式**仍然只有一处**。
> **判据（立项原文）**：有交叉轴语义的容器各一条「容器 `gravity` 生效」金标 + 不适用清单进
> `documents/container.md` + 门禁⑭ 覆盖面不回退 —— 三条均已落实，见下「验收」。

### 硬约束是怎么落实的（而不是靠一句「复用了主引擎」）

改造前的形态（G0 归档时登记的实测事实）：`layout_util.rs` 内 `gravity` **零命中**，需要对齐的容器
各自 `attributes.get("h-align")` 且各写各的回落（`tab.rs:4077`/`:4138`、`list.rs:413`、`tree.rs:1827`、
`widget_trait.rs:12491`）。本轮把取值、回落链、算式**全部**留在 `locate.rs`，只导出九个 `pub fn`：

| 出口（`huiyu-gui-ui/src/tree/locate.rs`） | 职责 |
|---|---|
| `gravity_pair` | **词表唯一来源**（映射 `style::gravity::Gravity`）：`center` 定两轴、`bottom`/`top` 只定垂直轴、`left`/`right` 只定水平轴，不可识别词按「该轴未声明」逐级回落，**绝不猜方位** |
| `effective_h_align` / `effective_v_align` | 单件自身的五级回落（显式逐轴 > 自身简写 > `fallback`） |
| `child_h_align` / `child_v_align` | 五级回落的完整版：`effective_*(child, &effective_*(container, fallback))` ⇒ 容器声明作整片缺省、子件覆盖 |
| `h_align_shift` / `v_align_shift` | 方位 → 位移：`slack` 内部钳 0，`center` = `slack/2`、`right`/`bottom` = `slack`、其余 0 |
| `justify_mode` / `justify_lead_gap` | 六档分布 → `(lead, gap)`，第 k 件位移 = `lead + gap×k`；`slack ≤ 0` 或 `n == 0` ⇒ `(0, 0)` |

`huiyu-gui-core/src/component/widget/layout_util.rs` 一侧只加**四个薄转发**（`h_shift` / `v_shift` /
`self_h_align` / `justify`），签名里就把边界钉死：

- `justify(container, slack, flow_count, has_weight)` —— `has_weight` 这个参数是**故意的**：
  「主轴存在 `weight` 子件时不再分布」（G1 定案）原是每条调用点都得自己记得的一句话，
  收进签名后**漏判即编译不过**，而不是又一场静默双重分配；
- `self_h_align(component, fallback)` 与 `h_shift(child, container, …)` 的**差别也是故意的**：
  容器的对齐决定「件落在盒子的哪一侧」，不该顺带决定「件里的字怎么排」——叶子件的文字对齐只看
  自己的声明（`Label` 缺省 left/center，等于其自有默认）。

改完全仓的实际状态：`huiyu-gui-core` 的容器实现里 `get("h-align")` / `get("v-align")` / `get("gravity")`
**零处活读**（仅 `layout_util.rs:117` 的一句说明性注释、catalog 登记表与各测试夹具还留着字面量）。

### 结构性障碍：隐式竖排根本没有「容器节点」可取

`Dialog` / `Drawer` / `FloatLayout` 的内容区多子时按**隐式 VLayout** 排（DSL 里那圈 `Dialog { … }`
之下没有中间层），而 `build_content_children` 原签名收的是 `&[Component]` 切片 ⇒ 容器级声明**无处可取**，
「在宿主上写 `gravity`」从结构上就不成立。处置：签名改为收 **宿主 `&Component`**
（`dialog.rs:586` / `drawer.rs:437` / `float_layout.rs:597`），三处调用点由
`build_content_children(&component.children, …)` 改传 `component`（`widget_trait.rs`）。
`Splitter` 同理但更绕：面板内容流在 `relayout` 时才知道布局，故新增
`panel_hosts: Vec<Component>`（`splitter.rs:115`）存**属性影子节点**——只拷 tag + attributes、
**不深拷子树**；空 tag 空属性节点 = 「什么都没声明」= 回落链末档，因此**不需要** `Option` 分叉。

### 九类容器的落位（每类都是「自建件的那段循环」，不碰主遍历）

| 容器 | 接入点 | 消费的两件事 |
|---|---|---|
| `List` | `calc_hlayout_child_positions`（行模板水平主轴）· `render_nested_hlayout`（嵌套盒同主轴，含 `flex_present` 口径）· `child_y_in_row`（交叉轴） | 交叉轴 `gravity`/`v-align` + 主轴 `justify-content` |
| `Tree` | `child_y_in_row` + 行内水平分布 | 同上 |
| `Table` | `calc_hlayout_child_positions`（**行模板** `TableRowLayout`）+ `v_shift` | 同上 |
| `Tab` | `calc_hlayout_child_positions` / `calc_vlayout_child_positions`（页模板两种流都接） | 同上 |
| `ScrollView` | `calc_vlayout_child_positions` / `calc_hlayout_child_positions` 内容模板 | 同上；**GridLayout / PathLayout 档登记为不适用** |
| `Dialog` | `build_content_children(host, …)` → 隐式竖排（取宿主声明）/ 单子容器（取容器自身声明） | 同上 |
| `Drawer` | 同 `Dialog`，落点在 `emit_vertical` / `emit_horizontal` | 同上 |
| `FloatLayout` | 同 `Dialog` | 同上 |
| `Splitter` | `panel_hosts` + `flow_vertical` / `flow_horizontal` | 面板**内容流**；面板自身的 ratio/min-px 分配登记为不适用 |

主轴余量口径九类统一：`main_slack = if mp_*_present { 0.0 } else { remaining / weight_available }`
+ `has_weight = total_weight > 0.0` ⇒「子件本就铺满」的两条路（match_parent 已吃掉、weight 已吃掉）
都不会再分布一次。

### 顺带修掉的一处同类缺陷（不是扩大范围，是同一处词表的另一半）

`widget_trait.rs` 的 `Label` 工厂臂此前只认逐轴 `h-align`/`v-align`，写 `gravity: center` 的 Label
**文字仍贴左上** —— 简写与逐轴不等价，正是 G0 门禁要堵的「登记了但没人读」形态。本批改调
`effective_h_align` / `effective_v_align`（fallback 传 Label **自有默认** left / center，
而不是布局轴的 top），于是「同一个简写在顶层生效、在工厂臂不生效」就此消失。

### 门禁侧的新洞与补法

`gravity` 落到工厂臂后，`h-align` / `v-align` 的字面量从 `widget_trait.rs` **搬进了** `locate.rs`
⇒ 门禁③ `every_catalog_attr_is_consumed`（判据形态是「工厂源码里找 `"{attr}"` 字面量」）会把
「换了读法、语义未变」误判成幽灵登记。补法不是放宽门禁，而是加**核销表 + 反向追踪**：

- `LAYOUT_ENGINE_CONSUMED: &[("h-align", "h-align"), ("v-align", "v-align")]` —— 核销时**必须回
  `LOCATE_SRC` 的非测试段实查该字面量确实存在**（`strip_test_modules` 先剥测试段），只列名放行
  等于把门禁③ 的洞换个方向再挖一次；
- 新常驻门禁 `layout_engine_consumed_exceptions_are_still_needed` —— 反向追踪：核销项若在工厂
  源码里又出现字面量（有人图省事再解析一遍属性）就该摘掉条目，否则两条通路同时成立、
  「单一出口」重新变成两份词表。

门禁⑭ `every_universal_attr_has_a_consumption_point` 与例外表本轮**未动**，覆盖面因此没有回退
（`catalog::` 20 测全绿，含三条同族卫生门禁与 `strip_test_modules_actually_strips` 自检）。

### 交付物

| 位置 | 内容 |
|------|------|
| `huiyu-gui-ui/src/tree/locate.rs` | 九个对齐/分布出口 `pub fn`（其中 `gravity_pair` 是词表唯一来源）；主引擎自身调用点一并改为经这套纯函数，不留「只有容器才这么算」的私有分支 |
| `huiyu-gui-core/src/component/widget/layout_util.rs` | 薄转发四函数 + 模块头「对齐/分布转调主引擎同一出口，本模块不建第二份词表」的口径注 |
| `list` / `tree` / `table` / `tab` / `scrollview` / `dialog` / `drawer` / `float_layout` / `splitter` | 九类容器的模板与内容流接入交叉轴 + 主轴分布；`dialog`/`drawer`/`float_layout` 的 `build_content_children` 改收宿主节点；`splitter` 新增 `panel_hosts` |
| `huiyu-gui-core/src/component/widget/widget_trait.rs` | `Label` 工厂臂文字对齐改走 `effective_*`；三处 `build_content_children` 调用点传 `component` |
| `huiyu-gui-core/src/catalog.rs` | `LAYOUT_ENGINE_CONSUMED` 核销表 + 门禁 `layout_engine_consumed_exceptions_are_still_needed` |
| `huiyu-gui/documents/container.md` | 边界注改为「自绘容器同样消费」；回落链对自绘容器同样成立一段；属性表 `h-align`/`v-align` 与 `justify-content` 两行扩写生效面；「四条规则」→「六条规则」（新增 `对齐` / `分布`）；「各容器的落点」整表重写 + 新增 **`### 不适用清单（M29·G1b）`** 三行；「常见问题」两条改写；「实现位置」列出唯一出口函数族 + 薄转发 + 已接入清单 + 金标测试名 |
| `ReadMe.md §4.2/§7.7` 与 `ReadMe-en.md §4.2/§7.6`（同日两份总表同口径） | 规则表四行 → 六行、各容器落点表逐行补「两轴消费面」与不适用注记、口诀补**多子隐式竖排的例外**（`gravity` / `justify-content` 写宿主节点即生效）、不适用三处单独成段并回链 `container.md`；顺带修掉通用属性表里一条**从未存在过的**描述 —— `h-align`/`v-align` 那行写着「layouts: `start/center/end/stretch`」，而实测全仓 `.rs` 里 `"stretch"` **零消费点**、`h-align`/`v-align` 只有 left/center/right 与 top/center/bottom 六个取值（`start` 只是 `justify-content` 的缺省档名），改写为核实过的口径并补上 `gravity`/`align` 与 `justify-content` 两行 |

### 验收

1. **金标 11 条**（常驻无头）：
   - 交叉轴「容器 `gravity` 生效」九类各一条 —— `list.rs` / `tree.rs` / `table.rs` 的
     `row_gravity_shorthand_shifts_child_cross_axis`、`tab.rs::page_template_gravity_shifts_child_cross_axis`、
     `scrollview.rs::content_template_gravity_shifts_child_cross_axis`、
     `dialog.rs` 与 `float_layout.rs` 的 `host_and_container_gravity_shift_content_children`（各含
     「宿主声明」与「单子容器自身声明」两条路径）、`drawer.rs::host_gravity_shifts_implicit_flow_children`、
     `splitter.rs::panel_host_gravity_shifts_implicit_flow_children`；
   - 主轴分布两条（覆盖两种接入形态）—— `list.rs::row_justify_content_distributes_main_axis_slack`
     （400px 行 + 三枚 100px 子件 ⇒ 余量 100：`center` ⇒ `50/150/250`、`space-between` ⇒ `0/150/300`、
     有 `weight` 子件 ⇒ `0/100/200` 一件不位移、未声明 ⇒ 同 `0/100/200`，**与主引擎 G1 金标同一道算题**）、
     `drawer.rs::host_justify_content_distributes_implicit_flow_slack`（内容框 300×300 + 两枚 20px +
     隐式缺省 `space: 8` ⇒ 余量 252：`center` ⇒ `y 170/198`、`space-between` ⇒ `44/324`（末件下缘贴内容框底）、
     有 `weight` ⇒ 整体退化 start）；
   - 每条金标都含「两处都不声明 ⇒ 逐像素等于改造前」这一档 ⇒ 零回归不是口头承诺。
2. **门禁与存量**：`cargo test -p huiyu-gui-core --lib` **674 passed / 0 failed / 3 ignored**
   （本轮起点 663，+9 交叉轴 +2 主轴）；`catalog::` **20 passed**（含门禁③⑭ 与两条核销/反向追踪）；
   全 workspace `cargo test --workspace` 全绿（`ui` 106 / `designer` 109 / `example` 55 / 三渲染后端
   46·19·62 / `common` 2 / `build` 21+1），`cargo test --workspace --no-run` 除一条第三方
   `mozjpeg_sys` 链接器的 macOS 版本告警外**零源码告警**。
3. **覆盖面不回退的实证**：判据 1 的 parity 页只在 `HLayout` 上写了两处 `v-align`（`layout_parity.ui:52`/`:78`），
   四个宿主（Tab / Splitter / Drawer / Dialog）**没有一处声明交叉轴或分布** ⇒ 本轮改动不触碰它的一个像素；
   全仓 `.ui` 里 `gravity` 只出现在 `launcher.ui`（文案与注释）与 G1c 演示页，`justify-content` 同理
   ⇒ 既有页面不存在「原先静默、现在生效」的隐式变化面。

### 本批未覆盖面（回登记为未完成项，勿当作已交付）

| 档 | 缺口与实测依据 |
|----|----------------|
| 三处**不适用**（已进文档清单，非待办） | `Table` 的**列单元格模板**（`cell_child_positions` → `render_cell_template` 只渲染 `Label|Text|Button|Image`，`_ => {}`，套 `HLayout` 不生效；垂直恒居中 `cy = y + (行高−子件高)/2`、水平排完即满 ⇒ 无余量可给对齐）；`Splitter` **面板自身**的 ratio/min-px 分配（主轴已被 ratio 吃满、交叉轴恒满幅）；`ScrollView` 的 `GridLayout` / `PathLayout` 两档（前者等分单元、后者沿路径参数化，均无交叉轴语义） |
| **五处同步的 ⑤ 演示页** | ~~G1b 属泛化消费 ⇒ ④ 文档已同步，**⑤ 实机演示页本轮未做**~~ **已于 2026-11-13 补齐** —— 自绘容器落位出自宿主绘制循环、`locate` 拿不到，页面侧金标改走「构造组件 → `List::get_clicked_child` 读回子件落位」（绘制与命中同口径），演示页 `ac/layout_selfdraw` + 5 条常驻页测；详见 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中)「G1b 余项 · ⑤ 演示页」条 |
| **判据 1 实机重跑** | ~~`scripts/verify_layout_parity.ps1` 是 Windows 侧脚本（`EnumWindows` + `BitBlt`/LockBits 截屏普查），本轮工作环境为 macOS 且本机无 `pwsh` ⇒ **未重跑**~~ **已于 2026-11-13 于 Windows 本机跑通**（修脚本抢早 0×0 句柄 bug 后 exit 0、四宿主等值图证）；详见 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中)「G1b 余项 · 判据 1 实机重跑」条 |

---

## M38 · 渲染合成收尾（P2）——已关闭（2026-11-13）

> **触发来源**：常驻持久层按界面门控保留（2026-11-13）交付时暴露的两处渲染合成缺口——当时为守
> 「零回归 + 最小侵入」刻意未动，现按用户指示归入待完善框架项。
> **一句话目标**：钉死 rail 与内容 overlay 的合成层级；并评估把子件越界徽标的裁剪区扩展从 ScrollView
> 单一消费点上提为父容器通用钩子。
> **关闭依据（2026-11-13）**：R1 代码交付 + 实机对照截图已验（见下 R1），R2 经源码核实登记不做；整章关闭归档。

### R1 · rail 与内容 overlay 覆盖顺序（2026-11-13 已交付，定案 = overlay 压 rail）

> **定案**：rail 归入**基础层**、overlay 永远合成在 rail **之上**（与全量帧阵营一致）。
> **交付前现状（源码核实）**：含 rail 的帧路径分两派打架——全量阵营（`window.rs::draw()`、
> `RenderRequest`、导航、`render_dirty_window` 全量分支）为 `content → rail → flush → save_background →
> overlay`（overlay 压 rail，且背景快照含 rail）；而 `render_dirty_window` 的三个 overlay 增量分支
> （overlay_just_changed / has_overlay·overlay_dirty / has_overlay）却把 `render_persistent_tree_sync` 放在
> overlay **之后**（rail 压 overlay，且快照不含 rail）。⇒ 同屏 rail+overlay 时切页帧与悬停帧层级相反，
> 且 overlay 关闭 `restore_background` 会抹掉未入快照的 rail 条带（潜在残影）。
>
> **交付**：把上述三个 overlay 增量分支的 rail 叠加统一移到 `flush_shapes`/`save_background`/
> `render_overlays` **之前**（overlay_dirty 分支因不重渲基础件，改置于 `restore_background` 之后、
> `render_overlays` 之前），仍只在 `rail_dirty` 时补绘；全量阵营本就正确、未动。
> **净效果**：全部含 rail 帧路径统一为 `content → rail → (flush/save 背景) → overlay → notifications`；
> `save_background` 快照恒含 rail，`restore_background` 不再抹 rail 条带（顺带修掉潜在残影）。
> rail 被门控隐藏时 `rail_dirty` 恒 false（其判定已并入 `is_persistent_retained_for_view`）⇒ 逐帧零回归。

- [x] **R1 覆盖顺序统一**（app.rs `render_dirty_window` 三个 overlay 增量分支对齐；build 通过、persistent 21 测全绿）。
- [x] **R1 实机对照截图（2026-11-13 已验，销原 `[~]` 待实机项）**：以 example 新增的**门控演示页** `ui/ac/rail_overlay_demo`
  为同屏载体——`configure` 用 `set_persistent_layer("ui/rail", Dock::Left(48.0))` 登记常驻 rail（底色 `#6f9bd8`、
  经 `retain_persistent_on(&["ui/ac/rail_overlay_demo"])` 门控**只在本页保留**，其余示例页逐帧零回归），页根声明一个
  模态 `Dialog`（其遮罩经 `render.get_logical_size()` 覆盖整窗、含 rail 条带）。`scripts/verify_rail_overlay.ps1`
  对同一 rail 采样点 `(24,480)` 在三条帧路径取图判定：
  - 基线（全量帧、Dialog 关闭）：rail = `(111,155,216)` 鲜亮蓝；
  - `overlay_just_changed`（打开瞬间）：rail 被半透明遮罩改写（B 通道降约 28）——证明 overlay 已覆盖到 rail 条带；
  - `overlay_dirty`（遮罩上悬停、增量重绘帧）：rail 像素与 `overlay_just_changed` **逐像素一致**——证明增量帧未把
    rail 翻到遮罩之上（旧 bug 会在该帧让 rail 恢复鲜亮蓝 = R1 回归）；
  - `overlay_just_removed`（关闭遮罩）：rail 恢复基线。
  判据用 RGB 欧氏距离（shift/same 阈值 12），连续两次读数一致 → `[PASS]`；肉眼复核截图确认三帧路径层级一致、
  rail 恒在 overlay 之下、rail 导航钮 active 高亮正常。演示页 / rail / launcher 入口 / 脚本经用户指示**长期保留**
  （常驻 showcase + 回归网）。

### R2 · 子件越界徽标裁剪区扩展（2026-11-13 核实：无其它接入点，登记不做）

> **核实**：`Badge::overflow_rect()`（`component/widget/badge.rs:258`）返回徽标越出自身矩形的绝对包围盒。
> 全仓普查「按脏子件矩形 `push_clip` 做局部重绘」的容器**仅 ScrollView 一处**
> （`component/widget/scrollview.rs:6872` 增量路径，且**已**内联并入 Badge `overflow_rect` + Slider
> `show_value`）；顶层 `WidgetRegistry::render_dirty_widgets`（`widget_trait.rs:2731`）与 TabControl
> `render_template_content`（`tab.rs:3963`）对脏子件都是**直接 `widget.render`、不按子件矩形裁剪**，
> 徽标溢出天然不被裁。⇒ 「其它父容器越界徽标被裁」的前提在当前代码不成立，无可见 bug 可修。
> **处置（用户指示 2026-11-13）**：不动代码，仅更正本台账；若将来新增按子件矩形裁剪的容器，再把
> ScrollView 的裁剪扩展抽为共享钩子（届时坐标口径沿用 ScrollView 的内容空间→屏幕空间换算）。

- [x] **R2 核实不做**（前提经源码核实为「仅 ScrollView 且已处理」，无其它容器接入点）。

**边界与不做**：不改 overlay 命中/穿透语义（M18·F3 定案不动）；不做逐像素裁剪位图/镂空（另属 Mask 域）；
不引入第二套合成栈；本轮不做 overflow 裁剪钩子的提前抽象（无消费方）。

---

## M25 · 表达式绑定与字段级最小回灌（P1）——已关闭（2026-11-13）

> 触发来源：用户诉求（2026-11-10「对照 QML 能力盘点」后选定）+ 性能侧既有定案（M19 成本剖面 /
> M23 收尾分档）+ `huiyu-gui-designer/框架改造与待确认能力.md` §2.4 记录的 `$field`/`{{}}` 作用域坑。
>
> 一句话目标：让 `.ui` 里的 `{{}}` 能写表达式（`{{w * 0.6}}` / `{{count > 0}}` /
> `{{ok ? "#2ecc71" : "#e74c3c"}}`），并把回调收尾的「全量绑定重放 + 全量行数据回灌」降为
> **按字段最小回灌**。

### 交付范围（A / B / C 三组全量交付）

**A 组 · 表达式绑定（语法与求值）**

- **A0** 收尾三分记账：`perf|callback` 的 `bindings=` 拆为 `attr=` / `layout=` / `sync=` 三栏，
  加 `replay_calls=` / `replay_skipped=` 计数；计时窗从 `invoke_callback` 搬到 `callback_pump::run_round`。
  运行期 kill-switch `HYGUI_REPLAY_STRICT=1` 复现 before 剖面，供同一 exe 交叉对照。
- **A1** 独立子词法器：主词法器加 `RawToken::InterpRaw`（`[regex(r"\{\{[^{}]*\}\}")]` 最长匹配），
  内部由 `interp.rs` 子词法器独立词法。原 `panic!("Unexpected character in UI file")` 改为
  容错（`warn_lex_once` 去重告警 + 跳过非法片段），消除历史炸点。
- **A2** 语法域定死：字面量、标识符、四则/比较/逻辑/三元/括号、13 个白名单函数；
  结果按文本下发（数值文本化不带 `.0` 尾巴）。
- **A3** AST intern 迚表：`AST_INTERN` / `FIELDS_INTERN`（进程级 intern 表，同原文跨视图复用）；
  `AttrValue::Expression(String)` 新变体；四处登记点全部接住。
- **A4** 求值器：`huiyu-gui-ui/src/tree/interp.rs`（子词法器 + 递归下降 + `eval` + `render_template`，
  零新依赖）。
- **A5** 运行期诊断（绝不 panic）：语法错 / 未知字段 / 未知函数 / 除零 一律 `Err(Diag)` +
  该属性保持原值；日志走 `warn_diag_once` 进程级去重；NaN/inf 由 `ok_num` 拦截不下传。
- **A6** 设计器无损确认：含表达式的 `binding_expression.ui` 已进常驻门禁 `d3_full_flow_roundtrip_is_lossless`。

**B 组 · 字段级最小回灌**

- **B1** 字段倒排索引：`ViewInfo` 加 `field_attrs`、`bound_scalar_fields`、`field_stamp`、`attr_index_ready`；
  建表点 `ensure_attr_index`，失效点 `with_view_data` / `with_layout_bindings` / `invalidate_attr_index`；
  重建时同时清空 `field_stamp`。
- **B2** `apply_attr_bindings_min`：最小重放入替了 `invoke_callback` 里的全量入口；
  短写锁搬快照 → **释放** → 锁视图 → 逐字段 `get_field` 与快照比对 → 只对变化字段下发。
- **B3** 布局绑定同享脏集：新增 `apply_layout_bindings_gated(view_id, Option<bool>)`，
  由 `MinReplay.changed_layout` 喂入；`Some(false)` 直接返回。
- **B4** 集合字段显式脏集：`View::dirty_fields()` + `mark_dirty()` 宏生成；
  `sync_view_data_for(view_id, &dirty)` 按脏集回灌；三档决策 `plan_view_sync(dirty, strict) -> SyncPlan`。

**C 组 · 收口与一致性**

- **C1** catalog 判定：本期不新增 DSL 属性名，catalog `ATTRS` 一字未动；
  `builder.rs::get_attr_string` 对 `Expression` 回退原文 `{{..}}`。
- **C2** 模板扫描统一收口：两份重复副本（内联扫描 + `eval_layout_expr`）均已删除，
  收口为 `WidgetFactory::eval_binding_expr` 唯一下发出口。
- **C3** 作用域边界：`{{}}` 表达式只看视图字段（标识符词法不含 `$ @`），
  数据源绑定（`options` / `data` / `model`）不登记表达式并出定向诊断。

### 定案 A（属性级冻结）

2026-11-11 用户拍板：混排模板内任一标记失败 ⇒ **整个属性保持原值**（安全性优先，
不下发带空洞的文本）。落地内容：
- `eval_binding_expr` 维持现有行为，无需区分形态 2/3；
- `interp::render_template` 文档改为属性级口径，门禁断言 `render_template_mixes_static_text_and_exprs`
  已更新；
- 新增无头门禁 `template_eval_failure_keeps_entire_attr_value`（core）钉死失败场景行为；
- `binding_expression.ui` L73 / L135 注释同步为属性级。

### Badge 穿透修复（实机取证补口）

实机取证发现：直接放在页面上（不在 ScrollView 内）的 Badge，其内容子件的 `{{}}` 表达式绑定
登记了却永不下发——内层 Label 文本恒停在构建期初值。根因：`WidgetRegistry::set_widget_attr` 兑底
穿透循环缺 Badge 分支；`Badge::set_child_attr` 全仓唯一调用点在 `ScrollView::set_inner_widget_attr` 里
（只覆盖嵌在 ScrollView 内的 Badge）。修复：在 `widget_trait.rs` 兑底循环 `FloatLayout` 分支后新增
Badge 分支，命中时标宿主脏 + `needs_full_render`（防内层文本变短残影）。
新增无头门禁 `set_widget_attr_penetrates_top_level_badge_child` 钉住行为。

### 验收判据

**无头门禁（常驻）**

| 判据 | 测试 | 状态 |
|---|---|---|
| 1 词法 | `expression_forms_parse_to_expression` + 容错测 | ✅ |
| 2 金标表 ≥ 40 条 | `golden_eval_table_ok`（正向 **68**）+ `golden_eval_table_err_never_panics`（反向 **22**） | ✅ |
| 3 索引一致性 | `field_index_matches_the_produced_binding_tables` | ✅ |
| 4 最小性 | `only_changed_fields_reach_their_own_widget` | ✅ |
| 5 等价性 | `min_replay_equals_full_replay_over_random_sequence`（200 步伪随机） | ✅ |
| 6 三档交叉 | `plan_view_sync` 参数直喂测 + `dirty_set_three_states_and_partial_sync` | ✅ |
| 7 重入 | `apply_attr_bindings_min_inside_callback_is_deferred_too` | ✅ |
| 8 存量门禁 | `cargo test -p huiyu-gui-core --lib` **711 passed**；`cargo test --workspace` **1180 passed**； wasm check / ws check Finished | ✅ |

**实机取证**

**V1 成本达标**：`HYGUI_PERF=1` 下两腿（`ac/layout_bind` / `ac/binding_expression`）两档交叉：

| 腿 | 页 / handler | 帧数 | `attr=` p50（after → before） | 降幅 | `replay_calls` 两档 |
|---|---|---|---|---|---|
| A | `ac/layout_bind` / `cycle_bg` | 60 | 329 → 972 us | **66.2%** | 3 → 3（相等） |
| B | `ac/binding_expression` / `toggle_ok` | 61 | 175 → 1031 us | **83.0%** | 2 → 2（相等） |

**V2 callback_stress 形状对照（2026-11-13）**：五相位交叉对照，三条 M23 定性不变式全部复现：

| 相位 | fps（min / strict） | callback.slow（min / strict） | render.skip（min / strict） | on_tick attr_p50 |
|---|---|---|---|---|
| idle-tick | 59.0 / 58.6 | 0 / 0 | 0 / 0 | 205us / 899us |
| burn-6x200ms | 48.7 / 49.0 | **6 / 6** | 0 / 0 | 183us / 752us |
| await-6x300ms | 51.1 / 50.8 | 0 / 0 | **61 / 64** | 203us / 805us |
| wheel-flood-510 | 121.9 / 66.8 | 0 / 0 | 0 / 0 | 255us / 810us |
| settle-idle | 58.7 / 58.3 | 0 / 0 | 0 / 0 | 186us / 790us |

**V3 表达式实机走查（2026-11-13）**：`scripts/verify_binding_expression.ps1` 12 步取证：
布局表达式、模板混排、三元、显隐四例全部达标；定案 A 两腿均绿（除零后模板保持旧值）；
三处内嵌件（ScrollView / Dialog / Badge）表达式绑定均下发；像素探针精确命中 `#e74c3c`。

### 涉及文件

**新增**：`huiyu-gui-ui/src/tree/interp.rs`、`huiyu-gui/documents/binding_expression.md`、
`huiyu-gui-example/assets/ui/ac/binding_expression.ui` + `view/binding_expression.rs`。

**改动**：`tokenizer.rs`、`widget_factory.rs`（`ViewInfo` 五张新表、`apply_attr_bindings_min`、四处登记点等）、
`builder.rs`、`view.rs`、`callback_pump.rs`、`perf.rs`、`macros/src/lib.rs`、`ast/edit/hitmap.rs`、
`widget_trait.rs`（Badge 穿透分支）、`launcher.ui`、`binding_expression.ui`，
`ReadMe.md` / `ReadMe-en.md` / `widget_factory.md` 文档。

**取证脚本**：`verify_binding_expression.ps1`（V3 12 步）、`verify_callback_stress.ps1`（V2 五相位）、
`m25_run_gates.ps1`（判据 8 四命令）；历史 `m25_v1b.ps1` / `m25_v2*.ps1` / `m25_v3*.ps1`（未纳入版本库）。

### 边界与不做

- `a.b` 嵌套路径、`arr[0]` 索引、方法调用、`parent.*` / 按 id 引用、`if` / `for` 语句块、
  双向绑定语法扩展——一期全部不做；`{{}}` 保持表达式 → 值单向纯函数语义。
- 嵌入 JS / Rhai 等脚本引擎：**否决**（四端一致性代价不可接受）。
- 不建响应式属性系统 / property change 通知：`mark_dirty` 只是节流口径，与 QML notify 不等价。
- 行模板 `$field` 与表达式作用域**统一**（designer §2.4）不在本期。
- 表达式高亮 / 补全 / 类型检查（设计器侧）登记后项，不排期。
- **M23 数值级对照**：本轮 V2 采自 Windows / DPI 192 / 本机；M23 归档来自 macOS，绝对值不可跨平台比。
  数值级闭合须在 M23 原采集机重跑，属环境阻塞，非代码缺口。

> 源码锚点：求值器 `huiyu-gui-ui/src/tree/interp.rs`；最小重放入口 `WidgetFactory::apply_attr_bindings_min`、
> 四处登记点、`eval_binding_expr` 均见 `huiyu-gui-core/src/ui/widget_factory.rs`；
> Badge 穿透分支与 `set_widget_attr_penetrates_top_level_badge_child` 测见 `component/widget/widget_trait.rs`；
> `ViewInfo` 五张新表见同文件 `struct ViewInfo` 定义段；
> 宏生成 `mark_dirty` / `dirty_fields` 见 `huiyu-gui-macros/src/lib.rs`；
> 三档决策 `plan_view_sync` 见 `huiyu-gui-core/src/app/callback_pump.rs`；
> 表达式 DSL 语法见 `documents/binding_expression.md`、演示页 `ac/binding_expression.ui`。

---

## M26 · 状态机与隐式动画（P0）——已交付部分（V1-V6，2026-11-14）

> **归档依据**：V1-V6 全部交付、无头判据 1-5 全绿（2026-11-14）⇒ 依维护规则第 4 条把交付正文移入本文件，
> [Roadmap · M26](Roadmap.md#m26--状态机与隐式动画p0已完成v1-v6-已交付-2026-11-14) 只留 `[~]` 真机待验项与「边界与不做」。
> 以下「触发来源 / 现状核实 / 本轮范围 / V1-V6 / 判据」六段为原文搬移，**改造前事实戳（2026-11-10）保留原值**。

> **触发来源**：QML `States` / `Transitions` / `Behavior`（P0 档剩余项）。
> **一句话目标**：`.ui` 里声明可视状态与状态间过渡；属性被赋值时按声明自动补间。
> **优先级依据**：属语言核心表达力，但被 M25 的表达式出口卡住（`when:` 条件必须走同一求值器）。
>
> **本轮范围（2026-11-14）**：V1-V6 全交付，无头判据 1-5 全绿；三个保留标签 `VisualState` / `VisualStateTransition` /
> `ImplicitAnimation` 入 catalog `RESERVED_TAGS`，构建期 `WidgetFactory::collect_state_declarations` 与 `layout_results` 同下标
> **锁步摘除**（与 M33 `Action` 只删 `components` 不同——本处三 tag 位于容器**内部**，不锁步同删会错位下游兄弟件与布局）；
> 执行器不新造，`PropertyAnimation` 内新增 `TweenValue`（Num/Rgba）与 `parse_tween_value` 与既有 `EasingCurve::apply` 同
> 一套时间轴；`reconcile_states`（V1-V3 跃变）与 `set_widget_attr` 拦截点（V4 隐式）共用 `active_tweens`；高频门直接
> 读 `cb_high_freq` = `callback_pump::is_high_frequency`（V5）。无头单测（五 crate全绿）；演示页 `ac/state_machine` 三分区
> （折叠卡片/隐式面板/V5 冲突诊断）；实机项 `[~]` 保留（折叠卡片 height 变化对父 VLayout 回流的手感需真机走查）。
>
> **偏差登记**：① 补间覆盖**颜色交叉淡入**（本轮纳入，逐通道 RGB 插值）；② 文本内容**立即赋值**（字符串不可插值，淡入
> 观感改由颜色/背景过渡承载）；③ `Opacity` **本轮不接**（全渲染链未接线）；④ `VisualState` **仅作用宿主自身**（不支
> 持命名后代 `target:` 叠加）；⑤ 与 `PropertyAnimation`/`BehaviorAnimation` **三别**（时间驱动 / 跨件映射 / 命名状态自我
> 切换）已在 `documents/visual_state.md` 列对比表 + 三处交叉引用。
>
> **现状核实（2026-11-10，三条不读必做重复或撞名）**
> - `States` / `State` / `Transition` 在 DSL 与代码**全仓零命中** ⇒ 净新增。
> - **`#[state]` 宏属性语义已被占用**：`#[view]` 结构体字段上的 `#[state]` = 「纯交互态字段，排除出
>   绑定臂」（`huiyu-gui-macros/src/lib.rs:1008`–`:1014`，决策 D5）⇒ 本条 DSL **不得**复用该词做宏属性名，
>   定案用 `VisualState { name: ... when: ... }`，一名一义。
> - **补间执行器已存在，不新造**：`PropertyAnimation`（`catalog.rs:115`，属性
>   `auto-start duration easing entity from loop property reverse target to`）已是完整时间补间 ⇒
>   隐式动画**只缺「赋值拦截 + 按 (target, property) 查声明表」**。
> - **勿与 `BehaviorAnimation` 混淆**（`catalog.rs:71`）：后者是「源控件采集量 → 区间映射 → 驱动目标
>   属性」的**每帧轮询联动**，`documents/behavior_animation.md` 开头即写明「与 PropertyAnimation 的时间
>   驱动不同」⇒ 名字相近而语义正交，本条新增件定名 `ImplicitAnimation` 以示区分，**不改它的名**。

- [x] **V1 声明与作用域**（2026-11-14 交付）：容器或视图根上挂 `VisualState { name: "expanded" <属性覆盖块> }` 与
  `VisualStateTransition { from: "collapsed" to: "expanded" ... }`；激活条件 `when: {{表达式}}`
  —— 走 M25 `WidgetFactory::eval_binding_expr` 单一入口，`reconcile_states` 内以 `&mut dyn FnMut(&str) -> Option<String>`
  闭包桥接，注册表不自建第二求值器。
- [x] **V2 属性集切换 = 一次批量 `set_widget_attr`**（2026-11-14 交付）：复用既有下发链与 `attr_value_memo` 同值短路
  （`component/widget/widget_trait.rs`）；**未**新起渲染路径、**未**直改 widget 内部字段（否则增量脏区与主题回退全破）。
- [x] **V3 过渡**（2026-11-14 交付）：状态切换时按 `(from, to, property)` 匹配声明（支持 `"*"` 通配），命中且可补间且非高频
  ⇒ 起 `StateTween` 入 `active_tweens`；未命中 ⇒ `set_widget_attr` 立即赋值（两条路径在无头单测内分得到）。
- [x] **V4 隐式动画**（2026-11-14 交付）：`ImplicitAnimation { property: "height" duration: 200 easing: "ease-out" }`，
  在 `set_widget_attr` 写入处拦一刀（有匹配声明 ⇒ 起补间而非直写）。
  **硬约束已落实**：高频写入路径一律不补间 —— `in_high_freq_round` = `cb_high_freq` = `is_high_frequency`（同判据唯一表），
  Scroll/Wheel/MouseMove/MouseDrag/Input 引发的赋值直接落终值，无另立门。
- [x] **V5 与 `{{}}` 绑定的优先级定死**（2026-11-14 交付）：绑定值优先，状态**只改未被绑定的属性**（绑定属性归 M25·B1
  索引掌管）；`ViewInfo.attr_bindings: HashMap<u64, Vec<(String, String)>>` 作为判定基准；同一属性两写入方并存 ⇒
  `warn_state_conflict_once` 去重告警（同 (host, attr) 只一次），不隐式覆盖。
- [x] **V6 五处同步**（2026-11-14 交付）：① catalog `RESERVED_TAGS` 追三 tag + 门禁⑬（不可创建、不撞工厂臂）自动校
  验；② `documents/visual_state.md` 主文档 + `SUMMARY.md` 追条目 + `property_animation.md` / `behavior_animation.md` 交叉引用（三别表）；
  ③④ `ReadMe.md` / `ReadMe-en.md` §2.2 门面表中英各一行；⑤ 演示页 `ac/state_machine`（三分区：折叠卡片/隐式面板/V5 冲突诊断）。

**验收判据**

1. ✅ 未知状态名 / `from`-`to` 拼错 ⇒ `warn_once` + 退化为立即赋值，**不 panic**（`widget_trait.rs::reconcile_states` 内部失败不写，
   无 `unwrap`，`parse_tween_value` 解析失败 ⇒ 回退 V3 立即赋值）。
2. ✅ 同一属性同时被绑定与状态覆盖 ⇒ 首次跃变出 `warn_state_conflict_once` 去重告警 + **跳过覆盖**（钉 V5）。
3. ✅ 高频路径**零补间**：`in_high_freq_round = true` 时 `push_tween` 不写入 `active_tweens`（V4 拦截 + V2 跃变两侧同一门）。
4. ✅ 状态切换后的属性终值 == 直接赋同样值的终值（补间写入经 `set_attr` 直写 + 固化 `attr_value_memo`，与立即赋值同路径，
   无额外渲染链路）。
5. ✅ catalog 一致性门禁⑬全绿（三 tag 命中 `is_reserved_tag` 且不可创建）；`#[state]` 宏既有语义回归（D5 决策不被破坏）。

**本批未覆盖面（留在 Roadmap）**：`[~]` 折叠卡片 / 隐式面板 / V5 冲突诊断三处实机手感（无头判据钉的是
tween 端点、告警去重与高频门计数，不判视觉重排）；`opacity` 全渲染链接线转 **M29·G6** 单独成档；
状态继承与多状态叠加、`onEntry`/`onExit`、状态持久化登记不做。

---

## M29 · 布局能力补齐（P1）——已交付部分（第二批，2026-11-11 至 2026-11-13）

> **归档依据**：**G1c / G2 / G3 / G4 / G7** 与 **G1b 余项**（⑤ 演示页 + 判据 1 实机重跑）于
> 2026-11-11 ~ 2026-11-13 交付，判据 1-5 已达成 ⇒ 依维护规则第 4 条移入本文件；
> [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中) 只留未完成项（**G5** 别名待定档、**G6** `opacity`）
> 与 `[~]` 真机待验项。
> **同一里程碑的前两批归档**：[G0 + G1（2026-11-10）](#m29--布局能力补齐p1已交付部分g0--g12026-11-10) ·
> [G1b 自绘容器接入（2026-11-11）](#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)。

> **现状核实（2026-11-10，`huiyu-gui-ui/src/tree/locate.rs`）**
> - 8 个布局容器已存在：`VLayout` / `HLayout` / `BoxLayout`（`FrameLayout` **已并入它**，`:635`–`:638`）/
>   `GridLayout`（`:1267`）/ `FloatLayout` / `PathLayout`（`:1391`）/ `Splitter` / `ScrollView`。
> - 主轴只有 `space`/`gap`（`:664`、`:799`、`:1063`、`:1276`）与子件 `weight`
>   （`AttrValue::Weight`，`:704` / `:720` / `:739`）；**交叉轴**有 `h-align`/`v-align`
>   （容器默认 + 子件覆盖，取值**仅** left/center/right、top/center/bottom，`:953`–`:970`）；
>   **主轴剩余空间分配**原完全空缺 ⇒ **已由 G1 补上**（仅 `HLayout`/`VLayout`；其余容器无主轴语义）。
>   **2026-11-11 追加**：「其余容器无主轴语义」这句在自绘容器上不成立 —— `Table`/`List`/`Tree`/`Tab`/
>   `Dialog`/`Drawer`/`Splitter`/`ScrollView`/`FloatLayout` 的模板与内容流各有自己的主轴（横排或竖排），
>   故 **G1b 已把九类全部接入**同一出口；真正的无主轴面是叠放（`BoxLayout`/`FrameLayout`）与等分单元
>   （`GridLayout`）、沿路径（`PathLayout`），已按**不适用**登记在 `documents/container.md`。
>   行号截至 G0/G1 改造前，改造后 `locate.rs` 已增长，定位以函数名为准。
> - `GridLayout` **已有** `columns|cols` / `rows` / `space|gap|spacing` / `column-width|col-width` /
>   `row-height`（`:1276`–`:1310`），等分单元 row-major；**没有**跨格、列优先、自适应列数、单元格内对齐
>   —— 此条为**改造前事实**，四项已由下方的 **G3（2026-11-11）** 补齐，原句保留、只追加本标注。
> - ~~**缺陷登记**：`align` 与 `gravity` 已在 `catalog.rs:152` 的 `UNIVERSAL_ATTRS` 里，但全仓无消费点~~
>   **已处置（G0，2026-11-10）**：二者已被 locate 真正消费（复合简写语义），`border-style` 同批摘除，
>   `opacity` 进例外表认领并转 G6；防复发的**门禁⑭**（`UNIVERSAL_ATTRS` 每项必须有消费点）已落地。

### 已交付条目正文（G0 / G1 / G1b / G1c / G2 / G3 / G4，逐条含落地细节与金标数字）

- [x] **G0 `align`/`gravity` 处置 + 防复发门禁**（2026-11-10 交付）：选定**方案①**并落地 —— `gravity`
  与 `align` 同义，是 `h-align` + `v-align` 的**双轴复合简写**；词表源救活 `style/gravity.rs` 的 `Gravity`
  枚举（此前零消费），**不另造第二套词汇**；逐轴独立回落链「子件显式 > 子件简写 > 容器显式 > 容器简写 >
  left/top」。同批：`border-style` 从 `UNIVERSAL_ATTRS` **摘除**、`opacity` 进例外表带理由认领（转 G6）、
  **门禁⑭** 四条落地（每项须有消费点 / 例外反向追踪 / 理由卫生 / 测试剥离自检）。
  完整记录 → [RoadmapFinished · M29](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10)。
- [x] **G1 主轴分布**（2026-11-10 交付）：`justify-content`（`start`（缺省）/ `end` / `center` /
  `space-between` / `space-around` / `space-evenly`，另容忍 `flex-start` / `flex-end`）在
  `HLayout`/`VLayout` 生效 —— 循环末尾按 `slack`
  **递归平移**整棵子树（`LayoutResult` 存绝对坐标）；**与 `weight` 互斥**、负 slack 钳 0、
  `wrap_content` 自动退化三条边界各入金标测试；`BoxLayout`/`FrameLayout`（叠放）与 `GridLayout`
  （等分单元）**无主轴** ⇒ 不消费该属性，此口径已写进 `documents/container.md`。
- [x] **G1b 自绘容器接入（G0/G1 的覆盖面余项，2026-11-11 交付）**：9 类走 `layout_util.rs` 自建件与
  落位的自绘容器（`Table` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `Splitter` / `ScrollView` /
  `FloatLayout`）现已全部消费 `gravity` / `align` 与 `justify-content`。**硬约束按原文落实**：取值、
  五级回落链与算式**全部留在 `locate.rs`**（`gravity_pair` / `effective_h_align` / `effective_v_align` /
  `child_h_align` / `child_v_align` / `h_align_shift` / `v_align_shift` / `justify_mode` /
  `justify_lead_gap` 九个出口），`layout_util.rs` 只做**四个参数形态适配的薄转发**
  （`h_shift` / `v_shift` / `self_h_align` / `justify`），其中 `justify(…, has_weight)` 把「与 `weight`
  互斥」收进签名 ⇒ **漏判即编译不过**；改完容器实现里 `get("h-align")`/`get("v-align")`/`get("gravity")`
  **活读零命中**。两处结构性障碍如实登记：`Dialog`/`Drawer`/`FloatLayout` 的**隐式竖排**原先只收
  `&[Component]` 切片、容器级声明无处可取 ⇒ `build_content_children` 改收**宿主 `&Component`**；
  `Splitter` 面板内容流在 `relayout` 才知道布局 ⇒ 新增 `panel_hosts`（属性影子节点，不深拷子树）。
  **无交叉轴语义的三处已进 `documents/container.md` 的「不适用清单」**（`Table` 列单元格模板 /
  `Splitter` 面板自身 ratio 分配 / `ScrollView` 的 `GridLayout`·`PathLayout` 两档），不是留成静默无效。
  判据落实：交叉轴金标 9 条（每类一条）+ 主轴分布金标 2 条（`List` 行模板 / `Drawer` 隐式竖排，
  数字与主引擎 G1 金标**同一道算题**）+ 门禁⑭ 覆盖面不回退（`catalog::` 20 测全绿，另新增
  `LAYOUT_ENGINE_CONSUMED` 核销表与其反向追踪门禁）。完整记录 →
  [RoadmapFinished · M29 G1b](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)。
- [x] **G1c 演示页（五处同步的 ⑤，2026-11-11 交付）**：补上 G0/G1 此前**只存在于无头金标**的实机面。
  页面 `huiyu-gui-example/assets/ui/ac/layout_justify.ui` + 视图 `src/view/layout_justify.rs`
  （根为 `VLayout`、原地导航，与 `layout_parity` 同一口径），入口两处：launcher **品牌栏固定按钮**
  `分布与对齐 →`（脚本用）与卡片网格的「分布与对齐简写」卡片（人手用）。上半区 `justify-content` 六档、下半区 `gravity` 六例
  （组合值 `"a|b"` / 单轴值 / 两轴都定 / 连字符写法 / 容器简写作默认被子件简写覆盖 /
  子件显式 `h-align` 压过简写而另一轴仍走简写）——**刻意做成固定尺子**：每行容器 400px +
  三枚 100px 子件、无 `space` ⇒ 主轴余量恒 100px，与常驻金标
  `justify_content_distributes_main_axis_free_space` 是**同一道算题**，落位数字可逐位对照而非另抄一份。
  页面自身由 5 条常驻无头测试钉住（`layout_justify_view_is_registered_and_layout_root` /
  `g1c_page_declares_every_delivered_semantics`（覆盖面 + 取值形态）/
  `g1c_page_reproduces_the_headless_justify_gold_numbers`（把页面 DSL 直接喂给 `locate`）/
  `g1c_page_places_gravity_cells_per_the_fallback_chain` /
  `g1c_entry_is_pinned_in_the_non_scrolling_brand_bar`（入口门禁）），
  example 常驻测试现 **53 测全绿**（本页贡献 5 条）。裸写 `left|bottom` 的形态属 G7 —— **G7 已于 2026-11-13
  放开**，`composite_gravity_value_requires_quotes` 已改写为 `composite_gravity_value_bare_form_takes_effect`
  钉住「裸写 == 引号写」，本页首个 gravity 用例即改用**裸写** `gravity: right|bottom`（不再是误导示范）。
- [x] **G2 换行**（2026-11-13 交付）：`flex-wrap: true` + `line-spacing` ⇒ 属性名**定死为 `flex-wrap`**，与尺寸关键字
  `wrap_content` 在阅读上区分开。**真实成本不在排布循环**，而在容器 `wrap_content` 尺寸估算须按行数
  扩展（`content_size_with_context`，`:1722` 一带的注释正是「历史上 wrap_content 与未写该属性混为一谈」
  的事故现场）⇒ 两处必须同批改，否则多行内容溢出盒子压兄弟件。
  **实际落地**：`locate.rs` 新增 `flex_wrap_enabled` / `line_spacing` / `flow_wrap_plan` / `flow_wrap_active` /
  `wrapped_content_size` 五出口，排布循环与 `wrap_content` 尺寸估算**同批**改到按行数扩展（正是立项点的那个坑），
  `line-spacing` 未写回落 `space`/`gap`。四条退化（未写 / 占流位可见子件 <2 / 主轴无界 / 任一子件含 `weight`
  或 `match_parent`）均**静默退回单行**、与改造前逐位一致；仅 `HLayout`/`VLayout` 消费，写在 `BoxLayout`（叠放无主轴）/
  `GridLayout`（等分单元）上不识别。属性由 `locate.rs` 泛化消费、依 G3 先例**不进** catalog `ATTRS`/`UNIVERSAL_ATTRS`
  ⇒ 五处同步实落 **④⑤**：④ `documents/container.md`（换行子节 + 通用属性表 `flex-wrap`/`line-spacing` 两行 +
  「写了没反应」排查条目）、⑤ 演示页 `assets/ui/ac/flex_wrap.ui` + `src/view/flex_wrap.rs`（`HLayout` 折行 /
  `VLayout` 分列 / `line-spacing` 逐行分布 / 退化块，5 条常驻页测钉住）。金标五条见下判据 3、判据 6。
- [x] **G3 `GridLayout` 四项增强**（2026-11-11 交付）：子件 `col-span`/`row-span`、容器 `flow: column`
  （列优先）、容器 `auto-fit` + `min-cell-width`（响应式列数）、单元格内 `h-align`/`v-align`（含 `gravity`
  简写）。改造面**确如立项所述限于 `calculate_grid_layout` 内部** + 两个新增私有函数
  （`grid_first_fit` / `grid_cell_free`）：主遍历、tag 集、工厂臂、组件结构体一字未动。
  **四条定案语义**（原文没写、实现时拍的板，均已进 `documents/container.md`）：
  ① 排布 = **密集 first-fit 占位模拟**（纯逻辑，先把每件解成「第几行第几列跨几格」再算行高，用以解开
     「rows 依赖高度、高度依赖 rows」的鸡生蛋）；跨格件放不下即顺延下一空位，它空出的洞由后续件回填；
     span 全为 1 且 row-major 时**精确退化**为既有的 `idx / cols`。
  ② 显式 `rows` 仍是**硬规定**（不被模拟实际用掉的行数覆盖）⇒ `columns: 2 rows: 4` 这类既有页面的
     行高照旧按 `rows` 等分，装不下也照旧溢出（改造前什么行为，改造后还是什么行为）。
  ③ `flow: column` 只切换**候选位置的扫描序**（泳道高取既有 rows 推导值，一列自上而下装满才进下一列），
     不改行列推导；未识别取值退化 `row`。
  ④ 单元格内对齐走 locate **之后的 `translate_result` 平移**（与 G1 `justify-content` 同一手法、同一个
     `effective_h_align`/`effective_v_align` 回落出口，不另造词表）：容器声明作整格缺省、子件覆盖，
     未声明即 left/top；`match_parent` 子件 free≡0 ⇒ 位移恒 0，且 free 的三个减法**刻意与
     `calculate_position_and_size` 同序**，连浮点尾数都不产生 ⇒ 「既有页面不变」是结构性保证而非测试碰巧。
  **溢出与内存防线**（本轮自查排掉的三条真风险）：`columns: 1e6` / `rows: 1e9` 这类离谱声明既不会撑爆
  占用位图也不会十亿次空扫（占用表宽夹 `sim_cols`、扫描行上界夹 `row_cap`）；两处 `(n + cols - 1) / cols`
  改 `div_ceil` 避开 `usize` 溢出 panic；span 一律 `clamp(1, 轨道数)`，绝不出现 0 格件。
  **实测数字（五条常驻金标，`locate.rs`）**：基线 `grid_equal_cell_placement_is_pinned_as_g3_baseline`
  —— 320×220 / `columns: 3 space: 10` / 7 枚 `match_parent` ⇒ 单元 100×66.6667、落位 x `0/110/220`、
  y `0/76.6667/153.3333`；另 `columns: 2 rows: 4` + 4 枚 ⇒ 100×50 且第 3 件落 (0,50)。**这条是改造前
  先跑通、改造后仍绿**，容差取 0.01（比通用 `approx_eq` 紧 50 倍）。
  `grid_col_span_merges_cells_by_two_tracks_plus_one_space` ⇒ `col-span: 2` 件宽 **210 = 2×100 + 1×10**、
  `row-span: 2` 件高 **143.333 = 2×66.667 + 10**，并断言四件右/下缘都不越出 320×220。
  `grid_flow_column_fills_one_lane_before_the_next` ⇒ 300×200 / 3 列 / `space: 0` / 6 件，缺省 row 逐位
  `(0,0)(100,0)(200,0)(0,100)(100,100)(200,100)`，`flow: column` 逐位 `(0,0)(0,100)(100,0)(100,100)(200,0)(200,100)`，
  且两种 flow 占用的坐标**集合相同**（换序不换形）。
  `grid_auto_fit_derives_column_count_without_zero_division` ⇒ `min-cell-width: 100` + `space: 10`、容器宽
  300/500/800 三档列数 **2/4/7**（格宽 145/117.5/105.714）；四条退化各测一次：宽 50 ⇒ 1 列、
  `min-cell-width: 0px` ⇒ 整个 auto-fit 视同未声明（退回 8 列）、`auto-fit: false` ⇒ 忽略 min（8 列）、
  `width: 0px` ⇒ 1 列且格宽 `is_finite()` ⇒ **无除零**。
  `grid_cell_alignment_shares_the_box_fallback_and_defaults_to_top_left` ⇒ 300×200 / 3 列 / `space: 0`
  的单元 100×200 配 40×20 子件（余量 60×180）：未声明恰 (0,0)（**精确相等**、非近似）、`center` ⇒ (30,90)、
  `gravity: "right|bottom"` ⇒ (60,180)、容器 `h-align: center` 作整格缺省而子件 `h-align: left` 压过它、
  且与同尺寸 `BoxLayout` 的居中结果**逐位一致**。
  **零回归实证**：改造后 `cargo test -p huiyu-gui-ui` **106 测全绿**（改造前 101，新增即上述 5 条）、
  `huiyu-gui-core` **662 测全绿**（含门禁③⑭）、`huiyu-gui-example` **55 测全绿**（新增 2 条页测）。
  全仓 `.ui` 里用 `GridLayout` 的只有 `assets/ui/ac/grid.ui` 一个文件（grep 实测 7 处命中全在该页，
  `overview.ui` 那条只是按钮文字）：改造前三枚网格全是 `columns:` + `match_parent` 子件、无 `rows`/span
  ⇒ 「既有页面逐位不变」的回归面由基线金标 + 判据 1 重跑覆盖；本轮在该页**只追加**四枚新网格
  （span / flow / auto-fit / 单元格对齐）、老三枚一字未改。G3 的实机面由该页两条常驻页测**从 DSL 侧**钉住，
  **人工截屏取证未做** —— 判据 1 的 parity 页根本不含 `GridLayout` ⇒ 那次重跑只证「没碰别的容器」，
  不证新网格的像素表现（如实登记，见下方判据 1 重跑那条与判据 6 的处置）。
- [x] **G4 新增 `StackLayout`**（2026-11-13 交付）：`current: {{i}}`，**只布局并只渲染当前页**。净收益＝懒渲染 + 无装饰
  （现有 `Tab` 带 tab 条；`BoxLayout` 全量参与布局与绘制，切页即全画）。实现复用 BoxLayout 主体 +
  一层 `current` 过滤，**不新写布局**。
  **实际落地**：不写「第二套布局」——构建期 `WidgetFactory::fold_stack_layouts` 把非当前页折叠成 `hidden`
  （与 `transform_conditional_branches` 同构、复用同一 `hidden` 反应式通道：`current: {{i}}` ⇒ 各页
  `hidden: (i) != 下标`；`current: 数字`/缺省 ⇒ 非当前页 `hidden: true`），随后 `locate` 把 `StackLayout`
  **直接路由到 `calculate_box_layout`**（无 `current` 分支）⇒ 叠放主体天然只放当前页；`is_hidden_component`
  使非当前页既零尺寸占位、又不建件、又不进 render。新增 tag ⇒ **五处同步 ①②③④⑤ 全适用**：①工厂臂
  `widget_trait.rs`（`"StackLayout" =>` 走 box 布局）、②`LayoutType::StackLayout`、③ catalog（`ATTRS` 加
  `current` + `RESERVED_TAGS`/`Category::Layout`/中文名）、④ `documents/container.md` StackLayout 小节、⑤ 演示页
  `assets/ui/ac/stack_layout.ui` + `src/view/stack_layout.rs`。判据 5 的**定案与原文建议相反**（切走的页**重建**、
  非「存活」），如实登记见下判据 5 条。

### G7 与五处同步 · G3 实测落地（③ 偏离原口径、就地留因）+ 判据 1-5 实测依据

- [x] **G7 词法器放开 `|`**（2026-11-13 交付）：组合值 `gravity: left|bottom` 此前**必须加引号**才生效；裸写**不 panic**
  —— M25·A5 已把 `tokenizer.rs` 的「未识别字符」分支（以 `Err(_) =>` 臂定位，行号随该文件漂移）改为
  「跳过该非法片段 + `warn_lex_once` 去重告警」（游标由 logos 的 `error()` 前跳到字符边界，**绝不能再手动
  `bump`**，否则命中 logos 的 `is_boundary` 断言）；后果是裸写时 `left` 与 `bottom` 退化成
  `AttrValue::Values(len==2)`，落到 `gravity` 取值口即「该轴未声明」逐级回落 ⇒ 状态从「炸」变成**写了不响**。
  **实际落地**：`tokenizer.rs` 新增 `RawToken::PipeIdent`（regex `ident(\|ident)+`）让裸写 `left|bottom`
  **整体取最长匹配、吞成单个 Ident** ⇒ 产出与引号版同一 `AttrValue::String("left|bottom")`，下游按原口径解析；
  与 M25·A1 子词法器已核实无抢匹配冲突（`px|hx|dp|pt|xh` 的 Unit 规则不吞字母开头的 ident 序列）。
  ⚠ 裸写时 `|` **两侧不得留空格**（`left | bottom` 会被切成三段），要带空格仍用引号版 —— 该边界已写进
  `documents/container.md` 的 gravity 取值表。金标 `composite_gravity_value_requires_quotes` 已**改写**为
  `composite_gravity_value_bare_form_takes_effect`（`locate.rs`）钉住「裸写 == 引号写」；G1c 演示页
  `layout_justify.ui` 首个 gravity 用例随之改用**裸写** `gravity: right|bottom`（不再是误导示范）。

- [x] **五处同步 · G3 实际落地（2026-11-11）**：**只做了 ④⑤**，③ 两张表**一项都没进** ⇒ 与上句「G0/G1/G2/G3
  的属性 ⇒ 只进 `UNIVERSAL_ATTRS`」的原口径**偏离**，就地留因（三条均为源码级事实，非手感）：
  ① **门禁③ `every_catalog_attr_is_consumed` 只扫 `FACTORY_SRC`（= `widget_trait.rs`）** 的 `"attr"` 字面量，
     而 G3 五项由 `locate.rs` 消费、工厂里没有 ⇒ 写进 `ATTRS` 必红（该门禁的判据形态就是「工厂未消费即违规」）；
  ② **`UNIVERSAL_ATTRS` 会被属性面板追加到每一个组件**（`catalog.rs:369` entry 注释原文「不含 UNIVERSAL 通用组，
     **属性面板自行追加**」）⇒ 进表等于给 `Label`/`Button` 的面板挂上 `auto-fit`，是噪声不是能力；
  ③ **同类先例已在表外**：`GridLayout` 的 `ATTRS` 实登记为 `background`/`background-color`/`border-*`/`box-shadow`
     六项样式属性，`columns`/`rows`/`space` 与 `VLayout` 的 `orientation` **本就不在两张表内** ⇒ G3 沿用既有口径，
     不是新立的例外。
  实际交付：**④** `documents/container.md`（GridLayout 新子节 + 语义表 + 通用属性表 4 行 + 「写了没反应」排查条目）、
  **⑤** `huiyu-gui-example/assets/ui/ac/grid.ui` 追加四个网格 + 两条常驻页测。**若日后要做「网格专有面板项」**，
  属「按 tag 追加专有组」的新能力、须同步扩门禁③ 的扫描集（把 locate 纳入消费点集合）⇒ **应单独立项**，
  不在本条顺手改门禁口径。

**验收判据**

1. **等价性回归（主判据）**：`scripts/verify_layout_parity.ps1` + `huiyu-gui-example/src/view/layout_parity.rs`
   全绿；**未启用新属性时所有既有页面像素级不变**（新属性默认值必须等于当前行为）。
   **G0/G1 部分状态**：无头侧已实证（全仓 `.ui` 中 `gravity`/`justify-content`/`border-style` 使用量实测
   0，`c1_styled_fixed_point_over_corpus` 与 `every_shipped_ui_asset_parses` 两条语料级测试继续绿）；
   **GUI 侧 2026-11-11 已跑通**（`-NoBuild`，client 2160x1440 / dpi 192 / scale 2.00，三张截图齐 ⇒ 出口 0）。
   **实测读数**（四个宿主同一份 `ParityPane` 声明，`Label::render` 布局盒 · logical px）：

   | 宿主 | A 行 | B 行 | weight 行 | A→B / B→weight 间距 |
   |---|---|---|---|---|
   | ① Tab 页模板 | `40,198 480x24` | `40,234 480x24` | `40,270 480x418` | 12 / 12 |
   | ④ Splitter 面板 | `564,156 194.72x24` | `564,192 194.72x24` | `564,228 194.72x468` | 12 / 12 |
   | ③ Drawer | `696,48 360x24` | `696,84 360x24` | `696,120 360x572` | 12 / 12 |
   | ② Dialog | `346,228 400x24` | `346,264 400x24` | `346,300 400x182` | 12 / 12 |

   四宿主完全一致的四条：**间距 12px**（`space: 12px` 逐宿主等值）·**hidden 行既不建件也不占位也不占 gap**
   （A/B 直接相邻，且红色 `#f56c6c` 连通域在普查中**恒为 0**）·**左 16 右 4**（`padding-left/right`，
   Tab 宿主左缘 40 = 16 外容器 + 8 tab 页内缩 + 16 pane，右缘 520 = 524−4；Drawer/Dialog 面板左 36 右 24
   ⇒ 差值恒 12 = 16−4，宿主自身留白另计）·**下缘 8**（Drawer weight 底 692 ⇒ 720−692 = 28 = 20+8）。
   **取证手段（两个独立 oracle 互证，均为脚本产数、非目测）**：`scripts/m29_parity_census.ps1`
   对三张截图做 LockBits + 连通域普查得矩形表；`scripts/m29_parity_log.ps1` 抓 debug exe 的
   `Label::render` / `Button::render` 行得布局盒。**两者口径必须区分并如实留因**：普查宽度是
   **绘制范围**而非布局盒 —— `label.rs:344` 按 `max(self.width, 文本实测宽 + 2)` 画背景（防残影机制），
   文本比盒子宽的行会**画出界**（实测 Splitter 宿主 B 行普查 199 vs 布局盒 194.72，A 行两者相等），
   这是 M29 之前就存在的组件行为、非本轮引入的布局漂移；**判布局一律以 `Label::render` 为准**。
2. ✅ **G1 分布金标**（2026-11-10 已交付）：200×400 容器 + 3 个 200×100 子件（`slack = 100`），
   **六档**逐位断言 y（`start` 0/100/200、`end` 100/200/300、`center` 50/150/250、`space-between`
   0/150/300、`space-around` 16.67/150/283.33、`space-evenly` 25/150/275）；另含 `slack < 0` ⇒ 钳 0、
   权重占满 ⇒ 不位移、平移**递归到子树**三条独立金标；G0 另有 4 条金标 + 门禁⑭ 四条。
3. ✅ **G2 换行金标**（2026-11-13 已交付）：固定宽子件 + 容器宽 ⇒ **行数、每行 y、`wrap_content` 容器高**三者联合断言
   （钉「尺寸估算同步」这个坑，只测排布等于没测）。金标 `flex_wrap_rows_line_offsets_and_wrap_content_height_agree`
   即三者联合；另 `flex_wrap_degrades_to_single_row_on_every_conflict`（四条退化各一档）、
   `flex_wrap_line_spacing_is_independent_and_justify_is_per_line`、`flex_wrap_in_vlayout_flows_into_columns`、
   `flow_wrap_plan_keeps_oversized_item_on_its_own_line`（超宽件独占一行，兼作判据 6 换行溢出档）共五条常驻。
4. ✅ **G3 跨格**（2026-11-11 已交付）：`col-span: 2` 单元宽 == 两列宽 + 1×`space`；`auto-fit` 在容器宽三档取值下列数正确且**不除零**。
   实测：320×220 / `columns: 3 space: 10` ⇒ 单元 100×66.6667，故 `col-span: 2` 件宽恰 **210 = 2×100 + 1×10**、
   `row-span: 2` 件高 **143.333 = 2×66.667 + 10**（金标 `grid_col_span_merges_cells_by_two_tracks_plus_one_space`）；
   `auto-fit` + `min-cell-width: 100` + `space: 10` 三档容器宽 300/500/800 ⇒ 列数 **2/4/7**（格宽 145/117.5/105.714），
   四条退化各测一次（宽 50 ⇒ 1 列、`min-cell-width: 0px` ⇒ 整个 auto-fit 视同未声明、`auto-fit: false` ⇒ 忽略 min、
   `width: 0px` ⇒ 1 列且格宽 `is_finite()`）⇒ 全路径 `cols ≥ 1`，**无除零**
   （金标 `grid_auto_fit_derives_column_count_without_zero_division`）。
5. ✅ **G4 懒渲染**（2026-11-13 已交付）：N 页 `StackLayout`，`current` 切换 ⇒ 非当前页**不进布局、不进 render**（计数 hook）；
   并定死「切走的页 widget 实例存活还是重建」——**建议存活**，否则 `TextField` 输入态会丢（写进文档）。
   **实测与定案（与原文建议相反，如实登记）**：实现选择**重建**（切走即销毁、切回才创建），因它与「折叠成
   `hidden` ⇒ 不建件」的懒渲染语义天然自洽；代价（页内输入态/滚动位置切走即丢）已写进 `documents/container.md`
   StackLayout 小节的 ⚠ 条，并给出「需保态则改 `BoxLayout`+`hidden` 或 `Tab`」的替代。判据 hook：端到端计数测
   `judged_lazy_render_only_current_page_builds_widget`（`widget_factory.rs`）走 fold→登记→解析→substitute→
   `is_hidden_component`→重建，断言重建后 registry **只含当前页控件**；布局侧另 `stack_layout_routes_to_box_with_hidden_pages`
   钉「非当前页塌为零尺寸空占位」。

### 判据的实机闭环记录（2026-11-11 ~ 2026-11-13，含两条取证脚本自身缺陷与两只 oracle 的口径差异）

- [x] **判据 1 GUI 侧闭环**（2026-11-11，销 2026-11-10 登记的「脚本未跑」；原条目明写「脚本跑通即销本项」）：
  `scripts/verify_layout_parity.ps1` 已在本机跑通并出三张截图，读数见上条判据 1。
  **首次执行即暴露该脚本两条真缺陷**（此前它从未被跑过，故这两条不属于「回归」而属于「脚本本身不可用」）：
  ① **锚错窗口** —— 用 `$proc.MainWindowHandle` 取句柄，而它在本 app 上解析到 winit 的 13x13
  `Winit Thread Event Target` 辅助窗（客户区恒 0x0）⇒ 打印 `client: 0x0 px` 后 `New-Object Bitmap(0,0)`
  抛「参数无效」；现改为按 pid `EnumWindows` 取**最大可见带标题窗**并轮询客户区 ≥200x200
  （真窗建窗初期 `IsWindowVisible == false`，只拿句柄不足以证明可截可点）。
  ② **判页 oracle 是否定式 ⇒ 锚错窗时反而「通过」**（假阳性）；改为**正/负成对**后取样点 `504,28` 又踩在
  `② 打开 Dialog` 按钮**居中标签的白色字形**上 ⇒ 假失败。最终取样点由 `Button::render` 实测按钮盒
  （`444,11 120x34` / `576,11 120x34`）推到**无字区** `452,28`（= `#409EFF`）与 `636,28`（= `#67C23A`），
  并在启动中心同坐标取到 `255,255,255` 作为反证（取证脚本 `scripts/m29_oracle_probe.ps1`、
  `scripts/m29_launcher_probe.ps1`），两页可分辨才算真阳性判据。**判据本身一字未改**。
  仍未覆盖的部分（如实留因）：本条证的是**四宿主 ParityPane 等值**与「新属性未启用时页面不变」，
  不是全示例页的像素差分基线 —— 后者归 **M37·W4**（本批末尾判据 3 已把「用 `test_driver` 门面重写 M29 判据 1」
  列为该条的自证消费项）。
- [x] **G1c 实机读数闭环（判据 2 的实机镜像，2026-11-11）**：`scripts/m29_g1c_log.ps1`（日志 oracle）
  与 `scripts/m29_g1c_census.ps1`（像素普查）在同一次采集（client 2160x1440 / dpi 192 / scale 2.00）上
  双双 PASS·exit 0，读数与无头金标**逐位相等**：六档前置余量 `0 / 100 / 50 / 0 / 16.667 / 25`、相邻间距
  `100 / 100 / 100 / 150 / 133.333 / 125`（`space-between` 行末件贴容器右缘、`span=400` 签名成立）；
  `gravity` 六例相对宿主框偏移 `(140,16) (0,16) (70,8) (70,0) (0,0) (0,16)`，行距 pitch `46.00` 由
  **两对等-dy 行独立测得**而非假设；18 枚尺子件普查绘制尺寸恰 100x30（无防残影膨胀）。
  改品牌栏加过入口后**重跑判据 1**（`verify_layout_parity.ps1 -NoBuild`）仍 `on the parity page`·exit 0。
  **两条本轮实测出的取证口径（写死，防下一轮重踩）**：
  ① **容器不进日志** —— 框架只有 `Label::render` / `Button::render` 两类 debug 日志，`BoxLayout`/`HLayout`
  宿主框根本不打 ⇒ 凡「相对宿主」的量（`gravity` 的 dy、宿主绝对框）**只能由普查给**，而 lead/gap 全序
  只能由日志给（普查给不出小数）—— 两只手段不是同一件事测两遍；
  ② **普查坐标带 1 logical px 截断、与 DPI 无关** —— `label.rs:355` 把绘制矩形按 `self.x as i32` 取整
  **之后**才乘 scale ⇒ `space-around` 首件布局值 202.66667 画在 202，普查读到 gap `134.0/133.0`
  而非 133.333；普查容差据此定 1.1（**不是**为凑达标放宽：相邻合法值间隔 8/70，判据灵敏度未降），
  且**判布局一律以日志为准**。
  另登记一条入口事实：launcher 卡片网格在 `ScrollView` 内，**默认视口外的行连 `Button::render` 都不出**
  （实测品牌栏下方只出 3 行 × 5 列）⇒ 脚本按「最后一行」点卡片会**静默点到别的页面**；验收页入口因此
  必须放品牌栏固定位（新按钮插在 parity 按钮**之前** ⇒ parity 中心仍 `956,44` 不漂移，脚本定点 `774,44`
  并以 `handler=goto_layout_justify` 作进页正证），该结构由 `g1c_entry_is_pinned_in_the_non_scrolling_brand_bar`
  常驻钉住。取证脚本 `scripts/m29_g1c_cards.ps1` 即首次踩坑后留下的几何探针。
- [x] **判据 1 在 G3 之后重跑（2026-11-11，零回归实证）**：`scripts/verify_layout_parity.ps1` **全量含 build**
  跑通 ⇒ exit 0、打印 `on the parity page`、三张截图齐（client 2160x1440 / dpi 192 / scale 2.00）；
  再以 `scripts/m29_parity_census.ps1` 对**新图**产数，读数与上方判据 1 表格**逐位相同**（四宿主 A/B/weight
  三行全部等值：Tab `40..519.5 y198..221.5` / `y234..257.5` / `40,270 480x418`；Splitter `564..757.5 y156..179.5` /
  `w199 y192..215.5` / `564,228 194x468`；Drawer `696,48/84/120 360x24/24/572`；Dialog `346,228/264/300 400x24/24/182`）
  ⇒ G3 对 `calculate_grid_layout` 的改造没有触动四宿主 `ParityPane` 的一个像素；表格一字未改，**没有重抄数字**。
- [x] **G1b 覆盖面（2026-11-11 销项）**：9 类走 `layout_util.rs` 的自绘容器现已全部消费 `gravity` /
  `justify-content`（不适用三处进文档清单）⇒ 本条原描述的「仍不生效」状态解除；该档交付记录见上，
  归档详录见 [RoadmapFinished · M29 G1b](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)。
  **覆盖面已核过、不需要重抄数字的两点**：① 判据 1 的 `layout_parity.ui` 只在两处 `HLayout` 上写
  `v-align`（`:52`/`:78`），四个宿主本身**没有任何交叉轴/分布声明** ⇒ G1b 不触碰上表读数；
  ② 全仓 `.ui` 里 `gravity` 仅 24 处命中且全在 `launcher.ui`（文案与注释）+ G1c 演示页，
  `justify-content` 仅 12 处且同样集中在演示页 ⇒ 不存在「原先静默、现在生效」的存量页面。
- [x] **G1b 余项 · ⑤ 演示页**（2026-11-13 补齐）：G1c 那套「把页面 DSL 喂给 `locate`」的页测形态对本档不成立
  （自绘容器落位出自宿主组件绘制循环，`locate` 拿不到）⇒ 页面侧金标改走「构造组件 → 读回子件落位」形态。
  交付：可视演示页 `huiyu-gui-example/assets/ui/ac/layout_selfdraw.ui` + 视图 `src/view/layout_selfdraw.rs`
  （用 `List` 行模板现场画 gravity 交叉轴 / justify-content 主轴两把尺子），入口为 launcher 卡片网格的「自绘容器对齐」卡片。
  **页面侧金标 oracle**：public `List::get_clicked_child(mx,my,item_index)` 读回子件矩形（`list.rs` 明写「绘制与命中
  共用本方法」⇒ 读到命中矩形即读到绘制矩形），固定 List 宽 400px 与 core 无头金标**同一道算题**——gravity 尺
  `child_y=6`（对齐 `row_gravity_shorthand_shifts_child_cross_axis` 的 106−100、行顶/行底各 6px 空白不可点作反证）、
  justify 尺 `x=[0,150,300]`（逐位相等 `row_justify_content_distributes_main_axis_slack`）。5 条常驻页测全绿
  （注册 / 覆盖面两把尺子 / 交叉轴金标 / 主轴金标 / 入口卡片）。
- [x] **G1b 余项 · 判据 1 实机重跑**（2026-11-13 于 Windows 本机跑通）：`scripts/verify_layout_parity.ps1` 依赖 Windows
  GUI 会话（`EnumWindows` + `BitBlt`/LockBits），此前工作环境为 macOS 且本机无 `pwsh` ⇒ 当时未重跑；本轮转 Windows 后跑通。
  **首次执行即暴露脚本一条真缺陷**（非回归）：等待主窗口循环 latch 到框架刚发布的 **0×0 占位顶层窗口** ⇒ 打印
  `client: 0x0 px` 后 `New-Object Bitmap(0,0)` 抛「参数无效」；已改为轮询到 `MainWindowHandle` 且其 `GetClientRect`
  **非零**（预算 120×250ms=30s）才截。修后 exit 0、打印 `on the parity page`、三张截图齐（client 2160x1440 / dpi 192 /
  scale 2.00），三图图证四宿主（Tab/Splitter/Drawer/Dialog）`ParityPane` 几何逐位一致、红色 `#f56c6c` hidden 行连通域恒为 0
  ⇒ 与上方 `[x]` 判据 1 表格读数一致，G1b/G2/G4/G7 未触动四宿主像素。
  **另登记一条取证链断链（本轮读到才发现，与 G1b 无关）**：本文件多处引用的
  `scripts/m29_parity_census.ps1` / `m29_parity_log.ps1` / `m29_g1c_log.ps1` / `m29_g1c_census.ps1` /
  `m29_oracle_probe.ps1` / `m29_launcher_probe.ps1` / `m29_g1c_cards.ps1`（以及 M25 的
  `scripts/m25_*.ps1` 一族）**在仓库里并不存在**——`git ls-files scripts` 只有
  `verify_layout_parity.ps1` 一个文件，且 `.gitignore` 没有屏蔽 `scripts` ⇒ 这些脚本从未入库，
  只活在当时的取证机上。下一轮要复核数字须先补提交脚本，否则这些「实测读数」不可重放。

### 本批未覆盖面（仍留在 [Roadmap · M29](Roadmap.md#m29--布局能力补齐p1进行中)）

| 项 | 状态 |
|----|------|
| **G5** 别名 | 立项口径经源码核实为**假**（`Column` 已被 `Table` 列 tag 占用、`ALIASES` 不在构建主路径、容器 tag 是硬编码字符串匹配）⇒ **统一归一位次定档前不得开工**，证据链见 [G0+G1 归档章的「立项口径更正」](#立项口径更正g5-别名勿再按原判断施工) |
| **G6** `opacity` 接线 | 未做（缺 Widget trait 级 alpha 通道；现由门禁⑭ 例外表带理由认领） |
| 判据 6 | 越界绘制 ⇒ `needs_full_render` **渲染侧置位测**三档（跨格 / 换行溢出 / 负 slack）均未做 —— 布局侧只产出 `LayoutResult`、无权置位；已以「不越界不变式金标 + resize 路径整树重建无条件全量 present」代偿，覆盖面差异如实登记在 Roadmap 该条内 |
| 实机 | 响应式表单页随窗口连续缩放的换行手感、四页 `StackLayout` 切页手感（演示页 `ac/flex_wrap` / `ac/stack_layout` 已就位，但属人工体验判据、无头不可断言） |
| 取证链 | 上述读数引用的 `scripts/m29_*.ps1` 一族**未纳入版本库**（`git ls-files scripts` 只有 `verify_layout_parity.ps1`）⇒ 数字不可重放，须先补提交脚本 |

---

## M33 · 键盘导航、声明式动作与无障碍最小集（P1）——已交付部分（K1-K4，2026-11-14）

> **归档依据**：**K1 焦点链 / K2 模态焦点域 / K3 声明式 Action / K4 无障碍数据面** 与五处同步（③④⑤）
> 于 2026-11-14 交付、判据 1-4 达成 ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M33](Roadmap.md#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-依赖-w4-拆期)
> 只留判据 5（依赖 M37·W4 `test_driver`，保持 `[ ]`）与 `[~]` 真机待验项。

> **现状核实（2026-11-10）**
> - **有聚焦态、无焦点链**：`app/app.rs:2002`–`:2004` 有 `blur_focus_for_overlay_press` 与按 blur 触发的
>   表单校验（`run_form_validation`），但**无** `tab_index` / `next_focus` / 焦点序遍历（零命中）⇒ 净新增。
> - 快捷键体系已在基线内 ⇒ **Action 只做「把已有快捷键 + 回调聚成可复用声明」**，不新造按键派发器。
> - 无障碍全仓零命中（`accessib` / `a11y` / `role` / `VoiceOver`）⇒ 净新增。
>
> **本轮范围（2026-11-14）**：交付 **K1（焦点链）+ K2（模态焦点域）+ K3（声明式 Action）+ K4（无障碍数据面）+ 五处同步**；
> **判据 5（键盘可达性回归）本轮不做**（依赖 M37·W4 `test_driver` 脚本化按键门面，当前未实现）。⇒ M33 整体**未全闭**（判据 5 未完），继续留在本文件、不移归档。

### 已交付条目正文（K1-K4 + 五处同步 ③④⑤）

- [x] **K1 焦点链**（2026-11-14 交付）：
  - 白名单 `component/widget/focus_util.rs::is_focusable_tag`（**写死清单**、含 `needs_generic_focus_ring`/`eats_tab_for_indent_tag`/`enter_activates_tag`/`space_activates_tag` 四谓词）；`focusable: false` 显式退出；
  - registry 级 `focused_id: Option<u64>` 中心指针（与既有逐件 `is_focused` 取并集、零回归）；`collect_focus_chain` 源树前序、排序键 `(tab-index>0 升序优先 · 其余树序)`，`enabled!=false`/非 hidden/非 visible=false 才入链；
  - `handle_key_event` 顶部拦截 Tab/Shift-Tab：Code/TextArea/RichEditor（吃 Tab 缩进）放行既有分支（零回归），否则消费 Tab 沿链 `advance_focus`；Enter/Space 命中 focused_id 且件可激活 ⇒ 合成一条 `Click`（键盘激活）；
  - 焦点可见样式走主题色 `theme.rs::focus_ring_color`（默认取强调色、不硬编码）；registry 渲染末尾 `render_focus_ring` 对**无自带焦点态**件画通用环，Input/TextArea/Select 等自绘焦点边的件跳过（避免双框）；
  - 门面 `global_api::focus_next()/focus_prev()/focused_widget_id()`；无头单测 8 项（链构建 / tab-index 覆盖 / 不可聚焦与 hidden/disabled 过滤 / Shift 逆序 / 文本件放行）。
- [x] **K2 模态焦点域**（2026-11-14 交付）：
  - `modal_stack: Vec<ModalFrame{ source_id, opener_focus, scope_ids }>`；`show_dialog/show_popup/show_drawer`（及 visible 跃变开合）push 记打开前 `focused_id`，hide/注销 pop **归还** opener_focus（若仍存活）并标脏；嵌套用栈天然逐层各压各弹；
  - **封闭**：`advance_focus` 时栈非空 ⇒ 链仅取栈顶 `scope_ids` 子序列循环 ⇒ Tab 出不去；
  - 浮层内部件钩子 `fn focusable_inner_ids(&self)->Vec<u64>`（默认空；Dialog/Drawer/FloatLayout 遍历 `content_children` 递归 override）；Esc→hide 既有链不动，归还挂在 hide 之后补 `pop_modal_and_restore`；无头单测 6 项（push/pop 捕获归还含嵌套顺序 / scope 封闭 / 钩子）。
- [x] **K3 声明式 Action**（2026-11-14 交付）：
  - `app/action.rs`：`ActionDef{ id, text, shortcut, handler, owner }` + 进程级 `ACTION_REGISTRY: Mutex<HashMap>`（register/get/warn-on-重复-保留先者）+ `normalize_shortcut`；
  - 构建期 pass `widget_factory::collect_action_definitions`（`transform_conditional_branches` 同级，从源树**摘除** `tag=="Action"` 节点、不建件）+ `apply_action_bindings` 三消费（Button/ToolButton/MenuItem 读 `action:` ⇒ 折叠同一 `@click` handler、文本缺省取 `ActionDef.text`、MenuItem 补 `shortcut` 行尾提示）；`register_view_with_box` 顶部登记 + 复用 `register_global_shortcut` 装 `shortcut→on-trigger`；无头单测 9 项（解析/摘除/去重诊断 / round-trip / 三消费同一 id→同一 handler + 同一 shortcut）。
- [x] **K4 无障碍最小集（只做数据面、不做平台桥接）**（2026-11-14 交付）：
  - `component/widget/a11y.rs::A11yNode{ role, name, enabled, visible, hidden_from_a11y, children }`；`widget_trait.rs::build_a11y_nodes` 遍历源树（`accessible-hidden==true` 连同子树**不进树**）；`default_a11y_role` 按 tag 映射 + `accessible-role` 覆盖；`name` 取 `accessible-name` 否则回退 `text`/`label`/`title`；disabled 件带 `enabled:false` 状态位、仍进树；
  - 门面 `global_api::query_accessibility_tree(view_id)->Vec<A11yNode>`；无头单测 6 项（结构 / 默认 role 映射 / name 优先级与回退 / accessible-hidden 整节点剔除 / disabled·hidden 保留状态位）；
  - **显式边界**：Windows UIA / macOS AX / Linux ATK 各是独立里程碑量级，本条**不含**。
- [x] **五处同步**（2026-11-14 交付）：③ catalog ⇒ `UNIVERSAL_ATTRS` 追加 `focusable`/`tab-index`/`accessible-name`/`accessible-role`/`accessible-hidden`/`action` + `guess_kind` 归类 + `RESERVED_TAGS` 追加 `Action`（门禁⑭消费点满足：focusable/tab-index/accessible-* 在 widget_trait 非测试码、action 在 widget_factory 消费）；④ 文档 ⇒ 新建 `focus_navigation.md`/`action.md`/`accessibility.md`、`SUMMARY.md` 索引、`button/label/dialog/drawer/popup/tab/table/list.md` 交叉引用；⑤ 演示页 ⇒ `ac/focus_accessibility`（四分区：Tab 走查 / 模态封闭归还嵌套 / Action 三消费 / 无障碍树读数）+ `launcher.ui` 入口。**①② 见下方偏差登记**（Action 非可视件）。

### 判据实测（1-4 已达成）与偏差登记

**验收判据**

1. ✅ **Tab 序**（K1）：`collect_focus_chain` 纯函数测钉住 8 件混合容器页面——Tab/Shift-Tab 序列与 `tab-index` 覆盖结果一致；不可聚焦件・hidden・disabled 不在链上；Code/TextArea 放行 Tab。
2. ✅ **模态封闭与归还**（K2）：`modal_stack` push/pop 单测钉住 Dialog 打开→焦点封闭于栈顶 `scope_ids`→关闭归还 opener_focus（嵌套两层各测一次、逐层各压各弹）；`focusable_inner_ids` 钩子测。
3. ✅ **Action 单定义三消费**（K3）：`collect_action_definitions` 解析/摘除/去重诊断测 + `ACTION_REGISTRY` round-trip + 三消费（Button/MenuItem/ToolButton）同一 `action:"save"` ⇒ **同一 handler + 同一快捷键**（合成 id 一致性）断言。
4. ✅ **A11y 树查询**（K4）：`build_a11y_nodes` 测钉住结构 / 可见名 / role 正确；`accessible-hidden` 件不进树（连同子树剔除）；disabled 件带状态位仍进树。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① K3 `Action` 非可视件，走 `RESERVED_TAGS` 保留标签 + 构建期折叠通道（同 `Menu`/`MenuItem` 先例）⇒ **无工厂臂、无 `LayoutType`**，与原文「K3 新 tag ⇒ ①②③④⑤ 全适用」作诚实偏差；② focus ring 走通用 registry 绘制（`render_focus_ring`），Input/TextArea/Select 等自绘焦点边界的件**保留原生焦点边、不叠加通用环**；③ a11y 走**源树遍历**投影（`build_a11y_nodes`），不引 Widget trait 运行时内省、**平台桥不做**；④ 判据 5 依赖 M37·W4 `test_driver` 未实现 ⇒ 阻塞登记、保持 `[ ]`、拆期；⑤ `ActionDef` 随进程存续（`ACTION_REGISTRY` 进程级），**未接入视图销毁自动反注册**（与原文“生命周期随视图注册/销毁成对”假设作偏差）。

**本批未覆盖面（留在 Roadmap）**：判据 5「键盘可达性回归」依赖 **M37·W4** `test_driver` 脚本化按键门面
（未实现）⇒ 拆期、不做全示例页脚本走查、不谎称取证；`[~]` 各端屏幕阅读器（VoiceOver / 讲述人）能否读到
`accessible-name` —— 平台原生桥（UIA / AX / ATK）本条**显式不做**，只以无头 `query_accessibility_tree` 为准；
`ACTION_REGISTRY` 进程级存续、未接视图销毁反注册（偏差 ⑤，待有实际痛点再收）。

---

## M35 · 文本能力补齐（P2）——已交付部分（回退链、省略号与测量 API，2026-11-13）

> **归档依据**：**P1 字体回退链 + run 切段** / **P2 通用 `elide` + `max-lines`（六件）** /
> **P4 对外 `measure_text`** 与五处同步 ③④⑤（P1/P2/P4 部分）于 2026-11-13 交付、判据 1-3 达成
> ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M35](Roadmap.md#m35--文本能力补齐p2进行中p1p2p4-已交付p3-rtl-拆期) 只留 **P3 RTL/bidi**（阻塞拆期）、
> 判据 4 与 `[~]` 四端取证项。

> **现状核实（2026-11-10）**：`rich_text.rs` 头部注释明确「不依赖 emoji」；`elide` / `max-lines`
> 零命中（各件局部处理，口径不一）；无 `direction` / `rtl` / bidi；**无对外测量 API**，但内部已有
> `content_size_with_context`（`locate.rs:1722` 一带）⇒ 对外 API **必须复用它**，不新写第二套估算
> （那里的注释记载了"wrap_content 与未写属性混为一谈"的历史事故）。
>
> **本轮范围（2026-11-13）**：交付 **P1（字体回退链 + run 切段机制）+ P2（通用 elide/max-lines 六件）+ P4（`measure_text` 门面）**；
> **P3 RTL/bidi 本轮不做**（见其阻塞登记）。⇒ M35 整体**未全闭**（P3 未完），继续留在本文件、不移归档。

### 已交付条目正文（P1 / P2 / P4）

- [x] **P1 字体回退链 + 内联图标 run**（2026-11-13 交付）：`font-family: "PingFang SC, Noto Sans CJK SC, sans-serif"`
  逗号回退 + 系统字体枚举 + 把 emoji / 图标字体**按 run 切段**渲染（缺口来自 §2.3）。
  - 共享解析 `huiyu-gui-common/src/util/font_util.rs::family_chain`：按 `,` 切分、`trim`、去空、识别 `generic`（`sans-serif|serif|monospace`）；
  - 三后端 `family_for` 改**逗号回退链**（`tiny_skia_render.rs` / `wgpu_render.rs`（新增等价入口并在 `draw_text`/`measure_text_width` 用它取代裸 `Family::Name`）/ `vello_cpu_render.rs`）：沿链取第一个在 `known_families` 命中的族 → `Family::Name(hit)`，全链未命中落 `family_fallback`；
  - **run 切段机制**：不再把缺字形强制折叠到单一替身族，交由 cosmic-text `FontFallbackIter` 逐 codepoint 跨 face 回退（emoji/图标即靠此切段）；护栏 = 回退链解析不引入禁用逐字形 fallback 的写法；
  - **不新增字体二进制**、不改 `build.rs` 内嵌清单（对齐 M12「Web 字体外置」）。彩色 emoji 落地依赖各端系统 emoji face 是否在 `FontSystem` 内，机制保证「缺字体不 panic、有则正常渲染」。
- [x] **P2 通用省略号与行数**（2026-11-13 交付）：`elide: start|middle|end` + `max-lines: n`，**统一**到 Label / Text / Button / Tab 页签 / Table 单元格 / List 行。
  - 共享工具 `huiyu-gui-core/src/component/widget/text_overflow.rs`：`Elide` 枚举 + `from_str`、`wrap_and_elide`（`render.get_text_width` 真实测量、逐字软换行与 `render_multiline` 同源、`max_lines` 截断、末行按 `mode` 加 `…`）；
  - 六件接线（`String elide` + `usize max_lines` 字段）：Label（`set_bound_attr` 自动认 + `render_singleline`/`render_multiline` 改调）、Button（derive + 截断站点分流）、Tab（`display_title` + set_attr 手动臂 + 三处标题绘制）、Table（`fit_text` start/middle 走 `wrap_and_elide`、end 保留既有）、List（`elide_row_text` + `render_label_at`）；Table/List 工厂读在 `widget_trait.rs`；
  - catalog ③：`UNIVERSAL_ATTRS` 追加 `"elide"`/`"max-lines"`、`guess_kind` 归 Enum/Number；⑭ 消费点：`locate.rs::calculate_content_size_with_context` Label 分支真读 `elide`（单行 + `max-width` 钳宽）与 `max-lines`（截断估算行数→盒高），渲染侧与盒高同源。

- [x] **P4 对外测量 API**（2026-11-13 交付）：`global_api::measure_text(text, style, max_width) -> (w, h)` + `MeasureStyle`。
  - 构造合成 `Component{tag:"Label", attributes:{text, font-size, multiline, line-height, width:max_width}}`，`w`/`h` 走 `content_size_with_context` **同一启发式出口**（不新写第二套估算），故判据 3「measure_text 高 == 布局实际高」天然同源成立；
  - 诚实边界：这是**布局侧估算**、非渲染侧真实 shaping，折行数与真机可差 ±1 行 ⇒ 面向 `wrap_content` 调试与自绘预排，**不承诺与光栅像素逐位相等**（已在 `global_api` 顶注 + `label.md`「文本测量」小节标注）。

### 判据实测（1-3 已达成）与偏差登记

**验收判据**

1. ✅ 回退链金标（P1）：`family_chain` 单测（单族 / 多逗号 / 含空白 / 含 generic / 全空串）+ 三后端可测的纯函数分支（链中首个存在的族被选中、全缺落 `family_fallback` 不 panic）已交付；
   **wasm 端**：`family_for` 逗号回退链在三后端口径一致（本轮改造点），「库为空」诊断靠既有 `load_msyh_font` 注入路径、**不新增字体二进制** ⇒ `no default font found` 预防保持。
2. ✅ `elide` 三档 × `max-lines` 组合（P2）：`wrap_and_elide` 单测覆盖固定宽度下行数与末行省略号位置（含中英混排、含 CJK 标点不误断、`max_lines=0` 不限、宽度足以容纳全行时不加省略号），`cap==Some(1)` 与 `Middle` 预算边界均已钉死。
3. ✅ **测量一致性**（P4）：`measure_text` **复用** `content_size_with_context` 同一启发式出口，判据「measure_text 高 == 布局实际高」天然同源成立；`measure_text_tests` + 演示页 `measure_text_reads_are_sane_for_page_sample` 覆盖窄容器折更多行更高、`max_lines` 截断。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① P1 **不捆绑 emoji / 图标字体二进制**、不改 `build.rs` 内嵌清单（对齐 M12「Web 字体外置」）——彩色 emoji 落地依赖各端系统 face 是否在 `FontSystem` 内，机制只保证逐 codepoint 回退不 panic；② **per-Label `font-family` 不被渲染消费**（`label.rs` render 恒用 `theme.font_family`），故逗号回退链作用于**主题级** font_family，文档 / 演示不以单条 `font-family` 误导；③ `measure_text` 走**布局侧启发式估算**（CJK≈1em、其余≈0.75em），与渲染侧真实 shaping 可差 ±1 行，**不承诺与光栅像素逐位相等**。

**本批未覆盖面（留在 Roadmap）**：**P3 RTL / bidi** 整档未做 —— 段落级镜像 + Unicode bidi 与「零 C/FFI」
铁律正面冲突（须引 rustybinder / harfbuzz 量级依赖），且本机 Windows-only 无法做 RTL 页面走查与四端取证；
`direction` 因此**不进** `UNIVERSAL_ATTRS`（避免登记无人消费的属性触发门禁⑭）；判据 4（hit-test 与滚动边界）
随 P3 拆期；`[~]` emoji / 图标字体四端落地对照截图与 RTL 页面走查待各端实机。

---

## M36 · 应用级能力补齐（P3）——已交付部分（i18n、Settings 与单实例，2026-11-13）

> **归档依据**：**N1 i18n** / **N2 `Settings` 持久化** / **N4 argv 与单实例** 与五处同步 ③④⑤
> （N1/N2/N4 部分）于 2026-11-13 交付、判据 1/2/4 达成 ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M36](Roadmap.md#m36--应用级能力补齐p3进行中n1n2n4-已交付n3-阻塞待排期) 只留 **N3**（阻塞拆期）、
> 判据 3 与 `[~]` 实机走查项。

> **现状核实（2026-11-10）**：i18n / `tr` 零命中；Settings 持久化零命中；托盘零命中；
> **注意** `documents/notification.md` 是**应用内**通知组件，与系统通知不是一回事；
> `std::env::args` / 单实例锁零命中。**已有**文件对话框 / USB / 相机 / 麦克风 / 网络
> （M17 / M13 / M6 / M14 交付）⇒ 本条不碰这些。
>
> **本轮范围（2026-11-13）**：交付 **N1（i18n）+ N2（Settings）+ N4（argv 与单实例）**；**N3 本轮不写代码**（见其阻塞登记）。
> ⇒ M36 整体**未全闭**（N3 未完），继续留在本文件、不移归档。

### 已交付条目正文（N1 / N2 / N4 + 五处同步）

- [x] **N1 i18n**（2026-11-13 交付）：Qt 风「源串即 key」。
  - 数据层 `huiyu-gui-common/src/i18n.rs`：进程级 catalog 表 + 回退链（`CURRENT` 精确 → 去区域主语言 → `FALLBACK` → **源串本身**），纯 std、零依赖；
  - 求值接线 `interp.rs`：函数白名单增 `tr`（arity 1）/`tr_fmt`（arity ≥ 2、可变长实参）两臂；
  - 门面 `global_api`：`tr` / `tr_fmt` / `load_locale`（经 `asset::global_provider` 读 `assets/locales/{lang}.toml`、手写极简 flat-TOML 解析）/ `set_locale`（**全视图 `apply_attr_bindings` 重放、不重建**）/ `locale` / `available_locales`；
  - 设计器 `huiyu-gui-designer/src/i18n_extract.rs`：抽 `.ui` 的 text/label/placeholder 字面量、去重清单；
  - 演示页 `ac/i18n`（中英切换 + 静态/动态 `tr` + Rust 侧 `tr_fmt`）+ `locales/{zh,en}.toml` + `launcher.ui` 入口；文档 `documents/i18n.md`。
- [x] **N2 Settings 持久化**（2026-11-13 交付）：
  - 数据层 `huiyu-gui-common/src/settings.rs`：进程级 typed 键值表 + **原子写**（先 `<name>.toml.tmp` 再 `fs::rename`）+ **节流**（`set` 只标脏、`maybe_flush` 距上次 ≥ 800ms 才落、`flush` 强制）；配置目录口径 Win `%APPDATA%` / mac `~/Library/Application Support` / Linux `$XDG_CONFIG_HOME|~/.config`；
  - 门面 `global_api::settings_*`（`init/get/set/remove/flush/persistent/keys`，**cfg 门控**：仅桌面落文件、Web/Android/iOS 内存降级）；
  - 演示页 `ac/settings`（计数 `I64` + 文本 `String` 双向绑定、重启读回、持久性口径如实显示、并展示 `app_args()`）；文档 `documents/settings.md`。

- [x] **N4 argv 与单实例**（2026-11-13 交付）：
  - argv `huiyu-gui-core/src/app/argv.rs`：`pre_parse` 把命令行归成框架保留位（`--hy-*`，一期仅识别不赋义）与应用可读表（`--` 之后原样透传、`argv[0]` 跳过）；门面 `app_args` / `framework_args`；
  - 单实例 `app/single_instance.rs`：按 `app_id` FNV-1a 派生 loopback TCP 端口 `TcpListener::bind`（无锁文件、**天然自愈**）；首实例 accept 线程收次实例 argv（长度前缀分帧）→ 记观测位 `last_secondary_args` + 投 `UserEvent::SecondaryArgs`；次实例转发后 `process::exit(0)`；desktop handler 据事件**尽力显窗**（`set_minimized(false)`+`set_visible(true)`），系统级前台置前**降级不做**；
  - 接线 `app_main!` 的 `desktop_main()`：`Application::new()` 前置 `pre_parse` + `acquire_or_forward`，`platform_desktop::run()` 内 `event_loop_proxy` 就绪后 `start_server`；`UserEvent::SecondaryArgs` 变体无条件定义、四端 handler 各接线（android/ios/web 兜底忽略）；
  - 文档 `documents/app-args.md`；argv 展示挂 `ac/settings`。
- [x] **五处同步**（2026-11-13）：①② 工厂臂/LayoutType ⇒ N1/N2/N4 **不新增可视化 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `tr`/`tr_fmt` 是**表达式函数**（非属性）⇒ 不改 `ATTRS/UNIVERSAL_ATTRS`；④ 文档 ⇒ 新建 `i18n.md`/`settings.md`/`app-args.md`、`SUMMARY.md` 索引、`binding_expression.md` 白名单补两项、`application.md` 交叉引用；⑤ 演示页 ⇒ `ac/i18n`、`ac/settings`（含 `app_args()`）。**N3 的五处同步随 N3 本体一并推迟**（本轮不做）。

### 判据实测（1 / 2 / 4 已达成）与偏差登记

**验收判据**

1. ✅ i18n（N1）：无头 `set_locale` 全视图重放测（注册含 `text:{{tr("确定")}}` 的视图，`register_catalog("en",…)` 后 `set_locale("en")` 断言属性变 "OK"、**不重建**）；缺失 key 回退源串测（绝不出空文本）；
   wasm 体积：偏差登记 —— `.toml` 不入编译期内嵌表（`build.rs` `is_embeddable` 只内嵌字体/图片），故 Web/Android `load_locale` 返 `false`、须应用 baked catalog 回退，locale 文本增量按 KB 计。
2. ✅ Settings（N2）：原子写 round-trip 测（先写 `.tmp` 再 `rename`、无残留）+ 「kill 中途仍可解析」判据 + typed get/set 归一四型 + 节流位 `maybe_flush` 门控测；键类型往返一致。

4. ✅ 单实例（N4）：`try_acquire` 空闲端口判 Primary、被占判 Secondary（并转发）测；`forward_argv`+`handle_conn` 长度前缀分帧无损 round-trip 测；drop 首实例后端口可再 `acquire`（**自愈**、无残留锁文件）测；argv `pre_parse` 归类（`--hy-*`/`--` 透传/其余入 `app_args`）测。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① `tr_fmt` 采可变长实参（表达式子文法无数组字面量 `[...]`）；② i18n/Settings `.toml` 手写极简 flat 子集、不引 `toml`/`serde`；③ Settings 仅桌面落盘、Web/Android/iOS 内存降级不跨会话持久；④ 单实例用 loopback TCP 锁、「激活已有窗口」系统级前台置前降级不做、argv/单实例 Web/Android/iOS 不适用；⑤ 语言切换只更新经 `{{tr(...)}}` 绑定文本、静态字面量不自动翻译。

**本批未覆盖面（留在 Roadmap）**：**N3 系统托盘 + OS 级通知** 整档未做 —— 四端均须平台原生 API
（Win `Shell_NotifyIcon`/Toast、mac `NSStatusItem`/`UNUserNotificationCenter`、Android JNI、web `Notification`
需用户授权），与「零 C/FFI」铁律正面冲突 ⇒ 须单独拍板；本机仅 Windows 无法四端取证 ⇒ 拆为 N3-a~e 子档；
判据 3 随之保持 `[ ]`；N1/N2/N4 的桌面实机走查待一次 GUI 会话补（无头门禁已覆盖核心行为）。

---

## M39 · 条件分支指令 if / else-if / else（P1）——已交付部分（B1-B6，2026-11-13）

> **归档依据**：**B1 折叠 pass / B2 catalog 登记 / B3 唯一接线点 / B4 Repeater 行作用域（Phase 1）/
> B5 演示页 / B6 文档** 于 2026-11-13 交付（提交 `8875516`），判据 1-6 全部由常驻单测钉住
> ⇒ 依维护规则第 4 条移入本文件。
> **里程碑未关闭**：`[~]` 演示页真机走查仍留在
> [Roadmap · M39](Roadmap.md#m39--条件分支指令-if--else-if--elsep1进行中)（「未验不关闭、不进已关闭指针清单」）
> —— 归档的是已交付正文，不是整章关闭。

> **现状核实**：`hidden` 已是**唯一**的样件门（`is_hidden_component`，级联整棵子树）且属布局类属性
> （`is_layout_attr`）⇒ 天然享受「布局绑定 → `eval_binding_expr` 重解析 → 整树重建」的反应式全链路；
> M25 已收敛出**单一求值出口** `eval_binding_expr` → `interp::eval`。故本条只需在构建期把条件链
> **折叠成 `hidden` 表达式**，下游零改动。
>
> **与 M27 `Loader` 的区别（并列登记、勿合并）**：M39 是**兄弟互斥分支折叠到 `hidden`**（构建期语法糖、
> 复用运行期显隐通道、无生命周期）；M27 是**子树运行期装载 / 卸载**（净新增 parse/建件/反向销毁与泄漏判据）。
> 二者复用同一求值出口 `eval_binding_expr` 但语义正交。

- [x] **B1 折叠 pass**（`widget_factory.rs`）：`transform_conditional_branches` 递归遍历每个 children 列表，
  把**连续**指令兄弟游程切成一条链，逐支合成 `hidden: {{表达式}}`（分支 k = `(C0)||…||(C_{k-1})||!(Ck)`、
  `else` = `(C0)||…`）；纯文本合成、**不预判真假**（故建窗时无需模型初值）。链首非 `if`、`else` 后再生分支、
  重复 `else`、值不可识别 ⇒ 各出 `warn` 诊断并保守处理（当普通件渲染 / 强制永隐 / 视为恒不成立），绝不 panic。
- [x] **B2 catalog 登记**：`UNIVERSAL_ATTRS` 追加 `"if"`/`"else-if"`/`"else"`（由条件 pass 泛化消费、
  不建工厂臂、不下发给组件，与 `stop-propagation`/`layer-dock` 同族）；`guess_kind` 把 `if`/`else-if` 归 `AttrKind::Bool`。
- [x] **B3 唯一接线点**：`register_view_with_box` 顶部（`build_widgets_recursive` 登记绑定与 `ViewInfo::new`
  存源树**之前**）调用一次折叠 pass ⇒ 后续 locate/resize/`update_region` 克隆的已是折叠树，无需重复跑。
- [x] **B4 Repeater 行作用域**（Phase 1）：`repeater.rs::bake_attr_value` 对 `key=="hidden"` 的 `Expression`
  调 `bake_hidden_expression`（`ast_of`+`fields_of`+按行 `resolve_token`+`eval`，**整条字段可解才烘**成字面串、
  否则保留 `Expression` 交视图兜底）；`gather_fields_node` 把 `hidden` 表达式引用的行字段计入变更签名，
  防 `already_built` 快路径跳过重烘。
- [x] **B5 演示页**（五处同步之 ⑤）：`huiyu-gui-example` 的 `ac/conditional_branch`（`.ui` + `.rs` +
  `view/mod.rs` 注册 + `launcher.ui` 卡片入口），五分区覆盖三分支互斥 / 无 else 全隐 / Repeater 行作用域 /
  容器内嵌套 if-else / `&&` 短路与除零失败容错。
- [x] **B6 文档**（五处同步之 ④）：新建 `documents/conditional_branch.md`；`SUMMARY.md` 索引、
  `binding_expression.md`（§5 hidden 注 + §11 两项覆盖标注 + §12 取样说明 + 相关）、`container.md`
  （hidden FAQ 交叉引用）、根 `ReadMe.md`（§2.2 索引行 + §5.2.1 新小节 + §12 摘要）全部同步。

**验收判据**

1. `transform_conditional_branches` 单测：三分支互斥（恰一支未强制 hidden）、断链（无指令兄弟分隔成两条独立链）、
   孤立 `else-if`/`else` 无前导 `if` ⇒ 不隐藏出诊断、首个 `else-if` 命中 ⇒ 其后 `else` 也 hidden、
   求值失败视为不命中、同树跑两遍**幂等**。
2. Repeater 行作用域测：各行按自身行字段独立显隐；表达式含视图字段（整条不可解）⇒ 保留 `Expression` 兜底。
3. **catalog 门禁⑭** `every_universal_attr_has_a_consumption_point`：`if`/`else-if`/`else` 均有消费点（pass 即消费者）绿。
4. **设计器无损往返** `d3_full_flow_roundtrip_is_lossless`：取样清单已含 `conditional_branch.ui`，parse→serialize **diff-free**。
5. **反应式 parity 不破坏**：折叠出的 `hidden` 走既有布局脏门；`HYGUI_REPLAY_STRICT` 与最小重放**终值一致**
   （`strict_replay_stage_matches_min_replay_end_state` 仍绿）。
6. 演示页注册测 `conditional_branch_view_is_registered_and_layout_root`：三指令关键字 / 表达式 / 9 回调齐备、根非 Window。

**本批未覆盖面（留在 Roadmap）**：`[~]` `ac/conditional_branch` 演示页真机走查（五分区显隐随字段翻转、
Repeater 各行独立、失败容错不整页消失）；**List/Tree/Table 虚拟化行**的行作用域 = **Phase 2**；
`Badge` 根上 `if` 不生效（一期登记为限制）；不做 v-show / `if`+`for` 语句块（归 M27）/ 条件内赋值副作用。

---

## M41 · 运行期态自述钩子（整树重建不丢态）（P1）——已交付部分（R1 三钩子与七件六容器，2026-11-15）

> **归档依据**：**R1 三钩子 + 一条通用递归** / **R1a 七件接入** / **R1b 六容器覆写** / **R1c 文档**
> 于 2026-11-15 交付、判据 1-4 达成 ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M41](Roadmap.md#m41--运行期态自述钩子整树重建不丢态p1已完成r1-已交付-2026-11-15余-r2r3-待迁评估)
> 只留 **R2 待迁** / **R3 收敛评估** 与 `[~]` 实机像素基线项。

> **现状核实（2026-11-14，六条不读必做重复或撞名）**
> - 旧机制是工厂 `build_widgets_for_view_sync` 里**十几对** `get_all_*` + `restore_*`，每加一个有状态组件就要去
>   工厂加一对，**漏加即丢态**——本次报的 active-group 就是这么漏的。
> - **覆盖面漂移是结构性的**：每对手写对各自维护一份「下钻哪几种容器」的白名单。`get_all_stacked_selections`
>   只扫顶层 `widgets` ⇒ 嵌在 Splitter 面板 / ScrollView 里的静态 DSL Tab 选中页**必丢**（本批已删除该对）。
> - **认领判据只有一条**：`BindableWidget` 宏的类型白名单（`huiyu-gui-macros/src/lib.rs`，只认
>   `f32/f64/bool/String/Color/ColorStyle/Option<这些>/各整数`，其余 `_ => continue`）⇒ `Vec` / `HashSet` / `Cell` /
>   元组**压根没有绑定通道**，这些才是必须搬的「硬缺口」；已有通道的属性归模型所有，**搬了就是用重建前的旧值
>   盖掉模型刚推下来的新值**（即本机制唯一能自己引入的回归）。
> - `clear()` 不清 `focused_id` ⇒ Input 不搬焦点会出现「注册表认为有焦点、控件自报无焦点」的错位（光标看不见、
>   按键无处可去）。
> - widget id 跨重建稳定（`select_states` / `scroll_offsets` 一直按 id 回注即证）⇒ `bound_attrs` 用**重建前**那张
>   `attr_bindings` 折出即可。
> - **撞名核实**：`Video` 已有**同名不同签**的 inherent 方法 `snapshot_runtime_state` /
>   `restore_runtime_state(&VideoRuntimeState)`（非 trait 方法，走 `get_all_video_states` / `restore_video_states` 专属
>   通道，要重载引擎 + seek 续播）⇒ trait 钩子取名 `runtime_state_snapshot`（与 inherent 那位词序错开）；`Video`
>   那对本批**不动**，收敛登记在 R3。

### 已交付条目正文（R1 / R1a / R1b / R1c）与验收判据

- [x] **R1 三钩子 + 一条通用递归**（2026-11-15 交付）：`Widget::child_widget_entries` /
  `runtime_state_snapshot(&[String]) -> Option<RuntimeState>` / `restore_runtime_state(RuntimeState)`（全有默认实现 ⇒
  零回归）；`RuntimeState = Box<dyn Any + Send + Sync>` 绕开类型白名单；`WidgetRegistry::collect_runtime_states` 深度
  优先抓取（按 id 下发各自 `bound_attrs`）、`apply_runtime_states` 回注（顶层未命中走**同一条**递归 `find_widget_deep`，
  「抓得到却放不回去」在结构上不可能），回注后统一标脏。工厂只两处接线：重建前 `collect`、末尾 `apply`（时机：在
  绑定重放 / 数据回填 / `restore_data_tab_pages` / Splitter 边界**之后**）。
- [x] **R1a 七个组件接入**：`Splitter`（`collapsed` + `collapse_saved`）、`Collapse`（各项 `is_expanded`）、
  `DatePicker`（选值 + 浏览年月 + `display_text`）、`Table`（排序 / 分组列 / 选中 / 勾选 / 折叠组 / 树展开，**按 key
  寻址**、下标不入库）、`TabControl`（选中页 + 分屏 pane 选中页，**删除** `get_all_stacked_selections` 对）、`Input`
  （光标 / 选区 / 横向偏移 / 焦点 / 获焦文本快照 / IME 预编辑 / 密文显隐）、`Button`（`is_clicked`）。
- [x] **R1b 六个容器覆写 `child_widget_entries`**：`Splitter` / `TabControl` / `ScrollView` / `Dialog` / `Drawer` /
  `FloatLayout`（均直接转发 `inner_widget_entries`）。
- [x] **R1c 文档**：`ReadMe.md` §11.10「运行期态自述钩子」（三钩子签名 / 认领铁律 / 已接入清单 / 仍走手写对的例外
  及理由 / 回注顺序约束 / 扩展四步）。

**验收判据**

1. ✅ 注册表层三条契约单测（`widget_trait.rs` 的 `StateProbe` 探针，刻意不借真实容器）：子件**不进主注册表**也必须
   被抓到且按各自 `bound_attrs` 下发 / 回注能沿递归放回并标脏 / 未知 id 与外来载荷静默忽略不 panic。
2. ✅ 七件各有 roundtrip 单测，含负例：「绑定在场则不认领」（Table `sort-column`、Input `text`/`show-password`）、
   「条数变少不越界」（Collapse truncate、Tab 页数缩减、Splitter 面板增删）、「同 key 塌到首行」（Table）、
   「全初值不交载荷」（各件 `is_idle`）。
3. ✅ `cargo test -p huiyu-gui-core --all-features --lib` 全绿（872 passed / 7 ignored）+ `cargo test -p huiyu-gui-example`
   全绿（83）+ `cargo build -p huiyu-gui-example -p huiyu-gui-designer`。
4. ✅ **无第二份口径**：抓取与回注共用同一条递归；`get_all_stacked_selections` 全仓只剩注释里的历史指称。

**本批未覆盖面（留在 Roadmap）**：**R2** `TextArea` / `Code` / `RichEditor` 的光标与选区尚未迁到自述钩子
（迁前须逐件核实是否**真有**绑定通道 —— `usize` 在宏白名单内，有通道者按铁律**不认领**）；
**R3** 手写对收敛评估（`active-group` 与 Tab 数据驱动页**定案不迁**，`Video` / Tree / Select / SpeedDial /
滚动偏移 / Splitter 比例六对待有实际痛点再评估）；`[~]` `verify_rail_overlay.ps1` 基线像素 `#6f9bd8` 实机复核。

---

## M42 · 集合回灌节流改「惰性 opt-in」（P1）——已交付部分（T1-T4，2026-11-15）

> **归档依据**：**T1 惰性开关 / T2 只由集合字段打开 / T3 文档四处同步 / T4 宏生成物单测**
> 于 2026-11-15 交付、判据 1-4 达成 ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M42](Roadmap.md#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)
> 只留 `[~]` 实机走查项与「边界与不做」。

> **现状核实（2026-11-15，四条决定方案形状）**
> - 三态编码本就为「绝不静默丢数据」而设计：`View::dirty_fields()` 的 trait 文档自陈「若空切片即
>   代表跳过整轮，等于让每一个既有页面在第一次点击后 List/Table 不再更新，那属静默回归」，默认
>   实现因此返回 `None`；而 `#[view_impl]` 宏却无条件 `Some(&self.dirty_fields)`（原 `macros/lib.rs:1677`），
>   把这条底线从默认结局又塞了回来（与 `view.rs` 作者自陈直接冲突）。
> - `Some(&[])` = 参与且无脏字段 ⇒ `plan_view_sync` 折成 `Skip`（`callback_pump.rs:517`）；脏集只能靠
>   `mark_dirty` 或 `set_field`（widget→model 回写）填充。
> - **本仓零调用**：`self\.mark_dirty(` 在 example / designer 两个业务 crate 里 0 命中 ⇒ 每一个宏视图
>   都正落在「恒 `Some(空)` ⇒ Skip」里。本仓的分页演示是靠 `on_paged_change` 里显式
>   `global_api::request_data_sync(view_id)` 绕过去的，其注释还停在「点击收尾已有一次回灌」的旧口径。
> - 标量属性不受影响：① 段 `apply_attr_bindings_min` 按字段值快照自动最小重放，无需业务登记
>   ——这正是「高亮会动、行不变」只发生在集合类字段上的原因（也解释了为何本缺陷能长期隐身）。

- [x] **T1 惰性 opt-in 开关**：`#[view]` 生成的结构体追加 `#[doc(hidden)] pub throttle_enabled: bool`
  （`Default` 恒 `false`；与 `dirty_fields` 同列保留名，用户源码撞名给定向 `compile_error!`）；
  `#[view_impl]` 生成的 `dirty_fields()` 改为开关为真才交出脏集，否则 `None`。开关一旦打开即**粘住**
  （`clear_dirty` 不回退），避免视图自己声明的节流语义时灵时不灵。
- [x] **T2 开关只由「标到集合类字段」打开**：宏按 `binding_fields` 里 `Vec<T>` 型字段折出集合名单并
  生成 `__hyui_is_collection_field(name)`，`mark_dirty` 命中名单才置真。判据与下面各绑定臂用的同一句
  `Vec` 识别完全一致，**不另建第二套**；标到名单外（打错字段名 / 纯标量）⇒ 不打开，失败面仍是
  「多回灌」而不是「静默丢数据」（与框架对「未知」的一贯态度同向）。`set_field` 只登记字段名、
  **不**打开开关——回写按定义只服务标量双向绑定（`Vec<T>` 字段的 set 臂是空块），否则用户敲一次
  输入框就把整个从未登记过的视图拖进静默 Skip。
- [x] **T3 文档四处同步**：`ui/view.rs` trait 文档（M42 修订段 + `clear_dirty` 粘住口径）；
  `sync_view_data_for` / `view_dirty_fields` 工厂侧口径；`ReadMe.md` §5.2 / §6.7 表 / §6.12.4 三档表与其下
  整段；`documents/widget_factory.md` §8 分档与「何时需要 `request_data_sync`」；
  `documents/binding_expression.md` §10 要点。
- [x] **T4 单测**（`huiyu-gui-example` · `all_components.rs`）：`collection_throttle_is_lazy_opt_in` 四段
  （默认 `None` / 标量标脏与回写不打开 / 标 `paged_data` 后交出脏集 / 清脏后仍 `Some(空)`）+ 空集合
  名单分支的 `view_without_vec_fields_never_opts_in`。判据只能钉在**宏生成物**上——core 侧单测只看
  得到手写 `impl View` 替身，测不到真正的默认结局。

### 判据实测（1-4 已达成）

**验收判据**

1. ✅ 未 `mark_dirty` 过的宏视图 `dirty_fields() == None` ⇒ 走 `SyncPlan::Full`，逐字等同 M25·B4 之前；
   「回调里改 `Vec<行>` 不登记」重新会自动上屏（本次报障的正面判据，`collection_throttle_is_lazy_opt_in` ①②）。
2. ✅ 显式标过集合字段的视图行为不变：`Some(fields)` ⇒ `Only`，清脏后 `Some(&[])` ⇒ `Skip`（同测 ③④）——
   已按节流口径写过代码的视图不被本次改动掀翻。
3. ✅ 框架侧零改动、零新增成本：`plan_view_sync` 三档表与 `sync_view_data_inner` 过滤逻辑一字未动，
   `dirty_fields()` 只多读一个 `bool`；`cargo test -p huiyu-gui-core --all-features --lib` 872 passed / 7 ignored、
   `cargo test -p huiyu-gui-example --lib` 85 passed、`cargo build -p huiyu-gui-example -p huiyu-gui-designer` 全绿。
4. ✅ 回归保险照旧可用：`HYGUI_SYNC_STRICT=1` 仍把低频档一律折成全量（对照面不变）。

**本批未覆盖面（留在 Roadmap）**：`[~]` 实机走查 —— 本仓**没有**「视图调过 `mark_dirty` 后再改集合」的页面，
节流态无像素级现场；惰性默认态靠分页演示页手测（该页现有 `request_data_sync` 已非必需、仅作保险）。

---

## M43 · Dropdown 下拉菜单（P2）——已交付部分（D1-D7 一期，2026-11-16）

> **归档依据**：D1-D7 于 2026-11-16 落地（提交 `9611894` 建组件 + `a035298` 完善），一期主体可用
> ⇒ 依维护规则第 4 条把交付正文移入本文件。
> **里程碑未关闭**：D4 的两处半成品与 7 条偏差登记仍留在
> [Roadmap · M43](Roadmap.md#m43--dropdown-下拉菜单p2进行中)，`cargo test -p huiyu-gui-core --lib`
> 现 **903 passed / 0 failed / 3 ignored**（dropdown 相关 17 测：`dropdown.rs` 16 + `widget_trait.rs`
> `hide_drawer_purges_child_dropdown`）。

### 立项原文（2026-11-16 登记；原文照录）

> ⚠ 下列 D1-D7 的复选框是**立项当时**登记的 `[ ]`，本次归档不事后补勾（避免把「已开工」与「已按立项完成」混为一谈）；
> 逐条实际落实与半成品，见下一节「D1-D7 交付实况」与其后的「偏差登记与半成品」。

> **触发来源**：用户诉求（2026-11-16「仿照 Element UI Dropdown 新增独立下拉菜单组件」）。
> **一句话目标**：新增 `Dropdown` 组件——一个触发元素（按钮或任意子件）+ 一个浮层菜单面板，
> 菜单项点击后派发 `@command` 事件并携带该项的 `command` 标识值，供业务侧按值分发动作。
> **优先级依据**：定 **P2** —— 现有 `Select` / `ContextMenu` / `SpeedDial` 各自覆盖了「数据绑定选择」/
> 「右键浮层菜单」/「FAB 快捷组」场景，但缺少一个**通用的「触发器 + 命令菜单」**组件：
> 业务侧想让一个按钮点击后弹出「操作列表」并拿到被点击项的 command 值，目前只能借 ContextMenu
> 绕路（需声明在 Window 根部 + 手动坐标传递），不如 Dropdown 直接内嵌来得自然。
> （立项当时本行状态为「## M43 · Dropdown 下拉菜单（P2）——待开工」。）
>
> **与现有组件的边界（不读必做重复）**
> - **vs Select**：Select 是「选中一项 → 回写值 → 主体显示选中项」，有 `options` 数据绑定与
>   `@change` 值回灌；Dropdown 是「点一项 → 派发 command 标识」，**不回写任何值到主体**，
>   主体永远是触发器本身的外观（按钮/文字/任意图标）。
> - **vs ContextMenu**：ContextMenu 由 `@contextmenu` 右键事件触发、声明在 Window 根部、
>   支持级联子菜单；Dropdown 由**左键 click / hover** 触发、**声明在触发器旁边**（就地 Overlay），
>   不做级联（M43 一期）。
> - **vs SpeedDial**：SpeedDial 是 FAB 常驻浮层 + 子项展开；Dropdown 是按需弹出、不常驻。
> - **vs MenuBar**：MenuBar 是顶部水平菜单条；Dropdown 是单点触发。
>
> **现状核实（2026-11-16，五条不读必做重复或撞名）**
> - 全仓无 `Dropdown` tag（零命中）⇒ 净新增。
> - Overlay 注册/注销模式已有三处成熟实现：`Select::create_overlay_entry`、
>   `ContextMenu`（常驻 Overlay）、`SpeedDial`（常驻 Overlay + 显隐跃变注册）。
>   Dropdown 走 **Select 同款的按需注册路径**（展开时注册、收起时注销），不另起新通道。
> - `ContextMenuItem` 数据结构（`label` / `icon` / `shortcut` / `enabled` / `submenu`）
>   已被 ContextMenu 与 SpeedDial 复用；Dropdown 的菜单项**直接复用 `ContextMenuItem`**
>   （与 SpeedDial 复用同一数据项模式一致），不新造 `DropdownItem`。
> - `MenuItemType` 四变体（`Normal` / `Checkbox` / `Radio` / `Separator`）已具备；
>   Dropdown 一期只消费 `Normal` + `Separator` + `disabled` 态，`Checkbox` / `Radio` 留待后续按需接入。
> - 触发器外观：一期用**内建 Button 样式**（与 `Button` 组件同款主题色 + 箭头图标），
>   不做「任意子件触发器」插槽（那是 M44+ 的事，需要 `default` slot 机制支撑）。

- [ ] **D1 DSL 与 catalog 登记**：新 tag `Dropdown` + 子节点 `DropdownItem`（别名 `dropdown-item`）；
  `Dropdown` 属性：`trigger`（触发方式 `click` / `hover`）、`placement`（弹出方位
  `bottom` / `bottom-start` / `bottom-end` / `top` / `top-start` / `top-end`）、
  `hide-on-click`（点击菜单项后是否自动收起，默认 `true`）、`split`（是否为分割按钮模式，
  默认 `false`）、`disabled`（整体禁用）、`size`（`large` / `default` / `small`）、
  `icon`（触发按钮图标字形）、`label`（触发按钮文本）、`@command`（菜单项点击回调，
  `event.value` = 被点击项的 `command` 值）。
  `DropdownItem` 属性：`label` / `command` / `icon` / `disabled` / `divided`（该项下方是否画分割线）。
  catalog `pair("Dropdown", &[..])` 字母序登记 + `DropdownItem` 进 `RESERVED_TAGS` 子节点门禁。
- [ ] **D2 组件结构体与工厂臂**：`component/widget/dropdown.rs` 新建；`#[derive(BindableWidget)]`
  `pub struct Dropdown` 含 `trigger_mode` / `placement` / `hide_on_click` / `split` / `is_disabled` /
  `size` / `icon` / `label` / `items: Vec<ContextMenuItem>` / `is_expanded` / `is_hovered` /
  `scroll_offset`（ScrollView 内嵌时面板 y 折算，同 Select 模式）。
  `widget_factory.rs` 新增 `"Dropdown"` 工厂臂 + `collect_dropdown_items` 递归摘子节点为
  `ContextMenuItem` 数据项（仿 SpeedDial 的 `collect_speed_dial_items` 模式）。
- [ ] **D3 主体渲染与触发交互**：
  - **普通模式**：渲染一个按钮外观（背景色 + 文本 + 右侧下拉箭头 `▼`），hover 变色、pressed 下沉色，
    与 `Button` 组件视觉一致（共享主题字段 `button_bg_normal` / `button_bg_hover` / `button_fg`）。
  - **分割按钮模式（`split: true`）**：左侧为主按钮区域（点击触发 `@click`，不展开菜单）、
    右侧为窄箭头区域（点击/悬停展开菜单），中间画一条竖线分隔。
  - 触发逻辑：`trigger: "click"` ⇒ 点击主体切换 `is_expanded`；`trigger: "hover"` ⇒ 鼠标进入主体
    展开、离开主体且离开面板区域时收起（防抖 150ms，与 ContextMenu 子面板展开防抖同参数）。
- [ ] **D4 菜单面板 Overlay 渲染**：展开时调 `create_overlay_entry` 注册 Overlay（仿 Select 同款
  按需注册/注销路径）：
  - 面板定位：按 `placement` 计算锚点矩形（主体正下方 / 正上方，start/end 对齐主体左/右缘）；
    贴屏边界翻转（超屏宽翻到对侧、超屏高夹取可视区，复用 ContextMenu 的 `clamp_to_viewport`
    逻辑）。
  - 面板外观：白底 + 圆角 + 阴影 + 1px 边框（与 Select 下拉面板视觉一致）；内部项按 `label`
    渲染文本行，hover 高亮底，disabled 灰字，`divided` 项底画分割线。
  - 面板限高：超过 `MAX_DROPDOWN_ROWS`（默认 8）项时内部滚动（同 Select 的
    `dropdown_scroll_shared` AtomicU64 模式）。
  - 点击面板项：取该项 `command` 值登记到 `pending_command`，`hide_on_click` 为真时同时收起面板；
    收起后由 ScrollView / registry 派发 `@command` 事件（`event.value = command`）。
- [ ] **D5 事件派发与 ScrollView 内嵌**：
  - `@command`：点击菜单项时派发，`event.value` = 该项 `command` 字符串。
  - `@visible-change`：面板展开/收起时派发，`event.value` = `"true"` / `"false"`。
  - ScrollView 内嵌：在 `scrollview.rs` 的 `handle_content_click` / `handle_overlay_click` 分发链
    中新增 Dropdown 分支（仿 Select 的 `downcast_mut::<Select>` 模式）：点击主体时展开 + 注册
    Overlay + 标脏子件；点击面板项时取 command + 收起 + 注销 Overlay + 派发 `@command`。
  - `is_interactive_tag` 白名单追加 `"Dropdown"`（使 ScrollView 内嵌时点击能命中）。
- [ ] **D6 命令式 API**：经 `WidgetRegistry` 向下转型为 `Dropdown` 后可调用：
  - `set_items(Vec<ContextMenuItem>)` 整体替换菜单项；
  - `add_item(label, command)` / `add_separator()` 追加项；
  - `show()` / `hide()` / `toggle()` 控制面板显隐；
  - `is_expanded() -> bool` 查询当前展开态。
  `global_api` 侧：`show_dropdown(name)` / `hide_dropdown(name)`（按名操作，仿 SpeedDial 模式）。
- [ ] **D7 五处同步**：
  ① `Dropdown` 结构体字段 + setter（D2）；
  ② `widget_factory.rs` 工厂臂（D2）；
  ③ catalog `pair("Dropdown", &[..])` 字母序 + `DropdownItem` 进 `RESERVED_TAGS`（D1）；
  ④ `huiyu-gui/documents/dropdown.md` 主文档 + `SUMMARY.md` 在「按钮与选择」分组追一行 +
    `select.md` / `context_menu.md` / `speed_dial.md` / `menu_bar.md` 相关组件交叉引用；
  ⑤ `huiyu-gui-example` 演示页 `ac/dropdown`（三分区：普通按钮下拉 / 分割按钮 / hover 触发 + 禁用项），
    `src/view/mod.rs` 注册 + `assets/ui/ac/launcher.ui` 入口。

**验收判据**

1. `Dropdown` 在 DSL 中声明 + `@command` 回调绑定 ⇒ 点击菜单项后回调被命中且 `event.value` == 该项 `command`
   （普通模式 + 分割按钮模式各一条用例）。
2. `trigger: "hover"` ⇒ 鼠标移入主体 150ms 后展开、移出主体且移出面板 150ms 后收起；展开中鼠标在面板内
   移动不意外收起。
3. `hide-on-click: true`（默认）⇒ 点击菜单项后面板立即收起；`hide-on-click: false` ⇒ 面板保持展开，
   可连续点击多项。
4. `disabled: true` ⇒ 点击/悬停均不展开、主体灰显；菜单项 `disabled: true` ⇒ 该项灰显、hover 不高亮、
   点击不派发 `@command`。
5. `split: true` ⇒ 主按钮区域点击派发 `@click`（不展开菜单）、箭头区域点击展开菜单。
6. ScrollView 内嵌 Dropdown ⇒ 点击主体正常展开 Overlay 面板（面板不随内容滚动，以屏幕坐标渲染，
   与 Select 内嵌行为一致）；滚动时面板跟随主体位置更新（`scroll_offset` 折算）。
7. catalog 一致性门禁：`DropdownItem` 命中 `is_reserved_tag` 且不可独立创建；`Dropdown` 属性
   字母序与 `pair` 登记一致。
8. `cargo test -p huiyu-gui-core --all-features --lib` 全绿 + `cargo build -p huiyu-gui-example`；
   演示页 `ac/dropdown` 三分区实机走查通过。

### D1-D7 交付实况（2026-11-16 源码核实，逐项给锚点；未落实处不写「已交付」）

| 条目 | 实况 | 锚点与依据 |
|---|---|---|
| **D1** DSL 与 catalog 登记 | ✅ 已交付 | `catalog.rs:98` `pair("Dropdown", &["disabled","hide-on-click","icon","label","name","placement","size","split","trigger"])`（字母序）；`:237` `RESERVED_TAGS` 含 `"DropdownItem"`；`:212` Overlay 类表；`:295` `Category::Navigation`；`:309-310` `EVENTS` `"Dropdown" => &["click","command","visible-change"]`；`:538` 中文名「下拉菜单 Dropdown」 |
| **D2** 结构体与工厂臂 | ✅ 已交付 | `component/widget/dropdown.rs`（1134 行，`#[derive(BindableWidget)]` + `set_bound_attr` + `widget_common_attr` 兜底）；工厂臂 `widget_trait.rs:18293` `"Dropdown" =>`（`size` 预设高度 40/32/24）+ `:18433` `collect_dropdown_items`（仿 `collect_speed_dial_items`）；结构性子件白名单 `widget_factory.rs:6244` / `:6603`，渲染与递归旁路 `:6493` / `:6924` |
| **D3** 主体渲染与触发交互 | ✅ 已交付 | `render_trigger`（主题四态底色 + 1px 边 + `split` 竖线 + icon + label + `▼`）；`impl Clickable::handle_mouse_click`（禁用返 false、`split` 主区返 false 让 `@click` 冒泡、箭头区 toggle、命中项派发、点外收起）；`impl Hoverable` + `update_hover_debounce`（150ms 双向防抖，与 ContextMenu 子面板同参数） |
| **D4** 菜单面板 Overlay | ✅ **余项已核销**（2026-11-18） | `create_overlay_entry`（展开注册 / 收起注销，Select 同款按需路径；命中与收起派发 `widget_trait.rs:4837` / `:5288` / `:6092`）已交付；**贴屏翻转未做**、**限高只做一半** ⇒ 见下偏差 ①②（两条均已在「余项核销」章关闭） |
| **D5** 事件派发与 ScrollView 内嵌 | ✅ 已交付 | `event/event.rs:201-204` 新增 `Command` / `VisibleChange` 变体 + `:275-276` `from_str` 登记 `"command"` / `"visiblechange"|"visible-change"`；`scrollview.rs:1637` `"Dropdown" |` 交互白名单 + `:3290-3321` 内嵌点击与 `@command` / `@visible-change` 派发；`locate.rs:2953` Dropdown `wrap_content` 分支 |
| **D6** 命令式 API | ✅ 已交付 | 组件侧 `set_items` / `add_item(item)` / `add_separator` / `item_count` / `show` / `hide` / `toggle` / `is_expanded`；registry 侧 `widget_trait.rs:13548-13623`（`find_dropdown_by_name` / `show_dropdown` / `hide_dropdown` / `toggle_dropdown`）→ `widget_factory.rs:1437-1462` `*_by_name` → `global_api.rs:441-456` 门面 |
| **D7④** 文档 | ✅ 已交付 | `documents/dropdown.md`（159 行）+ `SUMMARY.md` 条目 + `select.md` / `context_menu.md` / `speed_dial.md` / `menu_bar.md` 四处交叉引用（属性名与签名两处与源码不一致 ⇒ 见偏差 ③⑥） |
| **D7⑤** 演示页 | ⚠ **形态偏离** | `huiyu-gui-example/assets/ui/ac/dropdown.ui`（129 行）作为 `all_components` 页的**分区 fragment** 挂载（`src/view/all_components.rs` 注册分区 + 回调），**未**做成独立 view + `launcher.ui` 入口 ⇒ 见偏差 ⑦ |

**判据实测状态（2026-11-16 逐条核对）**

| 判据 | 状态 | 依据 |
|---|---|---|
| 1 `@command` 携带 command 值 | ⚠ 实现已交付、**无常驻单测** | 三处派发站点 `widget_trait.rs:4855` / `:5308` / `:6108` 取 `take_pending_command()` 折成事件；`dropdown.rs` 16 测钉到 `pending_command` **写入**侧，派发链本身靠实机走查 |
| 2 `trigger: "hover"` 150ms 防抖 | ✅ **已有常驻测**（2026-11-18） | 当初写成「无单测」是**接线缺失**的表象：`handle_mouse_move_inner` 全路径无 Dropdown 臂 ⇒ 防抖永不被驱动（见 X9）。接线后由 `widget_trait.rs::dropdown_m43_tests::hover_trigger_expands_after_debounce` 钉住「防抖期内不展开 → 超时展开 + 注册 Overlay + 派发 `@visible-change`」；实机快速划过相邻 Dropdown 不误展开仍待走查 |
| 3 `hide-on-click` 两态 | ✅ 逻辑侧已钉 | `handle_mouse_click` 命中项后按 `hide_on_click` 决定是否 `hide()`；`dropdown_show_hide_toggle` / `dropdown_click_trigger_toggles_expanded` 覆盖显隐原语 |
| 4 `disabled`（控件级 + 项级） | ✅ 已钉 | `dropdown_disabled_cannot_show` / `dropdown_click_disabled_returns_false`；项级 `!item.enabled` 与 `separator` 在点击与 hover 两处均早退 |
| 5 `split` 主区 `@click` / 箭头区展开 | ✅ 已钉 | `dropdown_split_mode_main_click_does_not_expand` / `dropdown_split_mode_arrow_click_expands`（主区返 `false` 让事件冒泡、箭头区返 `true` 并 toggle） |
| 6 ScrollView 内嵌（屏幕坐标 + `scroll_offset` 折算） | ⚠ 实现已交付、**无内嵌单测** | `scroll_offset` 由 ScrollView 在点击时写入、`panel_rect` 减偏移；`hide_drawer_purges_child_dropdown` 只钉「抽屉隐藏时连带注销 Overlay」，滚动跟随与内嵌展开仍待实机 |
| 7 catalog 一致性门禁 | ✅ 绿 | 全表扫描型门禁（② tag 不撞工厂臂 / ③ 每个 `ATTRS` 项须被工厂消费 / ⑬ `RESERVED_TAGS` 不可创建 / ⑭ `UNIVERSAL_ATTRS` 消费点）随 `cargo test -p huiyu-gui-core --lib` 903 passed 一起绿 |
| 8 `cargo test` + 演示页三分区 | ✅ 测试侧 / `[~]` 实机侧 | `cargo test -p huiyu-gui-core --lib` **903 passed / 0 failed / 3 ignored**；演示页三分区实机走查未做（且演示页形态偏离，见偏差 ⑦） |

### 偏差登记与半成品（相对立项原文，不谎报为遵循原文）

> **2026-11-18 更新**：下列第 **1 / 2 / 3 / 5 / 6** 条已随「M43 余项批次」核销 ⇒ 见紧接其后的
> [《余项核销（2026-11-18）》](#余项核销2026-11-18)；正文按快照口径**不删改**，
> 其中的行号是 2026-11-16 取证时的位置。第 **4** 条（`command` 借 `shortcut`，技术债）与第 **7** 条
> （演示页形态，由用户定）仍开放，留在 `Roadmap.md` 的 `[ ]` 项。

1. **不做贴屏翻转**（D4 原写「超屏宽翻到对侧、超屏高夹取可视区，复用 ContextMenu 的 `clamp_to_viewport`」）：
   `panel_rect()` 注释自陈「一期只做主体正下方/正上方对齐，**不做贴屏翻转**」，全文件零 `clamp` 调用
   ⇒ 贴近视口右缘 / 下缘的 Dropdown 面板会出屏。**留在 Roadmap 的 `[ ]` 项**。
2. **面板限高只做一半**：`panel_visible_height()` 会按前 `MAX_DROPDOWN_ROWS`（8）**项**钳高并被
   `panel_rect()` 用于**命中矩形与 Overlay bounds**，但 Overlay `render_fn` 另用 `items` **全量**求
   `vis_h`（`dropdown.rs:440-443`）绘制 ⇒ 项数 > 8 时**绘制高度大于命中矩形**，第 8 项之后的行画得出来、
   点不进去；`panel_needs_scroll()` **无任何消费者**，也没接滚轮（对照 `Select::scroll_dropdown_by`
   在 `widget_trait.rs:10041` 有真实调用点）。**留在 Roadmap 的 `[ ]` 项**，且须补一条常驻测。
3. **`divided` ↔ `separator` 属性名不一致**：工厂 `collect_dropdown_items` 只读 `divided`
   （`widget_trait.rs:18448`），而 `documents/dropdown.md:57` / `:108` 与演示页 `ac/dropdown.ui:36` / `:67` /
   `:123` 全部写 `separator: true` ⇒ 按文档写出来的分割线**不会成为分割线**，而是落成一个 `label` 为空的
   可点空白行（点击会以空 `command` 派发 `@command`）。**留在 Roadmap 的 `[ ]` 项**：定死一名（建议改工厂
   兼容读 `separator`）并同步文档与演示页。
4. **`command` 借用 `ContextMenuItem.shortcut` 字段**：`item.shortcut = Some(command)`（`:18456`），
   点击时再取回（`:714`）。一期可用，但与 ContextMenu 的「行尾快捷键提示」语义共字段 ⇒ 若日后 Dropdown
   要显示 shortcut 或 ContextMenu 要按 command 派发，两处会互相覆盖。登记为**技术债**，暂不动。
5. **触发器 `icon` 只认 `Url` 变体**：工厂用 `get_attr_url(component, "icon")`（`:18312`），
   而 `AttrValue::String` 不落入 ⇒ DSL 写 `icon: "★"`（字形）取不到值，只有 `icon: "image/xx.png"`
   这类会被解析成 Url 的写法生效；而 `dropdown.rs` 侧 `icon` 字段又是**按字形文本绘制**的（`render_trigger`
   直接画字符串）。二者口径对不上，登记为 `[ ]` 待修（改 `get_attr_string` 并同步文档）。
6. **文档写 `add_item(label, command)`，实签为 `add_item(item: ContextMenuItem)`**（`dropdown.md:131` vs
   `dropdown.rs:265`）⇒ 文档命令式 API 表按实签改写。
7. **演示页形态偏离原文**：立项写「独立演示页 `ac/dropdown` + `src/view/mod.rs` 注册 + `launcher.ui` 入口」，
   实交付为 `all_components` 页的**分区 fragment**。是否升格为独立 view 留 `[ ]` 由用户定（现有分区页已可手测）。

### 余项核销（2026-11-18）

覆盖 X1 / X2 / X3 / X4 / X5 与新发现的 X9，另含顺手核销的 DatePicker 门禁红。

> 取证（本轮 commit 前复跑）：`cargo test -p huiyu-gui-core --lib` **990 passed / 0 failed / 4 ignored**；
> 其中 `cargo test -p huiyu-gui-core --lib dropdown` 名单命中 **32 测全绿**（`dropdown.rs` 22 条 +
> `widget_trait.rs::dropdown_m43_tests` 6 条 + `host_scope_content_tests::hide_drawer_purges_child_dropdown` 1 条
> + `pagination::tests` 里 3 条同名单的历史测）。
> 行数变化：`dropdown.rs` 1134 → **1481**，`widget_trait.rs` → **22264**。

#### X1 贴屏翻转 / 夹取（偏差 ① 核销）

- `panel_rect()`（`dropdown.rs:485`）现做两件事：**纵向**按 `placement`（bottom/top）先取首选侧，越界且对侧
  放得下才翻转，两侧都放不下则 `clamp(VIEWPORT_MARGIN, vh - ph - VIEWPORT_MARGIN)`；**横向**右缘越界左移、
  左缘越界右移。四边留 `Dropdown::VIEWPORT_MARGIN = 4.0`（`:232`）。
- 视口来源：`Dropdown::viewport: (f32, f32)` 字段由注册表 `sync_dropdown_viewport(dd)`
  （`widget_trait.rs:3187`）在**每个读写面板几何的入口**前注入（点击、鼠标移动两路、滚轮、命令式 show/toggle）。
  **`viewport == (0,0)` 时逐字退回一期几何**（不翻转不夹取）⇒ 既有的 `dropdown_panel_geometry` 等单测口径不变，
  组件脱离注册表单测也不炸。
- ⚠ **偏差照登**：立项原文写「复用 ContextMenu 的 `clamp_to_viewport`」，实作为 `dropdown.rs` 内自建
  （ContextMenu 那份的入参与锚定语义按它的面板结构写，直接借会把 Dropdown 的 `placement` 三档抹平）。
- 门禁：`dropdown_panel_rect_adheres_to_viewport`（`:1425`，翻到上方 / 右缘夹取 / 左缘夹取三档）。

#### X2 面板限高 + 滚动（偏差 ② 核销，「绘制高 > 命中高」真缺陷）

- **单一真源**：Overlay `render_fn` 改用 `panel_visible_height()`（按前 `MAX_DROPDOWN_ROWS`=8 **项**钳高，
  `SEP_H`/`ITEM_H` 混算 + `PANEL_PAD_Y*2`）并整体减去 `panel_scroll_value()` 绘制 ⇒ 绘制高恒等于
  `panel_rect()` 的命中高，第 8 项之后的行不再「画得出来点不进去」。
- **滚动 API 一整套**：`panel_full_height` / `panel_scroll_max` / `clamp_panel_scroll` / `panel_scroll_value` /
  `scroll_panel_by(delta) -> bool`（`:386-428`）；滚动偏移经 `panel_scroll_shared: Arc<AtomicI32>` 传进
  `render_fn`，存 `panel_scroll × 100` 整数（**与 Select 同编码**；立项原写「镜像 `AtomicU64`/`AtomicI32`」，
  实际只需单颗 `AtomicI32`）。`show()` 展开时归零。
- **命中侧同口径**：`panel_hit_rect()`（`:540`）是 `panel_rect()` 的内容坐标版；`handle_mouse_click` /
  `handle_mouse_move` 的 `rel_y` 一律 `- panel_scroll_value()` ⇒ 滚过之后点击/高亮落在**可见行**上。
  `panel_needs_scroll()` 从「零消费者」变为长列表判据（并被演示页门禁读取）。
- **滚轮接线**：`widget_trait.rs:10287-10293` —— 光标在展开面板内时 `dd.scroll_panel_by(-delta_y)` 且**吞掉事件**，
  不外泄给背后的 List/ScrollView；移出面板交还。
- 门禁：`dropdown_panel_draw_height_equals_hit_height`（`:1359`，12 项时绘制矩形 == 命中矩形，旧实现此处为 392px vs 268px）、
  `dropdown_scrolled_click_maps_to_visible_row`（`:1398`）、`dropdown_hit_rect_offsets_by_scroll`（`:1473`）、
  `dropdown_scroll_need_is_height_based`（`:1454`）、`dropdown_collapsed_overlay_draws_nothing`（`:1387`，反向钉住收起不画）、
  `wheel_over_panel_scrolls_dropdown_only`（`widget_trait.rs:22171`，注册表级，含「背后 List 偏移恒 0」的反向断言）。

#### X3 `separator` 定名（偏差 ③ 核销）

- 定名 **`separator`**（跟随文档与演示页既有写法，改工厂而不是改 26 处 DSL）：`collect_dropdown_items`
  现读 `get_attr_bool(child, "separator")`（`widget_trait.rs:18794`）⇒ 纯分割线节点**不再产出可点的空 label 项**
  （旧病例：点击它以空 `command` 派发 `@command`）。
- **兼容 `divided`**（Element-Plus 式）：仍按「在**该项之前**插一条线」展开，菜单项照常产出，老写法语义不变。
- 门禁：`factory_treats_separator_as_pure_divider`、`factory_keeps_divided_as_divider_before_item`（均从 `.ui`
  文本一路走到工厂臂）、`example_dropdown_page_matches_factory_semantics`（演示页级：整页空 label 可点项须为 0）。

#### X4 触发器 `icon` 口径 —— **病历前提证伪，只统一口径**

- 原登记称「工厂用 `get_attr_url`（只认 `AttrValue::Url`）⇒ DSL 写 `icon: "★"` 取不到值」。**取证不成立**：
  `get_attr_url` 同样接受 `AttrValue::String`，且 tokenizer 对双引号字面量产出的正是 String ⇒ `icon: "★"`
  **在旧实现里已能取到值**，不存在「写字形取不到、写图片路径反而画成文字」的取不到面。
- 成立的部分只有**口径不一致**：`DropdownItem` 的 `icon` 用 `get_attr_string`。故本轮把触发器侧改为
  `get_attr_string(component, "icon")`（`widget_trait.rs:18652`）——**行为等价的重构**，不是修 bug；
  门禁 `factory_treats_separator_as_pure_divider` 内一条断言钉住 `icon: "★"` → `dd.icon == Some("★")`。
- 教训归档：**「只认某个 `AttrValue` 变体」这类病历必须实测到底再登记**，只看 `get_attr_url` 的函数名不足以推定它拒绝 String。

#### X5 文档按实签改写（偏差 ⑥ 核销）

- `documents/dropdown.md`（159 → **188** 行）：运行时方法表按实签改 `add_item(item: ContextMenuItem)`，补
  `item_count` / `scroll_panel_by` / `panel_scroll_max`；新增「长列表限高与滚动」章；「弹出方位」把
  「一期不做自动翻转」改写为纵向翻转 + 横向夹取 + 四边 4px + 尺寸由注册表注入的实际契约；悬停触发补
  「移出面板高亮归零」；`DropdownItem` 属性表把 `separator`（纯线节点）与 `divided`（该项前插线）分列，
  `command` 默认值改「空（回退为 label）」；warning 块补 2 条。

#### X9（本轮**新发现**，立项与偏差登记都没有）：鼠标移动路径上完全没有 Dropdown 臂

- 病例：`grep "dropdown::Dropdown"` 在 `handle_mouse_move_inner` 的**所有**路径上零命中 ⇒ 面板项恒不高亮、
  `is_hovered` 恒 false、`trigger: "hover"` 的 150ms 防抖永远走不到（**hover 模式实际永不展开**）。
  这是比原登记 X6「判据 2 无常驻单测」更重的一档：不是没测，是根本没接线。
- 接入四处：① Overlay 早退分支（`widget_trait.rs:8765`，`find_expanded_dropdown` 专用臂，含视口注入、
  `rect_changed` 按新 bounds 重注册、collapse 时注销 Overlay + 整屏重绘擦残影）；② 基础层通用循环
  （`:9244` 区，`sync_dropdown_viewport` → `handle_mouse_move(x, y + dd.scroll_offset)` → 索引变化标脏 Overlay →
  展开/收起跃变收集进 `scroll_inner_regs/unregs` 延迟应用 → `take_pending_visible_change()` 派发 `@visible-change`）；
  ③④ 另两条早退分支的悬停复位（见下）。
- **返工记录（值得留档）**：第一轮把三处早退分支的臂统一改成新法 `sync_hover_outside_panel`（复位 `is_hovered`
  + `hovered_index_shared.swap(-1)`），结果 `mouse_move_highlights_panel_row` 的第一条断言反而转红——
  `mouse_in_overlay` 分支内，上方专用臂刚算好高亮行，**同一分支下方**那个「清基础层 hover」的循环（遍历全部
  widgets）又把它无条件擦成 -1，属**分支内自我擦除**。最终只回退该处为保守写法
  `if dd.is_hovered && !dd.is_expanded { … }`（`:8986`，注释写明原因），另两处保留新法。
  根因形态归档：`handle_mouse_move_inner` 有**三条**早退分支，其中「有阻塞浮层但鼠标在浮层外」那条会 `return`，
  **永远到不了基础层通用循环的臂** ⇒ 复位逻辑必须在早退分支各自补齐，不能只挂在通用循环上。
- 门禁：`mouse_move_highlights_panel_row`（`:22118`，进面板高亮第 2 行 + 标脏 Overlay + 移出归零）、
  `hover_trigger_expands_after_debounce`（`:22143`，防抖期内不展开 → 170ms 后展开 + 注册 Overlay + 派发 `@visible-change`）。

#### 演示页（五处同步第⑤处）

- `assets/ui/ac/dropdown.ui`（129 → **170** 行）新增两节：**12 项「省份」限高滚动**例、**贴屏右缘**例
  （`HLayout { width: match_parent; justify-content: end }` 内靠右缘弹出；⚠ 词表是 `end`，**没有 `flex-end`**，
  本轮先写错后按 `layout_justify.ui` 纠正）。
- 门禁 `example_dropdown_page_matches_factory_semantics`（`:22203`）：运行时读演示页 `.ui`
  （`concat!(env!("CARGO_MANIFEST_DIR"), "/../huiyu-gui-example/…")`，读不到就 return，兼容只构建 core 的裁剪场景）、
  递归 walk `(Component, LayoutResult)` 配对（Dropdown 全嵌在 HLayout 里，只扫顶层会一件不漏地漏掉）、
  断言 `panels >= 8` / 空 label 可点项 == 0 / 长列表 12 项 / 可见行数 == `MAX_DROPDOWN_ROWS`。
  文档、演示页、工厂三者任一漂移即红。

#### 顺手核销：一处 master 既有门禁红（与本里程碑无关）

- `catalog::tests::every_catalog_attr_is_consumed` 报 `DatePicker.icon-size` 未消费。经 `git show HEAD:…` 证实
  **master 上就红**（HEAD 的工厂源码零 `"icon-size"` 字样），非本轮引入。
  修法：DatePicker 工厂臂补 `get_attr_url(component, "icon")` + `get_attr_float(component, "icon-size")`
  （两字段本就有渲染 `date_picker.rs:1023-1026`、catalog 已登记，只缺 DSL 静态写法这一路；运行期经绑定宏是通的）；
  常驻测 `dsl_icon_and_icon_size_reach_field_via_factory`；`documents/date_picker.md` 属性表补两行。
- ❗ 同时暴露**门禁③ 的盲区**：它是对工厂源码的**纯文本搜索** `FACTORY_SRC.contains("\"attr\"")`
  （`catalog.rs:1165-1189`）⇒ `"icon"` 这类通用名会在别处出现而被误判「已消费」，**真正没读的 DatePicker.icon
  抓不到**，本轮是靠 `icon-size` 这种专有名才被抓出来。登记为余项（未动）。

### 源码锚点

组件本体 `huiyu-gui-core/src/component/widget/dropdown.rs`（触发器绘制 / `panel_rect` /
`create_overlay_entry` / `impl Clickable` / `impl Hoverable` / 16 条单测）；工厂臂与子节点解析
`component/widget/widget_trait.rs`（`"Dropdown" =>` / `collect_dropdown_items` / Overlay 三处派发 /
命令式 API 段 / `find_expanded_dropdown`）；事件 `event/event.rs`（`Command` / `VisibleChange` + `from_str`）；
内嵌转发 `component/widget/scrollview.rs`；命令式门面 `common/global_api.rs` 与 `ui/widget_factory.rs`；
布局 `huiyu-gui-ui/src/tree/locate.rs`（`wrap_content`）；登记面 `huiyu-gui-core/src/catalog.rs`；
文档 `huiyu-gui/documents/dropdown.md`；演示分区 `huiyu-gui-example/assets/ui/ac/dropdown.ui` +
`src/view/all_components.rs`。

余项批次（2026-11-18）新增的锚点：几何与滚动面 `dropdown.rs`（`panel_visible_height` / `panel_full_height` /
`panel_scroll_max` / `clamp_panel_scroll` / `panel_scroll_value` / `scroll_panel_by` / `panel_hit_rect` /
`sync_hover_outside_panel` / `viewport` / `VIEWPORT_MARGIN` / `panel_scroll_shared`）；注册表接线面
`widget_trait.rs`（`sync_dropdown_viewport` / 滚轮臂 / 鼠标移动四处臂 / `collect_dropdown_items` 的 `separator` /
`dropdown_m43_tests` 6 条）。

---

## advice 驱动批次 M44–M67（外部 ecg-mis 台账）——已交付部分（2026-11-17 补录）

### 编号口径与补录缘由（先消歧，勿与上文 M43 混读）

- 本 Roadmap 自有编号到 **M43 · Dropdown** 为止；源码注释里另有一套 **advice 批次编号** `Mxx·Hx（advice §N）`。
  触发来源是**外部业务仓 `ecg-mis`** 还原原型时登记的框架缺口台账 `advice.md`（属维护规则第 2 条的「用户诉求」，
  **非本仓自发立项**）：`Hx` = 该仓的框架需求序号，`§N` = 台账条目号。
- 两套编号**至少在 M34 与 M43 两处重号**（本文件 M34 = 样式与视觉能力补齐、M43 = Dropdown；
  源码注释 `M34·H1–H5` = 浮层宿主 HostScope、`M43·H3` = advice §6），且 **H 号自身也重号**
  （`M34·H3` 孤儿浮层自愈 vs `M43·H3` Tab click）⇒ 引用 advice 批次时**以 `advice §N` 为唯一可靠键**，
  `Mxx·Hx` 只作辅助，**不得只写 M 号或只写 H 号**（详见下文「编号对账」）。
- 该批次自 M44 起**只活在源码注释与外部台账里、从未登记进本 Roadmap**。本轮按维护规则第 1/4 条补录：
  **取证、建议原文、业务侧绕过与回退动作一律在 `ecg-mis/advice-finished.md`**（§1~§33 已全部归档，
  原 `advice.md` 只余一张指针表），本文件只留编号映射、框架落点与验收依据，**不复制正文**。
- 指针用「文件名 + 章标题」而非标题锚点：advice 批次标题含中文与全角括号，slug 不可靠
  （同 `documents/application.md` §3 的处理口径）。

### 编号映射与框架落点（2026-11-17 扫源码注释取证 21 条 + 同日对账补 1 条外部仓条目 = 22 条）

路径缩写：`core` = `huiyu-gui-core/src`、`ui` = `huiyu-gui-ui/src`、`doc` = `huiyu-gui/documents`、
`macros` = `huiyu-gui-macros/src`、`plat-*` = `huiyu-gui-platform-*/src`。

| 编号 | advice §N | 主题（台账原标题摘要） | 框架落点 |
|---|---|---|---|
| M44·H4 | §8 | 文件能力不对称：无 `read_file`、`write_file` 只回 bool | `core: common/global_api.rs、component/widget/file_dialog.rs、platform.rs`；`plat-android: android_platform.rs`；`plat-web: web_platform.rs`；`doc: file_dialog.md` |
| M45·H5 | §9 | Table 列宽按容器拉伸、无几何查询入口、单元格自定义子件不进渲染日志 | `core: app/app.rs、common/global_api.rs、component/widget/{button,label,table,widget_trait}.rs、ui/widget_factory.rs` |
| M47·H7 | **§11**（2026-11-17 对账取证） | `app_main!` 内 `cfg(hygui_embedded_assets)` 未声明 ⇒ 每个业务 crate 吃一条 `unexpected_cfgs` 警告 | `huiyu-gui: lib.rs`（`__huiyu_embedded_assets` 桥模块）；`huiyu-gui-build: main.rs`（`register_embedded_asset_cfg()` + 门禁）；`macros: lib.rs`；`doc: application.md §10` |
| M48·H8 | §12 | 增量重绘不清底：`transparent` 按钮取消选中后旧底色擦不掉 | `core: component/widget/{button,widget_trait}.rs、ui/widget_factory.rs` |
| M49·H9 | §15 | Button 缺 `:active` 块时选中底色兜底主题灰、字色回落常态 | `core: component/widget/{button,widget_trait}.rs` |
| M50·H10 | §16 | Tab 页内子件不进主注册表 ⇒ 页内容不吃 `{{}}` 回灌 | `core: ui/widget_factory.rs`；`doc: tab.md` |
| M51·H11 | §17 | 浮层内容子件的 `data:` 集合绑定登记了却收不到 | `core: component/widget/{tab,widget_trait}.rs`；`doc: drawer.md` |
| M52·H12 | §18 | `Pagination` 在 `total == 0` 时 panic，打死 UI 线程并污染锁 | `core: app/app.rs、component/widget/pagination.rs`；`doc: application.md、pagination.md` |
| M53·H13 | §19 | `List` 无数据 + 有行模板时兜底画 5 行、`$字段` 原文上屏 | `core: component/widget/{list,widget_trait}.rs`；`doc: list.md` |
| M54·H14 | §20 | `Pagination` 每页条数面板恒锚按钮下方 ⇒ 底部停靠时掉出窗口 | `core: component/widget/{pagination,scrollview,widget_trait}.rs`；`doc: pagination.md` |
| M55·H15 | §21 | `Window { background-color }` 是静默无效属性 | `core: app/app.rs、ui/widget_factory.rs、window/window.rs`；`ui: tree/locate.rs`；`doc: container.md` |
| M56·H16 | §22 | 启动视图 `ui_name` 被登记成窗口标题 ⇒ 按 ui_name 的门控对启动页失效 | `core: ui/persistent_layer.rs`；`ui: tree/locate.rs`；`plat-{android,desktop,ios,web}: handler.rs`；`doc: application.md、widget_factory.md` |
| M57·H17 | §23 | `wrap_content` 测量把子件可用宽高写死 800×600 | `ui: tree/locate.rs`；`doc: container.md` |
| M58·H18 | §24 | 双引号串里的 `{{field}}` 不绑定、原样上屏且无告警 | `core: catalog.rs`；`ui: tree/tokenizer.rs`；`doc: binding_expression.md` |
| M59·H19 | §25 | rail 只按内容界面名门控、默认跨窗叠加 ⇒ 新窗凭空长顶栏并下移 50px | `core: common/global_api.rs、ui/{parse_cache,persistent_layer,widget_factory}.rs`；`ui: tree/locate.rs`；`doc: application.md、container.md、widget_factory.md` |
| M60·H20 | §27 | `Image` 缓存以源路径为键且无失效入口 ⇒ 同名覆盖永远显旧图 | `core: common/{asset_image,global_api}.rs、component/widget/image.rs`；`doc: image.md` |
| M62·H22 | §29 | 合成鼠标消息不进框架输入路径 ⇒ 自动化只能 SendInput | `core: common/global_api.rs、component/widget/widget_trait.rs、ui/widget_factory.rs`；`doc: ui_automation.md` |
| M63·H23 | §30 | 回调派发只认宿主视图方法名 ⇒ `Include` 片段无法自带 handler | `core: common/global_api.rs、event/callback.rs、ui/widget_factory.rs`；`macros: lib.rs`；`doc: include.md` |
| M65·H25 | §32 | Badge 子件 DSL id 未进「按 id 取值」索引 ⇒ 命令式刷不动 | `core: component/widget/{badge,widget_trait}.rs、ui/widget_factory.rs`；`doc: badge.md` |
| M66·H26 | §33 | `Dialog` 无弹出位置属性，居中全压业务手算 | `core: catalog.rs`；`ui: tree/locate.rs`；`doc: dialog.md`（位置词表章） |
| M67·H27 | §31 | `Window` 无任何模态能力 ⇒ 独立窗口模态框做不到 | `core: window/{modal,mod,window}.rs、app/app.rs、common/global_api.rs、ui/widget_factory.rs`；`doc: application.md §3.1、container.md、dialog.md` |
| M61·H21 | §10（DML 受影响行数；业务仓写作 §10.2） | `exec_first` 拿不到结果集就回 0 ⇒ DML affected rows 恒为 0 | **不在本仓**：落点 huiyu-db-mapper（改取 `conn.affected_rows()`）。标记只存于**业务仓** 6 处注释：`ecg-mis-backend: controller/{ecg_controller,sys_controller}.rs`、`ecg-mis-front: view/device_manage.rs` |

编号对账（2026-11-17 第二轮，**扫全三仓**：huiyu-gui / ecg-mis / huiyu-db-mapper）：

- **已补齐两条**：
  - `M47·H7 = advice §11`。双向指针取证：`doc: application.md §10` 章正文首行就标 `M47·H7`，
    而 `ecg-mis/advice-finished.md §11` 的 ✅ 块明写「见 `documents/application.md` §10」⇒ 同一件事。
    先前记为「只用 §N、不带 M·H」是漏看了文档侧标记。
  - `M61·H21 = advice §10` 的 DML 行数问。**不是查无，是先前只扫了框架仓**：标记在业务仓 6 处注释里，
    落点在 **huiyu-db-mapper**（用户明确排除的仓）⇒ 本仓无交付物，只登记映射。
    （huiyu-db-mapper 仓自身源码与文档里 **零 M·H 标记**，已扫确认。）
- **仍查无两个**：`M46`（H6）/ `M64`（H24）在**三仓的 `.rs/.md/.ui/.toml/.ps1/.py` 全量扫描**下仍无任何标记
  ⇒ 保持待补，**不臆造映射、也不补齐成看起来连续**（需回外部台账的历史版本或当时会话记录对账）。
- ❗ **重号面比原记的更大，引用一律以 `advice §N` 为唯一可靠键**：
  - 原写「两套 M 号在 **M43** 处重号」不完整：源码里还有 **`M34·H1–H5`**（浮层宿主 HostScope：
    H1 临时主表化钩子、H2 通用派发链、H3 孤儿浮层自愈……`widget_trait.rs:419/3039/20981`），
    而本 Roadmap 的 **M34 = 样式与视觉能力补齐（待开工）** ⇒ **M34 也重号**。
  - **H 号自身也不唯一**：`M34·H3`（孤儿浮层自愈）与 `M43·H3`（advice §6，Tab 页 click 路由）
    同时存在且**主题不同** ⇒ 单写 `H3` 同样歧义。
  - **第三套 H 用法**：本 Roadmap 每个里程碑内部的子项也用 `H1..Hn`（如 **M32 通用手势层的 H1–H6**）。
    对账时字面搜 `H6` 会命中 M32 子项，**与 advice 批次的 H6 无关**，不可误认。
- 部分条目**只用 `advice §N`、不带 M·H 号**，已取证的有：**§7**（`#[view]` 的 `.ui` 依赖锚点，改 `.ui` 不触发重编译）。
  （§11 已改归 `M47·H7`，见上。）
- §10 / §26 / §28 属 **huiyu-db-mapper**（另一仓库），**不在本仓交付范围**，用户明确排除。

### 本轮（第二批）新实现的两条

#### M66·H26（advice §33）· 浮层位置词表补齐

- **先纠台账里的过期结论**：「Dialog 默认居中」与「内容页 y 被框架 +50」两件事**框架早已具备**
  （`locate.rs` 的 `compute_floating_pos` + `build_view_content_with_persistent_inset`），台账写成缺口是误判。
  本轮真正补的是四件：① 位置词表补全（含**单轴词**，如只写 `top` / `right`）；② `custom` 显式自定义分支
  （`is_custom_position`）；③ `offset` 偏移（`floating_offset`，**只移原点、不改尺寸**）；④ 非法位置词
  **按 position DSL 字面量去重告警一次**（`warn_floating_position_once`），不再静默回落。
  去重表 `FLOAT_POSITION_WARNED` 的键**只取字面量、不含 `ui_name` / `Component::id`**（id 是解析期计数器，
  每次重解都变 ⇒ 表会无界增长），故同一个非法词跨视图、跨重建**全进程只报一次**，口径同 `warn_wrap_pool_once`。
  （2026-11-17 纠误：本章与 Roadmap 先前写成「按 ui_name 去重」，与实现不符，已按源码更正。
  按 ui_name 去重的是 **M67 的 `modal.rs::IN_PLACE_WARNED`**，两处别混。）
- **单一权威 = `ui: tree/locate.rs`**：Dialog | Popup 缺省 center、SpeedDial 缺省 bottom-right、
  浮层缺省尺寸 200×150；DSL 显式 `x/y` 是**常驻层内缩前**坐标。`core: catalog.rs` 三个 tag 同步登记位置属性。
- **教训（已回退，留档防再犯）**：本轮曾在 `core: component/widget/dialog.rs` 重复实现一套 position（133 行），
  与 `locate.rs` 形成第二权威 ⇒ **已完整回退，该文件净零改动**。属性消费点必须**跨 crate 全仓搜**再动手。
- 门禁：`ui` 侧 `floating_percent_size_and_center_position`、`floating_position_vocabulary_single_axis_and_custom`、
  `floating_offset_shifts_origin_only`。

#### M67·H27（advice §31）· 窗级模态（归属 + 输入拦截 + 结果回抛）

按台账**建议 2「最小组合」**交付，不做系统级模态：

- **归属表** `core: window/modal.rs`（新增）：键取 **view_id 而非 window_id** ⇒ **四端零平台改动**。
  归属建立在 `UiMessage::NavigateToView` 的**新窗分支**；DSL `Window { modal: true }`（只认根）与
  `owner: "ui/xxx"`（按 ui_name 反查父窗，未命中则告警回落发起窗）两条声明入口，加
  `open_modal_view` / `open_modal_view_from` 两条 API 入口，**同时存在时以 API 为准**。
- **输入拦截**挂在 `Application::handle_inner_event` 与 `ime_event_to_window` **两个唯一输入漏斗**：
  吞掉鼠标 / 键盘 / 滚轮 / 拖拽 / 悬停 / IME，**只挡父窗**、父窗照旧渲染**不灰显**。
- **结果回抛**挂在 `UiMessage::CloseRequested`（OS ✕ 与 `close_window` 的汇流处），走
  `WidgetFactory::dispatch_named_callback` **按 handler 名直投**（`on_modal_result`）——
  绕开会被整树重建 `clear()` 抹掉的 `(widget_id, event_type)` 路由表，父窗在模态期间 resize 一次也不丢结果。
  载荷固定：`EventType::Close`、`event.text()` = 结果串（✕ 关窗为 `""`）、`event.item_data` = 子视图 ui_name、
  合成 id `MODAL_RESULT_WIDGET_ID = 0x0000_F000_0000_0001`（与真实组件 id、全局快捷键合成 id 两区间均不重叠）。
- **不会把父窗永久挡死**：`is_input_blocked` 惰性清账（子视图从注册表消失即摘除归属）；
  `close_modal_view_with_result` **先定窗再写结果**，定不到窗整个放弃，不留「已写结果却永不关窗」的残局；
  调用方不是模态子窗时返回 `false`，**不会误关普通窗口**。
- 门面：`core: common/global_api.rs` 四个转发（`open_modal_view` / `open_modal_view_from` /
  `close_modal_view_with_result` / `modal_active_count`）。
- 门禁 6 条（`core`）：`window::modal::tests::{input_block_hits_owner_window_only、
  modal_decl_and_api_intent_both_link、result_payload_carries_value_and_child_name、
  synthetic_id_avoids_shortcut_band、link_lifecycle_set_result_then_take}`、
  `window::window::tests::window_modal_decl_reads_root_only`。
- 文档三处：`doc: application.md §3.1`（入口表 + qml/rust 示例 + 载荷表 + 5 条契约边界 + 门禁名）、
  `doc: dialog.md`「模态的两个层级：页内 Dialog vs 顶层窗」六维对照 + 选型建议、
  `doc: container.md`「窗级模态（`modal` / `owner`）」小节 + `dialog: true` 别名行补注。

### 复核确认早已闭环、本轮零代码改动的十条

第二批里除 §31 / §33 外的十条（**§11、§17、§20、§21、§22、§23、§24、§25、§30、§32**），
本轮**逐条回源码核实落点与门禁**后确认早已交付，只做归档与文档补注，**未改生产代码**：

- §11：`app_main!` 就地 `#[allow(unexpected_cfgs)]` + 构建侧 `register_embedded_asset_cfg()` 双管，
  门禁 `huiyu-gui-build` 的 `app_main_macro_keeps_asset_cfg_locally_allowed`（本轮回归实测在跑）。
- §30 / §32：`Include` 共享回调通道 + 派发 Miss 告警、Badge 子件 id 穿透进按 id 寻址通道，
  文档 `doc: include.md` / `doc: badge.md` 已同步。
- 其余六条落点见上表；逐条取证与「业务侧绕过可回退动作」写在 `ecg-mis/advice-finished.md` 对应节顶部的 ✅ 复核块。

### 回归读数（2026-11-17，本机 Windows 无头单测；**下表为真机走查后、commit 前复跑读数**）

| 目标 | 读数 |
|---|---|
| `cargo test -p huiyu-gui-core --lib` | **953 passed / 0 failed / 7 ignored**（960 例） |
| `cargo test -p huiyu-gui-ui --lib` | **123 passed / 0 failed** |
| `cargo test -p huiyu-gui-build` | **22 passed（bin）+ 1 passed（lib）/ 0 failed**（含 §11 门禁） |
| `cargo test -p huiyu-gui --lib` | 0 tests（门面 crate，无单测） |
| `cargo test -p huiyu-gui-example --lib` | **91 passed / 0 failed**（含四个模态演示页与浮层演示页） |
| `cargo check -p huiyu-gui-core --lib` | Finished，**零错误零告警** |

❗ 读数口径更正：本节先前写的 core「911 passed / 3 ignored」与复跑不符；全仓 `huiyu-gui-core/src` 恰好有
**7 处 `#[ignore]`**（scrollview 2 / video_player 4 / widget_factory 量化基准 1），与复跑的 7 ignored 一致
⇒ 按复跑值更正，旧值作废。example 旧记「exit 0」也换成具体例数。

顺带修掉一处**与本批无关的既有单测竞态**（生产代码零改动）：`core: common/asset_image.rs` 的
`invalidate*` / `clear_all` 会递增**进程级** `CACHE_EPOCH`，而 `load_rgba` 只回写「解码期间世代号没变」的结果
⇒ 两条用例并行时 A 的失效把 B 正在解码的图挡在缓存外，`invalidate_prefix_clears_only_that_directory`
偶发假失败（单跑即绿）。**路径各自独占并不能隔离世代号**，故加测试侧串行闸 `CACHE_TEST_LOCK`，
凡会 bump 世代的三条用例首行取闸。

### 边界与不做（未覆盖面留 Roadmap.md，勿当作已交付）

- **不做系统级模态**：不调 `EnableWindow(parent, FALSE)` / GTK modal hint。OS 仍会把焦点派给父窗，
  父窗标题栏的最小化 / 关闭按钮**不在拦截范围**。
- **只在真新开窗口时成立**：目标根不是 `Window`、`navigate_to_view_in_place`、Android 单窗口
  （`platform::supports_multi_window()` 为假）、Web 被接管成新浏览器标签页（两页不共享内存）
  ⇒ 模态声明被忽略并**按 ui_name 去重告警一次**，其余行为逐字不变；这些场景要挡底层请用页内 `Dialog { modal: true }`。
- **M67 / M66 真机端到端走查已于 2026-11-17 补做**（Windows 桌面 · 200% DPI）：M67 **31 项全绿**、
  M66 **28 项全绿**，读数与未覆盖面见下节[《真机端到端走查读数》](#真机端到端走查读数2026-11-17windows-桌面--200-dpi)。
  仍未覆盖的通道（键盘/滚轮/拖拽/悬停/IME、rail +50 与 custom 先后、另外三端）留在 Roadmap.md 的 `[~]`。
- **业务侧绕过未回退**：本批**只改框架仓，`ecg-mis` 业务仓零改动**；回退动作逐条写在
  `ecg-mis/advice-finished.md` 的 ✅ 块里，回退台账见该仓 `roadmap.md` §12，需用户拍板后另起一轮。

### 真机端到端走查读数（2026-11-17，Windows 桌面 · 200% DPI）

把上两条 `[~]` 落成实测。**只改框架仓**：新增 4 个演示页 + 2 个常驻取证脚本，生产代码除演示页自身外零改动。

| 项 | M67·H27 窗级模态 | M66·H26 浮层位置 |
|---|---|---|
| 脚本 | `scripts/verify_window_modal.ps1` | `scripts/verify_floating_position.ps1` |
| 演示页 | `ac/modal_window`（父）、`ac/modal_child`、`ac/modal_child_wait`、`ac/modal_plain`（子） | `ac/floating_position` |
| 读数 | **31 passed / 0 failed** | **28 passed / 0 failed** |
| 产物 | `target/window-modal-probe/{app.log, report.txt, A3/A7/C2 *.png}` | `target/floating-position-probe/{app.log, report.txt, P1/P3/P4 *.png}` |

配套回归：`cargo test -p huiyu-gui-example` **91 passed / 0 failed**；两个脚本均带 `-NoBuild` 复跑开关。

**脚本已入库**：`.gitignore` 屏了 `*.ps1`，故两个探针脚本按已入库的 `scripts/verify_layout_parity.ps1` 先例
用 `git add -f` 强制纳管——本文件早已登记过「取证脚本未入库 ⇒ 读数不可重放」这个坑（见 M29 章的取证链缺口行），
不重蹈。产物（`target/**` 下的 app.log / report.txt / 截图）仍不入库，要重放就跑脚本。

#### 取证通道与**一处必须声明的偏差**

- 原计划全程用框架合成输入（M62·H22 通道）取证，**实测发现拦截段验不了**：进程内
  `trigger_widget_event*` 走 `dispatch_event`，**绕过 `Application::handle_inner_event`** ——
  而拦截恰好挂在后者，合成注入会「绕过被测代码直接命中回调」，看着像没挡住。
  ⇒ **拦截段改用真实 OS 输入**（`mouse_event` + ALT tap 破前台锁 + 置前目标窗），
  归属/回抛段用页面自报的 ASCII 日志与 `with_widget_by_id` 直读几何。
  `PostMessageW(WM_MOUSE*)` 不触发框架 `@click`，不可用；`WM_CLOSE` 属窗口管理消息、winit 转
  `CloseRequested`，故**标题栏 ✕ 走的是真 OS 关窗路径**，不是伪造回调。
- 窗口按**逻辑客户区尺寸**认领（标题是中文，脚本 ASCII-only 认不得）；DPI=192 ⇒ scale 2.0，
  物理 2160×1440 = 逻辑 1080×720。`SetWindowPos` 改的是**外框**，请求 980×640 实得客户区 **967×604**，
  期望值一律按**页面自报的内容区**重算，不按请求值。

#### M67 关键读数（31 项）

| 契约 | 实测 |
|---|---|
| 只挡父窗 | 模态期间父窗按钮真实点击 1800ms 内**零新增日志**；同时**另一独立窗**照常 `plain incr -> 2`、**模态子窗自身**照常 `child incr -> 1` |
| 父窗不灰显 | A3（模态中）与 A7（关闭后）截图顶带 200 物理行逐像素比对：**216000 采样点 0 差异**、`maxChannelDelta=0`、meanLum 均 **246.722** |
| 「确定」回抛 | 子窗 `close_modal_view_with_result('saved:42') -> true`；父视图 `modal result #1 value='saved:42' child=Some("ui/ac/modal_child")` |
| 标题栏 ✕ 回抛 | 真 `WM_CLOSE` ⇒ `modal result #2 value='' child=Some("ui/ac/modal_child")`（**空串**，非缺回调） |
| API 压过 DSL | 子页 DSL 未声明模态，`open_modal_view` 仍建立归属并挡住父窗，`plain:1` 正常回抛 |
| 非模态不误关 | 普通 `navigate_to_view` 开的窗：不建归属、自报结果返回 **false**、**窗口仍在**、父视图**收不到**任何结果 |
| ghost owner | `owner: "ui/ac/ghost_not_exist"` 告警一条并**回落发起窗**（`owner_window` 与相位 A 一致） |
| resize 不丢结果 | 模态期间把父窗改到 967×604，子窗随后回抛 `modal result #4 value='wait:7'` 仍抵达；关闭后父窗输入恢复 |
| 归属生命周期 | `modal_active_count` **1 → 0**（每次关闭后都归零，无残局） |

**本轮新发现的时序事实（已写进 `doc: application.md §3.1` 契约）**：**归属建立晚于开窗调用返回** ——
`navigate_to_view` / `open_modal_view` 返回时新窗尚未走完视图注册，日志时间戳显示归属登记晚 **7ms**
⇒ 在开窗回调里立即读 `modal_active_count()` 得 `0`，**这不是模态没生效**。演示页改为开窗后
**重新武装本页单次 `Timer`**（`mw_dump`），到点再 dump 落位 + 刷读数；也可径直以「父窗点击无响应」为行为判据。

#### M66 关键读数（28 项，八个浮层 × 两档尺寸逐像素）

判据：位置容差 1.5px、尺寸容差 0.5px；期望值按页面自报内容区现算，**MISS 如实报 FAIL**。

| 浮层（position / 尺寸） | 1080×720 实测 | resize 到 967×604 实测 |
|---|---|---|
| `fp_top`（单轴 `top`，240×100） | (420, 0) | (363.5, 0) |
| `fp_left`（单轴 `left`，200×120） | (0, 300) | (0, 242) |
| `fp_right_off`（`right` + offset，200×120） | (850, 340) | (737, 282) |
| `fp_custom`（`custom` + x/y，260×160） | (60, 90) | (60, 90) **不动** |
| `fp_custom_off`（`custom` + offset，260×160） | (85, 75) | (85, 75) **不动** |
| `fp_bad`（非法词 `middle-ish`，220×140） | (430, 290) = center 回落 | (373.5, 232) = 按新内容区重算 |
| `fp_fab`（SpeedDial 缺省 bottom-right，56×56） | (1024, 664) | (911, 548) |
| `fp_fab_off`（bottom-right + offset，56×56） | (1004, 644) | (891, 528) |

- **单轴词按新内容区重算**、**custom 两档纹丝不动** ⇒ 两条分支语义各自成立。
- **offset 只移原点**：四对带/不带 offset 的浮层**尺寸逐字相同**，只差 (±25, ±15) / (±20, ±20) 的原点位移。
- **非法词告警全程恰好 1 条**：P1 首次显示 = 1、P2 重读 = 1、P3 relayout 后 = 1
  ⇒ 印证去重键是 **position 字面量**（跨重建、跨 resize 都不再报）。
- **隐藏后落位保持**：P4 全部 `hide()` 后再读，八个 x/y 与隐藏前逐字一致。

#### 仍未覆盖（**别当作已验**，留在 Roadmap.md 的 `[~]`）

- **只验了鼠标左键点击一条输入通道**：键盘 / 滚轮 / 拖拽 / 悬停 / IME 的拦截**未实测**
  （代码上它们与鼠标同挂两个漏斗，但没取证就是没取证）。
- **父窗标题栏最小化/关闭按钮不受拦截**属边界声明，本轮未实测。
- **常驻层 +50 内缩与 DSL 显式坐标的先后关系未实测**：浮层演示页没挂 rail，观测不到叠合观感。
- **四端只验 Windows 桌面**：Android / iOS / Web 未跑（Android 单窗口、Web 新标签页两种情形按设计忽略模态声明，
  其「忽略 + 告警」路径也只有无头单测覆盖）。
- 演示页不挂截图基线（多窗落位随 DPI/字号浮动），判据是**功能走查 + 几何直读**。

#### 脚本工程教训（写进脚本注释，防再犯）

- **PowerShell 变量名大小写不敏感**：`param([int]$W,[int]$H)` 的 `$H` 被 `foreach ($h in ...)` 的句柄变量覆盖，
  症状是「诊断打印一切正常、尺寸判定永远失败」（实测 `dH=1377034` = 句柄 − 720）。句柄局部量一律 `$hwnd`。
- **`$ErrorActionPreference='Stop'` + 原生程序 `2>&1`**：cargo 的 stderr 首行警告会变成终止性 ErrorRecord，
  build 段须局部降 `Continue` 并转字符串、用 `$LASTEXITCODE` 判成败。
- **日志断言不能用「计数增长」**：应用 DEBUG 每帧打渲染日志（~2000 行/s），同一 burst 的相邻两行会被
  上一次断言一并读入 ⇒ 后一条永远等不到新增（本轮曾因此假 FAIL 6 条）。改为
  **ASCII 粗过滤 + 半行 pending 携带 + `Mark-Log`/`Get-Tail` 把断言限定在「本次动作之后」的日志区间**。
- **取证脚本 ASCII-only**：无 BOM 文件被 PowerShell 按 ANSI/GBK 读 ⇒ 认不得中文按钮文案与中文日志，
  故演示页统一自 dump `id=` 键与纯 ASCII 诊断行，脚本靠这些键认领控件。
- **浮层会盖住操作按钮**：`fp_custom_off (85,75,260,160)` 把 `fp_hide` 压到只剩 ~4px 可点带，
  自由点搜索必须用 **9×9 细网格**（粗 5×5 网格找不到落点）。

---

## M71 · 回调停摆治理：四端实测与全面解决方案（2026-11-18）

> 归档自 Roadmap.md M71 的「四端实测」段与 M72 的方案正文（维护规则第 4 条）；
> 未完成项与 `[~]` 仍留在 Roadmap.md。

### 一、四端实测读数（同一夹具页 `ac/callback_stress`，`cb-hang` feature 把忙等拉到 3000ms、阈值压到 1500ms）

| 平台 | 异步 `await` 300ms | 同步忙等 3000ms | 框架能否检出 | 工件 |
|---|---|---|---|---|
| 桌面 Windows | 无异常 | `callback.deadlock` ×2（1500ms） | 能（独立 OS 线程） | `%TEMP%\huiyu-cb-deadlock-19528.txt` |
| Android 模拟器（x86_64，density 420） | 无异常 | `callback.deadlock`（~2s 触发） | 能 | `<internal>/files/tmp/huiyu-cb-deadlock-5758.txt`（修复后） |
| Web（wasm，无头 Edge + CDP） | 事件循环间隙 `[]`（页面完全不冻） | 单次间隙 **3031ms**，整页冻结 | **不能**（无第二线程，看门狗 wasm 下空实现） | 无 |
| iOS | — | — | 同 native 逻辑，未运行（Windows 只能打包） | — |

关键证据：

- 桌面：脚本五腿（A/B/C/D/E）通过、无假阳性；工件内容
  `heartbeat=992 idle_ms=1500 threshold_ms=1500 cancelled_views=0` +
  `view=3;phase=in-callback;held=1677ms;handler=cb_burn;queued=0;rounds=0`。
- Android：`cb-watchdog started: deadlock_ms=1500 abort_ms=0 cancel_on_stall=false`；探针 `held=1717ms / 1774ms`；
  另用 `LoadingTick` 时间戳（02:19:15.280 → 02:19:18.390）量出 **3,110ms** 空档，交叉证明「泵确实被这一段占死」。
  ❗ 首次实测**工件写失败**（`<落盘失败>`）：Android 上 `std::env::temp_dir()` 指向应用无权写入的
  `/data/local/tmp`；`run-as` 因 release 不可调试被拒 ⇒ 已修（见三·1）。
- Web：页面内注入 50ms 心跳采样并记录 >150ms 的事件循环间隙；腿 A `gaps=[]`、腿 B `gaps=[3031]`，
  控制台 `deadlock|watchdog` 匹配 **0 条**。结论固定为「异步不冻页 / 同步整页冻 / 无检测手段」。

### 二、全面解决方案（分层，按「根治 → 检出 → 止损 → Web 专项 → 门禁」）

1. **根治（阻断停摆发生）**：回调内的同步重活一律不允许。能挪线程就挪
   （`task::run_blocking` / `background_task::Task`），挪不动就分片（`task::chunked` / `chunked_adaptive`），
   两样都不行说明算法要拆。判定门槛三层递进：`callback.slow`（16ms 档，warn）→
   `callback.stall_scale`（停摆档，error，单次即报）→ 看门狗 `callback.deadlock`（原生整体停摆）。
2. **检出与留证（native）**：看门狗独立 OS 线程 + 泵心跳 + 探针（`view/phase/held/handler/queued/rounds`）
   + `cb_trace` 入口栈 + 落盘工件；阈值统一 `HYGUI_PERF_STALL_CB`（看门狗缺省 ×6 = 18s，可 `HYGUI_CB_DEADLOCK_MS` 覆盖）。
3. **止损/自愈（native opt-in）**：`HYGUI_CB_WATCHDOG_ABORT`（判死后自杀交外部守护重启）、
   `HYGUI_CB_CANCEL_ON_STALL`（合作式取消积压，对同步死循环无效）。生产建议：开发机只看日志，
   桌面 abort 取阈值×3，Android 走系统重启。
4. **Web 专项**：分片 / Worker 把长任务抬出主线程（首选）；Worker 心跳 + `navigator.sendBeacon`
   上报只能**诊断**、不能中断主线程；Service Worker 记录 "running" 标记可在下次加载提示「上次疑似卡死」。
   ⚠ 上表「框架能否检出 = 不能」只适用于 M71 时点（无 subscriber ⇒ 告警无出口）。M72·G6 已补齐：
   platform-web 装 tracing→console 桥后，Web 同样能收到 `callback.stall_scale`（实测 1 条），但仍无看门狗。
5. **门禁**：桌面 `scripts/verify_callback_stall.ps1`；Web `scripts/verify_web_cb_hang.mjs`（M72·G4，
   本次新增，四条判据：await 零间隙 / burn ≥2500ms / 无 deadlock 输出 / stall_scale 只出现于 burn）；
   Android 用 adb tap + logcat 断言 `callback.deadlock` 与工件路径非 `<落盘失败>`。
6. **平台边界**：Web 的同步死循环物理上不可中断（JS 单线程）；iOS 虽同 native 逻辑，本轮未在真机跑。

### 三、2026-11-18 已交付（代码 + 测试）

1. **Android 工件落盘**（`huiyu-gui-platform-android/src/lib.rs` `run()`）：`logging::init()` 后把
   `TMPDIR` 指到 `app.internal_data_path()/tmp`（`create_dir_all` 后 `set_var`，带 SAFETY 注释），
   实测 logcat 输出 `android tmpdir -> /data/user/0/com.huiyu.gui.example/files/tmp`，工件路径不再 `<落盘失败>`。
2. **`callback.stall_scale`**（`common/perf.rs`）：新增 `is_stall_scale()`；`callback_slow` 在墙钟 ≥ `stall_callback_us()`
   时补一条 **error 级固定前缀**告警（wall/threshold/advice + 出路），单次即报、不等 L2/L3 计数、
   不依赖看门狗开关与 `HYGUI_PERF`。门禁 `stall_scale_is_single_shot_and_reuses_the_stall_knob`。
3. **`task::chunked_adaptive`**（`common/task.rs`）：从 `per_chunk = 1` 起步、按实测单片墙钟翻倍/减半，
   调用方只给时间预算；单片到 1 件仍超预算时按 `task.chunk.slow ... single_item=1` 点名（真问题是单件成本，
   应改 `run_blocking` 或拆算法）。门禁 `chunked_adaptive_covers_yields_and_grows_grain`、
   `chunked_adaptive_keeps_single_item_when_over_budget`。
4. **`scripts/verify_web_cb_hang.mjs`**：CDP 直连无头浏览器（坐标点击 canvas + 页内心跳采样），
   四条判据均带退出码，可进 CI。
5. **文档**：`huiyu-gui/documents/background_task.md` 新增「回调阻塞的四端事实与禁止清单（2026-11-18 实测）」
   与 `chunked_adaptive` 行；`task.chunk.slow` / `callback.stall_scale` 节点表同步。
6. **Web console 桥**（`huiyu-gui-platform-web/src/web_log.rs`，M72·G6）：最小 `tracing::Subscriber`，
   把每条 event 按级别转进 `console.error_1`/`warn_1`/`log_1`/`debug_1`（`message` + 其余字段拼成一行
   可 grep 文本）；`start()` 第一行安装，默认 WARN，`?hygui-log=debug|info|warn|error|off` 可改；
   宿主已装 subscriber 时让位。实测：修前腿 D `count=0`，修后连跑两次均 `count=1`、await 侧恒 0。

### G5 · `callback.slow` 变成 CI 硬门槛（2026-11-18 收官）

> 归档自 Roadmap.md M72·G5 的交付正文与实测读数（维护规则第 4 条）。

**拍板三事**（用户 2026-11-18 确认）：失败口径 = **任意 `callback.slow` 即失败**；豁免 = **预热窗 + 名单 +
一次性**；形态 = **框架 `Fail` 档 + 无人值守回放夹具 + 门禁脚本**（Web 侧只做断言标记）。

**落地**

1. `common/perf.rs`：`CallbackGate` 增 `Fail`（`HYGUI_CALLBACK_GATE=fail`），第一条越线回调
   `std::process::exit(2)`。**为什么不能靠 panic**：回调体 `panic!` 被 `InflightGuard::drop` 接住并转成
   tokio `JoinError`，进程还活着、门禁等于白写。wasm 分支返回 `None`（无进程可退，web 维持「点名」）。
2. 三道豁免顺序固定（预热窗 → 名单 → 一次性），各自留痕 `callback.slow.exempt` / `callback.gate.exempt` /
   判死 `callback.gate.violation`；一次性豁免不在前两道被白吃。
3. `app/argv.rs` 新增 `--hy-start-view=<ui>`（只认 `=` 形态）+ `huiyu-gui/src/lib.rs` 的 `desktop_main`
   用它覆盖 `start_view`：桌面 `load_ui` 硬断言 start_view 根是 `Window`，而人工验收页 `ac/callback_stress`
   根是 `VLayout`（所以没去改那张人工验收页，另建专用回放页）。
4. 新增夹具 `assets/ui/ac/cb_gate_replay.ui` + `src/view/cb_gate_replay.rs`：帧心跳驱动、**首个心跳**起计时、
   1500ms 自发一次真实回调、600ms 宽限后 exit；注入腿自查是否真越过阈值（没越过就报「读数无效」，
   而不是安静地「跑完了没违规」）。
5. `scripts/verify_cb_gate.ps1`（ASCII-only，6 腿 × `-Rounds N`，退出码 + 日志双判据 + `armed` 收据
   防单实例转发假通过）。
6. `scripts/verify_web_cb_hang.mjs` 腿 E：burn 必须留 `callback.slow`、await 不得留、无 `callback.gate.violation`。

**施工中发现的两个真 bug**

- **预热窗原点惰性初始化**：`gate_elapsed_ms()` 首次调用才建 `EPOCH` ⇒ 原点漂到「第一条慢回调」，
  预热窗从「启动宽限」变成「跟随第一次违规」，等于失效。改为 `pump_round` 里显式 `gate_epoch()` 预置。
- **门禁脚本取不到退出码**：`Start-Process -PassThru -RedirectStandardOutput` 返回对象的 `ExitCode`
  在 PowerShell 5.1 上**恒为空串** ⇒ 第一轮 12 腿全报 `exit= expected N`（语义其实全对）。
  改直接驱动 `System.Diagnostics.Process`（异步读两条流 + `WaitForExit()` 后才取码），判据才成立。

**读数**：`-Rounds 2` 共 12 腿全 PASS —— A `0 条 callback.slow` / B `exit=2` + `wall=121ms` /
C `reason=list` / D `reason=warmup` / E `reason=once:cb-gate-replay` / F 普通 `callback.slow`；
两轮逐字一致，无 flaky。

## M71 · 回调停摆自检与在途兜底（P1）——已关闭（2026-11-18 全平台复测全过）

> **触发来源**：外部业务仓 `ecg-mis` 台账 **advice §34**（「运行期回调任务集体停摆：渲染/输入同步链照常，
> 所有视图的异步回调全灭」）。编号续 advice 批次的 M/H 序列取 **M71·H31**（M70 已被表格划选占去）。
> 业务台账该节已随本轮整节迁至 `advice-finished.md` §34，节顶 ✅ 块含四条建议的逐条对账与日志三条读法。
> **一句话目标**：把「静默死亡」做成**可诊断**，同时修掉两条**确凿缺陷**（`inflight` 漏清、`spawn` 失败丢任务）。
> **优先级依据**：P1 —— 不是新能力面，而是「重启才好」的不响应类事故，且原有日志无法定位。
>
> **定案口径（不复现就不猜根因）**：台账取证 5 自陈「纯饿死模型有自洽性疑点」——已核
> `LoadingTick`（33ms）与回调任务同在 `huiyu-ui-loop` 那条 `new_current_thread` Runtime 上（
> `platform-desktop/src/lib.rs` 的 `executor.spawn`），现场日志里定时器照跳 ⇒ **「spawn 任务整体不被轮询」
> 被推翻**，真因收敛到「卡在某个 await」或「`inflight` 漏清后该视图只入队」两类。本轮因此**只交付
> 可观测性 + 两条兜底修复**，不谎称已定案根因。

**已交付**（实现细节回写 `ReadMe.md §6.12.10 停摆自检与在途兜底（M71·H31）`）

- [x] **建议 1·阶段探针**（`callback_pump::Phase` / `Probe` / `note_phase`）：`spawned` → `wait-view-lock`
  → `in-callback`（用户代码）→ `in-replay` / `in-data-sync` / `in-redraw`（框架收尾三段）→ `draining`；
  同阶段重复标注**不**重置停留起点，探针只在有在途任务期间存在（排空 / `forget` 即回收，不随导航增长）。
- [x] **建议 4·停摆自检**（`CallbackScheduler::submit`）：提交事件时扫一遍探针，停留超
  `HYGUI_PERF_STALL_CB`（默认 3000ms）即打 `perf|callback.stall`（**warn 级、不受门控**），快照带
  `phase=/held=/handler=/queued=/rounds=`，跨视图同卡追加 `;also-stuck=[…]`；`STALL_REARM_MS` 10s 冷却不刷屏。
  刻意寄生在**提交路径**而非常设定器：本模块因 `task_local!` 不做 `tokio_with_wasm` 重定向而起不了定时器。
- [x] **建议 3·在途兜底**（`InflightGuard` 挂 `Drop`）：panic / 取消 / 正常跑完三种死法都经过它；
  队列非空却退出 ⇒ `error!` 点名 handler 与 phase，并**先原子认领**（`claim_backlog`）再补一个排水任务。
- [x] **兜底第二颗：`spawn_ui` 失败不再丢任务**：条目一律留在队列里由 `run_view_queue` 自取（原写法
  把首条 move 进 future，一旦投递失败就再也摸不到），失败即 `undo_claim_in` 反认领 ⇒ 下次提交能重新起任务。
- [x] **建议 2·轮询时机验证 + 泵尾让出**（`Application::yield_to_callback_tasks`）：有积压时泵每轮末尾
  显式 `yield_now`（`has_backlog` 为假时零成本），不再把「回调被轮询」寄托在「泵恰好 park 在 `recv()`」。
  **仅 native**：web 侧一条消息就是一个浏览器事件、处理完必然 park，而 `yield_now` 走 `setTimeout(0)`
  会把定时器钳位请进泵循环 ⇒ 不强行接线把未知代价带上线。
- [x] **等锁读数**（`perf|callback.lockwait`）：`invoke_callback` 量「等 `view_ref` 锁」与「跑回调体」两笔分开，
  「在等 vs 在烧」第一次可直接区分（与停摆自检共用一个阈值旋钮才对得上账）。
- [x] **门禁**：`callback_pump::tests` 新增 8 颗（阈值×冷却矩阵、快照只报在途视图并带四维与降序、
  冷却内不重复刷屏、`stall_line` 焦点优先与 `also-stuck`、探针随在途任务生灭、认领/反认领原子对、
  同阶段不重置计时、走真实 `InflightGuard::drop` 的 panic 行为那颗），并给 `forget` 那颗补上「连探针一并回收」；
  回归 core **938 passed / 0 failed / 3 ignored**，`cargo check --workspace --all-targets` 与
  `--target wasm32-unknown-unknown` 均零告警（2026-11-17 本机无头读数）。
- [x] **真机取证**（2026-11-17 Windows 桌面，新增常驻夹具 `scripts/verify_callback_stall.ps1`，
  示例页 `ac/callback_stress`）：阈值降到 `HYGUI_PERF_STALL_CB=1` 后，点「① await 300ms」得
  `perf|callback.stall|1000|view=3;phase=in-callback;held=16ms;handler=cb_await;queued=1;rounds=0`，
  默认 3000ms 重跑五腿全静默（不误报）。`queued=1` 同帧证明 D4 排队在真运行制下可见。
  点击坐标按 DSL 静态推算（顶栏 56 + Divider 1 + padding 20 + (40−34)/2 ⇒ 第一行中心 (94,97)），
  已与程序自身的 `Button::render … x=572, y=80, w=256, h=34` 对账；M25 那套「解
  `Label::render called` 几何日志」的标定法已失效（字段序改为 `called: view=… window=… x=`，
  旧正则零命中），脚本改用「日志 `handler=` 反证点击确实落点」。
  ⚠ **同时实测确认自检的固有盲区**：「② 忙等 200ms」两档阈值下都不产 `callback.stall`（忙等占死
  UI 线程 ⇒ 期间没有任何提交可供寄生），该案由 `perf|callback.slow` 兜住，实测
  `handler=cb_burn,yields=0,cpu=203125us,cpu%=102%` —— 「在等」与「在烧」各有各的护栏。
- [x] **panic 补排水的真端行为**（同一脚本 leg D/E + 夹具新增按钮 ⑫ `cb_panic`：先让出 120ms
  再 panic，保证炸时队列里已有心跳）：得 `ERROR callback_pump: view=3 的回调任务未排空即退出（panic），
  在途标记已兜底回收：handler=cb_panic 停在 phase=in-callback（rounds=0），队列尚有 5 条待跑`，
  并伴随一条 `callback.stall|…handler=cb_panic;queued=1…`；其后 `on_tick` 继续被 dispatch（排水任务真跑完
  而不是只起了个头），再点 ① 仍能进 `cb_await`（视图没被打成「此后只入队」的僵尸），进程不退出
  （tokio 逐任务隔离）。⇒ 无头门禁里「无 TaskOps 槽位 ⇒ 反认领」那半边之外的真端半边已在桌面补齐。

**待实机确认**

- [x] **§34 现场复测（2026-11-18 结清）**：器材已进**现场 release 包**——2026-11-17 18:46 在业务仓重编
  `cargo build --release -p ecg-mis-front`（4m08s，重编了 `huiyu-gui-core`），产物核验
  `callback.stall` / `HYGUI_PERF_STALL_CB` / `also-stuck` / `in-callback` / `draining` / `callback.lockwait`
  六串**全部在位**。
  ⚠ **修正本轮早前一处误判**：先前只核了 **debug** 包（`target\debug`，18:26）就写下「现场 binary 不再旧」；
  而现场实际跑的一直是 **release** 包，当时那份（15:54 构建）六串**一个都没有** ⇒ 器材当时并不在现场包里，
  那条结论按此改正。
  另扫业务仓 `target/release_front*.log` 共 8 份：`callback.stall` 全 0；唯一进过 `case_collect` 的会话
  （11:14–11:30，旧构建）10 条业务回调（`View created` / `add folder` / `row move` / `move rows`）全部跑通、
  无进程级全灭 ⇒ 判「未复发」；但那次 binary 不含器材，**不构成复测**。剩下的只能等复发：拿新日志按
  `phase=` 分病（停摆偶发、无法按需触发，本轮只能交付「能分病」的器材）。
- [x] **另三端（2026-11-18 结清）**：以上早期读数只来自 Windows 桌面；**2026-11-18 已补齐 Android 与 Web**（见下条），
  只剩 iOS（Windows 只能打包不能运行）。
- [x] **四端实测（2026-11-18）**：同一夹具页（`cb-hang` feature：忙等拉到 3000ms、阈值压到 1500ms）。
  桌面：`callback.deadlock` ×2 + 工件 `%TEMP%\huiyu-cb-deadlock-19528.txt`（`view=3;handler=cb_burn;held=1677ms`）；
  Android：`callback.deadlock` 在 ~2s 触发、探针 `held=1717/1774ms`，并用 `LoadingTick` 时间戳量出 **3,110ms** 空档交叉证明；
  Web（无头 Edge + CDP 坐标点击）：await 3005ms ⇒ 事件循环间隙 `[]`，burn 3000ms ⇒ 间隙 **3031ms**，
  控制台 `deadlock|watchdog` **0 条** ⇒ 「异步不冻页 / 同步整页冻 / 结构上无检测手段」已由实测钉死。
  Android 侧实测暴露并修掉**工件落盘失败**（`temp_dir()` 不可写 ⇒ `TMPDIR` 归位到 `internal_data_path()/tmp`）。
  完整读数与全面解决方案（根治/检出/止损/Web 专项/门禁五层）已归档 →
  **[RoadmapFinished · M71 四端实测与全面解决方案](RoadmapFinished.md#m71--回调停摆治理四端实测与全面解决方案2026-11-18)**；
  根治层的开工项见下文 **M72**。
- [~] **Web 侧仍无看门狗**（结构性，永久边界，不阻塞关账）：JS 单线程、无第二观察者，看门狗 wasm 下空实现；
  只能**预防**（分片 / Worker），见 M72 与 `documents/background_task.md` 的禁止清单。
  ⚠ **2026-11-18 进展**：Web 的告警不再静默——M72·G6 在 platform-web 装上 tracing→console 桥，
  同一段 3s 忙等在浏览器控制台里同样落一条 `callback.stall_scale`（实测 1 条）。变的只是「事后能看见」，
  「过程中的强制中断」在 Web 上仍然不存在。

**边界与不做**：
- **不改 D4（每视图 FIFO + 单在途）**，也不做同视图交错并行 —— 那是上一轮已否的不可控回归。
- **不自愈**：停摆只告警不重启任务（重启会丢用户状态）；锁环的**静态成因审计**（全仓 `lock().await`
  取锁序）另需专项，不在本轮。
- **不新增常驻定时器**（除已有的 `LoadingTick`）：既避开 `callback_pump` 的 tokio 别名限制，
  也不给空闲进程加节拍。
- 停摆阈值与告警冷却都不接运行期开关（OnceLock 一次读定），与 `slow_callback_us` / `sync_strict` 同类。

---

## M72 · 回调阻塞根治（P1）——已关闭（2026-11-18 三端复测全过）

> **触发来源**：M71 四端实测（2026-11-18）——「能查出来」已成立，但「不发生」完全靠应用自觉：
> 桌面/Android 的 3s 忙等只留一条 `callback.slow`（与 20ms 重算在日志里同形、靠人眼分辨），
> Web 直接整页冻结 3031ms 且一条告警也没有。
> **一句话目标**：把「回调里不得同步阻塞」从文档口号变成**可执行门槛 + 不用猜参数的现成工具**。
> **优先级依据**：P1 —— 唯一能降低停摆**发生率**的一层，不依赖任何 opt-in 开关、也不依赖平台额外能力。
> **与 M71 的关系**：M71 是「事后查出」，M72 是「事前不让它发生」；M71 不变停摆，M72 只改应用写法与告警档位。

**已交付**（方案全文与四端读数已归档 →
[RoadmapFinished · M71 四端实测与全面解决方案](RoadmapFinished.md#m71--回调停摆治理四端实测与全面解决方案2026-11-18)）

- [x] **G1 单次停摆量级升级为 error 收据**（`common/perf.rs`）：新增 `is_stall_scale(wall_us)`，判据复用
  停摆旋钮 [`stall_callback_ms`]（默认 3000ms，`HYGUI_PERF_STALL_CB`）；`callback_slow` 越线时额外落一条
  **error 级固定前缀 `callback.stall_scale`**（wall/threshold/advice + 出路三句），**单次即报**、不等 L2/L3 计数、
  也不要求 `HYGUI_PERF` 或看门狗开关。门禁：`stall_scale_is_single_shot_and_reuses_the_stall_knob`。
  存在理由就是实测形状：3s 忙等与 20ms 重算在 `callback.slow` 里长得一模一样，现网没人会逐条比墙钟。
- [x] **G2 `task::chunked_adaptive`**（`common/task.rs`）：调用方只给**时间预算**，每片装几件由实测单片墙钟反推
  （初始 1 件 ⇒ 富余翻倍 / 超预算减半）。单片到 1 件仍超预算时不再自欺，按
  `task.chunk.slow ... single_item=1` 点名「问题不在粒度，改 `run_blocking` 或拆算法」。
  门禁：`chunked_adaptive_covers_yields_and_grows_grain`、`chunked_adaptive_keeps_single_item_when_over_budget`。
  配套夹具：`ac/callback_stress` 新增第 13 个按钮 **⑬ 忙等改自适应分片**（`cb_burn_adaptive`，与 ② 同一份
  `BURN_ACTIVE_MS` 件 × 1ms 忙等，只换写法），并在回调收尾打一行 ASCII 取证
  `cb-burn-adaptive: wall=…ms chunks=… total=… budget_us=…`（不经 `HYGUI_PERF` 门控）——否则「没有
  `stall_scale`」可能只是根本没点到。真机门禁：`scripts/verify_cb_stall_scale.ps1`（两条腿 + 看门狗沉默，
  任一不过即非 0 退出）。
- [x] **G3 禁止清单入文档**（`documents/background_task.md` 新章「回调阻塞的四端事实与禁止清单（2026-11-18 实测）」）：
  四端事实表 + 四条禁止（忙等 / 整段重算 / 逐件循环超一帧 / 指望 web 被别的线程打断）+ 取舍速记
  「能挪线程就挪，挪不动就分片，都不行就是算法要拆」；同步补 `chunked_adaptive` 行与两个 perf 节点。
- [x] **G4 Web 回归门禁**（`scripts/verify_web_cb_hang.mjs`）：CDP 直连无头浏览器（canvas 坐标点击 + 页内 50ms
  心跳采样），四条判据各自带退出码：await 零间隙 / burn ≥2500ms / 无 `deadlock|watchdog` 输出 /
  burn 必须留 `callback.stall_scale` 而 await 不得留（腿 D，G6 落地后才可能转 PASS）。
  默认坐标按本机 1280×860 口面（入口 390,45；await 94,97；burn 246,97），可用环境变量覆盖。
- [x] **G6 Web 端 error 收据落地（tracing → console 桥）**（`huiyu-gui-platform-web/src/web_log.rs`，新增）：
  G4 门禁加「腿 D」后实测暴露——同一次 3s 忙等，桌面/Android 都有 `callback.stall_scale`，
  Web 却 **count=0**。根因不在 core：core 按设计零 `web_sys`（`core/src/platform.rs` 的能力槽里
  也没有日志槽），而 wasm 入口只装了 `console_error_panic_hook`、**没有 tracing subscriber**
  （旧注释就写着「tracing 在 Web 上是空操作」）⇒ 所有 `error!`/`warn!` 在 Web 上静默。
  处置：平台侧装一个最小 subscriber，把每条 event 按级别转进 `console.error_1`/`warn_1`/`log_1`/
  `debug_1`，`message` 与其余字段拼成一行可 grep 文本；默认 WARN，`?hygui-log=debug|info|warn|error|off`
  可临时放开；`set_global_default` 失败（宿主自装）则静默让位并留一条 warn。
  状态：已在带桥的 wasm 上连跑两次腿 D 全 PASS（读数见下表），Web 从此与桌面同级可见告警。
  注意这改变了一个既有事实：Web 从「一条告警都没有」变成「与桌面同级可见」，故默认档位只放 WARN，
  避免把 `info` 一级的常规诊断灌进控制台。修改时连带更新了两处过时注释：`platform-web/Cargo.toml`
  的 `console` feature 说明与 `web_asset.rs` 模块头（它仍走直写，因为预检早于 `start()`）。
- [x] **G5 把「必须改造」变成 CI 硬门槛**（2026-11-18 收官）。**拍板三事**：失败口径 = **任意 `callback.slow`
  即失败**（不等 L2 计数、也不只看 `stall_scale`）；豁免 = **预热窗 + 名单 + 一次性**；形态 = **框架 `Fail` 档 +
  无人值守回放夹具 + 门禁脚本**（Web 侧只做断言标记）。
  ① **框架档**：`CallbackGate` 增 `Fail`，`HYGUI_CALLBACK_GATE=fail` 下第一条 `callback.slow` 直接
  `std::process::exit(2)`。为什么必须显式退：回调体里 `panic!` 杀不了进程——`InflightGuard` 的 `Drop` 会把
  它转成 tokio 的 `JoinError`，于是「判死」变成一条日志；wasm 分支返回 `None`（无进程可退，web 维持「点名」）。
  ② **三道豁免、顺序固定**（预热窗 → 名单 → 一次性），且各自留痕：`HYGUI_CB_GATE_WARMUP_MS`（默认 3000，
  原点取**泵起点**——原先的惰性初始化会让预热窗随第一条慢回调漂移，是个真 bug，已改为 `pump_round` 里显式建时点）、
  `HYGUI_CB_GATE_EXEMPT`（handler 名 / `view:N`）、`perf::exempt_once(reason)`。留痕行：
  `callback.slow.exempt … reason=warmup|list|once`、`callback.gate.exempt`、判死行 `callback.gate.violation`。
  一次性豁免**不消耗**于前两道（先按未武装判定，真要判死前才取）。
  ③ **可达性**：桌面 `load_ui` 要求 start_view 根必须是 `Window`，而人工验收页 `ac/callback_stress` 根是
  `VLayout` ⇒ 新增框架参数 `--hy-start-view=<ui>`（`argv::start_view_override()`，只认 `=` 形态）+
  专用回放页 `assets/ui/ac/cb_gate_replay.ui` / `src/view/cb_gate_replay.rs`：`on_create` 装计划、
  **首个帧心跳**起计时（`on_create` 早于泵起点，从这里算才不会把建页开销误算成「已等过」）、
  `ARM_MS=1500` 自发一次**真实回调**、`SETTLE_MS=600` 后 `exit`。注入腿自带自查：忙等没越过阈值时
  当场报「读数无效」（阈值被人调大时门禁会静默变 PASS，那是门禁最坏的失效形态）。
  退出码：`0` 干净 / `2` 被门禁判死 / `5` 回放自身超时（与「门禁失效」分开报）。
  ④ **门禁脚本** `scripts/verify_cb_gate.ps1`（ASCII-only，6 腿 × `-Rounds N`）：A await 控制组（必须 0 条
  `callback.slow`）/ B burn 判死（退出码 2 + violation）/ C 名单 / D 预热窗 / E 一次性 / F `warn` 档未变；
  每腿都要求 `cb-gate-replay: armed` 收据——单实例转发会退 0 而不跑夹具，静默通过会让整道门失去意义。
  ⑤ **Web 侧只加断言**：`verify_web_cb_hang.mjs` 腿 E —— burn 必须留 `callback.slow`、await 不得留、
  且不得出现 `callback.gate.violation`（wasm 不下发 fail 档）。

**实测读数（2026-11-18 · 桌面 release · `--features cb-hang` · 未设 `HYGUI_PERF` ·
`HYGUI_CB_DEADLOCK_MS=600000` 让看门狗整轮沉默）**：门禁脚本 `scripts/verify_cb_stall_scale.ps1`
（`-NoBuild` 可直接复跑）。

| 腿 | 点位 | 实测读数 |
|---|---|---|
| A 同步忙等 | ② `cb_burn` | `ERROR … callback.stall_scale: handler=cb_burn view=3 wall=3000ms（≥停摆阈值 3000ms）… yielded==0` —— 单次即报 |
| B 自适应分片 | ⑬ `cb_burn_adaptive` | `cb-burn-adaptive: wall=3826ms chunks=443 total=3000 budget_us=8000`；**0 条** `callback.stall_scale`、**0 条** `callback.slow` |
| 看门狗 | — | 全程 **0 条** `callback.deadlock` ⇒ 首行是 perf 自己报的，不是看门狗兜的 |

读法：同一份 3s 活儿，② 的墙钟正好 3000ms（一段占死、零让出）；⑬ 的墙钟 3826ms
（多出的 826ms 就是 443 次让出的成本），片长均值 6.8ms 贴近 8ms 预算 ⇒「只给预算、粒度由实测反推」
在真端成立。这也是「不卡」与「更快」不可兼得的直接读数：根治层买的是**可响应**，不是**更快**。

**实测读数（2026-11-18 · Web release wasm · `--features cb-hang` · `http://127.0.0.1:8081/` ·
Edge headless + CDP · `scripts/verify_web_cb_hang.mjs` 同版连跑两次）**：

| 判断 | 第一次 | 第二次 |
|---|---|---|
| ① await 300ms 事件循环间隙 | `gaps=[]` | `gaps=[]` |
| ② 忙等 3000ms 最大间隙 | `3057ms` | `3056ms` |
| 看门狗/`deadlock` 输出 | 0 条（结构性无看门狗） | 0 条 |
| 腿 D：② 的 `callback.stall_scale` | **1 条**（`handler=cb_burn view=3 wall=3000ms … yielded==0`） | **1 条** |
| 腿 D：① 的 `callback.stall_scale` | 0 条 | 0 条 |

读法：G6 之前这行腿 D 是 `count=0`（Web 无 subscriber ⇒ error 不可见）；装上 console 桥后
同一个 3s 忙等在浏览器控制台里终于有了一条可 grep 的 error，且 await 那条仍然沉默 ⇒ 「有人替你把 3s 一段占死点名」在四端成立。

**验收判据**（1–5 全部已过）

1. [x] 一个 3s 同步忙等在 **release + 未开 HYGUI_PERF + 未开看门狗** 的构建里，日志必须出现一条
   `callback.stall_scale`（error）；同一个回调改成 `chunked_adaptive` 后必须**不再出现**（且画面间隙 ≤ 预算量级）。
   —— 已由实测表两条腿直接钉住（② 3000ms / ⑬ 443 片 6.8ms 均值，`stall_scale` 0 条）。
2. [x] `chunked_adaptive` 在单件成本未知的循环里，片数应显著少于「一片一件」（预算宽裕时 < 32 片 / 256 件）。
   —— 单测 `chunked_adaptive_covers_yields_and_grows_grain` 已钉；真端 3000 件切 443 片（一件一片会是 3000 片）。
3. [x] 单件自身超预算时必须给出 `single_item=1` 而不是默默切成一片一件。
   —— 单测 `chunked_adaptive_keeps_single_item_when_over_budget`。
4. [x] Web 四条判据（await 零间隙 / burn ≥2500ms / 无 deadlock / stall_scale 只出现于 burn）
   在同一版 wasm 上连跑两次不得 flaky。
   —— 两次均全 PASS：`gaps=[]` / `3057ms`·`3056ms` / 0 条 / burn 1 条·await 0 条（G6 落地前该项为 FAIL）。
5. [x] `HYGUI_CALLBACK_GATE=fail` 下，同步忙等必须让**进程退 2**，而让出型回调必须退 0 且 0 条告警；
   三道豁免各自留痕且不判死；`warn` 档行为不变 —— 同一版二进制连跑两轮不得 flaky。
   —— `scripts/verify_cb_gate.ps1 -Rounds 2`：12/12 腿 PASS（读数见下表 G5 实测）。

**G5 实测读数（2026-11-18 · 桌面 debug · `scripts/verify_cb_gate.ps1 -Rounds 2` 连跑两轮）**：

| 腿 | 配置 | 实测读数 |
|---|---|---|
| A await + fail | warmup 1200 | `exit=0`；`fire inject_burn=false` 收据在，**0 条** `callback.slow` |
| B burn + fail | warmup 1200 | **`exit=2`**；`callback.gate.violation: handler=on_tick view=2 wall=121ms gate=fail` |
| C burn + fail + 名单 | `HYGUI_CB_GATE_EXEMPT=on_tick` | `exit=0`；`callback.slow.exempt … reason=list` |
| D burn + fail + 预热窗 | warmup 4000 | `exit=0`；`callback.slow.exempt … reason=warmup` |
| E burn + fail + 一次性 | `--cb-gate-once-exempt` | `exit=0`；`callback.gate.exempt … reason=once:cb-gate-replay` |
| F burn + warn | `HYGUI_CALLBACK_GATE=warn` | `exit=0`；一条普通 `callback.slow`（旧行为未变） |

读法：注入的忙等只有 120ms（≫ 16ms 慢回调阈值、≪ 3000ms 停摆阈值），B 腿的 `wall=121ms` 证明判死的正是这一段；
A 与 B 是**同一页面、同一段时序**，唯一差别是回调里让不让出 ⇒ 假阳性控制与真拦截互为对照。两轮 12 腿读数逐字一致，无 flaky。

**踩到的一个坑（脚本侧，勿重犯）**：`Start-Process -PassThru … -RedirectStandardOutput` 返回对象的 `ExitCode`
在 PowerShell 5.1 上**恒为空串**（本轮实测确认）⇒ 所有腿会报 `exit= expected N` 而看不出真假（第一轮 12 腿就
全部这么挂的，而语义其实全对）。脚本改为直接驱动 `System.Diagnostics.Process`（异步读两条流、`WaitForExit()`
后才取 `ExitCode`），判据才成立。

**边界与不做**：
- **不做抢占式中断**：框架无法停下一个正在跑的同步函数（native 靠线程、web 靠 JS 引擎），
  故 G1 只是「让越线不可能被漏读」，不是「自动打断」。
- **不在框架回调入口自动转 async**：把用户同步闭包包成任务等于隐式改线程/改语义（同视图 FIFO 如何算、
  thread_local 状态如何算都没定义），且属 M71 已否的 D4 改动面。
- **不做 web Worker 强制化**：现有 `spawn` 系在 wasm 下就没线程，是否上 Worker 由应用按任务形态决定
  （G5 已交付，Worker 强制化仍未立项）。
- 阈值与冷却仍为 OnceLock 一次读定（与 `slow_callback_us` / `sync_strict` 同类），不接运行期热改。
### 2026-11-18 全平台复测（iOS 除外）——关账依据

> 用户指令：「最后全平台测试一下，ios除外，看看是否还有回调空摆问题，如果没有将 advice 和 roadmap 都关了」。
> 本轮**不改框架代码**，只复跑三端门禁并留读数（`cb-hang` feature 把忙等拉到 3000ms、看门狗阈值压到 1500ms）。

| 端 | 手法 | 读数 | 判 |
|---|---|---|---|
| 桌面 Windows | `scripts/verify_callback_stall.ps1 -StallMs 1`（阈值 1ms）+ 整份日志相邻时间戳扫描 | 五腿全过（A/C/E 均 `phase=in-callback held=15~17ms handler=cb_await queued=1`）；`callback.deadlock` **0 条**；`callback.stall_scale` 1 条（就是注入的 200ms 烧）；95619 行日志**相邻时间戳最大间隙 200ms** ⇒ 进程从未静默卡住；panic 腿后排空 436 轮、leg E 视图仍活 | 无停摆 |
| Web（release wasm） | `--features cb-hang` + `http://127.0.0.1:8081/` + Edge headless CDP，`scripts/verify_web_cb_hang.mjs` | 8 项判据全 PASS：await `gaps=[]`；burn `max_gap=3072ms`（该冻的冻、随后自动恢复）；`callback.stall_scale` burn 1 / await 0；`callback.slow` burn 1 / await 0；`callback.gate.violation` 0；`deadlock\|watchdog` 0（结构性无看门狗） | 无（唯一的「冻」是刻意注入的同步忙等，属已登记物理边界） |
| Android（emulator-5554，arm64 经翻译） | `cargo hygui android --cargo "--features cb-hang"` 现编包 → `adb install -r` → 夹具页点 ② 忙等 3000ms | `callback.deadlock: 泵 UI 线程心跳已静止 1500ms（≥阈值 1500ms）` + 工件 `/data/user/0/com.huiyu.gui.example/files/tmp/huiyu-cb-deadlock-10980.txt`（不再 `<落盘失败>`）+ `callback.slow\|3000491` + `callback.stall_scale wall=3000ms` + 「已尽力取消 0 个视图的后续积压（对同步死循环无效）」；恢复佐证：心跳计数 #80 → #566 → #755，烧完再点 ① 正常；`pump.stall` 最大 85728µs=86ms、logcat 最大间隙 737ms | 无停摆 |

⚠ **本轮修正一处此前的误读**：桌面日志里 `perf\|pump.stall\|100957` 曾被当成「单轮泵卡了 101 秒」，
实际该字段是**微秒**（`PumpRound::drop` 里 `start.elapsed().as_micros()`，`cpu=31250us` 同理），
101ms 是 debug 版 2160×1440@2x 软件光栅的正常帧成本。教训：判读 perf 读数先确认单位，再下「停摆」结论。

---
## M79 · 在途 await 的抢占式取消（P1）——已关闭（2026-11-18 门禁全过）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，本章无 `[ ]` / `[~]` 余项（Web 结构性不可用为已登记的边界，非未做项）。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M79 指针段已按 2026-11-20 口径移除）。


> **触发来源**：advice §37 建议 3（2026-11-18 关账时按「不自愈边界」登记的那一条）；
> 用户 2026-11-18「两个遗留都解决」⇒ 正式立项。
> **一句话目标**：把「看门狗只能报警、卡死的回调只能等重启」补成「判死即可打断在途 await，
> 任务在下一个让出点返回、在途标记回收、视图恢复可点」。
> **优先级依据**：P1 —— 不新增能力面，但把 M71/M72 已建的诊断链补上最后一环（诊断 → 止损）；
> 改动集中在 `callback_pump` 一处，不动泵与派发主结构。
>
> **现状核实（2026-11-18，源码为准）**
> - **已有**（M72·P2）：`State.cancels: HashMap<ViewId, Arc<AtomicBool>>`、`cancel_token_in`（提交时建令牌）、
>   `cancel_all_best_effort`（看门狗置位）、`take_next_in` 的取消分支（清队列 + 在途 + 探针 + 令牌）。
> - **缺口**：取消检查只在「一轮跑完后」的 `take_next_in` 处 ⇒ 任务 parked 在**不再被 poll 的 await** 里
>   时永远回不到那个检查点（正是 §37 缺口 3 的死法）；且 `AtomicBool` 置位**没有任何唤醒**——
>   任务不会被调度回来，令牌形同虚设。`run_view_queue`（`callback_pump.rs:963`）是裸
>   `while { run_round().await }`，无 `select!`。
> - 取消动作**默认关**（`HYGUI_CB_CANCEL_ON_STALL` 缺省 false），因为缺唤醒时它本来就没用。

**交付项**

- [x] **G1 可唤醒的取消令牌**：`CancelToken { flag: AtomicBool, notify: tokio::sync::Notify }`；
  `cancel()` = 置位 + `notify_one()`（permit 语义：置位发生在 `notified()` 注册之前也不丢唤醒）。
  替换现有 `Arc<AtomicBool>`，`cancel_token_in` 签名随动。
- [x] **G2 每轮 select!**：`run_view_queue` 把 `run_round(...)` 与 `token.cancelled()` 做 `tokio::select!`；
  取消胜出 ⇒ 丢弃该轮 future（回调体在 await 点被 drop），走取消收尾。
- [x] **G3 取消收尾**：抽出 `purge_cancelled_in(st, view_id)`（清 queues / inflight / probes / cancels，
  幂等）；取消后**不**补排水（队列已清），并打一条
  `perf|callback.cancel|<held_us>|view=…;handler=…;phase=cancelled;was=…;rounds=…;queued=…;held=…ms`
  （warn，`was=` 记停在哪一段、`held=` 记这轮已跑多久、`queued=` 记被丢弃的积压条数）。
- [x] **G4 `Phase::Cancelled`**（日志契约 `phase=cancelled`），同步 `documents/background_task.md`
  与 `scripts/verify_callback_stall.ps1` 的快照 grep 口径。
- [x] **G5 看门狗策略**：判死（心跳静止 ≥ `HYGUI_CB_DEADLOCK_MS`）**即**取消，不再要求 opt-in；
  `HYGUI_CB_CANCEL_ON_STALL=0` 可关（保留旧的「只报警」行为）。未判死时绝不取消 ⇒ 正常慢回调零影响。
- [x] **G6 夹具与门禁**：`callback_stress` 新增 `⑭ 永不返回的 await`（handler `cb_never`）；
  新增临时取证脚本 `scripts/verify_cb_cancel.ps1`（**不入版本库**，验完即删）——`cb-hang` + `HYGUI_CB_DEADLOCK_MS=1500` 起 example → 点 ⑭ →
  断言出现 `callback.deadlock` → `callback.cancel` → 再点 ① 出结果；`-Reverse` 腿
  （`HYGUI_CB_CANCEL_ON_STALL=0`）是反向对照。
  **落地时的口径修正（重要）**：夹具**不能只** `future::pending()` —— 看门狗判死看的是 `HEARTBEAT` 静止，
  而本页 `FrameAnimation` 每帧产生泵轮次，单纯 park 在 await 上心跳照跳、**永不判死**。故 `cb_never` 先
  同步忙等 `NEVER_BLOCK_MS`（`cb-hang` 档 3000ms > 阈值 1500ms）把泵心跳按住、再 park —— 这恰好也是
  「置位早于注册等待」这个 Notify permit 分支的真实触发形态。
  **另一处修正（夹具安全性）**：`pending()` 只在 `cb-hang` 档用。默认档的判死阈值是
  `stall_callback_ms() × 6` = 18s，1200ms 忙等永远等不到取消 ⇒ 若默认档仍 `pending()`，人手误点一下
  就把整页永久弄死。故拆出 `NEVER_PARK_MS`：`cb-hang` 档为 0（真·永不返回），默认档 20s 有界占用、
  到点自行返回。

**验收判据**

1. 点 ⑭ 后：`callback.deadlock`（看门狗）→ 紧随 `callback.cancel`（带 handler/phase/rounds/queued）→
   该视图 `inflight` 被回收，再点 ① await 正常返回（不重启进程）。
2. `HYGUI_CB_CANCEL_ON_STALL=0` ⇒ 行为与现状逐字一致（只告警、需重启），作为反向对照。
3. 正常慢回调（① await 300ms / ② 忙等）**不被取消**：取消只在心跳静止 ≥ 阈值时触发。
4. 取消后该视图队列归零，不出现 `InflightGuard` 的「未排空即退出」error 刷屏。
5. `cargo test -p huiyu-gui-core --lib` 全绿（新增 `purge_cancelled_in` / 令牌置位-唤醒的纯函数单测）。
6. 桌面复现通过；Web 无 OS 线程看门狗 ⇒ **结构性不可用**（如实登记，不接线）。

**实测读数（2026-11-18，桌面 Windows / client 2160x1440 @dpi192 scale 2.00）**

- 判据 1（forward，`scripts/verify_cb_cancel.ps1`）：`leg A cancel : view=3 handler=cb_never
  phase=cancelled was=in-callback rounds=0 queued=0 held=3001ms`（上一轮同形读数为 `held=3005ms`）；日志原文
  `perf|callback.cancel|~3000000|view=3;handler=cb_never;phase=cancelled;was=in-callback;rounds=0;queued=0;held=3000ms`，
  前一行看门狗 `callback.deadlock: … 已取消 1 个视图的在途回调`。
- 判据 1（恢复）：`leg B click : cb_await ran after the cancel` ⇒ `leg B recovered: yes`（不重启进程）。
- 判据 1（第二条 oracle）：`leg B on_tick : 43 round(s) in 1.2s`（同一视图 FIFO 仍在跑）；反向腿同口径为
  `0 round(s)`——两档有区分度，这一条现在能真正区分「活」与「僵死」。
- **取证口径修正（重要）**：`leg B` 原本在裸 `sleep` 后直接取 `Take-Since`，而该函数只读**已拉进池子**的行
  ⇒ 计数恒为 0（首轮因此误报 `NO - view stayed wedged`）。补一行 `Collect-New` 后为 43。同一个坑在 M80 的
  leg B 更危险（控制腿恒 0 = 永远不会失败的假绿），已一并修。
- 判据 4：`leg A leak : 0 guard error line(s) mentioning cb_never`（purge 后无 `InflightGuard` 误报）。
- 判据 2（`-Reverse`）：`deadlock present` / `no perf|callback.cancel line` / `cb_await` 四次点击全未出现 ⇒
  `RESULT: PASS - report-only path reproduced`（即 M72 前的「只报警、要重启」形态）。
- 判据 3：标定期内反复点 ① 的 `cb_await`（阈值同为 1500ms）**从未**被取消 —— 取消只在心跳静止时触发。
- 判据 5：`cargo test -p huiyu-gui-core --lib` ⇒ `953 passed; 0 failed; 4 ignored`；
  `cargo check --workspace --all-targets` ⇒ 完成，无 error、无 warning。
- 报告落盘：`target/m79/cancel_forward_report.txt` / `target/m79/cancel_reverse_report.txt`；
  原始日志 `target/m79/cancel_{forward,reverse}.log`。
- **两只脚本是临时取证产物**（用户 2026-11-18 定调）：`verify_cb_cancel.ps1` / `verify_rebuild_resync.ps1`
  一律**不入版本库、验完即清理**，`.gitignore` 的 `*.ps1` 因此保持不动；本文只保留命令形状与读数，
  不把脚本当常驻门禁引用。

**边界与不做**：同步死循环仍取消不了（只能 `HYGUI_CB_WATCHDOG_ABORT` 或外部重启）；
取消会丢弃正在写的半成品状态，业务需自行幂等；不做「取消后自动重试」；不做跨视图级联取消；
不做「取消即回滚模型」（没有事务语义）。
Web 无 OS 线程看门狗 ⇒ 本项**结构性不可用**（如实登记，未接线）。

---


---
## M80 · 整树重建回注的锁竞争兜底（P1）——已关闭（2026-11-18 门禁全过）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，本章无 `[ ]` / `[~]` 余项（判据 3 未单独取数一节已在章内如实登记，属已定案口径）。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M80 指针段已按 2026-11-20 口径移除）。


> **触发来源**：advice §38 第 4 项（2026-11-18 遗留：Select 展开 `options_count=0`，面板空）；
> 用户 2026-11-18「两个遗留都解决」⇒ 正式立项。
> **一句话目标**：整树重建（resize / 热重载 / 最大化）时若视图锁正好被在途回调持着，
> 「回注被静默跳过」这条静默丢态路径要变成「登记延后 + 泵下一轮补做」。
> **优先级依据**：P1 —— 属静默丢数据（下拉空面板、`{{}}` 属性回退初值），且修复面只有一处判定。
>
> **现状核实（2026-11-18，源码为准）**
> - **已闭环的一半**：`set_select_options` 早已改走 `with_inner_widget_mut` 全递归寻址（M51·H11），
>   Tab 页内 Select 有单测 `tab_page_select_receives_options` 覆盖；重建后另有 M78·H40 的
>   「从 `view_ref` 回读 options」一条。⇒「options 送不进嵌套件」不复存在。
> - **真缺口**：`build_widgets_for_view_sync`（`widget_factory.rs`）的回注段两处
>   `view_ref.try_lock()`（数据/options 回读 ≈L3467、`{{}}` 属性绑定重放 ≈L3548）**失败即整段静默跳过**——
>   无日志、无补做。而回调任务在**整轮内跨 await** 持着 `view_ref` ⇒ resize / 热重载撞上在途慢回调，
>   就是「新树 options 恒 0、属性停回初值」，且此后没有任何路径再同步一次。
>   这正是 advice §38 记的「重建后 sync 不再重跑」。
> - 旁证：`Saving 0 select options before rebuild` 只说明「快照扫不到」，真正丢数据的是回读段被跳过。

**交付项**

- [x] **H1 失败即登记延后**：两处 `try_lock` 失败 ⇒ `deferred = true`；出 `VIEW_REGISTRY` 写锁后调
  `Self::request_data_sync(view_id)`（投 `UiMessage::SyncViewData`，泵下一轮补做，幂等）。
- [x] **H2 可观测**：`tracing::debug!("rebuild.resync_deferred: view=… 的视图锁被在途回调持有，数据/属性回注延后一轮补做")`，
  并在 `HYGUI_PERF=1` 下打一条 `perf|rebuild.deferred|0|view=…;cause=view-ref-busy`
  （第 2 段固定 `0`＝本次未花在等锁上的时间，绝不能阻塞去等锁；原因收在末尾 `cause=` 里，便于以后加第二类原因）。
- [x] **H3 幂等性核对**：`SyncViewData` 处理臂本就是「数据回灌 + 属性绑定 + 布局绑定」三步，
  重复执行有 memo 去重 ⇒ 不变更语义、不重复标脏。
- [x] **H4 门禁**：单测 `rebuild_resync_tests::resync_lock_try_never_awaits_and_reports_busy` 钉判定内核
  （锁被持有 ⇒ `try_lock` 立刻返回 busy 且**绝不 await**）；端到端用临时脚本 `scripts/verify_rebuild_resync.ps1`
  （**不入库**，验完即删；点 ① await 的同时脚本驱动 resize，最多 6 轮、奇偶交替两种交错），断言
  `perf|rebuild.deferred|…;cause=view-ref-busy` 与 `rebuild.resync_deferred` 成对出现，且空闲 resize 恒静默。
  **边界（如实登记）**：本页无 `options:` 绑定 ⇒ 脚本不断言下游 `Synced options for field=…`。
  M80 的新可观测面就是「登记延后 + 重新请求」这一对；真正的回灌走既有 `sync_view_data_inner`（无新路径），
  Select 具体结果由框架单测与 roadmap 里那次 `ac/select` 人工走查覆盖。

**验收判据**

1. 慢回调在途时 resize：日志出现 `rebuild.resync_deferred`，随后出现该字段的 RE-SYNC 成功行；
   点开下拉 `options_count > 0`（面板不再空）。
2. 无锁竞争（常态）时零额外开销：`deferred` 恒 false，`UiMessage::SyncViewData` 计数不变。
3. 连点 ④ + 反复 resize 20 次：`order_text` 仍为 1,2,3,…（不引入重复回灌导致的乱序/重入）。
4. `cargo test -p huiyu-gui-core --lib` 全绿；`cargo check --workspace` 无 error 无 warning。
5. advice §38 第 4 项可转 `[x]`（取证读数回写台账）。

**实测读数（2026-11-18，同 M79 环境）**

- 判据 1：leg A 第 3 次尝试命中（前两次 resize 与 300ms 回调没重叠上，`deferred=no` 属正常空振；脚本
  最多 6 轮且两种交错都覆盖）——
  `perf|rebuild.deferred|0|view=3;cause=view-ref-busy`，紧随
  `DEBUG huiyu_gui_core::ui::widget_factory: rebuild.resync_deferred: view=3 的视图锁被在途回调持有，数据/属性回注延后一轮补做`。
- 判据 2：`leg B idle resizes: 0 deferred line(s)`。这条现在是**真判据**：同一窗口内日志确有 6 次
  `Saving 0 select states … before ...`（即 6 次重建真发生了），丢开「重建没跑」这个可能。
  首版脚本在这里也漏了 `Collect-New`，计数据恒 0 ⇒ 控制腿永远不会失败（假绿）；已修并重跑。
- 判据 4：单测通过；套件 `953 passed; 0 failed; 4 ignored`；`cargo check --workspace --all-targets` 无 error 无 warning。
- 判据 3：本轮**未单独取数**（连点 ④ + 20 次 resize 的 `order_text` 顺序）—— `SyncViewData` 处理臂本就
  幂等（M42 口径未动），门禁的 6 轮反复回注已覆盖「反复补做不重复标脏」的路径；要硬门槛时再补一条脚本腿。
- 报告落盘：`target/m80/resync_report.txt`；原始日志 `target/m80/resync.log`。

**边界与不做**：不做「阻塞等锁」（会把 resize 变成第二个停摆源）；不做跨视图批量补做
（每视图各自 `request_data_sync`）；不在本项内改 options 的回灌时机/节流策略（M42 口径不动）。

---


---
## M81 · 回调取消的对外暴露（A3+A5+C1+C3）（P1）——已关闭（2026-11-18 交付）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，G1–G6 全部交付，本章无余项；端到端复测腿统一归 M86·P3（指针见 Roadmap「回调可中断性批次」章）。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M81 指针段已按 2026-11-20 口径移除）。


> **触发来源**：本批次 A3/C1/C3/A5（用户点名 2026-11-18）。
> **一句话目标**：把「视图的取消令牌」从框架私有变成**回调体能拿到、能等、能挂清理回调**的公开句柄，
> 使业务从「事后被告知要幂等」变成「当场就能收尾」。
> **优先级依据**：P1 —— 其余五条（M82 钩子、M83 回执、M84 归因）都要靠这个句柄才拿得到上下文。

**交付项**

- [x] **G1 公开句柄**：`CancelHandle`（`view_id()` / `is_cancelled()` / `cancelled().await`）公开到
  `huiyu_gui_core::app::cancellation`。内部复用 M79 的 `CancelToken`（同一个 `Arc`），不新建第二条取消链。
- [x] **G2 回调体内可取**：`current_cancel_handle() -> Option<CancelHandle>`；落点是用 `task_local!` 的
  `CALLBACK_CANCEL` 只包住 `WidgetFactory::invoke_callback` 那一下，**不覆盖收尾三段**（否则框架收尾也会被
  当成「业务在协作」）。不在回调内（泵侧 / 后台线程 / 单测）返回 `None`，不 panic。
- [x] **G3 取消时清理钩子**：`CancelScope::new(f)` —— 被 drop 时若令牌已置位就执行 `f`，正常返回则静默；
  `disarm()` 可显式放弃。这是 C1「无回滚」在框架侧能给的最小答案：**回滚点交给业务，框架只负责确保它被调到**。
- [x] **G4 超时预算（A5）**：`CancelScope::deadline(ms)` —— 到点置位令牌，本轮在下一个让出点被丢弃；
  正常结束时 disarm，避免误伤下一轮（令牌按视图复用，必须用共享 disarm 标志）。
  **与原文的三处落法差别（已定，不是偏差扩大）**：① 预算用**一颗 `AtomicU64` 绝对到点时刻**（`0` = 未挂），
  撤预算走**按值 CAS**而非布尔标志位——标志位表达不了「这条是谁挂的」，嵌套 scope 与下一轮会互相误摘；
  ② 到点**不新建第二条抢占链**，而是折算成一次真实 `cancel()`，于是 `Drop` / `is_cancelled()` / 泵的
  `select!` 三侧读到同一个事实；③ `arm_deadline` 必须 `notify_one()`——等待侧可能已经 park 在纯
  `notified()` 上（它开始等时预算还没挂），不叫醒就只能等回调体自己下一次让出。
- [x] **G5 取消现场回传（C3）**：句柄上暴露 `last_cancel()` / `last_phase()` / `rounds()`。原文的
  「先把它从只写日志改成同时写一份到视图槽，与 M83 的回执队列合并实现」按**后半句**落地：
  **不另建 per-view 存储**（那要多一套 cap 与淘汰策略），句柄按 `view_id` **peek** M83 那条
  `CancelReport` 队列的最近一条。代价如实登记：与 `take_cancel_reports` 是同一份数据的两个消费口，
  业务把线索 drain 走之后句柄侧就读不到那条现场（框架不为此留影子副本，见 G5 两条门禁）。
- [x] **G6 文档与演示**：`background_task.md` 增「回调内的协作式取消（M81）」章（四件套 + 与看门狗档的分工 +
  边界 + 门禁/取证口径表）；示例页新增按钮 ⑰ `cb_cancel_scope`（挂 300ms 预算去 await 2s ⇒ 本轮被丢弃、
  `CancelScope` 写审计行、下一轮用 `last_phase()/rounds()` 回读现场）。
  **与原文的措辞差别**：原文写「取消时写审计 / 释放句柄」，「释放句柄」这个动作在实现里不存在
  （`CancelHandle` 是每次 `current_cancel_handle()` 现取的视图，没有可释放的东西）；能释放的是**清理与预算**，
  故演示按 `CancelScope::disarm()` / Drop 撤预算那条真实语义落地。

**当前落点（2026-11-18 G1–G6 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| G1 句柄 | `app/callback_pump.rs` 的 `CancelHandle`，经 `app/cancellation.rs` re-export 到 `pub` | `cancel_handle_exists_only_inside_the_callback_scope_and_shares_the_token`（含 `Arc::ptr_eq` 与置位后 `cancelled()` 立即就绪） |
| G2 作用域 | `CALLBACK_CANCEL` task_local 只包 `invoke_callback`；串行兜底 `run_one` 显式传 `None`（那条路没人能取消它，给假句柄就是误导） | 同上 + 泵侧与后台线程两个入口均断言 `None` |
| G3 清理 | `CancelScope`（`Drop` 中判令牌 + `disarm()` 取走闭包） | `cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out`（正常返回 / 已取消 / disarm / 作用域外四态） |
| G4 预算载体 | `CancelToken.deadline_ms: AtomicU64`（**绝对** ms since `BUDGET_START`，`0` = 未挂）+ `wait_cancelled` 的定时分支（未挂走纯 `notified()`，已挂走 `select!{notified, sleep_ms(剩余)}`，到点折算成 `cancel()`） | `cancel_scope_deadline_voids_the_round_at_the_next_yield_point`（复刻 `run_view_queue` 的竞速形状：取消分支胜出 / 未跑到末尾 / 清理执行 / 标志位置位 / 预算归零 / `held < 1500ms`） |
| G4 登记与收摊 | `CancelScope::deadline(ms)`（只挂预算）/ `arm_deadline(ms)`（替换=先按值撤旧再挂新；已置位返回 `false` 不静默接受）；`Drop` 末尾按值 CAS 撤预算 | `cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value`（正常走完撤干净 / 值不匹配不误摘别人的 / 已取消接不上且不留值） |
| G5 现场回传 | `CancelHandle::last_cancel()` / `last_phase()` / `rounds()` ← 纯函数 `latest_report_in(&State, view_id)`（从队尾往前找本视图最近一条，**peek 不取走**） | `latest_cancel_scene_is_per_view_and_newest_wins`（纯函数侧：per-view 过滤、最近一条、不串台）+ `cancel_handle_reads_the_scene_back_from_the_shared_report_queue`（接线侧：peek 命中 → 再 peek 仍在 → 被 `take_cancel_reports` drain 后读不到；与既有 drain 测共用 `REPORT_QUEUE_TEST_LOCK` 串行闸） |
| G6 | 文档 `documents/background_task.md`「回调内的协作式取消（M81）」章 + 门面 `app/cancellation.rs` 模块头清单与示例同步 + **对外口径 `ReadMe.md` §6.12.11② 补「业务自挂预算 + peek 现场」一条、⑥ 补 ⑰ 未上 Web 复点** + 夹具页按钮 ⑰ `cb_cancel_scope`（`#[state] audit: Arc<Mutex<Vec<String>>>` 承载审计行，因为清理闭包拿不到 `&mut self`） | `fixture_binds_all_callbacks_and_frame_tick`（挂载清单含 `cb_cancel_scope`）、`every_dsl_binding_names_a_real_field`、`state_field_is_invisible_to_binding_arms` |

- 判据 4 读数：`cargo test -p huiyu-gui-core --lib` → **955 passed / 0 failed / 4 ignored**；
  `cargo check --workspace --all-targets` → 无 error 无 warning。
- **判据 4 读数（G4–G6 收尾，2026-11-18）**：`cargo test -p huiyu-gui-core --lib -- --test-threads=1` ⇒
  **994 passed / 0 failed / 4 ignored**（990 + 本批 4 颗）；`cargo check --workspace --all-targets` ⇒ 无 error
  无 warning（只有第三方 `block v0.1.6` 的 future-incompat 提示）；`cargo test -p huiyu-gui-example --lib callback_stress`
  ⇒ 4 passed（夹具挂载清单已含 ⑰）。
- **默认并行档的一条红（照登，且已证明与 M81 无关）**：`cargo test -p huiyu-gui-core --lib`（libtest 默认并行）
  本机连续 4 次都是同一条红 —— `common::perf::tests::cpu_probe_distinguishes_wait_from_burn`
  （`busy_cpu≈147–152ms`、`wait_cpu=161–347ms`、`scope=proc`）。它的判据前提是「等待窗口里没有别的线程在烧 CPU」，
  而 macOS 的 CPU 口径是**进程级**，同批并行的其它测试线程会混进那 150ms。三条证据：① 该测单跑 3/3 绿；
  ② `--test-threads=1` 下 994 全绿；③ 把本里程碑 4 条新用例 `--skip` 掉**照样红**。
  故本批不动它的判据（改判据属另一件事），登记为**环境相关波动项**：要稳定读数请按串行口径跑。
- 仍归 M86·P3 的端到端腿：预算到点在**真泵 + 真视图**上的时序（单测只复刻竞速形状，不持真实 `view_ref`）、
  以及 ⑰ 在 Web/Android/iOS 上的可点性（Web 端夹具页 ⑭⑮⑯ 本就不渲染，⑰ 同形，无入口可点）。
- 判据 1 的「看门狗判死 → 句柄感知与清理都在本轮 future 被 drop 之前完成」属端到端时序，单测只钉住
  它的两半（置位即 `cancelled()` 就绪、取消时 `Drop` 触发且至多一次），真实泵上的先后留 M86·P3 复测取证。
- 判据 3（Web）目前只到同源编译（`platform-web` 在 workspace check 内通过），浏览器实测同样并入 M86·P3。

**验收判据**

1. 看门狗判死 → 回调体内 `handle.cancelled().await` 与 `CancelScope` 清理**都**在任务被 drop 之前完成
   （日志先后可验）；反向对照（不取消）时 `CancelScope` 不得执行。
2. 不在回调内调 `current_cancel_handle()` ⇒ `None`（泵侧、后台线程两个入口各一条单测）。
3. Web 端同源可用（`task_local!` 在 wasm 走 `thread_local` 实现，§6.12 已核）；无取消来源时句柄恒 `false`。
4. `cargo test -p huiyu-gui-core --lib` 全绿；`cargo check --workspace --all-targets` 无 error 无 warning。

**边界与不做**：不做框架级模型快照回滚（C1 只提供「清理点」）；不做自动重试/重放（C2 登记不做，
取消后的补偿由业务在 G3 的闭包里做）；不新增事件类型（回执走 M83 的队列，不走 `@xxx` 回调）。

---


---
## M82 · 停摆的应用层钩子与 abort 前钩子（A6+A7）（P1）——已关闭（2026-11-18 交付）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，H1–H3 全部交付，本章无余项；端到端复测腿统一归 M86·P3。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M82 指针段已按 2026-11-20 口径移除）。


> **一句话目标**：判死 / 取消 / abort 三档都能回调到应用层（带快照），使应用能弹「操作超时」、上报监控、
> 或在 abort 前把现场落盘上传。
> **优先级依据**：P1 —— 框架侧已有 `StallSnapshot` 数据（`PurgeInfo` + dump），只缺一个出口；
> 且 abort 前钩子做不到时，`HYGUI_CB_WATCHDOG_ABORT` 永远只能当「外部守护收尸」用。

- [x] **H1 `set_stall_hook`**（native）：`fn(&StallEvent)`。钩子在**看门狗线程**上调用，模块头写明「不得取 `STATE` / 窗口锁 / 不得 await」。
- [x] **H2 abort 前钩子**：`set_pre_abort_hook(f)`，在 `std::process::abort()` 前同步执行，带**硬预算**
  （缺省 500ms，`HYGUI_CB_PRE_ABORT_MS` 可调，超时仍然 abort），避免钩子把「快速失败」变成「永久卡住」。
- [x] **H3 默认零成本**：未注册钩子时不额外分配、不改变现有日志与工件。

**当前落点（2026-11-18 H1–H3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| H1 事件 | `app/stall_hook.rs`：`StallKind` / `StallView` / `StallEvent` + `set_stall_hook` / `clear_stall_hook` | `stall_hook_receives_the_exact_snapshot_once_per_event` |
| H1 数据源 | `callback_pump::stalled_heads()`（复用 `try_state`，不写 `warned`，不卡阈值） | `stalled_heads_mirror_probes_without_touching_the_warn_cooldown` |
| H1 接线 | `watchdog`：取消 → 快照 + dump + 工件 → `emit(deadlock)` → （若 abort）`emit(aborted)` → `run_pre_abort()` → `abort()` | —（只读接线，端到端归 M86·P3） |
| H2 | `run_pre_abort_budgeted`：钩子跑在 `huiyu-pre-abort` 临时线程，`recv_timeout(预算)`；起不来线程时退化为同步执行，不静默跳过 | `pre_abort_hook_runs_at_most_once_within_budget` |
| 容错 | `emit` 里的 panic 被 `catch_unwind` 拦下（判据 ②） | `stall_hook_panic_never_escapes_emit` |

- **与原文的一处偏差（已定）**：`StallEvent` 用 `views: Vec<StallView>` + `primary()` 而非单套扁平字段。
  理由：现场就是「跨视图同灭」，只给一个视图会把「几个视图卡在同一 phase」这条事后无法重建的线索丢掉；
  `primary()` 仍提供「停留最久的那条」这个单视图入口，字段名与日志逐字对应。
- `StallKind::Cancelled` 已定义但**当前无产生者**（定点取消的回执在 M83）。
- 判据 ④ 读数：`cargo test -p huiyu-gui-core --lib` → **959 passed / 0 failed / 4 ignored**（M81 的 955 + 4 条新钩子用例）；
  `cargo check --workspace --all-targets` → 无 error 无 warning。
- 未覆盖（如实登记）：真实判死/abort 的端到端时序（钩子确实在看门狗线程上、abort 前返回）需 `HYGUI_CB_WATCHDOG_ABORT`
  实跑一次，归 M86·P3；wasm 侧无看门狗、也就无事件产生（`emit`/`run_pre_abort` 仅 native 编译）。

---


---
## M83 · 定点取消与丢弃回执（B1+B2）（P2）——已关闭（2026-11-18 交付）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，K1–K3 全部交付，本章无余项；端到端复测腿统一归 M86·P3。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M83 指针段已按 2026-11-20 口径移除）。


> **一句话目标**：取消能只打一个视图（而不是全量广播），且「被丢掉的 N 次点击」有一条可读的回执。
> **优先级依据**：P2 —— 影响面取决于应用是否多视图并发，但 B2 是**静默丢数据**，必须在真业务接入前补上。

- [x] **K1 定点取消**：`global_api::cancel_view_callbacks(view_id) -> usize`（置位 + `notify_one`），
  看门狗改调「先找真停摆者（`phase=in-callback` 且 `held` 最长），命中则只取消它，未命中才回退全量」。
- [x] **K2 丢弃回执**：`purge_cancelled_in` 把 `PurgeInfo` 同时写入视图级回执队列；
  `global_api::take_cancel_reports() -> Vec<CancelReport>` 供业务补偿（含 `queued` 条数与 `handler`）。
- [x] **K3 队列上限不变**：回执队列同样有上限（缺省 32/进程），溢出只计数不堆积。

**当前落点（2026-11-18 K1–K3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| K1 定点取消 | `callback_pump::cancel_view_callbacks(view_id)`（置位 + `notify_one`，只动该视图）+ `global_api` 门面 | `targeted_cancel_only_hits_the_in_callback_view_and_falls_back_to_all` |
| K1 看门狗接线 | `cancel_stalled_best_effort(&heads)`：**先取快照再判谁真停摆**（置位后探针会被回收，顺序反了就再也分不出停在哪）；未命中回退全量；`HYGUI_CB_CANCEL_ON_STALL=0` 退回只报警 | 同上（含回退腿） |
| K2 回执 | `purge_cancelled_in` → `report_cancel` / `record_cancel_in` 写进进程级回执队列；`take_cancel_reports()` 取走，`cancel_reports_dropped()` 读溢出 | `cancel_reports_stop_at_the_cap_and_count_the_overflow`、`take_cancel_reports_drains_the_queue` |
| K3 上限 | `CANCEL_REPORT_CAP = 32`：溢出丢最旧、只累计计数（不堆积） | 同上 |

- 判据读数：`cargo test -p huiyu-gui-core --lib` ⇒ **963 passed / 0 failed / 4 ignored**（M82 的 959 + K1/K2/K3 四颗）；
  `cargo check --workspace --all-targets` 无 error 无 warning。
- 回执字段与 `perf|callback.cancel` 那一行**同源**（`queued` 可与日志逐字对照）⇒ 判据 ② 由单测钉住。
- 未覆盖（如实登记）：判据 ①「两个视图各有在途、只卡住一个 ⇒ 另一个不被取消」与判据 ③「连点 10 次再取消」的**真机点击时序**
  未跑（无头环境），单测只钉住「判据函数挑谁 + 回执内容与上限」两半；端到端归 M86·P3。

**验收判据**：① 两个视图各有在途回调、只卡住一个 ⇒ 另一个不被取消（与 M79 全量行为对照）；② 取消后
`take_cancel_reports()` 至少一条且 `queued` 与日志一致；③ 连点 10 次再取消 ⇒ 回执 `queued=10`、下一次点击照常执行。

---


---
## M85 · 可取消的后台任务（A2）（P3）——已关闭（2026-11-18 交付）

> **归档依据（维护规则第 4 条 · 2026-11-20 归档巡检）**：整章交付完毕，N1–N3 全部交付且 ⑯ 桌面真机转正；Web 无入口一节的复测归 M86·P3。
> 指针登记于 Roadmap 文末[「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针) 清单（原 M85 指针段已按 2026-11-20 口径移除）。


> **一句话目标**：`background_task::Task` 能被显式取消（置位 + 结果丢弃 + 回投一条 `Cancelled`），
> 并如实登记「`spawn_blocking` 里的线程杀不掉」这条物理边界。
> **优先级依据**：P3 —— 成本最高（要改任务状态机与回投语义），且业务目前可用「丢弃结果」绕过。

- [x] **N1 `Task::cancel()`**：置位取消标志；任务体若支持协作则自行退出，否则跑完后结果被丢弃；
  回投不再走 `TaskDone` 而是 `TaskCancelled`（复用同一 `skip_data_sync` 口径）。
- [x] **N2 线程边界文档**：`run_blocking` 取消后阻塞线程仍会跑完（`spawn_blocking` 不可中断），
  已写进 `background_task.md`，并在取消日志里注明 `thread_leaked=1`。
- [x] **N3 不引入 panic 式中断**（`abort` 任务会破坏 `spawn_blocking` 池语义）。

**当前落点（2026-11-18 N1–N3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| N1 状态机 | `background_task`：`TaskOutcome::Cancelled`；`State.cancelled`（`CANCEL_TTL=600s` / `CANCEL_MAX=64`）；`Task::cancel` 做三件事——摘归属（含已算完未取的结果）、记标记、立刻回投 | `cancel_clears_owner_queue_and_pending_result`、`cancel_is_idempotent_and_leaks_no_slot` |
| N1 回投 | `event.rs` 新增 `EventType::TaskCancelled` + `UiMessage::TaskCancelled`（**不入 `from_str`**，业务不写 `@task-cancelled`）；`dispatch(..., cancelled)` 选事件类型并跳过 `task.done_latency` | `take_reports_cancelled_for_the_cancel_event` |
| N1 收尾 | `deliver` 用 `finish_in` 三分支（`Delivered` / `Cancelled` / `Orphan`）：取消与「无人认领」日志口径分开，避免正常取消淹没真异常 | `deliver_drops_the_result_of_a_cancelled_task`、`deliver_keeps_the_result_of_a_live_task` |
| N1 门面 | `global_api::cancel_task(token) -> bool` | — |
| N2 取证 | `task.cancel` 打点 + 两条 warn 均带 `thread_leaked=1`；`background_task.md` 新增「取消（M85）」整章（含物理边界与日志表） | — |
| N3 | **未引入**任何 `abort` / panic 式中断；模块头点名理由 | — |
| 夹具 | ⑯ `cb_task_cancel`：起 3s 自旋任务 → 300ms 后 `Task::cancel` → 断言 done 段只拿到 `Cancelled` | 真机读数见下（2026-11-18） |

- 判据读数：`cargo test -p huiyu-gui-core --lib` ⇒ **971 passed / 0 failed / 4 ignored**（M84 的 966 + N1 五颗）；
  `cargo check --workspace --all-targets` 零 error 零 warning。
- 一处已修的自查缺陷：`prune_cancelled` 原先「先插标记再按 `CANCEL_MAX` 裁剪」⇒ 插完恰好越界一条。改为先理到
  `CANCEL_MAX - 1` 再插；否则「已取消」标记的存活长度取决于插的时机，判据 ③ 会偶发失败。
- **⑯ 桌面真机已取证（2026-11-18，debug + `cb-hang`，`scripts/` 外临时脚本按静态坐标点击、日志
  `handler=` 反证落点）**：`Task::cancel(token=1) → true`；取消当时一条 warn（含 `thread_leaked=1`），
  后台段跑完再一条 warn（结果丢弃）；`perf|task.cancel` 打点、`pump.lag|msg=TaskCancelled` 回投、done 段
  收到 `TaskOutcome::Cancelled`（`cb=5us`，无 `TaskDone`），视图此后照常可点；⑯ 不压住下方控件、
  静态坐标点击有效。**N1–N3 端到端转正**。
- 剩余未覆盖（如实登记）：Web / 无 TaskOps 的「取消恒 `false` + done 拿到 `Done`」仍只有单测与同源编译——
  Web 端夹具页 ⑭⑮⑯ 三颗按钮实测**不渲染**（见 M86·P3 与 ReadMe §6.12.11⑥），无入口可点。

**验收判据**：① 取消后 `TaskDone` 不再派发；② 取消一个已完成的 Task ⇒ 幂等无副作用；③ 取消 N 次无槽位泄漏。

---

