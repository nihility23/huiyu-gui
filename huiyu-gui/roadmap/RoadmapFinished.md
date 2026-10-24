# Huiyu GUI Roadmap · 已完成归档

> 本文件归档 Roadmap 中**已完成/已关闭**的基线与里程碑交付记录：事实不再修改，只追加新条目
> （新关闭的里程碑整章移入此处）。进行中的路线图唯一维护处在 **[Roadmap.md](Roadmap.md)**，
> 其中对应位置只留指向本文件的指针。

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

---

## M5 · 生态（P3）——已关闭

文档站点化与 Chart 三轮扩充均完成（依据见基线表）。两项后续处置：

- `.ui` 可视化设计器**升格为独立大项 [M9](Roadmap.md#m9--dsl-可视化设计器wysiwyg-ui-编辑器p2)**；
- 「图表等高级组件持续扩充」转为**常设入口**：按用户诉求与 `assets/ac/` 覆盖面增补类型，
  沿用 Chart 三轮扩充范式（枚举 + 别名 + `set_attr` + `.ui` 示例 + `chart.md` 五处同步）。

---

## M7 · Html/WebView 组件完善（P2）——已关闭

#1–#12、#14 全部完成（压缩记录见基线表），仅 #13（Android 真嵌 WebView）移入 M6。
实现细节与平台边界（叠加模型固有约束、Web/Android 兜底行为）以 `documents/html.md` 与 ReadMe §8.3 为事实源。

---

## M8 · Scene3D 已交付部分（第一至十一档 + 实机补修）——里程碑仍在进行

> 完整进行中条目见 [Roadmap.md · M8](Roadmap.md#m8--scene3d-3d-渲染能力完善p2进行中)。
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
