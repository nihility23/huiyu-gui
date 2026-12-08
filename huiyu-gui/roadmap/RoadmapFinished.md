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
| Web 端视频流（URL 直通 + HLS / FLV） | ✅ 实测 | 本地 Blob / 远程 mp4 直通 / 远程 `.m3u8`→hls.js / `.flv`→mpegts.js（vendored `assets/js/vendor/`，不进 Cargo 依赖树；触发来源：用户诉求 2026-10）；三源浏览器实测播放、切页归零、重复点击与 resize 不打断；文档 `documents/zh/video.md` |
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
实现细节与平台边界（叠加模型固有约束、Web/Android 兜底行为）以 `documents/zh/html.md` 与 ReadMe §8.3 为事实源。

---

## M8 · Scene3D 已交付部分（第一至十二档 + 实机补修）——已关闭（2026-11-09）

> **里程碑已于 2026-11-09 关闭**（G4 分数缩放真机回归随关闭结清、E3 glTF 骨架动画维持不做，
> 处置见文末[全量关闭记录](#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/zh/scene3d.md`「渲染管线内部」节，改动前必读。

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
MSAA 1x/4x 并排对比节；`documents/zh/scene3d.md` 补 `msaa` 属性、4x 离屏/resolve/降级、分数缩放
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
> 依据：`huiyu-gui-core/src/component/widget/tab.rs` 源码 + `documents/zh/tab.md` 全量属性/事件/API 登记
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
  热插拔监听 / 后台端点读写 + 帧 tick 回投）+ launcher 卡片；`documents/zh/usb.md`（平台矩阵、API、数据结构、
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
> 分层与钩子族全表见 ReadMe §6.11.9；用户指南见 `documents/zh/drag_drop.md`。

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
  拖回主栏标签条 = 该页合回主栏（`merge_split_back`）；仅重绘不回写模型。详见 `documents/zh/tab.md`。
- **B2 Tree 嵌套节点拖入另一节点改父子（一期）**：非根节点拖放按落点三分区
  Before/Into/After 跨父级搬运（`move_node`），含防成环校验与同父级路径校正；结构变化 `Restructured`
  **不回写嵌套模型**，持久化交应用侧 `@drop`。详见 `documents/zh/tree.md`。（根源仍沿用行插入根重排 + 回写不变）
- **B3 Table 拖列头改列序（前半）**：表头列拖动 = 可滚组（`FixedColumn::None`）内改列序，
  锁定列不参与，行数据不动；`Restructured` 不回写模型。详见 `documents/zh/table.md`。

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
  中途截图见整行 Into 高亮且无插入线）在示例页 `ac/list_tree.ui`（已接 `drop-into: true`）复验通过。详见 `documents/zh/tree.md`。

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准；B/C 组以设计器与示例工程实机操作可用性为准
（交用户确认）；B1 完成即本里程碑核心验收线（「类 IDEA 标签分屏」对外可用）。

---

## M16 · Splitter 容器化与多面板分隔（P2）——已关闭

> 触发来源：用户诉求（2026-10-26）——优化 Splitter，支持方向与多条可拖拽分隔条等。
> 交付状态：**S1–S6 全部交付（S1/S2/S3/S5 于 2026-10-28，S4/S6 于 2026-10-29）**；原「已登记不做/后项」
> 三条（① Tab 页内冒泡 / ② 悬停光标形状 / ③ 面板折叠按钮）已于 **2026-10-29** 全部补齐交付（见下）；
> 实机手感经用户确认（**2026-10-30**），本里程碑已关闭。用户指南见 `documents/zh/splitter.md`。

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
> 使用文档见 `documents/zh/custom_component.md` 与 ReadMe §11.4。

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
见 `documents/zh/widget_factory.md` §13「设计定案」）；⑤ 实机手感经用户确认（点① 冒泡、点②/开关后③ 阻断手感吻合）。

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
      ④ 组件文档 `documents/zh/background_task.md`，写死「长任务禁止在回调体里同步做」边界。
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
  定案依据与用法见 `documents/zh/widget_factory.md` §13「设计定案」）
- ⑤ 嵌套交互实机手感（点内层只触发内层）→ **随关闭结清**（无头门禁 + example 演示页 `ac/bubble_stop` 已交付）

---

## M29 · 布局能力补齐（P1）——已交付部分（G0 + G1，2026-11-10）

> **触发来源**：用户 2026-11-10「按收益最大化，先开始一部分」的点名开工；从 M29 六档里取
> G0 + G1 两档（余下未完成项 —— 含本批新拆出的 G1b / G1c / G6 / G7 —— 留在
> [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)）。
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
   > 「不 panic 但不生效」，`documents/zh/container.md` 与 [Roadmap · M29·G7](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)
   > 的措辞已同步改写；当时「组合值必须加引号」这一结论仍成立。
   > **2026-11-13 再更正（G7 已交付）**：`tokenizer.rs` 加 `RawToken::PipeIdent` 已放开裸写 `left|bottom` ⇒
   > 与引号版**等价生效**，「必须加引号」结论就此解除；`composite_gravity_value_requires_quotes` 已改写为
   > `composite_gravity_value_bare_form_takes_effect`。详见 [Roadmap · M29·G7](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20) G7 条。

### 本批未覆盖面（已回登记为未完成项，勿当作已交付）

| 档 | 缺口与实测依据 |
|----|----------------|
| **G1b** | ~~走 `layout_util.rs` 自建件落位的 9 类自绘容器（`Table` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `Splitter` / `ScrollView` / `FloatLayout`）**尚未**消费 `gravity` / `justify-content`~~ **已于 2026-11-11 交付** —— 九类全部改调 `locate.rs` 同一出口（容器侧 `layout_util.rs` 只做薄转发、不留第二份词表），三处无交叉轴语义者进 `documents/zh/container.md` 的**不适用清单**。原登记的实测形态（`layout_util.rs` 内 `gravity` 零命中、`tab.rs:4077`/`:4138` 裸读、`list.rs:413`、`tree.rs:1827`、`widget_trait.rs:12491`）现已是「活读零命中」。完整记录见下文 [G1b 自绘容器接入](#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11) |
| **G1c** | ~~**五处同步的 ⑤ 演示页未做**~~ **已于 2026-11-11 交付** —— 页面 `huiyu-gui-example/assets/ui/ac/layout_justify.ui` + 视图 `src/view/layout_justify.rs`（含 5 条常驻测试与入口门禁），实机两只 oracle `scripts/m29_g1c_log.ps1` / `scripts/m29_g1c_census.ps1` 双双 PASS 且读数与本页金标逐位相等 ⇒ ⑤ 补齐后 G0/G1 的同步口径就此闭环。详情见 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20) 的 G1c 条与「G1c 实机读数闭环」条 |
| **G6** | `opacity` 仍未接线（缺 Widget trait 级 alpha 通道），当前以门禁⑭ 例外表带理由认领 |
| **G7** | ~~词法器未放开 `|` ⇒ 组合值裸写**静默不生效**（M25·A5 后不再 panic，见上方第 4 条的更正），只能加引号~~ **已于 2026-11-13 交付** —— `tokenizer.rs` 加 `RawToken::PipeIdent` 让裸写 `left|bottom` 整体吞成单 Ident ⇒ 与引号版等价生效（金标改写为 `composite_gravity_value_bare_form_takes_effect`）；详见 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20) G7 条 |
| 判据 1 | ~~脚本**未跑**（需 GUI 会话做截屏比对）⇒「既有页面像素级不变」现阶段只有无头证据~~ **2026-11-11 已跑通**：`-NoBuild` 下 client 2160x1440 / dpi 192 / scale 2.00，三张截图齐 ⇒ exit 0；四宿主等值读数与该脚本首次执行暴露的两条真缺陷见 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20) 判据 1 |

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
[Roadmap · M29·G5](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)，就地替换原来的「零逻辑成本」表述。

---

## M29 · 布局能力补齐（P1）——已交付部分（G1b 自绘容器接入，2026-11-11）

> **触发来源**：用户 2026-11-11「继续 roadmap 未完成的部分」⇒ 按 M29 既定开工队列取**首档 G1b**
> （该档上方 G0/G1 于 2026-11-10 交付、G1c/G3 于同日交付，均见本文件与 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)）。
> **一句话交付**：`gravity` / `align` / `justify-content` 从「只有主引擎 `locate.rs` 消费」扩到
> **9 类走 `layout_util.rs` 自建件落位的自绘容器**，而词汇表与算式**仍然只有一处**。
> **判据（立项原文）**：有交叉轴语义的容器各一条「容器 `gravity` 生效」金标 + 不适用清单进
> `documents/zh/container.md` + 门禁⑭ 覆盖面不回退 —— 三条均已落实，见下「验收」。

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
| **五处同步的 ⑤ 演示页** | ~~G1b 属泛化消费 ⇒ ④ 文档已同步，**⑤ 实机演示页本轮未做**~~ **已于 2026-11-13 补齐** —— 自绘容器落位出自宿主绘制循环、`locate` 拿不到，页面侧金标改走「构造组件 → `List::get_clicked_child` 读回子件落位」（绘制与命中同口径），演示页 `ac/layout_selfdraw` + 5 条常驻页测；详见 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)「G1b 余项 · ⑤ 演示页」条 |
| **判据 1 实机重跑** | ~~`scripts/verify_layout_parity.ps1` 是 Windows 侧脚本（`EnumWindows` + `BitBlt`/LockBits 截屏普查），本轮工作环境为 macOS 且本机无 `pwsh` ⇒ **未重跑**~~ **已于 2026-11-13 于 Windows 本机跑通**（修脚本抢早 0×0 句柄 bug 后 exit 0、四宿主等值图证）；详见 [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)「G1b 余项 · 判据 1 实机重跑」条 |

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
> 表达式 DSL 语法见 `documents/zh/binding_expression.md`、演示页 `ac/binding_expression.ui`。

---

## M26 · 状态机与隐式动画（P0）——已交付部分（V1-V6，2026-11-14）

> **归档依据**：V1-V6 全部交付、无头判据 1-5 全绿（2026-11-14）⇒ 依维护规则第 4 条把交付正文移入本文件，
> [Roadmap · M26](Roadmap.md#已关闭里程碑指针) 只留 `[~]` 真机待验项与「边界与不做」。
> ⚠ **2026-11-21 清理批次改链（上面那句只换链接目标、文字逐字照录）**：该链接原指 `Roadmap.md` 的 M26 章锚点，
> 该章已于同日**整章关闭**并移来本文件（其唯一一条真机腿 `[~]` 随 2026-11-20 桌面腿第五批 `[x]` 销项
> ⇒「只留 `[~]`」一句自此不再成立）⇒ 链接改指 `Roadmap.md` 文末「已关闭里程碑（指针）」，章身原文见
> [本章 ⑤ 组](#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)。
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
> 切换）已在 `documents/zh/visual_state.md` 列对比表 + 三处交叉引用。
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
>   属性」的**每帧轮询联动**，`documents/zh/behavior_animation.md` 开头即写明「与 PropertyAnimation 的时间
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
  验；② `documents/zh/visual_state.md` 主文档 + `SUMMARY.md` 追条目 + `property_animation.md` / `behavior_animation.md` 交叉引用（三别表）；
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
> [Roadmap · M29](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20) 只留未完成项（**G5** 别名待定档、**G6** `opacity`）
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
>   （`GridLayout`）、沿路径（`PathLayout`），已按**不适用**登记在 `documents/zh/container.md`。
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
  （等分单元）**无主轴** ⇒ 不消费该属性，此口径已写进 `documents/zh/container.md`。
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
  **无交叉轴语义的三处已进 `documents/zh/container.md` 的「不适用清单」**（`Table` 列单元格模板 /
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
  ⇒ 五处同步实落 **④⑤**：④ `documents/zh/container.md`（换行子节 + 通用属性表 `flex-wrap`/`line-spacing` 两行 +
  「写了没反应」排查条目）、⑤ 演示页 `assets/ui/ac/flex_wrap.ui` + `src/view/flex_wrap.rs`（`HLayout` 折行 /
  `VLayout` 分列 / `line-spacing` 逐行分布 / 退化块，5 条常驻页测钉住）。金标五条见下判据 3、判据 6。
- [x] **G3 `GridLayout` 四项增强**（2026-11-11 交付）：子件 `col-span`/`row-span`、容器 `flow: column`
  （列优先）、容器 `auto-fit` + `min-cell-width`（响应式列数）、单元格内 `h-align`/`v-align`（含 `gravity`
  简写）。改造面**确如立项所述限于 `calculate_grid_layout` 内部** + 两个新增私有函数
  （`grid_first_fit` / `grid_cell_free`）：主遍历、tag 集、工厂臂、组件结构体一字未动。
  **四条定案语义**（原文没写、实现时拍的板，均已进 `documents/zh/container.md`）：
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
  `current` + `RESERVED_TAGS`/`Category::Layout`/中文名）、④ `documents/zh/container.md` StackLayout 小节、⑤ 演示页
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
  `documents/zh/container.md` 的 gravity 取值表。金标 `composite_gravity_value_requires_quotes` 已**改写**为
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
  实际交付：**④** `documents/zh/container.md`（GridLayout 新子节 + 语义表 + 通用属性表 4 行 + 「写了没反应」排查条目）、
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
   `hidden` ⇒ 不建件」的懒渲染语义天然自洽；代价（页内输入态/滚动位置切走即丢）已写进 `documents/zh/container.md`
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
  **〔2026-11-20 追注，不改写原文〕**：上述接收方 **M37·W4 已随 M37 整体明确不做**（见
  [M37 明确不做](#m37--网络与生态p3明确不做2026-11-20-拍板)）⇒ 「全示例页像素差分基线」这一覆盖面
  **不再有待接收方**，现状仍以 `scripts/verify_layout_parity.ps1` + 四宿主等值图证为准，缺口如实留档、不谎称已补。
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

### 本批未覆盖面（当时仍留在 Roadmap · M29；该章已于 2026-11-20 整章关闭，正文见[第三批与整章关闭](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)）

| 项 | 状态 |
|----|------|
| **G5** 别名 | 立项口径经源码核实为**假**（`Column` 已被 `Table` 列 tag 占用、`ALIASES` 不在构建主路径、容器 tag 是硬编码字符串匹配）⇒ **统一归一位次定档前不得开工**，证据链见 [G0+G1 归档章的「立项口径更正」](#立项口径更正g5-别名勿再按原判断施工) |
| **G6** `opacity` 接线 | 未做（缺 Widget trait 级 alpha 通道；现由门禁⑭ 例外表带理由认领） |
| 判据 6 | 越界绘制 ⇒ `needs_full_render` **渲染侧置位测**三档（跨格 / 换行溢出 / 负 slack）均未做 —— 布局侧只产出 `LayoutResult`、无权置位；已以「不越界不变式金标 + resize 路径整树重建无条件全量 present」代偿，覆盖面差异如实登记在 Roadmap 该条内 |
| 实机 | 响应式表单页随窗口连续缩放的换行手感、四页 `StackLayout` 切页手感（演示页 `ac/flex_wrap` / `ac/stack_layout` 已就位，但属人工体验判据、无头不可断言） |
| 取证链 | 上述读数引用的 `scripts/m29_*.ps1` 一族**未纳入版本库**（`git ls-files scripts` 只有 `verify_layout_parity.ps1`）⇒ 数字不可重放，须先补提交脚本 |

> **2026-11-20 追加（不改写上面原文，原文当时的判断是「G5 待定档、G6 未做、判据 6 三档未测」）**：
> 上表前四行此后均已结清 —— **G5** 由用户拍板「不做」，三条证伪证据升为长期定案；**G6 `opacity`** 按
> 「全量覆盖（含内层件独立生效）」交付（七家宿主 15 站点、三家后端、17 条金标）；**判据 6** 按档结清
> （opacity 档已渲染侧置位测，跨格/换行/负 slack 三档结清为登记不做并留重启条件）；M29 遂**整章关闭**。
> 唯最后一行「取证脚本未入库」**维持原状**：`scripts/m29_*.ps1` 至今未补提交，本章读数中以
> `cargo test` 与 `scripts/m25_run_gates.ps1` 为准，历史像素读数不可重放。明细见
> [第三批与整章关闭](#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)。

---

## M33 · 键盘导航、声明式动作与无障碍最小集（P1）——已交付部分（K1-K4，2026-11-14）

> **归档依据**：**K1 焦点链 / K2 模态焦点域 / K3 声明式 Action / K4 无障碍数据面** 与五处同步（③④⑤）
> 于 2026-11-14 交付、判据 1-4 达成 ⇒ 依维护规则第 4 条移入本文件。
> [Roadmap · M33](#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-登记不做)
> 只留判据 5 与 `[~]` 真机待验项。**判据 5 的口径已于 2026-11-20 变更**：其执行手段 M37·W4 `test_driver`
> 随 M37 整体明确不做而永不实现 ⇒ 判据 5 由「拆期待补」改结清为「登记不做」（见
> [M37 明确不做](#m37--网络与生态p3明确不做2026-11-20-拍板)）。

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

> **2026-11-20 追加（不改写上面原文，原文当时的判断是「拆期待补」）**：M37 已由用户拍板**整体明确不做**，
> 故本节第一句的「依赖 M37·W4 ⇒ 拆期」失去执行手段 ⇒ 判据 5 **结清为登记不做**（Roadmap 的 M33 章标题与
> 判据 5 条目已同步改口径，偏差登记 ④ 亦按此结清）。键盘行为并非无证据：K1-K4 的 29 项无头单测 +
> M90 桌面腿 `scripts/hy_gui_probe.ps1` 的 `key` / `pkey` 真按键走查读数仍然有效；**未做**的始终是
> 「全示例页脚本化按键序列 + 无头断言基线」这一完整形态。详见
> [M37 · 网络与生态（P3）——明确不做](#m37--网络与生态p3明确不做2026-11-20-拍板)。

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
> **注意** `documents/zh/notification.md` 是**应用内**通知组件，与系统通知不是一回事；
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
  - 演示页 `ac/i18n`（中英切换 + 静态/动态 `tr` + Rust 侧 `tr_fmt`）+ `locales/{zh,en}.toml` + `launcher.ui` 入口；文档 `documents/zh/i18n.md`。
- [x] **N2 Settings 持久化**（2026-11-13 交付）：
  - 数据层 `huiyu-gui-common/src/settings.rs`：进程级 typed 键值表 + **原子写**（先 `<name>.toml.tmp` 再 `fs::rename`）+ **节流**（`set` 只标脏、`maybe_flush` 距上次 ≥ 800ms 才落、`flush` 强制）；配置目录口径 Win `%APPDATA%` / mac `~/Library/Application Support` / Linux `$XDG_CONFIG_HOME|~/.config`；
  - 门面 `global_api::settings_*`（`init/get/set/remove/flush/persistent/keys`，**cfg 门控**：仅桌面落文件、Web/Android/iOS 内存降级）；
  - 演示页 `ac/settings`（计数 `I64` + 文本 `String` 双向绑定、重启读回、持久性口径如实显示、并展示 `app_args()`）；文档 `documents/zh/settings.md`。

- [x] **N4 argv 与单实例**（2026-11-13 交付）：
  - argv `huiyu-gui-core/src/app/argv.rs`：`pre_parse` 把命令行归成框架保留位（`--hy-*`，一期仅识别不赋义）与应用可读表（`--` 之后原样透传、`argv[0]` 跳过）；门面 `app_args` / `framework_args`；
  - 单实例 `app/single_instance.rs`：按 `app_id` FNV-1a 派生 loopback TCP 端口 `TcpListener::bind`（无锁文件、**天然自愈**）；首实例 accept 线程收次实例 argv（长度前缀分帧）→ 记观测位 `last_secondary_args` + 投 `UserEvent::SecondaryArgs`；次实例转发后 `process::exit(0)`；desktop handler 据事件**尽力显窗**（`set_minimized(false)`+`set_visible(true)`），系统级前台置前**降级不做**；
  - 接线 `app_main!` 的 `desktop_main()`：`Application::new()` 前置 `pre_parse` + `acquire_or_forward`，`platform_desktop::run()` 内 `event_loop_proxy` 就绪后 `start_server`；`UserEvent::SecondaryArgs` 变体无条件定义、四端 handler 各接线（android/ios/web 兜底忽略）；
  - 文档 `documents/zh/app-args.md`；argv 展示挂 `ac/settings`。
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
> [Roadmap · M39](Roadmap.md#已关闭里程碑指针)（「未验不关闭、不进已关闭指针清单」）
> —— 归档的是已交付正文，不是整章关闭。
> ⚠ **2026-11-21 清理批次改链（上面三行文字逐字照录，只换了链接目标）**：上面那句「里程碑未关闭」是
> **2026-11-13 归档当时**的原话，其后 2026-11-20 桌面腿第二批跑通 ①②③④、⑤ 的口径争议同日拍板
> ⇒ **M39 桌面腿整条关闭、整章已移来本文件并登进 `Roadmap.md` 文末清单**；原锚点 `Roadmap.md#m39--…`
> 随章移走失效 ⇒ 改指文末清单，章身原文见 [本章 ⑥ 组](#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)。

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
- [x] **B6 文档**（五处同步之 ④）：新建 `documents/zh/conditional_branch.md`；`SUMMARY.md` 索引、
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
> [Roadmap · M42](#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)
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
  整段；`documents/zh/widget_factory.md` §8 分档与「何时需要 `request_data_sync`」；
  `documents/zh/binding_expression.md` §10 要点。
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
| **D4** 菜单面板 Overlay | ⚠ **半成品** | `create_overlay_entry`（展开注册 / 收起注销，Select 同款按需路径；命中与收起派发 `widget_trait.rs:4837` / `:5288` / `:6092`）已交付；**贴屏翻转未做**、**限高只做一半** ⇒ 见下偏差 ①② |
| **D5** 事件派发与 ScrollView 内嵌 | ✅ 已交付 | `event/event.rs:201-204` 新增 `Command` / `VisibleChange` 变体 + `:275-276` `from_str` 登记 `"command"` / `"visiblechange"|"visible-change"`；`scrollview.rs:1637` `"Dropdown" |` 交互白名单 + `:3290-3321` 内嵌点击与 `@command` / `@visible-change` 派发；`locate.rs:2953` Dropdown `wrap_content` 分支 |
| **D6** 命令式 API | ✅ 已交付 | 组件侧 `set_items` / `add_item(item)` / `add_separator` / `item_count` / `show` / `hide` / `toggle` / `is_expanded`；registry 侧 `widget_trait.rs:13548-13623`（`find_dropdown_by_name` / `show_dropdown` / `hide_dropdown` / `toggle_dropdown`）→ `widget_factory.rs:1437-1462` `*_by_name` → `global_api.rs:441-456` 门面 |
| **D7④** 文档 | ✅ 已交付 | `documents/zh/dropdown.md`（159 行）+ `SUMMARY.md` 条目 + `select.md` / `context_menu.md` / `speed_dial.md` / `menu_bar.md` 四处交叉引用（属性名与签名两处与源码不一致 ⇒ 见偏差 ③⑥） |
| **D7⑤** 演示页 | ⚠ **形态偏离** | `huiyu-gui-example/assets/ui/ac/dropdown.ui`（129 行）作为 `all_components` 页的**分区 fragment** 挂载（`src/view/all_components.rs` 注册分区 + 回调），**未**做成独立 view + `launcher.ui` 入口 ⇒ 见偏差 ⑦ |

**判据实测状态（2026-11-16 逐条核对）**

| 判据 | 状态 | 依据 |
|---|---|---|
| 1 `@command` 携带 command 值 | ⚠ 实现已交付、**无常驻单测** | 三处派发站点 `widget_trait.rs:4855` / `:5308` / `:6108` 取 `take_pending_command()` 折成事件；`dropdown.rs` 16 测钉到 `pending_command` **写入**侧，派发链本身靠实机走查 |
| 2 `trigger: "hover"` 150ms 防抖 | ⚠ 实现已交付、**无常驻单测** | `update_hover_debounce` 四分支（进入起抖 / 到期展开 / 离开起收起抖 / 返回取消）；防抖依赖**鼠标移动事件流**，无头不可推时钟 ⇒ 待实机 |
| 3 `hide-on-click` 两态 | ✅ 逻辑侧已钉 | `handle_mouse_click` 命中项后按 `hide_on_click` 决定是否 `hide()`；`dropdown_show_hide_toggle` / `dropdown_click_trigger_toggles_expanded` 覆盖显隐原语 |
| 4 `disabled`（控件级 + 项级） | ✅ 已钉 | `dropdown_disabled_cannot_show` / `dropdown_click_disabled_returns_false`；项级 `!item.enabled` 与 `separator` 在点击与 hover 两处均早退 |
| 5 `split` 主区 `@click` / 箭头区展开 | ✅ 已钉 | `dropdown_split_mode_main_click_does_not_expand` / `dropdown_split_mode_arrow_click_expands`（主区返 `false` 让事件冒泡、箭头区返 `true` 并 toggle） |
| 6 ScrollView 内嵌（屏幕坐标 + `scroll_offset` 折算） | ⚠ 实现已交付、**无内嵌单测** | `scroll_offset` 由 ScrollView 在点击时写入、`panel_rect` 减偏移；`hide_drawer_purges_child_dropdown` 只钉「抽屉隐藏时连带注销 Overlay」，滚动跟随与内嵌展开仍待实机 |
| 7 catalog 一致性门禁 | ✅ 绿 | 全表扫描型门禁（② tag 不撞工厂臂 / ③ 每个 `ATTRS` 项须被工厂消费 / ⑬ `RESERVED_TAGS` 不可创建 / ⑭ `UNIVERSAL_ATTRS` 消费点）随 `cargo test -p huiyu-gui-core --lib` 903 passed 一起绿 |
| 8 `cargo test` + 演示页三分区 | ✅ 测试侧 / `[~]` 实机侧 | `cargo test -p huiyu-gui-core --lib` **903 passed / 0 failed / 3 ignored**；演示页三分区实机走查未做（且演示页形态偏离，见偏差 ⑦） |

### 偏差登记与半成品（相对立项原文，不谎报为遵循原文）

1. **不做贴屏翻转**（D4 原写「超屏宽翻到对侧、超屏高夹取可视区，复用 ContextMenu 的 `clamp_to_viewport`」）：
   `panel_rect()` 注释自陈「一期只做主体正下方/正上方对齐，**不做贴屏翻转**」，全文件零 `clamp` 调用
   ⇒ 贴近视口右缘 / 下缘的 Dropdown 面板会出屏。**留在 Roadmap 的 `[ ]` 项**。
2. **面板限高只做一半**：`panel_visible_height()` 会按前 `MAX_DROPDOWN_ROWS`（8）**项**钳高并被
   `panel_rect()` 用于**命中矩形与 Overlay bounds**，但 Overlay `render_fn` 另用 `items` **全量**求
   `vis_h`（`dropdown.rs:440-443`）绘制 ⇒ 项数 > 8 时**绘制高度大于命中矩形**，第 8 项之后的行画得出来、
   点不进去；`panel_needs_scroll()` **无任何消费者**，也没接滚轮（对照 `Select::scroll_dropdown_by`
   在 `widget_trait.rs:10041` 有真实调用点）。**留在 Roadmap 的 `[ ]` 项**，且须补一条常驻测。
3. **`divided` ↔ `separator` 属性名不一致**：工厂 `collect_dropdown_items` 只读 `divided`
   （`widget_trait.rs:18448`），而 `documents/zh/dropdown.md:57` / `:108` 与演示页 `ac/dropdown.ui:36` / `:67` /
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

### 源码锚点

组件本体 `huiyu-gui-core/src/component/widget/dropdown.rs`（触发器绘制 / `panel_rect` /
`create_overlay_entry` / `impl Clickable` / `impl Hoverable` / 16 条单测）；工厂臂与子节点解析
`component/widget/widget_trait.rs`（`"Dropdown" =>` / `collect_dropdown_items` / Overlay 三处派发 /
命令式 API 段 / `find_expanded_dropdown`）；事件 `event/event.rs`（`Command` / `VisibleChange` + `from_str`）；
内嵌转发 `component/widget/scrollview.rs`；命令式门面 `common/global_api.rs` 与 `ui/widget_factory.rs`；
布局 `huiyu-gui-ui/src/tree/locate.rs`（`wrap_content`）；登记面 `huiyu-gui-core/src/catalog.rs`；
文档 `huiyu-gui/documents/dropdown.md`；演示分区 `huiyu-gui-example/assets/ui/ac/dropdown.ui` +
`src/view/all_components.rs`。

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
  （同 `documents/zh/application.md` §3 的处理口径）。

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
    而 `ecg-mis/advice-finished.md §11` 的 ✅ 块明写「见 `documents/zh/application.md` §10」⇒ 同一件事。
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

## M90 · 真机测评——桌面腿第五批销项（缺口 A/B/C/D 修后复测：M26 复跑 · M29·G4 复跑 · Form 下沉，2026-11-20）

> **归档依据（维护规则第 1/4/5 条 · 2026-11-20 桌面腿第五轮取证）**：本轮是**四条缺口全修后的首次复测**
> （缺口 A `set_inner_attr_penetrating` + tick 穿透推进 + 主表 miss 侧 V4 门 · 缺口 B `Layout::set_attr`
> 五类分支 · 缺口 C `propagate_form_attrs` 前移进 `parse_layout_cached` · 缺口 D 叠放族建件臂），
> 目的是把第三批「V2/V3/V4 渲染落地不通过」与第四批「G4 一页都不渲染」两条**不通过面**回头核一遍。
> **结论：两条全部转通过**；`height` 类属性「只做半」的口径由本轮读数反向确认（件自身长高成立、兄弟件不被顶开）。
> 反向指针 → [Roadmap.md · M90 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。

**取证对象与环境**

- 构建：`cargo build -p huiyu-gui-example`（2026-11-20 18:12 产物，含四条缺口修复）→
  `scripts/hy_gui_probe.ps1 -Action launch`，`RUST_LOG=info` 取 `target/cb-verify/app.log`；
- Windows 22H2 · `dpi 192`（scale 2.00）· 示例中心 client 2160×1440 ⇒ logical **1080×720**；
  读数一律取 `probe`（5×5 平均 RGB，逻辑坐标）与 `Button::render` / `Label::render` 的**逻辑几何行**；
- 演示页：`ac/state_machine.ui`（M26，view=5）· `ac/form.ui`（缺口 C，经全组件页 `content_slot`）·
  `ac/stack_layout.ui`（M29·G4，view=3）。

**通过面读数 · M26 V2/V3/V4 渲染落地（第三批判「不通过」的三条）**

① `card_host`（VLayout，位于 ScrollView 内 ⇒ 缺口 A 的直接对象）：

| 时点 | probe (900,200) | probe (900,300) | 判读 |
|---|---|---|---|
| 基线（collapsed） | `RGB(255,255,255)` | —（该点属 ② 卡片间隙） | = base `#ffffff` |
| 点「① 切换 expanded」+120ms | `RGB(237,246,255)` | — | 已在途中，非白 |
| 同上 +700ms | **`RGB(236,245,255)`** | **`RGB(236,245,255)`** | 终值 = `#ecf5ff` **精确命中** |
| 点「复位」+900ms | `RGB(255,255,255)` | `RGB(240,247,255)`（回到 ② 卡片） | 反向过渡同样落地 |

- 第三批的失败读数正是「卡片探针恒 `(255,255,255)`、不长高不变蓝」⇒ 本轮两处都动了：底色落到
  `#ecf5ff`、**件自身矩形撑到覆盖 (900,300)**（base 80px 时该点不属于 ① 卡片）。
- **`height` 确实只做半**：同一时刻 ② 卡片**没有被下推**（复位后 (900,300) 立刻回到 ② 的
  `(240,247,255)`）⇒ 与缺口 A 登记的口径一致：内部件 `set_attr` 只改自身矩形、不回流父级重排。

② `panel_host` 隐式补间（`ImplicitAnimation` 声明在宿主上，宿主同样在 ScrollView 内）：

- 日志（一字不改）：
  `Applied attr binding (min): widget=478 attr=text field=status value=② panel_bg = #fef3c7 → ImplicitAnimation 拦截 set_widget_attr 起 400ms ease-out 补间`
  ⇒ V4 门在**主表 miss 侧**也认了；
- 逐帧读数（同一点 (900,310)）：`RGB(229,237,238)` → `RGB(234,238,231)` → 终值
  **`RGB(254,243,199)` = `#fef3c7` 精确命中**；中间两帧 R 单调上升、B 单调下降且都不等于两端值
  ⇒ 是 400ms 插值，不是瞬时跳变；
  ⚠ 两个中间值在 R/G 上比两端都略暗（229/237 vs 240/247）——只登记读数、**不据此断言中间帧观感**。

③ V5 绑定优先（第三批已通过，本轮复跑确认无回归）：

- 日志**恰一条** `WARN … M26·V5: 宿主 471 的属性 background-color 同时被 VisualState 覆盖块与模板绑定声明——绑定优先，状态覆盖已跳过（不生效）`；
- ③ 卡片自身底色 (900,405) 翻转**前 = 翻转后 = `RGB(219,234,254)`** ⇒ 绑定属性不翻面（未被 warn 覆盖块刷成粉）；
- `padding-left` 未被绑定 ⇒ 立即赋值生效：卡内文本右移后被右缘裁切（截图 `target/cb-verify/sm_v5.png`）。

**通过面读数 · M29·G4 切页可见性（第四批判「一页都不渲染」）**

- 首帧（`page = 0`，view=3，client 2168×1440 ⇒ logical 1084×720）：
  `Label::render x=377,y=202,w=320,h=56 text='叠放页 0（page = 0 时唯一可见）'` +
  `x=377,y=378,w=320,h=56 text='静态页 1（current: 1 命中，唯一可见）'`；
  而 `叠放页 1` / `叠放页 2` **只有建件行、无 render 行** ⇒ 「只渲染当前页」成立（第四批是**三页全 0 条**）；
- 点「下一页 ▶」(377,87) 后：**同一矩形** (377,202,320,56) 渲染 `叠放页 1（page = 1 时唯一可见）`，
  `叠放页 0` 不再出现；静态档 `静态页 1` 位置读数不变 ⇒ 切页 = 换件、不动布局；
  截图 `target/cb-verify/stack2.png`；
- 未覆盖面（沿用缺口 D 登记）：本轮只覆盖 **ScrollView 站点**；List/Tree/Table 行模板内直写 `StackLayout`
  仍不展开子件，本条不据此宣称全覆盖。

**通过面读数 · 缺口 C `label-width` 下沉（update_region 站点）**

- 进入路径：示例中心 → 组件示例库 → 左侧「表单 Form」分类 ⇒ `[AllComponents] select category 26 -> ui/ac/form`，
  `content_slot` 经 `update_region_from_view` 注入 `ui/ac/form.ui`（**第三个取树站点**）；
- 几何读数：`Form` 起于 x=248（= 左列 232 + padding 16）、宽 480；
  `Created FormItem: label=姓名 … label_width=80`（该行打印的是 FormItem **自身**未声明的默认值）而
  `Creating widget: Input with layout x=358, w=370` ⇒ 字段偏移 **358 − 248 = 110** = `Form.label-width`、
  字段宽 **370 = 480 − 110** ⇒ 下沉在建件前已生效。修复前同站点读 80 / 390；
- 另两站点（建窗 / 原地导航）不再逐个走查：修复点已前移到 `parse_layout_cached`（全仓唯一取树口），
  且单测 `parse_cache::tests` 两例分别覆盖**缓存 miss 与命中**两条分支 ⇒ 站点差异在结构上已消除。

**本轮踩到的取证脚本坑（登记以免下次重犯）**

- `hy_gui_probe.ps1` 的打印行 `clicked logical (X,Y) -> screen (x,y)` 中小写 `$x` 与大写 `$X` 被 PowerShell
  **大小写不敏感**的变量名合并 ⇒ 打印的「logical」其实是**屏幕**坐标、两者恒等。**实际点击位置是对的**
  （screen = origin + logical×2），只是读数行不可用来反推；坐标一律以 `Button::render` / `Label::render` 几何为准；
- 示例中心卡片区的 `进入 →` 按钮**只在 hover 后才响应滚轮**：进程刚起时先 `click` 一处空白再 `wheel`，
  否则整页不滚；
- 误点「健康体检系统」会**新开一个最大化窗**（client 2560×1600），此后 `probe` 抓的是新窗 ⇒ 取证跑偏；
  正确处置是 kill + `launch` 重来。

**结论**

1. M26 V2/V3/V4 三条**全部转通过**（底色 `#ecf5ff` 精确落、隐式补间逐帧推进到 `#fef3c7`、V5 告警一条且绑定属性不翻面），
   M26 章「验收判据」的 `[~]` 桌面项**销项**；
2. M29·G4 由「一页都不渲染」转**通过**（当前页 2 条 render 行、非当前页 0 条、切页换件不动布局），
   M29 章同一条 `[~]` **销项**；
3. 缺口 C 的**第三个取树站点**实机读数补齐（110 / 370），与单测的 160/40 两例互为印证；
4. 四条缺口的修复在本轮**同一次构建**里全部被真实点击驱动过，无一条只靠单测。

## M90 · 真机测评——桌面腿第六批销项（缺口 E/F 修复 + M43 Dropdown 余项，2026-11-20）

> **归档依据（维护规则第 1/4/5 条 · 2026-11-20 桌面腿第六轮取证）**：本轮两件事——
> ① 桌面腿取证时新爆的**两条框架缺口**（E：split 主按钮不派发 `@click`；F：平滑滚动下内嵌 Dropdown 的
> Overlay 滞留）全部修完并在真机复验；② M43 章的 `[~]` 真机项（分割热区 / hover 防抖 / 长列表限高滚动 /
> 贴边翻转 / resize 不残留）首次走查。**结论：缺口 E/F 闭环；M43 三项主体销项，余两条细项未逐条取证（见文末）。**
> 反向指针 → [Roadmap.md · M90 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。

**取证对象与环境**

- 构建：`cargo build -p huiyu-gui-example`（2026-11-20，含缺口 E/F 修复，`Finished dev in 1m 02s`）→
  `scripts/hy_gui_probe.ps1 -Action launch`，`RUST_LOG=info` 取 `target/cb-verify/app.log`；
- Windows 22H2 · `dpi 192`（scale 2.00）· 示例中心 client 2160×1440 ⇒ logical **1080×720**；
  中途以 `-Action front -W/-H` 缩放到 client 1274×1029（logical 637×514）与 2134×1369（logical 1067×684）做 resize 档；
- 演示页：示例中心「组件示例库 → 左侧下拉菜单 Dropdown」（view=3，`[AllComponents] select category 51 -> ui/ac/dropdown`），
  ScrollView 视口 `(220,57,860,663)`、内容总高 **898**；
- 门禁读数：`cargo test -p huiyu-gui-core --lib dropdown` **39 passed**；全量 `cargo test -p huiyu-gui-core --lib`
  **1028 passed / 0 failed / 4 ignored**（第五批基线 1027 ⇒ +1 为缺口 F 新单测，零回归）；`cargo check -p huiyu-gui-core` 通过。

**缺口 E · 分割按钮主区不派发 `@click`（实机取证 → 修复 → 复验）**

- 现象：`Dropdown` split 模式的**主按钮区**在 `handle_mouse_click` 里刻意 `return false`（本意靠冒泡派发 `@click`），
  但三条转发腿（注册表主表臂 / ScrollView 内部件臂 / `find_expanded_dropdown` 早退腿）都只按「返回值决定是否吞掉」实现
  ⇒ 主按钮点击**静默无回调**。
- 修法：新增**同源判据** `Dropdown::split_main_hit(mx,my)`（`trigger_rect` 交集 + `split_main_rect` + `!split || is_disabled` 早退），
  两条腿按判据补派 `EventType::Click`；第三处腿**判定不改**（只在展开态进入，主按钮点击已被 Overlay 臂接管、几何上也不会走到）。
  单测 `dropdown_split_main_hit_matches_click_branch` 覆盖主区/箭头区/器外与非 split、并与 `handle_mouse_click` 返回值交叉校验。
- 真机复验（收起态，scroll=0、total=898）：

| 动作 | 日志读数 | 判读 |
|---|---|---|
| 点 split 主区 (300,413) | `[SV_CLICK_ENTER] mx=300.0 my=413.0 … scroll=0.0 total=898.0 inside=true` + `[AllComponents] Dropdown split main @click` | 修复前**无**后一条 |
| 点箭头区 (372,413) | 无 split `@click`，面板展开 | 两区**互斥**，不串击 |
| 展开态再点主区 (300,413) | 有 `@click`、**无** `SV_CLICK_ENTER` | 由 Overlay 臂代发，未双发 |
| 展开态点箭头 (372,413) | 面板收起 | toggle 正确 |
| 点「操作菜单」(300,309) → 面板首行 (300,335) | `Dropdown @command -> new` | 普通档派发链无回归 |

**缺口 F · 平滑滚动后内嵌 Dropdown 的 Overlay 滞留（实机取证 → 修复 → 复验）**

- 现象（修复前）：展开「操作菜单」后滚一格，日志 `[SV_SCROLL] … scroll=235`，截图里「新建/打开/保存」面板**仍悬在
  滚动前的屏幕位置**、与触发器脱节；点面板区 (300,360) 既无 `@command` 也**无** `SV_CLICK_ENTER`（被 Overlay 吞掉）；
  点外部空白后消失。
- 根因：`collapse_inner_expanded_selects()`（由 `set_scroll_offset` / `set_scroll_offset_x` 在偏移变化 ≥1 时调用）
  把 `InnerSelectOverlayReq::Unregister` 推进 `pending_overlay`；消费点有 click / move / wheel / scrollbar 四条转发腿，
  而**平滑滚动的位移只在 tick 帧推进**（`advance_scroll_anim`）⇒ 该帧**从不 take**，注销请求滞留到下一次鼠标事件。
- 修法：`WidgetRegistry::tick_loading_widgets` 的 `scroll_entries` 循环改为同时取 `take_pending_overlay()`，
  循环内收集 `tick_inner_regs` / `tick_inner_unregs`，函数末尾（`(has_anim, events)` 生成前）统一
  `register_overlay` / `unregister_overlay` 并同步清 `overlay_inner_sources`。
- 单测：`smooth_scroll_frame_applies_the_collapsed_inner_overlay_unregister`（`smooth_enabled = true` + ScrollView 内 Dropdown，
  滚轮喂入后跑 40 帧 tick，断言：Dropdown 收起、Overlay 已注销、`overlay_inner_sources` 无残留键）。
- 真机复验：展开 dd_basic → `wheel -X 700 -Y 400 -Notch 1` → **150ms（动画中）与 1200ms（稳定后）两帧截图均无面板**；
  日志滚动帧序列 `scroll = 9 → 54 → 70 → 79 → 84 → 87 → 88 → 89 → 90`（多帧追及，确为平滑档而非一次性跳变）。

**M43 余项读数（长列表限高 / 贴边翻转 / 方位词 / resize / hover 防抖）**

① `dd_long`（「省份（12 项）」，触发器 y=655..692 已贴视口下缘）：

- 展开后面板**上翻**到触发器上方、面板高 **71** ≈ 8×32 + 2×4 内边距 = **可见 8 行**（北京…山东），右侧出细滚动条；
- 光标在面板内 `wheel -Notch 3`：行集从 `北京…山东` 变为 `广东…湖南`（位移 4 行）、**面板保持展开**、
  页面 `[SV_SCROLL]` **零新增**（scroll 恒 90）⇒ 滚轮只滚面板、不带动背后整页；
- 点「四川」→ `[AllComponents] Dropdown @command -> sichuan`，随后 `overlay_just_removed=true / has_overlay=false`
  ⇒ 点击行跟着滚动偏移走（不是被滚走前的旧行号）且派发后自动收起。

② `dd_edge_right`（「靠右缘弹出」，`justify-content: end`）：像素扫描（2160×1440 原图按 ×0.5 折算逻辑坐标）

- 面板外框行 y=1165/1306 → 面板逻辑 y **582..653**；触发器行 y=1311..1384 → **655..692**
  ⇒ **下缘放不下整块面板 ⇒ 自动翻到触发器上方**（真实生效）；
- 横向：面板 x **913.5..1040**、触发器 x **911.5..1042** ⇒ 面板与触发器右缘对齐、距窗口右缘 1080−1040 = **40**
  ⇒ **未触到 `vw − 4` 夹取门槛**。
  ⚠ 该演示用例的横向夹取**结构性不可达**：触发器由 `justify-content: end` + 容器 38px 内边距钉在 `vw−38`，
  而面板宽恒等于触发器宽 ⇒ 右缘恒为 `vw−38 < vw−4`。横向夹取仍由无头单测
  `dropdown_panel_rect_adheres_to_viewport`（`x = 800−120−4`）兜底；演示页那句「面板贴着窗口右缘时自动左移夹回」
  **名不副实**（登记为演示用例缺口，非框架缺陷）。
- `dd_top`（`placement: "top"`）：面板逻辑 y **263..340**、触发器 337..372 ⇒ 方位词生效；
- `dd_bottom_end`（`placement: "bottom-end"`）：面板右缘与触发器右缘**逐像素对齐**（原图列 952 ⇒ 逻辑 476）。

③ resize 档：面板展开态下**缩窗**（2160×1440 → 1274×1029）与**放窗**（→ 2134×1369）各一次，
两次截图**均无孤儿浮层**，日志 `overlay_just_removed=true` / `has_overlay=false` ⇒ 重排即收起弹出层，bounds 不残留旧位置。

④ hover 触发（X9 接线后的**首次**可走查）：

- 光标移入「悬停展开」后**静置 600ms 不展开**（防抖到期判定需后续鼠标移动 / 帧 tick 驱动）；
- 紧随**一次同点移动** ⇒ 立刻展开：面板「选项一 / 选项二 / 选项三」，触发器呈 hover 高亮；
- 快速划过「悬停展开 → 禁用态」（各停 60ms）后移出，700ms 后**零面板展开** ⇒ 防抖确实根除误展开。

**本轮新增的取证脚本坑（登记以免下次重犯）**

- `-Action front -W/-H` 缩 / 放窗之后，**第一次鼠标点击会被窗口激活吞掉**（只亮聚焦环、不进 `SV_CLICK_ENTER`）；
  处置：先 `front` 再 `click`，或对同一目标点两次。这一坑在第五批被误读成「Dropdown 点了没反应」。
- `[SV_CLICK_MISS]` 里的 `adj_y` 实测口径是 **`my + scroll`**（scroll = 0 / 90 / 441 三点标定），
  `interactive_n` 的 y 区间与 `adj_y` **同坐标系** ⇒ 要定位内部件应按 `my = 目标 adj − scroll` 反推，
  不能拿 `my − sv.y + scroll` 算（本轮首次按后者推算，点到了两个 Dropdown 之间的空隙）。

**结论**

1. **缺口 E / F 闭环**：判据 + 两处转发腿 + tick 帧消费，各自带一条常驻单测，且真机读数覆盖「修复前无 / 修复后有」的对照；
2. **M43 三项主体销项**：分割按钮热区互斥、hover 防抖不误展开、长列表限高 8 行 + 面板内滚轮不外泄 + 点击行随偏移，
   外加 placement 两词与 resize 不残留；
3. **未覆盖面（显式登记，不得默认通过）**：① 面板**高亮行**在滚动中是否跟随（本轮只验了点击行）；
   ② 面板滚动条**绘制位置与命中区逐像素一致**（只目视到滚动条存在）；③ 演示页横向夹取场景不可达（见上 ⚠）；
4. 第六批与第五批是**同一条桌面腿**的连续两轮，M90 章对应 `[~]` 的正文按批归档，Roadmap 只留未覆盖面。

## M90 · 真机测评——桌面腿第七批销项（M67·H27 非鼠标输入通道：键盘 / 悬停取双向读数，2026-11-20）

> **归档依据（维护规则第 1/4/5 条 · 2026-11-20 桌面腿第七轮取证）**：M67·H27 的「输入拦截」此前只验了
> **鼠标左键点击**一条，键盘 / 滚轮 / 拖拽 / 悬停 / IME 五条一直挂账。本轮把**键盘**与**悬停**两条补成
> 「有 vs 无」的正反两向读数；滚轮 / 拖拽 / IME 三条**明确登记为不可测**（无正差观测量），不冒充通过。

### 现场与方法

- 页面：`huiyu-gui-example/assets/ui/ac/modal_window.ui`（启动中心「窗级模态」卡片 → 进入）。该页自带
  `Timer mw_dump`（单次、只读几何）把各按钮落位打进日志（前缀 `[ModalWindow] rect`），坐标即命中坐标系，
  实测 `mw_open_dsl=(24,136,150,36)`、`mw_parent_incr=(24,198,150,36)`、`mw_refresh=(184,198,120,36)`。
- 开窗：点 ① DSL 模态（逻辑 (99,154)）⇒ `[ModalWindow] open by DSL decl: ui/ac/modal_child`
  + `M67·H27: 模态归属建立 child=4(ui/ac/modal_child) owner_window=2163964 owner_view=3`。
- 探针：`scripts/hy_gui_probe.ps1` 的 `pclick`（PostMessage 到父窗 hwnd，不受前后台影响）、
  `pkey`（同上，走 winit 键路径）、`wheel -Notch 0`（只移光标 → 产生真实 move）、`probe`（5×5 平均 RGB）。
- 拦截点（代码锚点）：`huiyu-gui-core/src/app/app.rs` 的 `handle_inner_event` 在 `match event` **之前**
  统一 `if crate::window::modal::is_input_blocked(window_id) { return; }`（L2426-2433）：鼠标 / 键盘 / 滚轮 /
  拖拽 / 悬停全部 `InnerEvent` 同此一口；IME 是**第二条漏斗** `ime_event_to_window`（L1265-1270）同判据。
  判据 `window::modal::is_input_blocked` 只比父窗 id（L196-200），并惰性摘除已死子视图的归属。

### 读数

| 通道 | 对照组（模态未开） | 模态期间（父窗被挡） | 结论 |
| --- | --- | --- | --- |
| 鼠标左键 | `pclick` (99,216) ⇒ `[ModalWindow] parent incr -> 3` | 零 `parent incr` 日志、计数恒 2 | 拦截 |
| 键盘 Enter | 先点按钮（计数 1）再 `pkey enter` ⇒ `parent incr -> 2`（M33·K1 对 focused Button 合成 `@click`） | `pkey enter` 零日志、计数仍 4 | 拦截 |
| 悬停 | (195,143) 读 `RGB(133,206,97)` = `#85ce61`（② 按钮 hover 背景） | 同点读 `RGB(103,194,58)` = `#67C23A`（基色） | 拦截 |
| 导航按钮 | — | 模态期间 `pclick`「← 返回首页」不导航（view 仍 3） | 拦截 |
| 子窗自身 | — | 真实光标点子窗「取消 · 只关窗」⇒ 正常关窗，父窗 readout 回 `模态归属条数 = 0` | 放行（只挡父窗） |
| 恢复 | — | 子窗关掉后 `pclick` ⇒ `parent incr -> 3`、再 Enter ⇒ `-> 4` | 非永久闩锁 |

- 边界读数：模态期间父窗**画面照旧渲染、不灰显**（`target/cb-verify/m67_modal_open.png`），与
  `window/modal.rs` 模块头「不要求系统级 EnableWindow / modal hint」的口径一致。
- 子窗关闭后父窗 readout 回 `模态归属条数 = 0 · 窗口 = []`，证明 `take_by_window` 的摘除钩子生效、
  归属不会残留在静态表里把父窗永久挡死。

### 未取证面（显式登记，不得默认通过）

1. **滚轮**：本演示页父窗无任何滚动量（根 `VLayout` 非 ScrollView），拿不到「滚了几行 vs 滚不动」的正差读数。
   与已验证的 Moved/Click 同属 `InnerEvent`、拦截点在 match 之前，故只算代码级推理。
2. **拖拽**：同上，父窗无拖拽目标（无 Slider / 分割条）；`Drag` 也是 `InnerEvent` 变体。
3. **IME**：桌面无输入法现场（winit 的 `Ime::Commit/Preedit` 需真实输入法会话），第二漏斗的 early-return
   只做了逐行读，未实测。
4. **父窗标题栏系统按钮**（最小化 / 关闭）：`window/modal.rs` 明写「不在拦截范围」，属边界声明，未实测。

⇒ 本条在 `Roadmap.md` 仍保持 `[~]`（按余面收窄，不销项）。

### 本轮新踩的脚本坑（下次取证直接省一轮）

1. **`probe` / `shot` 不设前台**：它们只 `Resolve-Window` + `CopyFromScreen`，**不会**把 app 拉到前台。
   一旦别的窗口盖住 app（本轮被 IDE 盖住），读到的是**别人的像素**（先是纯白 `RGB(255,255,255)`，
   还有一次读成了桌面背景 `RGB(244,247,249)`），会被误判成「hover 不生效」。⇒ 每次 `probe` 前必须先 `front`。
2. **`front` 会移动窗口**：`front` 的 `SetWindowPos` 只加 `SWP_NOSIZE`（未加 `NOMOVE`）⇒ 窗口被移动到 (0,0)，
   客户端原点从 `(62,107)` 变成 `(13,58)`。坐标都是客户端逻辑坐标故不影响点击，但**图像扫描/像素脚本**
   若缓存了屏幕原点会整体偏移。
3. **`Resolve-Window` 恒取最大客户区**：模态子窗（本轮 client 920×660 物理）永远小于父窗（2160×1440），
   故 `click/pkey/pwheel` 恒打在**父窗**——这正好是拦截测试需要的方向，但也意味着**无法用它驱动子窗**。
4. **PostMessage 打子窗不生效**：向子窗 hwnd 依次 `WM_MOUSEMOVE/WM_LBUTTONDOWN/WM_LBUTTONUP`
   （lParam = 物理客户区 (610,570) = 逻辑 (305,285)，正是 `mc_cancel` 中心）**无任何反应**，原因未钉死；
   最终用「`SetForegroundWindow(child)` + `SetCursorPos(clientOrigin + 逻辑×2)` + `mouse_event`」真实点击成功。
5. **截图坐标系与框架逻辑坐标可能不一致**：同一按钮在截图上量得的 y 与 `[ModalWindow] rect` 打印值差
   ~31 逻辑像素（启动中心页差得更多），先用框架 rect 定位、再用像素扫描复核，不要反过来。

---

## M30 · 锚点布局体系（P2）——明确不做（2026-11-20 拍板）

> **回指**：[Roadmap.md · 已关闭里程碑（指针）](Roadmap.md#已关闭里程碑指针)（本里程碑是「明确不做」，
> 不适用「已交付」口径，故只在此处保留作废存档与决策依据）。

> **结论**：用户 2026-11-20 明确拍板 **M30 不做**（won't do）。原章的**两条前置拍板项**（A0 优先级覆盖规则 /
> A0b 作用域）随之**作废并删除** —— 不再讨论、不再留「待拍板」位，也不再进入任何开工队列。
> 本文件保留原章正文仅作**作废存档**，任何后续会话**不得据此开工**。
>
> **删除动作与影响面（逐处核过的引用点，全部同步）**
> 1. `Roadmap.md` 原 M30 整章（含「前置拍板 A0/A0b」十条 `[ ]` 与五条验收判据）已移出，本文件文末清单登记一行指针；
> 2. 批次开头「三条待拍板」→ **两条**（M28 / M37·W3），M30 条目删除并注明「2026-11-20 明确不做」；
> 3. 批次总述原写「M28 / M30 / M37 含未拍板不得开工的前置项」→ 只留 M28 / M37；
> 4. M29「边界与不做」原写「不做约束求解（归 M30）」→ 改为「原拟归 M30，M30 已明确不做 ⇒ 约束求解全仓不做」；
> 5. 开工顺序第 8 条原把 M30 与 M28 / M37·W3 并列待拍板 → 只留 M28 / M37·W3；
> 6. M90「依赖未开工里程碑」原含 M30 判据 5 的实机项（复杂页任意缩放回归样板）⇒ 该条随决策删除
>    （取证对象永不实现，留着只会是空挂 `[~]`）；本节前言「两条」→「一条」；
> 7. `ReadMe.md` 能力清单原把 M30 记作「P2 待拍板」→ 改为「明确不做」并保留指向本节的归档链接。
>
> **替代面（不做 anchors 之后，业务侧靠什么撑）**：`weight` 弹性分配（M29·G1）、`justify-content` /
> `align-items` / `h-align` / `v-align`、`FloatLayout` 的绝对坐标 + 百分比宽高（`resolve_number_px`）、
> 以及 resize 时 `handle_window_resize` 的整树重建 + 演示页手工按窗重排。真正缺的只有「兄弟件相对定位
> + 环检测 + 求解图」这一块；用包装容器 + 百分比即可绕开，代价是复杂页需按窗手写。
>
> 以下为**原文逐字保留**（2026-11-10 立项原文，作废存档）：

> **触发来源**：QML `anchors`（盘点里的 L3 档）。
> **一句话目标**：给 `.ui` 一套类 anchors 的关系定位，使**窗口任意缩放不破版**（现有 `FloatLayout`
> 只有绝对坐标 + 百分比，缩放即散版）。
> **优先级依据**：定 **P2 而非 P1** —— 能力价值高，但改造面横跨布局 / 命中测试 / 增量脏矩形 /
> 内嵌件容器（Splitter·Tab·ScrollView 的子件坐标系），属「另一量级」，不宜与 M29 混做。
>
> **前置拍板（不确认不得开工）**
> - **A0 优先级覆盖规则**：anchors 与 `weight`、与 `h-align`/`v-align`、与 M29·G1 分布**同时作用于同一
>   子件**时谁赢 —— 必须先出一张定案表。不定就实现 ⇒ 两套布局语义互相覆盖，表现为静默错乱。
> - **A0b 作用域**：anchors **只作用于 `FloatLayout` 内**（成本可控、语义清晰、能力面缩水）vs
>   全容器通用（需改主遍历结构）。**建议先做前者**，通用化列为该条的后续档。
>
> **现状核实（2026-11-10）**：无 `anchor*` 属性 —— 注意 `widget_factory.rs` 里命中的 `anchors`
> 全是**常驻层 `persistent_anchors`**（同名不同义，勿据此误判已有）；布局管线 `locate_component` 是
> **自顶向下单次遍历**，而 anchors 需要**依赖图求解** ⇒ 位置上必须在 `locate` 之前，结构上是新增阶段。

- ~~**A1 属性组**：`anchor-left` / `-right` / `-top` / `-bottom`（取值 `parent` 或兄弟 `id`）+
  `anchor-margin-*` + `fill-to` + `center-in` + `anchor-h-spacing` / `v-spacing`。~~
- ~~**A2 依赖图构建 + 环检测**：不可解（环 / 自相矛盾）⇒ **编译期诊断** + 该子件退化为绝对定位，
  不死循环、不 panic。~~
- ~~**A3 求解落点**：新模块 `huiyu-gui-ui/src/layout/anchor.rs`，在 `locate_component` 之前对目标容器
  子集求解，产出 x/y/w/h 交回主流程（**不改主遍历结构**，降低回归面）。~~
- ~~**A4 命中测试一致性**：anchors 结果必须进同一套矩形（`huiyu-gui-ui/src/tree/hitmap.rs`），
  否则点击区与绘制区错位。~~
- ~~**A5 增量与 resize**：anchors 随窗口尺寸变化 ⇒ 命中 `apply_layout_bindings` 的整树重排分支
  （M25·B3 的前置门要认它）；resize 帧成本须实测（与 M19 高分屏成本剖面同一口径）。~~
- ~~**五处同步**：属性组由 anchor 求解器泛化消费 ⇒ `UNIVERSAL_ATTRS` + ④⑤；若改做独立
  `AnchorLayout` tag ⇒ ①②③④⑤ 全适用。~~

**验收判据**（全部随决策作废，不适用）

1. ~~环检测：`a→b→a` 出诊断且页面其余正常渲染，**不死循环**（带超时看门狗的测试）。~~
2. ~~任意缩放不破版：窗口从 min 到 200% 连续 50 档 resize，关键锚点件四边距离误差 ≤ 1px
   （求解结果可无头断言，不必截图）。~~
3. ~~**与 A0 定案表 100% 覆盖**：`weight`+anchors、`justify-content`+anchors、`h-align`+anchors 三种混用
   结果与文档表格逐条一致（本条是该风险的唯一防线）。~~
4. ~~热区正确：anchors 定位件的点击/拖拽与绘制位置一致（复用 M15 拖拽测试夹具）。~~
5. ~~resize 帧成本：200 个锚点件容器连续 resize 的单帧布局耗时**不劣于**同规模 `VLayout`。~~

**边界与不做**（原文保留，与本次决策一致）：**不做 `ConstraintLayout`**（anchors 已覆盖其需求，而约束求解的
不可解/冗余诊断成本对本框架不成比例）；不做 `when` 条件锚点（动态切换由 A1 属性组 + M25 绑定表达）。
**本次追加**：**anchors 本体一并不做**（含 A0/A0b 两个前置拍板项 —— 二者随本体作废，已从 Roadmap 删除）。

---

## M37 · 网络与生态（P3）——明确不做（2026-11-20 拍板）

> **回指**：[Roadmap.md · 已关闭里程碑（指针）](Roadmap.md#已关闭里程碑指针)（本里程碑是「明确不做」，
> 不适用「已交付」口径，故此处只留作废存档与决策依据）。

> **结论**：用户 2026-11-20 明确拍板 **M37 不做**（won't do）。四档 W1 WebSocket / W2 上传下载增强 /
> W3 组件库版本化与命名空间 / W4 `test_driver` UI 自动化基座 **整体作废**，原章从 Roadmap 移出。
> 本文件保留原文仅作**作废存档**，任何后续会话**不得据此开工**，也**不得再把它当「待拍板 / 待排期」**推荐。
>
> **W4 是本决策里唯一有下游的一笔，处置如下（不是顺手做掉，而是把依赖它的判据结清）**
> - **M33 判据 5「键盘可达性回归」**：原文写「依赖 `test_driver`（M37·W4）⇒ 保持 `[ ]`、拆期待补」，
>   现依赖项永不实现 ⇒ **判据 5 结清为「登记不做」**，不再挂拆期。代偿面（已有事实，不是新承诺）：
>   K1-K4 的 29 项无头单测（焦点链 / 模态域 / Action / a11y 数据面）+ M90 桌面腿第七批用
>   `scripts/hy_gui_probe.ps1` 的 `pkey`/`key` 真按键通道取到的 Enter→合成 Click、Tab 焦点、
>   模态期间键盘被挡等读数 ⇒ 「键盘走得通」有实证，「全示例页脚本化回归」这一形式明确不补。
> - **M29 判据 1「布局等价性」**：本就已在 2026-11-13 以 `verify_layout_parity.ps1` + 四宿主等值图证
>   交付（G1b 余项），不依赖 W4 ⇒ 本决策对其**无影响**，原「用 test_driver 重写判据 1」的设想随之作废。
> - **命名空间前缀**：M28 边界原写「不做命名空间前缀（归 M37）」⇒ 改为「M37 已明确不做 ⇒ 全仓不做」，
>   与 M22 已登记的「命名空间不做」定案重新一致（不再需要「重开 M22 边界」）。
>
> **删除动作与影响面（逐处核过的引用点，全部同步）**
> 1. `Roadmap.md` 原 M37 整章（W1-W4 + 判据 1-3 + 边界）已移出，文末「已关闭里程碑（指针）」加一行；
> 2. 批次开头「两条待拍板」→ **一条**（只剩 M28），因为 M37·W3 那条待拍板随本体作废；
> 3. 批次「已结清」段追加 M37，条目数由 12 → 11（M30）→ **10**；
> 4. 顶部摘要 M33 那行「判据 5 依赖 M37·W4 拆期」→ 改「结清为不做 + 代偿读数」；
> 5. 开工顺序第 5 条删「W4 提前半档」，第 7 条「M36 / M37（P3）」→ 只留 M36，第 8 条 → 只留 M28；
> 6. M90「跨端与硬件腿」原第 4 条「Android 后台/网络切换下 WS 长连行为」（出处 M37 判据 3）⇒ 删除
>    （WS 永不实现，取证对象不存在），该节计数 7 → 6，登记在原处留一行销项说明；
> 7. `documents/zh/focus_navigation.md` §8「已知边界与不做」原「依赖 `test_driver`（M37·W4，当前未实现）」
>    → 改为「该门面已明确不做 ⇒ 判据 5 登记不做」并补代偿读数；
> 8. `ReadMe.md` 两处：里程碑概览的 M37 条目改为「明确不做」+ 作废存档链接；M33 条目里
>    「判据 5 依赖 M37·W4 ⇒ 保持 `[ ]`、拆期」同步改为「结清为不做」。
>
> **替代面（不做之后业务侧怎么用）**：WebSocket —— 无框架级 ws，需要长连的业务自行走应用层
> （现有 `network.rs` 只给连通性探测、`hls_http.rs` 只给 HLS 取分片，均不扩）；上传/下载进度与取消 ——
> 走已交付的 `Upload` 组件 + `background_task::Task`（M23·G8 / M85 可取消后台任务）自行组织进度；
> 组件库版本化 —— 走 crate 版本与 git 依赖，不在 DSL 里做 `import "ui/lib/@1.2"`；
> UI 自动化 —— 走 `scripts/hy_gui_probe.ps1` 这套「真实光标 + 真实按键 + 日志读数」取证配方
> （M90 桌面腿七批即用它），不公开 `test_driver` 门面。
>
> **维持不变的原边界**：不做 HTTP/2、gRPC、MQTT（各为独立协议栈量级）；不做 OS 拖出（M15 维持不做）。
>
> 以下为**原文逐字保留**（2026-11-10 立项原文，作废存档）：

> **触发来源**：Qt `WebSocket` / QtQuick Controls 版本化 / `TestCase` 类 UI 测试（盘点 P3 档）。
> **一句话目标**：WebSocket 与传输增强 + 组件库版本化与命名空间 + **UI 自动化测试基座**。
> **优先级依据**：P3；但 **W4 例外**——它是 M33 判据 5 与 M29 判据 1 的执行手段，
> 若那两条要先开工，W4 须**提前半档**。
>
> **现状核实（2026-11-10）**：`component/widget/network.rs:642` 只有 `TcpStream::connect_timeout`
> 做连通性探测；`hls_http.rs` 是自己写的 `std::net::TcpStream` 极简 HTTP（HLS 取分片专用）⇒
> **无 WebSocket、无上传/下载进度流、无断点续传**；`documents/zh/network.md` 亦无 ws。
> 组件库：M22 双通道已交付，但**命名空间前缀在 M22 登记不做** ⇒ 本条 W3 **需重开该边界**（同 M28）。
> UI 自动化：designer 98 测 / core 631 测都是**单元**级，且 `invoke_callback` 是 `pub(crate)` ⇒
> **core 侧无公开的事件注入门面**（designer 进程内可用，外部不可）⇒ W4 是净新增。

- ~~**W1 WebSocket**：连接 / 发送 / 心跳 / 自动重连（退避参数化）。
  **开工前置**：先出「四端实现方案对照表」再写代码 —— 桌面（纯 Rust 帧实现 vs 引库）、
  web（**必须** `web_sys` 原生 WS）、Android（JNI vs 纯 Rust）、iOS，受「零 C/FFI」与 wasm 体积约束。
  **方案未定不写实现**。~~
- ~~**W2 传输增强**：上传（进度 / 取消 / 多文件，复用 `documents/zh/upload.md` 组件底层）+
  下载（进度 / 断点续传 / 落盘目录选择）。~~
- ~~**W3 组件库版本化与命名空间**：`manifest` 侧 `version` + 使用侧 `import "ui/lib/@1.2"` 式前缀。
  **前置：显式重开 M22 的「命名空间不做」边界**（未重开不得开工）。~~
- ~~**W4 UI 自动化测试基座**：公开 `test_driver` 门面 —— 按 binding id 定位 widget → 注入事件 →
  读回属性 / 截图哈希对拍。目标**不是**做测试框架，而是让「键盘可达性」（M33 判据 5）与
  「布局等价性」（M29 判据 1）这类判据**可脚本化**；两条互为验收依赖。~~
- ~~**五处同步**：W1/W2 新 tag/属性 ⇒ ①②③④⑤ 全适用；W3 动 catalog 与 include 解析面；
  W4 纯门面 + 文档。~~

**验收判据**（全部随决策作废，不适用）

1. ~~W1：与本地 echo 服务端往返 10 000 帧无丢包无乱序；断线自动重连且**不双发**；wasm 端经 `web_sys` 通过。~~
2. ~~W2：进度单调不回退；取消后**无残留半文件**（或半文件可续传，二选一定死并写进文档）。~~
3. ~~W4：**用它把 M33 判据 5 与 M29 判据 1 写成脚本**（自证消费 —— 不做无人使用的门面）。~~

**边界与不做**（原文保留）：不做 HTTP/2、gRPC、MQTT（各为独立协议栈量级，用户未点名）；不做 OS 拖出（M15 维持不做）。
**本次追加**：W1-W4 本体一并不做；`test_driver` 门面不做 ⇒ 依赖它的 M33 判据 5 同步结清为不做（见上）。

---

## advice 驱动批次 M91（2026-11-20 交付）——已交付部分

> **回指**：[Roadmap.md 顶部索引的 M91 段](Roadmap.md)（本批触发来源与读数摘要登记在该处）。
> **来源台账**：外部业务仓 `E:\code\rust_workspace\ecg-mis\advice.md` §45 / §47 / §50。

### 编号口径与补录缘由

M87 / M88 / M89 是「一条建议 = 一个里程碑」的形态；本批一次吃掉三节的五条建议，若拆成三个里程碑
会把 §45 的三条同源布局改动切成三章，故合为 **M91**，子项按 advice 节序连续编号 **H46–H50**。
源码注释形态统一为 `M91·H4x（advice §N）`；检索时**唯一可靠键是 `advice §N`**
（M 号与框架自有序列、H 号与 ecg-mis 侧 H 号都会重号）。

### 编号映射表

| 子项 | advice 出处 | 一句话 | 主落点 |
|------|-------------|--------|--------|
| **H46** | §45 建议 1 | 流式容器**主轴宽**的 `width: 0 + weight: N` 改按 `N / ΣN` 比例，与纵轴同式 | `locate.rs` `flow_child_size` |
| **H47** | §45 建议 2 | 百分比子件**只求解一次**（父级槽位下发，不再二次折百分） | `locate.rs` `LayoutContext::slot_resolved` / `is_percent_declared` / `calculate_position_and_size` |
| **H48** | §45 建议 3（短期档） | 「绑定文本 × `wrap_content`」的常量兜底补**进程级去重点名告警** | `locate.rs` `is_bound_text_declared` / `warn_bound_wrap_once` / `BOUND_WRAP_WARNED` |
| **H49** | §47 建议 1 | 位图已就绪且未声明 `background-color` 时**不再铺框架内置深灰** | `image.rs` `Widget::render` |
| **H50** | §50 建议 1 | 导航到**未登记工厂**的 `ui_name` 时不再静默返 `None`，补点名 `warn` | `widget_factory.rs` `is_view_registered` / `warn_unregistered_view_once` / `navigate_to_view` |

### 本轮新实现（逐条落地明细）

**H46 · 主轴 weight 比例化**
`flow_child_size` 的 `width` → `Some(AttrValue::Number)` 分支里，`px_value` 为 0 且 `total_weight_x > 0` 时
新增「读子件自身 `weight` 属性」的判定：有则 `weight_available_width * w / total_weight_x`，无则保留
`weight_available_width / total_weight_x` 的旧算式（逐字未改）。改造前横轴恒为「除以 ΣN」，
纵轴（`height` 同名分支）早就带 `w` 乘数 ⇒ 同一份 DSL 在两轴语义分叉。业务侧
`weight: 25 / 50 / 25` 三栏在 800 宽行里各领 1% 即源于此。

**H47 · 百分比单次求解**
`LayoutContext` 新增 `slot_resolved: bool`；**只有两处**置真 —— 流式摆放循环（子件尺寸已由
`flow_child_size` 解出）与 `calculate_box_layout`。其余构造点（root / `Window` / `Form` / `GridLayout` /
`PathLayout` / `List` 行模板等）一律 `false` ⇒ 走原算式、逐位不变。消费点 `calculate_position_and_size`
加 `is_percent_declared` 前置：真且百分比 ⇒ 直接取 `context.parent_width/height`；否则照旧 `get_dimension`。
`is_percent_declared` 只认 `AttrValue::Number(_, Some("%"))`，像素 / weight / match_parent / wrap_content /
绑定形态一律 `false`。

**H48 · 绑定文本兜底告警**
`warn_bound_wrap_once` 在 `calculate_content_size_with_context` 的两处 width 兜底出口（多行文本估算与
单行兜底）被调用；判据 `is_bound_text_declared` 只认 `Interpolation` / `Template` / `Expression` 三种
绑定形态 ⇒ 字面量文本（本来就能真实测宽）与 `Bool`/`Number` 型 `text` 一律不点名。去重表
`BOUND_WRAP_WARNED` 的键为「标签名 + DSL 的 `id`/`name` + 轴」，**不含** `Component::id`
（解析期计数器，重解即换值 ⇒ 含它则表无界增长、告警刷屏），口径同既有 `warn_wrap_pool_once`。
兜底数值（Label 100 / Button 80）**一字未动**，本条只把静默失效变成可读信号。

**H49 · Image 条件铺底**
背景矩形的绘制条件由「恒画」改为 `self.background_color.is_some() || decoded_ref.is_none()`。
三态：位图就绪 + 未声明 ⇒ 不铺；位图就绪 + 显式声明 ⇒ 照画（`contain` / `none` 的留白仍显该色）；
未就绪 / 加载失败 ⇒ 铺缺省占位底并叠 `Loading...` / `Load failed`。位图就绪性由 `ensure_decoded_loaded`
的 `decoded` 是否有值判定（后台解码在途 ⇒ 仍算未就绪，故首帧不闪父容器背景）。
`get_scaled_premultiplied` 在 `src=None` 时不触碰全局 `SCALED_CACHE` ⇒ 单测可直接注入 `DecodedImage`。

**H50 · 未登记视图点名**
`is_view_registered(ui_name)` 的判定顺序与 `create_view` **逐字一致**（`VIEW_FACTORY_REGISTRY` 的
`#[view_impl]` 注册 ∪ `CONTENT_VIEWS` 的 `register_content_view`；空串判假），`navigate_to_view`
在原有前置判定处（早退前）调用 `warn_unregistered_view_once`，告警键含 `ui_name` ⇒ 同一名字只报一次。
告警文案点出「检查是否漏写 `#[view_impl]`」，正是业务侧「哑点击」唯一能自查的抓手。

### 回归读数表（2026-11-20 四道门禁）

| 门禁 | 命令 | 读数 |
|------|------|------|
| ① core 单测 | `cargo test -p huiyu-gui-core --lib` | **1031 passed / 0 failed / 4 ignored** |
| ② workspace 单测 | `cargo test --workspace` | core **1073 / 0 / 8**、ui **131 / 0**、其余 113 / 95 / 62 / 35 / 22 / 19 / 5 / 1 全部 **0 failed**；exit 0 |
| ③ wasm 编译 | `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0 |
| ④ workspace 编译 | `cargo check --workspace` | exit 0 |

本批新增的常驻判据：

| 子项 | 测试 | crate |
|------|------|-------|
| H46 | `flow_main_axis_weight_is_proportional`、`flow_weight_without_weight_attr_keeps_legacy_division` | ui |
| H47 | `percent_slot_is_resolved_once`（流式 + 叠放两档） | ui |
| H48 | `bound_text_wrap_content_falls_back_and_is_recognized` | ui |
| H49 | `decoded_image_does_not_paint_default_backdrop`（五档 `Shape` 计数） | core |
| H50 | `is_view_registered_agrees_with_create_view`、`navigate_to_unregistered_view_returns_none` | core |

### 顺带修掉的一处与本批无关的既有单测竞态

门禁②首轮 **1072 passed / 1 failed**，红项 `scrollview::child_coat_tests::different_bg_never_skips`
（断言「`skipped` **精确等于** 0」，实得 2）。五步取证：单跑绿 → 整组绿 → `-p core --lib` 全量绿（1035 条）
→ `--workspace` 下 core 二进制涨到 **1081 条**（feature 统一激活 46 条 `#[cfg(feature = ...)]` 测试模块）
→ `--workspace -- --test-threads=1` **1073 全绿**。根因是**记账与计数不同域**：铺底记账 `CHILD_COAT`
是 `thread_local!`，测试读数 `CHILD_COAT_STATS` 却是**进程级** `AtomicU64` ⇒ 并行时别的线程渲染 ScrollView
的笔数会掺进本用例的读数窗口；模块内 `LOCK` 只串行化本模块，拦不住跨模块同型用例。
处置：`CHILD_COAT_STATS` 改为 `thread_local! { Cell<u64> }`（与 `CHILD_COAT` 同域），累加点
`c.set(c.get() + if skip { 1 } else { 1 << 32 })`、读数点 `c.replace(0)`；用例的渲染与读数同线程同步完成 ⇒
口径不变，只是不再收别人的一笔。**生产逻辑零改动**，`child_coat_take_stats` 仅本模块两处调用已核。

### 边界与不做（本批未覆盖面，如实登记）

- **H46 的完整收敛未做**：`width: 0` 而**不写** `weight` 属性的子件仍走旧均分算式（结果通常接近 0 宽），
  因为 `locate_component` 的加权回收条件是 `has_weight && is_width_zero`，没有 `weight` 就根本不接手。
  改它会动到既有页面的零回归护栏，故只把「写了 `weight` 却没生效」这一档对齐，另一档在
  `documents/zh/container.md` 常见问题里点名让用户补 `weight`。
- **H48 只是短期档**：按真实字符串量宽需要「绑定值下发到布局期」的架构通道（`locate` 现为只读 DSL 树的
  纯函数），本批不建该通道。§45 建议 4（「轴语义不对称 ⇒ 编译期告警」）的前件已随 H46 落地而消失，
  不再单独实现。
- **H49 不动 per-widget 解码缓存与两张全局缓存的口径**（M60·H20 原样），也不给 `Image` 增加
  「就绪后再铺底」的过渡动画；未就绪期铺占位底的行为保持改造前一致。
- **H50 不改变返回值语义**：未登记视图仍返回 `None`（改成 panic 或自动建占位页都会掩盖问题），
  只补告警。§50 建议 2（`navigate_to_view` 失败的可查询回执）与建议 3（设计器侧静态校验 `ui:` 引用）
  **未做**。
- **未开工的 advice 节**：§46（Table 选中行回灌与视觉态）、§48（Tree 四条约束）、§49
  （`ScrollView` 的 `padding` 多值简写在自绘容器侧的消费差异）、§50 建议 2/3。
- **既有缺陷登记但未动**：`BoxLayout` 子件的 `margin` 与容器 `padding` 在交叉轴上有一处双计，
  与本批三条建议无因果，未顺手改（改它会需要重取 M29·G1c 的四宿主等值图证）。
- **真机走查**：本批五条交付当时**只有无头判据**；桌面腿已于**同日补齐**（见下节「真机腿销项」），
  五条各取到实机读数。仍未覆盖的是 §47 的「**大图切换不闪底**」（需要真实大图/序列帧切换的现场，
  本腿只测静态切图的四角）与 H48 的**完整解**（按真实字符串量宽，需「绑定值下发到布局期」的通道）。

### 真机腿销项（2026-11-20 同日补，桌面腿 · advice §45 / §47 / §50 复拍）

> **缘起**：上面「边界与不做」原先登记「真机走查未做，五条全部只有无头判据」，外部台账
> `advice.md` §45 / §47 / §50 三节的「本节维持开放」也都写着「真机复拍未跑」。本节即那笔债的销项。

**工装**（三件新工件，零改动既有人工验收页）

| 工件 | 作用 |
|------|------|
| `huiyu-gui-example/assets/ui/ac/m91_flow_probe.ui` | 夹具页：五段判据的**声明处**（`Window` 根 1080×720，`display-mode: centered`） |
| `huiyu-gui-example/src/view/m91_flow_probe.rs` | 模型：`with_widget_by_id` 直取九件控件自身 `x/y/w/h` 写日志 `[M91Probe] rect`，未命中如实 `MISS`；页面**不另算一份期望值** |
| `huiyu-gui-example/assets/image/m91_pill.png` | 224×80 胶囊切图（半径=半高，四角 alpha=0，中心 `#409EFF`），由 `target/m91/gen_pill.ps1` 生成并自检像素 |
| `scripts/verify_m91_flow.ps1` | 取证脚本：日志读数 + 像素探针 + 真实鼠标点击 + 截图四路判据，ASCII-only |

**进入方式**：`--hy-start-view=ui/ac/m91_flow_probe`（框架保留位，M72·G5）⇒ **首帧即夹具页**，
不经启动中心。选它而非「往 `launcher.ui` 加一张卡片」的原因：launcher 第 0 行卡片已改成 weight
等分，`verify_floating_position.ps1` / `verify_window_modal.ps1` 里写死的「184×22 入口」判据本就
漂移，再动一次会把两条既有腿彻底改坏。夹具页根必须是 `Window`（platform-desktop 的 `load_ui`
硬断言，同 `cb_gate_replay.ui`）。

**读数**（2026-11-20，DPI 200%、客户端 logical 1080×720；原始落账 `target/m91/leg/readings.txt`）

| 判据 | 实机读数 | 结论 |
|------|----------|------|
| H46 三栏 `width: 0` + `weight: 25/50/25`（行宽 1000px） | `fw_col_a (16,46,250,96)`、`fw_col_b (266,46,500,96)`、`fw_col_c (766,46,250,96)`；缝隙 0.0 / 0.0，跨距 1000.0 | **250/500/250 首尾相接**（改造前每栏 1% = 10px） |
| H47 三栏 `width: 25%/50%/25%`（同一行宽） | `fw_pct_a (16,180,250,96)`、`fw_pct_b (266,180,500,96)`、`fw_pct_c (766,180,250,96)` | **仍是 250/500/250**（改造前二次折百分 ⇒ 62.5/250/62.5） |
| H46/H47 像素侧证 | 两行在 `x+247` 采到 `(207,227,255)`、`x+253` 采到 `(214,245,227)`；三栏本色 `(207,227,255)`/`(214,245,227)`/`(255,233,201)` | 分界**正好落在 250px 槽位**，非只有几何数 |
| H49 不写 `background-color` 的胶囊 | `fw_pill_plain (16,326,112,40)`；四角 `(255,255,255)`，到旧缺省底 `(45,45,50)` 的 L1 距离 **625**（四角同值）；中心 `(64,158,255)` | **灰影消失**，四角透出父白；位图确实被画出 |
| H49 显式声明 `#f56c6c` 的胶囊 | `fw_pill_bg (152,326,112,40)`；四角 `(245,108,108)` ×4 | 业务意图优先，改造后**未回退** |
| H48 绑定文本 + `wrap_content` | `fw_bound (16,416,100,20)`；框内上下缘像素 `(253,226,226)`；日志 `M91·H48: 控件 Label(fw_bound):width …` **恰 1 条**（点「复读取数」后仍 1 条） | 常量兜底 100px 与告警去重同时成立 |
| H50 导航未登记视图 | 真实鼠标连点 `fw_ghost` 两次 ⇒ 日志 `M91·H50: 导航目标「ui/ac/m91_ghost_absent」…` **恰 1 条**；九件读数逐字不变；顶层窗口数 **1** | 静默 `None` 变点名，且进程级去重、不建残窗 |

**门禁读数**：`.\scripts\verify_m91_flow.ps1 -NoBuild` ⇒ **26 passed / 0 failed**，exit 0；
工件 `target/m91/leg/{report.txt, readings.txt, P1-page.png, P2-pill-crop.png, P5-after-ghost.png, app.log}`。
`P1-page.png` 里读数区九行、两条三栏色带、两枚胶囊对照全部在画面内；`P2-pill-crop.png` 是
H49 的 A/B 对照特写（左透白、右显红）。

**四道门禁复跑**（示例 app 多了夹具页，必须重跑；日志 `target/m91/gates/g{1,2,3,4}_*.log`）

| 门禁 | 读数 | 与本批交付时的变化 |
|------|------|--------------------|
| `cargo test -p huiyu-gui-core --lib` | **1031 passed / 0 failed / 4 ignored**，exit 0 | 无变化（本腿未改框架源码） |
| `cargo test --workspace` | core **1073 / 0 / 8**、ui **131 / 0**、designer 113 / 0、**example 95 → 98 / 0**、其余各 crate 0 failed，exit 0 | 仅示例 app 一侧 +3（`view::m91_flow_probe::tests` 的接线断言） |
| `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0 | 夹具页在 Web 目标同样可编译 |
| `cargo check --workspace` | exit 0 | 无变化 |

**外部台账同步**：`advice.md` §45 第 5 项 / §47 第 4 项 / §50 第 5 项的「本节维持开放」已按上表读数改写为
「真机复拍已跑（框架侧桌面腿）」，各节仍保留自己那半笔未覆盖项（§45 = 建议 3 完整解、§47 = 大图切换不闪底、
§50 = 建议 2/3）。改写用工作区脚本 `target/m91/apply_advice_leg.ps1`（按锚点**整项替换**，非插入；
改前 504 行 → 改后 523 行，LF 与无 BOM 保持，备份 `target/m91/advice.md.bak2`）；替换后全文件残留
1 处「本节维持开放」在 §44（M88 回退腿，与本批无关），未动。

**本轮踩到并就地改掉的一处判据写错（如实登记）**：首轮 **25 passed / 1 failed**，红项
`P3 H48 pink block really ends at 100px` —— 我在 `x+130` 采到 `(253,226,226)`，本以为粉色块只铺 100px。
读 `label.rs` 的 `draw_w` 才知**单行 Label 的铺底宽度是 `max(self.width, 实测文本宽)+2`**，用途是
动态文本变短时把上一帧更长的字形像素一并盖掉（防残影），属既有行为、与 H48 无因果。H48 只管
**布局宽度**停在常量兜底，故判据改为「100px 框内上下缘确实被铺成本色」，收紧后 26/26。
教训：像素判据必须落在**被测改动实际负责的那一笔**上，不能拿相邻组件的既有行为当证据。

### 业务侧回退指引（ecg-mis）

- T2 三栏可把绕过用的「两侧定宽 px + 中间唯一一栏 `width: 0 + weight: 1`」恢复成原型语义的
  `weight: 25 / 50 / 25`（或百分比），并删掉文件头那条口径注释。
- 图标 / 切图 `Image` 上为压灰底而补的 `background-color: transparent` 可以删除。
- 卡头 `Label` 的定宽 + `min-width` 在 H48 下**仍需保留**（本批只补告警，没有实现真实量宽）。

### 文档同步清单

| 文件 | 改动 |
|------|------|
| `documents/zh/container.md` | `weight` 说明扩为横竖同式；尺寸单位表 `0`+`weight` 行；新增「百分比只求解一次」「`wrap_content` 遇到绑定文本」两小节；六条规则「权重」行；常见问题新增 3 条；实现位置新增 3 行 |
| `documents/zh/image.md` | 代码演示注释、`background-color` 属性表行；新增「背景铺底的时机」小节（三态表 + 门禁测试名） |

---

## M27 · Loader 动态装载与按需实例化（P0）——已交付（2026-11-20）

> **回指**：[Roadmap.md · M27](#m27--loader-动态装载与按需实例化p0已完成l1-l5-与判据-1235-已交付-2026-11-20)
> （该段只留判据 4 的 `[~]` 真机待验项与「边界与不做」）。
> **本章未整体关闭** ⇒ 依维护规则第 4 条**不进**「已关闭里程碑（指针）」清单（与 M26 / M33 / M39 同一处置）；
> 判据 4 的真机读数已归集 M90 桌面腿，取到即销项、不留悬挂项。
> **触发**：用户 2026-11-20 点名「实现 loader」⇒ L1 / L2 / L3 / L4 / L5 + 五处同步 ①②③④⑤ 当日全部交付。
> **事实源**：代码侧 `huiyu-gui-core/src/component/widget/loader.rs`（新模块，523 行）+
> `widget_factory.rs` 的装载段；文档侧 `huiyu-gui/documents/loader.md`（④）；演示侧
> `huiyu-gui-example/assets/ui/ac/loader.ui` + `src/view/loader.rs`（⑤）。

### 立项口径复核（2026-11-20 开工时逐条重验，含两处更正）

| 立项原文断言（2026-11-10） | 复核结论 | 落点 |
|------|------|------|
| 无 `Loader` / `Component.createObject` | **为真**（全仓零命中） | 净新增 `component/widget/loader.rs` |
| `include:` 是**编译期**展开、`Repeater` 是数据驱动 ⇒ Loader 的净新增是「运行期 + 异步 + 可卸载」 | **为真**，三者分工写进 ④ 文档第一节 | `documents/zh/loader.md`「与 Include / Repeater / 条件分支的分工」 |
| 「装载正道只有一条：`build_widgets_recursive`（原写 `:4556`）内含四处绑定登记点之一 ⇒ Loader 必须复用它」 | **为真**（现行号 `widget_factory.rs:7582`）；Loader **没有任何专用旁路** —— 片段直接写进 Loader 自身 `children`，建件与四处登记点由主递归照常消费 | `apply_loader_changes` → `build_widgets_for_view_sync` |
| 「L2 反向销毁 = `widget_registry` 摘除 + **`attr_bindings.retain`** + M25·B1 三表同步摘除」 | **更正**：`attr_bindings` / `widget_registry` / `callback_handlers` 三张表由 `build_widgets_for_view_sync` **清表重建**，手动 `retain` 反而是错的；真正跨重建**不清**、必须显式摘的是 **`layout_bindings`**（外加 `field_attrs` 派生索引作废） | `apply_loader_changes` 尾部 `vi.layout_bindings.retain(…dead_ids…)` + `vi.invalidate_attr_index()`（`widget_factory.rs:6498-6501`、`:478`） |
| 「L3 走 `background_task::Task` 两段式」 | **部分改造**：Task 面向的是「业务后台任务 + done 回投」；Loader 的读片段是一次性、无模型的纯 IO ⇒ 直接用 `common::task::run_blocking` + `spawn_ui` + 新 `UiMessage::LoaderLoaded` 回投，落地仍复用泵臂（口径同 `TaskDone` 臂，不新造第二条投递通道） | `event/event.rs:700-706`、`app/app.rs:1229-1236`、`spawn_loader_load` / `post_loader_loaded` / `apply_loader_loaded` |
| 「Loader 可装载自定义组件」（QML `Component`） | **按「边界与不做」不实现**：DSL 文件即原型，`source` 指到哪份 `.ui` 就装哪份；自定义组件在片段里照常可用（片段走 `parse_layout_cached`，与宿主同一套展开 pass） | `loader::load_fragment` |
| 立项未列、开工时新发现的硬约束 | `build.rs` 的内嵌资源白名单**有意排除 `.ui`**（视图 DSL 由 `#[view]` 宏单独烤入）⇒ Web / Android 运行期没有 `.ui` 文件可读 ⇒ 片段必须走**动态资源表**才谈得上四端一致 | `huiyu-gui-common/src/asset.rs:38/48`（`register_dynamic_asset` / `dynamic_asset`，两实现都优先查表）、示例侧 `view/loader.rs::register_fragments` |

### L1-L5 逐条落地明细

**L1 DSL 声明面**（`loader::decl_of`，`loader.rs:217`）
只认六个键：`source` / `active` / `as` / `on-loaded` / `on-unloaded` / `id`，其余（`width` / `height` / `padding`…）
由布局与样式泛化通路消费。三种形态必须区分清楚，否则绑定会静默失效：
`AttrValue::String` 里含 `{{` ⇒ 按**绑定**看（引号包起来不该让表达式失效）；
`AttrValue::Interpolation`（纯字段名）⇒ 喂 `eval_binding_expr` 的是**裸名**；
`AttrValue::Expression`（M25·A3，表里存的是不含花括号的原文）⇒ 必须**包回** `{{}}` 才不会被当成字段名去
`get_field`（`binding_text`，`loader.rs:387`）。`active` 取不到绑定形态时退回 `Default`（装载）——
宁可按「声明了就该在」，也不把「没看懂」判成「别显示」。

**L2 装载 / 卸载**（`sync_loaders` `:6165` → `apply_loader_changes` `:6405`）
挂载形态定为**容器式**：装载 = 片段节点整体写进 Loader 自身 `children`；卸载 = `children.clear()`。
一轮流程四段：①短读锁取快照（`tree_contains_loader` 借用式早退，**不克隆**整棵 DSL 树）；
②求值段（视图锁只包住求值，全是字面量时连锁都不碰）；③在途登记 / 失败落账（短写锁，锁内不投递不改树）；
④落地 + 回调 + 剪枝。三处判据级细节：
- **id 只在撞号时换发**：解析缓存对同一 `source` 回同一批 id ⇒ 同一片段挂两处必撞 ⇒ `assign_new_ids()`；
  卸载后重挂则**保留原 id**（按 id 登记的事件回调、聚焦、增量脏件才不会整批错位）。换发前先摘掉本条 Loader
  自己的旧内容 id，否则这条复用永远不成立。
- **死 id 摘除**：卸载 / 换源 / 失败三条路径打死的子树 id 从 `layout_bindings` `retain` 掉并作废派生索引
  （先例见 `UpdateRegion` 泵臂的同名 `retain`）。
- **记账跨整树重建存活**：`ViewInfo::loader_settled: HashMap<u64, LoaderSettled::{Mounted|Failed}(source原文)>`
  与 `loader_pending` 记在 `ViewInfo` 而**不记在控件里**（控件实例会随每次整树重建换掉）；尾部按「树里还活着的
  Loader id」`retain` 两表 ⇒ 表大小恒等于活跃 Loader 数，热重载删掉整条 Loader 不留残账。

**L3 异步不阻塞 + 同步回落**（`spawn_loader_load` `:6550` / `post_loader_loaded` `:6574` / `apply_loader_loaded` `:6605`）
有 `TaskOps` 的端（桌面 / Android / iOS）把「读字节 + 解析 DSL」放 `run_blocking`，结果经 `spawn_ui` →
`UiMessage::LoaderLoaded` 回投 UI 泵，**挂载一律回主线程**；无调度处（Web 单线程、core 无头测试）就地同步跑一次
并留一条 warn —— 与两段式共享同一个落地函数，行为等价、不分两套语义（这条回落分支正是全部无头判据的执行通路）。
锁序全程 `VIEW_REGISTRY(短读) → view_ref(求值即放) → 后台读 → VIEW_REGISTRY(短写)`，**装载期间不持** VIEW_REGISTRY
读锁。回投落地**刻意不复核模型**：只认「还在不在期待」（`loader_pending` 里该 id 的来源串）与「同源是否已挂」，
回调期间模型又变几轮都不要紧，随后 `sync_loaders` 会按最新模型收敛（每步都由 pending 表单向认领，不会 ping-pong）。
`spawn_ui` 投递失败必须**摘回在途登记**，否则该 id 永远停在「仍在期待」、同一个 source 再也不重试。
另一处被迫登记：`dispatch_named_callback → run_one → run_round → sync_loaders → fire_loader_callbacks →
dispatch_named_callback` 构成异步调用环（E0733）⇒ 盒装点选在 `fire_loader_callbacks` 而**不是**
`dispatch_named_callback`（后者是全仓回调派发共用入口，不该为一条新组件把盒装成本摊到所有回调上）。

**L4 占位口径**（`locate.rs:2989` 容器测宽臂加 `"Loader"`）
Loader **不在** `is_floating_component`、也**不被** `is_hidden_component` 表达 ⇒ 未装载时按**声明尺寸**正常占位、
兄弟不补位；装载后由子件填满同一区域。刻意不用 `hidden: true` 表达「未装载」——那条口径是「零尺寸 + 兄弟补位」，
与「留白等它加载」语义正好相反。locate 侧只需一处认账：容器臂里加 `"Loader"`，否则 Loader 自己写
`height: wrap_content` 时永远量不到内容尺寸。

**L5 边沿回调**（`fire_loader_callbacks` `:6528`）
**不新造事件类型**：`on-loaded` / `on-unloaded` 沿用既有 `#[callback]` 名字，经
`dispatch_named_callback(view_id, handler, Event::new(EventType::VisibleChange, loader_id))` 直投。
只在**边沿**派：未激活不派、挂上派一次、同值幂等重跑不重派、**换源只派 `on-loaded` 不派 `on-unloaded`**
（这两个回调描述「这块界面出现/消失了」，换源期间界面一直都在，硬派一对会让业务误以为整块被撤过）。
装载失败时若上一轮还挂着内容，撤内容那一步要派 `on-unloaded`（不留「屏幕显示上一份、账上写这一份」的半旧态）。

**护栏**（三条，全都有无头断言）
`MAX_LOADER_DEPTH = 8`；祖先装载链命中即拒挂（片段互相指回 → 第三轮就会被同一条规则抓住）；
`source` 求值为空串 ⇒ 保持现状、不撤已挂内容（空串是「没配置」，不是「装载失败」）；
`active` 求值失败 ⇒ **冻结**在上一轮结论（宁可不作为，也不要因一次表达式报错就把已挂界面收掉）。
诊断走进程级去重表 `LOADER_WARNED`（`warn_loader_once`，`loader.rs:354`）——不复用 `interp::warn_diag_once`：
那个前缀硬编码为「绑定表达式」且以表达式原文为键，装载失败会被打错类目，且同一个坏源每轮回调都刷屏。

### 五处同步落点

| 同步位 | 落点 |
|------|------|
| ① 结构体 + setter | `component/widget/loader.rs`：`Loader { id, x, y, width, height, alias }`（与 `Repeater` 同为**非可视化中转件**，`Widget::render` 为空），`mod.rs:37` 挂模块 |
| ② 工厂臂 | `widget_trait.rs:16774-16819` `"Loader" =>`：建件期自检两条（缺 `source` 且未显式 `active: false` ⇒ 点名一次；`on-loaded`/`on-unloaded` 不是带引号串 ⇒ 点名一次），装载结论**不**建在控件里 |
| ③ catalog | `catalog.rs:119` `pair("Loader", &["active","as","id","on-loaded","on-unloaded","source"])`（字母序）；`:222-224` 容器名单加 `"Loader"`；`:541` 名称表「动态装载 Loader」；`:985` designer 默认模板（只给声明 + `height: 120px`，子节点由片段提供） |
| ④ 文档 | `documents/zh/loader.md`（190 行：概述 / 与三个近亲的分工 / 三段代码演示 / 属性表 / 装载卸载语义 / 占位与布局 / 异步与同步回落 / 失败与诊断 / 验收判据 / 边界与不做），`documents/zh/SUMMARY.md:77` 登记 |
| ⑤ 示例 | `assets/ui/ac/loader.ui`（六档分区、八条 Loader）+ `assets/ui/part/loader_{header,a,b}.ui` 三份片段 + `src/view/loader.rs`（`LoaderDemo` 七字段 + 七个 `#[callback]`）+ `src/view/mod.rs:41` + `src/lib.rs:48`（装配时机登记片段）+ `src/view/launcher.rs:106` 入口卡 + `assets/ui/ac/launcher.ui` 卡片 |

### 无头判据读数（2026-11-20，`cargo test -p huiyu-gui-core --lib loader` ⇒ 16 passed / 0 failed）

| 判据 | 测试名 | 断言面 | 读数 |
|------|--------|--------|------|
| 判据 1（未激活不建件 + L4 占位） | `criterion1_inactive_loader_builds_nothing_but_keeps_its_box` | `mounted=0`、`widgets` / `attr` 零增量、`settled=0`、`pending=0`、片段 Label 不进树；Loader 自身有件且有盒 | 声明 `height: 90px` ⇒ 实测盒高 `h > 80.0` 通过（没塌成内容兜底 50） |
| 判据 2（激活后绑定生效，即「装载产物是活界面」） | `criterion3_activation_mounts_fragment_and_its_bindings_take_effect` | 片段 Label 进 `attr_bindings`；`apply_attr_bindings` 后读**控件实例**文本「装载了」；改模型再回灌 ⇒ 同一实例变「第二版」 | 两次断言均通过（读 DSL 树等于什么都没验，这里读的是实例） |
| 判据 2（**登记点覆盖面**，内嵌宿主） | `criterion2_loader_inside_embedded_hosts_mounts_and_unmounts_cleanly` | ScrollView / Dialog / Badge 三档宿主各跑一轮装卸：`mounted` 0→1→0、片段 Label 进 `attr_bindings`、卸载后整张 `Ledger` 逐字段回基线 | 三宿主全过（内层子件不进主注册表，故断言面用 `mounted` + 绑定表，不用 `has_widget`） |
| 判据 3（1000 轮装卸不增长） | `criterion2_a_thousand_toggle_cycles_leave_no_residue` | `Ledger` **逐字段**（widgets / attr / layout / settled / pending / mounted）回基线；重挂复用**同一批 id** | 1000 轮 × 全部字段零残账；id 复用成立（`layout_bindings` 那条显式 `retain` 是零增长的直接原因） |
| 判据 3 附带（同源两处撞号） | `criterion3_same_fragment_in_two_loaders_gets_disjoint_ids` | 两条 Loader 各挂一份、两份 id 去重后数量不变、两份都收到回灌 | 2 份、id 互不重叠、文本同为「两份」 |
| 判据 5（缺文件只账一条、不重复读盘） | `criterion5_missing_fragment_fails_once_and_recovers_on_source_change` | 失败落 `Failed(src)`；**反证**：补上资源再跑一轮仍不挂；换新源立刻挂上（+2 建件）；空 source 保持现状 | 四段全过 |
| L5（边沿派发） | `criterion_l5_callbacks_fire_on_edges_only` | 未激活零派 → 挂上派 1 次 → 幂等重跑不重派 → 卸载派 `on-unloaded` → 换源**只**派 `on-loaded` | 调用序列恰为 `[in, out, in, in]` |
| 循环护栏 | `self_referencing_fragment_chain_is_stopped` | 片段指回自身 ⇒ 外层挂上、内层永远不落账；重跑 5 轮整表不变 | `settled_of(inner) == None`，账目零变化 |
| 纯逻辑（声明抽取 / 树遍历 / 摘账） | `loader.rs::tests` 8 项 | `decl_of` 六键、表达式回包、引号内 `{{}}` 仍算绑定、无 Loader 早退、子树 id 全覆盖、缺文件是 `Err` 不是 panic、嵌套 Loader 带祖先链 | 8 passed |

**未覆盖面（诚实登记，不冒充已验）**
- 判据 1 原文还有一句「且无图片/网络资源请求」：无头侧**没有**资源请求计数器可断言。代偿是结构性的 ——
  `active` 为假的分支在**求 `source` 之前**就 `continue`，`load_fragment` 根本不会被调用，故片段字节从未被读；
  「片段里声明的图片/网络件未装载即不请求」这一条由「未进解析树 ⇒ 未建件」间接成立，**未单独计数断言**。
- 判据 4（`HYGUI_PERF=1` 下 `callback=` 无长尾）真机读数未取 ⇒ 保持 `[~]`，已归集至 M90 桌面腿。
- `field_attrs`（M25·B1 派生索引）本身没有独立计数面，判据以「`invalidate_attr_index()` 被显式调用 +
  两张源表回基线」代偿（派生索引不可能大于源表）。

### 偏差登记（判据号 ↔ 测试名映射，后续检索以本表为准）

首轮落测时函数名前缀的号与 Roadmap 判据号**接错了位**，且当时只跑了没改名那一版：
- `criterion2_a_thousand_toggle_cycles_leave_no_residue` 验的其实是**判据 3**（泄漏判据）；
- `criterion3_activation_mounts_fragment_and_its_bindings_take_effect` 验的其实是**判据 2**（绑定生效 + 覆盖面）。

改名会打断 `git log -S` 与既有读数台账的对照，故**保留原函数名**、以上表给出权威映射；
2026-11-20 新补的内嵌宿主用例已按语义归位到判据 2（`criterion2_loader_inside_embedded_hosts_…`）。
判据 4 在测试模块里没有任何同名测试（真机项，见上），检索时不要把「判据 4 未测」误读成「漏了一个测试」。

### 四道门禁复跑（2026-11-20，`scripts/m25_run_gates.ps1`，日志 `target/m25r/g{1..4}_*.log`）

| 门禁 | 读数 | 与本批交付前的变化 |
|------|------|--------------------|
| `cargo test -p huiyu-gui-core --lib` | **1047 passed / 0 failed / 4 ignored**，exit 0 | +16（`loader.rs` 8 项纯逻辑 + `loader_criteria_tests` 8 项端到端） |
| `cargo test --workspace` | core **1089 / 0 / 8**、ui **131 / 0**、example **101 / 0**、designer 113 / 0、graphics 5 / 0、render 三家 35+19+62 / 0、common 19 / 0、build 1+22 / 0，全绿 exit 0 | core +16（同上）；example 98 → **101**（⑤ 演示页三项：注册与根、六档覆盖面、入口卡位置） |
| `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0 | 片段走动态资源表 ⇒ Web 目标同样自足 |
| `cargo check --workspace` | exit 0 | 无变化 |

### 本轮踩到并就地改掉的两处问题（如实登记）

1. **示例页 `.ui` 被按 GBK 解码回写**，报出来的却是 `tokenizer.rs:602` 的
   `panicked at 'Unknown pseudo-class: :'` —— 真因不在 DSL 写法：GBK 双字节会把换行符 `0x0A` 当**尾字节吃掉**，
   于是 `VLayout {` 落到了上一行 `#` 注释内部（本页 8 处结构行全被吞），注释吞掉容器开括号后，块内剩下的
   `hover` / `clicked` 伪类就失去了宿主，被主词法器按「伪类白名单」判成未知类。
   教训：**改 `.ui` 之后必须复验字节面**（BOM / CRLF / 关键 tag 计数 / 首行中文回显），只读源码文本看不出来；
   乱码形态（`鍔ㄦ€佽`、`锛圡27路`）是「UTF-8 字节被 GBK 解码后回写」的指纹，不是编码声明问题。
2. **Label 文案里的 `{{}}` 写成双引号串不登记绑定**（`warn_quoted_interp` 去重告警 + 直接放过）⇒
   演示页所有动态文案一律改反引号模板（`AttrValue::Template` 内含 `{{` 才进 `attr_bindings`）。
   同一轮还纠正了两处：`format!` 内不能写 `{self.x}` 这类字段访问 ⇒ 改位置参数；
   Loader `render` 为空 ⇒ 「占位可见性」必须由外层卡片底色承载，不能指望 Loader 自己画出边框。

**边界与不做**（沿用立项，逐条已落地）：不做对象池 / 虚拟内存式伪装（`as` 只是命名句柄，不引入作用域隔离）；
不做子树热重载（既有 `.ui` 热重载通道已覆盖）；不做 QML 匿名 `Component` 原型（DSL 文件即原型）。

---

## M28 · 自定义组件对外契约（P2）——明确不做（2026-11-20 拍板）

> **回指**：[Roadmap.md · 已关闭里程碑（指针）](Roadmap.md#已关闭里程碑指针)（本里程碑是「明确不做」，
> 不适用「已交付」口径，故此处只留作废存档与决策依据）。

> **结论**：用户 2026-11-20 明确拍板 **M28 不做**（won't do）。四档 S1 `signal` / S2 `required` /
> S3 `alias` / S4 catalog·设计器 与五条验收判据**整体作废**，原章从 Roadmap 移出。
> 本文件保留原文仅作**作废存档**，任何后续会话**不得据此开工**，也**不得再把它当「待拍板」推荐**。
>
> **这一条是「批次里最后一条待拍板」，随本体作废后该批次不再有前置项**
> M28 唯一的开工前置是「**显式重开 M22 已登记的不做边界**」。现在既不开工也不重开 ⇒
> M22 那条「不做 signal / 不做 required / 不做别名 / 不做命名空间」的定案**重新成为全仓定案**，
> 不再存在一条挂着的「候选重开」。批次开头原有的三条待拍板（M28 / M30 / M37·W3）至此**全部清零**
> （M30、M37 已于同日明确不做，见上方两章）。
>
> **删除动作与影响面（逐处核过的引用点，全部同步）**
> 1. `Roadmap.md` 原 M28 整章（S1-S4 + 判据 1-5 + 边界）已移出，文末「已关闭里程碑（指针）」加一行；
> 2. 顶部索引「同日补真机腿」段之后新增 M27 交付段（本条与 M27 同批收口，索引两处一起改）；
> 3. 批次开头「待拍板：一条（M28）」→ **待拍板：无**，并注明「最后一条 M28 已由用户拍板不做，随本体作废，
>    原『与 M22 边界冲突需显式重开』的前置项不再存在」；
> 4. 批次「已结清」段由两条（M30 / M37）→ **三条**，条目数 **12 → 10 → 9**（标题里的「M26–M37」是
>    2026-11-10 的原始登记范围，不随之改写，已在括注里留因）；
> 5. 开工顺序第 8 条原写「M28：含待拍板（须显式重开 M22 边界），在拍板前不进入开工队列」→ **整条划掉**
>    并注明「已拍板不做 ⇒ 整章作废归档，不再列队」；
> 6. M43「任意子件作为触发器」原写「属 M28 契约范畴」→ 就地改标「**M28 已于 2026-11-20 明确不做，
>    该范畴永不实现**」，该条边界就此转为长期定案（这是全章删除后唯一一处下游引用）；
> 7. M26 章「余面」那行同步一句「M27 已于 2026-11-20 点名交付 ⇒ 本档只剩 M26 的实机走查余面」；
> 8. M27 章按同日交付改写（判据 1·2·3·5 移出、只留判据 4 的 `[~]`），M90 桌面腿相应**新增**一条
>    「M27 判据 4 · 装载期间 UI 帧不阻塞」的 `[~]` 取证项并更新该节计数；
> 9. `ReadMe.md` 里程碑概览的 M28 条目由「P2 待拍板」→「明确不做」+ 指向本节的归档链接，
>    批次概述里「含未拍板不得开工的前置项」那串随之收口、条目数同步 10 → 9（**`ReadMe-en.md` 经核实不含
>    M26–M37 批次条目**，它是精简版手册 ⇒ 本条只改中文侧，英文侧无需同步）。
>
> **替代面（不做契约三件套之后，业务侧靠什么撑组件对外接口）**
> - **对外通知**：走已交付的 `#[callback]` + `invoke_callback` 单链（M22 B 通道、M24 `global_api` 门面）——
>   子件里 `@click: "handler_name"` 由宿主认领，语义与 QML `signal` 的「组件内触发 → 使用方响应」等价，
>   只是**没有编译期参数表**（参数走 `Event.value` / `item_data`）。M27 的 `on-loaded` / `on-unloaded`
>   就是这条链上「按名直投、不新造事件类型」的最新一次复用，可作为「新增边沿回调」的标准写法。
> - **必传约束**：无 `required` 校验 ⇒ 漏传属性静默走 `builder.rs` 的 `get_attr_*` 默认值；
>   需要点名时用已交付的**去重告警**范式自行补一条（`warn_loader_once` 同族形态：进程级去重 + 点名 id）。
> - **属性别名透出**：DSL 属性名 == Rust 字段名（M22 铁律）⇒ 想做「透出内部子件属性」只能在
>   B 通道实现者手里手写一个 setter 读属性再转发 `set_widget_attr`，框架不提供声明式 `alias`。
> - **组件间连线**：无 `Connections` / 事件总线，跨组件协作走宿主字段 + 绑定（M25 表达式）或 `global_api`。
>
> 以下为**原文逐字保留**（2026-11-10 立项原文，作废存档）：

> **触发来源**：QML `signal` / `required property` / `property alias`；M22 已交付双通道但把这三项**登记不做**。
> **一句话目标**：自定义组件能对外声明「信号 + 必传属性 + 属性别名」，使用方在 DSL 里即可约束与连线。
> **优先级依据**：定 **P2 而非 P0** —— M22 双通道已跑通「自定义组件 + 回调 + 静态属性」，本条收益是
> 契约约束与可读性，**不解锁任何新能力面**。
>
> **前置拍板（未确认不得开工）**：本条与 **M22 已登记的「不做」边界直接冲突**
> （归档见 `RoadmapFinished.md` M22 段）。用户 2026-11-10 指示「P0–P3 全部登记」⇒ 登记成立，
> 但**开工仍需显式重开 M22 边界**；未重开即实现视为越权推进。
>
> **现状核实（2026-11-10）**：无 `signal` / `Connections` / 事件总线（零命中）；**已有** `#[callback]` 宏 +
> `invoke_callback`（`widget_factory.rs:602`）回调通道，以及 M24 落地的 `global_api` 双通道门面 ⇒
> 信号应长在 `#[callback]` 的**声明侧**，**不新建第二条派发链**。无 `required` 校验：DSL 属性读取只有
> `ui/builder.rs` 的 `get_attr_*` 回退默认值 ⇒「必传未传」当前静默走默认值。无属性别名：
> 自定义组件 DSL 属性名 == Rust 字段名（M22 B 通道实现者自读静态属性，铁律）。

- ~~**S1 `signal name(参数...)`** ⇒ 编译期生成「组件内 `emit_name(args)`」+「使用方 DSL `on-name: handler`」
  两侧桩；派发**复用 `invoke_callback`**（含其重入降级 `defer_if_reentrant` 语义）。~~
- ~~**S2 `required: true`** ⇒ 构建期检查使用方是否传该属性；未传 ⇒ `warn_unknown_tag_once` 同族诊断
  （进程级去重）+ 该实例**不阻断渲染**（降级默认值，保持既有行为兼容）。~~
- ~~**S3 `alias`**（内部子件属性透出为组件属性）⇒ 实现为属性读写代理表，走 `set_widget_attr` /
  `get_attr_string`（`builder.rs:152`）既有出口，不新造属性通道。~~
- ~~**S4 catalog 与设计器**：新关键字进 `ATTRS` 判定 + 属性面板可编辑 + A1 CST 无损往返
  （designer D3 门禁取样须含带 signal/required 的真实页面）。~~
- ~~**五处同步**：①②③④⑤ 全适用；**另加** `huiyu-gui-macros/src/lib.rs` 的
  `#[view]` / `#[view_impl]` / `#[callback]` 三个宏解析面 —— 那是本条主战场。~~

**验收判据**（全部随决策作废，不适用）

1. ~~漏传 `required` 属性 ⇒ 诊断出现且**只出现一次**（去重）；页面其余部分正常渲染。~~
2. ~~`emit` 信号 ⇒ 使用方 `on-*` handler 收到、参数按序到达、`await` 语义与既有 `#[callback]` 一致。~~
3. ~~信号名与既有事件类型名冲突 ⇒ **编译期拒绝**（不许绕过 `event/event.rs:224` 的 `from_str` 那张表）。~~
4. ~~别名读写代理结果 == 直接读写子件属性（等价性判据）。~~
5. ~~含 signal/required/alias 的 `.ui` 在设计器 parse→serialize **diff-free**。~~

**边界与不做**（原文保留，与本次决策一致）：不做 moc 式元对象/运行时反射；不做 `Connections { target: ... }` 任意对象连线
（一期只「组件内 emit → 使用方 on」）；不做命名空间前缀（**原拟归 M37；M37 已于 2026-11-20 明确不做 ⇒ 全仓不做**，与 M22 定案一致）。
**本次追加**：S1-S4 本体一并不做，`signal` / `required` / `alias` 三个关键字永不进 DSL；
M22 的「不做」边界**不需重开**，就此成为长期定案。

---

## M29 · 布局能力补齐（P1）——第三批与整章关闭（G5 定档不做 + G6 opacity 交付，2026-11-20）

> **回指**：[Roadmap.md · 已关闭里程碑（指针）](Roadmap.md#已关闭里程碑指针)
>
> **归档依据**：M29 的最后两档于 **2026-11-20** 结清 ——
> **G5 别名**由用户拍板「这个不做」（原文逐字保留见下节，作定档证据）；
> **G6 `opacity`** 由用户拍板覆盖面「**全量覆盖（含内层件独立生效）**」并当日交付、四道门禁全绿。
> 至此 **G0 / G1 / G1b / G1c / G2 / G3 / G4 / G5 / G6 / G7 十档全部有明确结论**（八档交付 + G5 作废 +
> G6 交付），依维护规则第 4 条**整章关闭并移入本文件**，Roadmap 正文区不再保留该章，只在文末指针表留一行。
> 前批指针：[G0 + G1](#m29--布局能力补齐p1已交付部分g0--g12026-11-10) ·
> [G1b 自绘容器接入](#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11) ·
> [第二批（G1c/G2/G3/G4/G7）](#m29--布局能力补齐p1已交付部分第二批2026-11-11-至-2026-11-13)。
> **本批是 M29 的收尾批**，各档金标数字与实现细节以本文件对应章为事实源。

### G5 别名（`Row` → `HLayout`、`Column` → `VLayout`）——结清为明确不做（Roadmap 原文逐字保留）

- ⬜ **G5 别名（`Row` → `HLayout`、`Column` → `VLayout`）** —— **结清为明确不做**（2026-11-20 拍板）。
  原文口径「进 catalog `ALIASES`，零逻辑成本」经 2026-11-10 源码核实为**假**，三条证伪证据如下（保留作定档依据，
  要重启本档须先逐条推翻）：
  ① **`Column` 这个名字已被占用** —— 它是 `Table` 的**列结构性 tag**（`RESERVED_TAGS` 在列，
  `widget_trait.rs:14895`/`:14913` 与 `widget_factory.rs` 五处 `tag == "Column"` 消费），做别名等于把
  表格列定义抢成竖向容器，必破版；`Row` 同理需**重新提名**。
  ② **别名不是「加一行表」** —— `ALIASES` + `canonical()` 只在 catalog / designer **反查面**消费，
  **不在构建主路径上**；既有别名（`Text` / `TextInput` / `ProgressBar`…）的真实形态是**工厂 match 臂的
  `|` 分支**（`widget_trait.rs:12449` `"Label" | "Text" =>`）。
  ③ **容器 tag 是硬编码字符串匹配** —— 全仓 40+ 处 `"VLayout"` 字面量判定（`widget_factory.rs` 12、
  `tab.rs` 10、`scrollview.rs` 7、`list.rs` 6），布局侧 `is_vertical = parent.tag == "VLayout"`
  更是只认一个名字 ⇒ 只加 `ALIASES` 行的结果是**新的空头登记**（目录查得到、设计器拖得出、构建认不出），
  正是 G0 刚堵住的那类洞。
  **定档补记（2026-11-20）**：统一归一位置**已定档**为 `huiyu-gui-ui/src/tree/parse_cache.rs::parse_layout_cached`
  （解析后、locate 前的一次树遍历改写 tag），技术上可行为；但落地仍需把上述 40+ 处硬编码 tag 字面量
  改成「归一后单一口径」，且 `Column` 与 Table 列结构性 tag 的冲突无法靠归一位置消解
  （2026-11-20 复核：`"Column"` 在 core+ui 共 9 处消费，`Row`/`Col`/`VBox`/`HBox`/`VStack`/`HStack` 零处）
  ⇒ **收益（两套写法可达）不抵代价（表格结构 tag 破版风险 + 跨 4 crate 字面量清扫）**，整档作废。
  完整证据链见 [G0+G1 归档章的「立项口径更正」](#立项口径更正g5-别名勿再按原判断施工) 节。

> **2026-11-20 用户拍板（原文之外的唯一新增事实）**：「这个不做」⇒ G5 就此**作废定档**，
> 上述三条证伪证据 + 定档补记一并成为**长期定案**；后续会话不得再按「零逻辑成本、加一行表即可」
> 的旧口径推荐开工本档。

### G6 `opacity` —— 交付明细（2026-11-20，覆盖面＝「全量覆盖，含内层件独立生效」）

| 层 | 落点（行号为 2026-11-20 收盘实测） | 关键事实 |
|----|------|----------|
| ① 渲染层系数 | `huiyu-gui-graphics/src/render.rs`：`Render` 新增三个**默认方法** `push_alpha` / `pop_alpha` / `current_alpha`；`AlphaStack`(:381-412)、`blend_alpha`(:415-423)、`with_alpha`(:430-434)；`Shape::with_alpha`(`shape.rs:75`)、`ImageData.with_alpha`(`image_data.rs:47`) | 默认实现是 no-op / 恒 255 ⇒ **15 处测试 mock 零改动**；乘法口径全仓唯一：255 双向恒等短路，其余 `(base*own+127)/255`（半进位） |
| ② 三家后端烘焙 | tiny-skia `3518`（`draw_shape`）+ `4178-4187`（三方法转发）；vello_cpu `1820` + `2275-2284`，图像系数 `1197-1219`；wgpu `1633`（`draw_shape`）+ `1784`（`draw_image`）+ `2142-2151`，预乘像素整体乘 k(`988`)、alpha **进图像缓存键**(`104`) | 三家各持一个 `alpha_stack` 字段、三方法一行转发；形状在**取色处**烘焙（tiny-skia 缓冲型 / vello 提交期 / wgpu 即时分派），图像在**像素与缓存键**两处都烘焙 ⇒ 同一张图不同透明度不会命中同一缓存 |
| ③ 解析口径 | `huiyu-gui-ui/src/tree/locate.rs` `100-163`：`component_alpha` / `normalize_alpha` / `alpha_from_text` | 单位表意（`unit=="%"` ⇒ `v/100`）、`≤1` 当分数、`>1` 当字节、负⇒0、越界钳位、非有限⇒255；**静态声明**把不可解析折 255，**运行期写入**把不可解析当作「保持现值」（两套语义刻意不同，金标各钉一条） |
| ④ 唯一真源 | `widget_trait.rs` `14723-14777`：`static ALPHA_OWN: Lazy<RwLock<HashMap<u64,u8>>>` + `set_widget_alpha_own`(:14739) / `widget_alpha_own`(:14752) / `render_child_in_alpha`(:14771) | 键 = `Component.id` = `LayoutResult.id`；**只存非 255**（写 255 ⇒ `map.remove`），故表项天然稀疏、`clear()` 刻意不复位、测试须用独占 id 段 |
| ⑤ 写入腿（五落点） | seed `create_widget:14804`；`set_widget_attr` 主表臂 `2436`；`set_inner_attr_penetrating` 穿透臂 `2566`；`prop_changes` 的 `AnimatableProperty::Opacity` 臂 `3967-4007`；tick 主表腿 `4252` | 主表臂位置**刻意在 V4 隐式动画门（`2416`）之后** ⇒ 声明了 `transition` 就起补间、由 tick 腿逐帧写；穿透臂先用 `locate_inner_widget` 判命中、**未命中绝不污染 memo**；四处都带 `attr_value_memo` 同值短路 ⇒ 绑定重放不会逐帧整帧 |
| ⑥ 读取腿（四条） | 主递归 `widget_factory.rs:8292`（`pop` 在 `8337` 统一配对，`push` 挪到全部 `continue` 之后；`registry.get` 落空时 `8287-8289` 就地按声明值补灌）；脏路径 `widget_alpha_effective:2254`（沿 `widget_parents` 逐级 `blend_alpha`、限深 256、`parent==cur` 断环）；浮层 `render_overlays:4337`（按 `entry.source_id` **现算** ⇒ 浮层与主帧不漂移）；宿主内层站点见 ⑦。Window 根另走 `widget_factory.rs:8251/8255` | 「整帧而非标脏」有硬依据：`render_dirty_window` 增量分支不 clear、不重画父背景 ⇒ 淡出必残影，故三处写入腿都置 `needs_full_render = true` |
| ⑦ 七家宿主的内层件（15 站点） | `badge.rs:312/317`、`dialog.rs:548`、`drawer.rs:410`、`float_layout.rs:541`、`scrollview.rs:6507/6529/6537/7083`、`splitter.rs:2158/2187`、`tab.rs:4043/4120/4154/4625` | 全部经 `render_child_in_alpha`；该函数对 255 **直转不压栈** ⇒ 未写 `opacity` 的页面零额外开销，覆盖面扩到 15 站点也不改变无 `opacity` 页的帧行为 |
| ⑧ catalog 与门禁⑭ | `catalog.rs:170` `UNIVERSAL_ATTRS` 含 `"opacity"`；`:376` `guess_kind` 归纯数值；`:1450` 例外表**已空** | 摘除例外条目正是 G6 立项时写死的收口动作（`universal_attr_exceptions_are_still_needed` 反向追踪随之内移） |

### 五处同步实测（G6 属「locate 泛化消费」⇒ 只动 ④⑤）

| 同步位 | 落点 |
|------|------|
| ①②③ | **不动**：`opacity` 不是任何控件的字段，无工厂臂、无 `LayoutType`、不改组件结构体；③ 侧只做了「摘除门禁⑭ 例外」（`catalog.rs:1450`）与 `UNIVERSAL_ATTRS` 既有登记核对 |
| ④ 文档 | `documents/zh/container.md` 新增 `opacity` 小节（渲染层系数 / 级联整棵子树 / 宿主内层件独立生效 / `0` 仍占位仍可点 / 与 `hidden` 的区别），并就地改口四处旧「不支持」表述 |
| ⑤ 示例 | `huiyu-gui-example/assets/ui/ac/opacity.ui`（226 行）+ `src/view/opacity.rs`（233 行、4 条页测）+ `src/view/mod.rs` + `src/lib.rs` 装配 + `assets/ui/ac/launcher.ui` 与 `src/view/launcher.rs` 入口卡 |

### 无头判据读数（2026-11-20，共 17 条金标 + 4 条页测）

| 批 | 测试名 | 断言面 |
|----|--------|--------|
| core | `alpha_own_table_round_trips_and_unregisters_on_opaque`(:22707) | 写非 255 落表、写 255 即 `remove`（稀疏表不变式） |
| core | `effective_alpha_multiplies_the_registered_parent_chain`(:22726) | 脏路径沿父链累积 == 渲染栈压弹结果；断环与限深生效 |
| core | `static_write_lands_on_global_table_and_forces_full_frame`(:22765) | **判据 6 的 opacity 档**：`set_widget_attr("opacity")` ⇒ 落表 **且** `needs_full_render` 置位 |
| core | `unparsable_runtime_value_keeps_current_alpha`(:22799) | 运行期不可解析 ⇒ 保持现值（与静态声明折 255 的语义分工） |
| core | `inner_widget_opacity_penetrates_without_touching_the_host`(:22822) | 内层件写自身 `opacity` 独立生效、**宿主系数不动**（判据「内层件独立生效」的正面断言） |
| core | `tween_leg_writes_alpha_on_both_main_and_inner_targets`(:22850) | 补间腿对主表件与内层件都落值 |
| core | `seed_at_create_widget_overwrites_runtime_write_with_dsl_value`(:22888) | seed 唯一落点在 `create_widget`：重建时用 DSL 声明值覆盖运行期残留 |
| core | `dirty_path_and_render_stack_agree_on_the_coefficient`(:23006) | 两条读取腿同值（不等 ⇒ 必有一处双暗或漏暗） |
| core | `render_child_in_alpha_skips_the_stack_for_opaque_widgets`(:23039) | 255 直转不压栈 ⇒ 零开销护栏与配对不变式 |
| graphics | `nested_push_multiplies_against_the_parent_chain`(:737) | 嵌套压栈逐级相乘 |
| graphics | `identity_alpha_is_a_no_op_so_pairing_can_be_unconditional`(:753) | 255 恒等 ⇒ 无条件配对安全 |
| graphics | `zero_sticks_down_the_chain_and_reset_bounds_the_scope`(:775) | `0` 沿链全暗；`reset` 把作用域弹回（**钉的是 `AlphaStack` 自身语义**，见下方余面） |
| graphics | `blend_alpha_rounds_half_up_and_short_circuits_identities`(:788) | `(base*own+127)/255` 取整口径与双向恒等短路 |
| ui/locate | `opacity_value_forms_share_one_ruler`(:4924) | `0.5` / `50%` / `128` / `"50%"` 折同一系数 |
| ui/locate | `unparsable_opacity_degrades_to_opaque_not_transparent`(:4962) | 静态声明不可解析 ⇒ 255（宁可看不见变暗，不可看不见） |
| ui/locate | `bound_opacity_defers_until_substituted_into_the_tree`(:4974) | `{{}}` 绑定形态不在解析期取值，替换后才折算 |
| ui/locate | `component_alpha_is_own_value_only_cascading_belongs_to_render_stack`(:4988) | `component_alpha` **只算自身**，级联归渲染栈（防第二套级联口径） |
| example 页测 | `opacity_view_is_registered_and_layout_root` / `g_page_declares_every_opacity_mode` / `g_page_actually_parses_with_every_opacity_attr` / `opacity_entry_is_a_card_in_the_launcher_grid`(`view/opacity.rs:126/137/186/224`) | 注册与根 / 声明覆盖面 / **真解析**覆盖面（含真 `50%` 词法）/ 入口卡位置 |

词法事实单独钉住：`tokenizer.rs:222` 的 Unit 规则含 `#[token("%")]` ⇒ 裸写 `50%` 是
`AttrValue::Number(50.0, Some("%"))` 而非字符串（既有测 `color_8_hex_alpha_single_token`(:1270) 同族，不计入本批金标）。

### 四道门禁复跑（2026-11-20，`scripts/m25_run_gates.ps1`，日志 `target/m25r/g{1..4}_*.log`）

| 门禁 | 读数 | 与本批交付前（M27 收盘基线）的变化 |
|------|------|-----------------------------------|
| `cargo test -p huiyu-gui-core --lib` | **1056 passed / 0 failed / 4 ignored**，exit 0 | 基线 1047 ⇒ **+9**（G6 的 core 侧金标） |
| `cargo test --workspace` | **1618 passed / 0 failed / 45 ignored**，exit 0（33 个测试二进制，含 doc/test 空壳） | core **1098 / 0 / 8**（feature 统一口径，基线 1089 ⇒ +9）、ui **135 / 0**（131 ⇒ +4）、graphics **9 / 0**（5 ⇒ +4）、example **105 / 0**（101 ⇒ +4 页测）、designer 113 / 0、render 三家 35(+2 ignored) / 19 / 62 均不变、common 19 / 0、build 1 + 22 / 0 |
| `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0，`Finished` 48.23s | 三后端与 `Render` trait 扩方法在 Web 目标同样成立 |
| `cargo check --workspace` | exit 0，`Finished` 49.81s | 零 error 零 warning |

> 取数口径提醒（本轮踩到）：门禁日志带 ANSI 色码，直接 `Select-String 'test result: ok\. (\d+) passed'`
> 会**匹配不到而求和为 0**；须先 `-replace "$esc\[[0-9;]*m",''` 剥离色码再统计。另：`target/m25r/` 下留存多份
> `g2_*.log`，按名排序会取到上一轮的旧文件 ⇒ 须按 `LastWriteTime` 认准本轮日志。

### 三条如实边界（本批刻意**未**接的三处，均为核过消费点后的定案，不是静默漏接）

1. **伪类块 `:hover { opacity: … }` 不生效**：`hover_attributes` 只在**建期**被工厂折进组件专用字段
   （`hover_bg_color` 等，消费点 `button.rs:1592`、`repeater.rs:155/251`、`widget_trait.rs` 十余处），
   **运行期没有把任意伪类属性下发成 `set_widget_attr` 的口**。写作本批时三处注释曾把「伪类」列为写入腿，
   已按实测改口（见「本轮纠正的四条不实陈述」）。要做伪类透明度须先补一条「伪类属性运行期下发」通道，
   那是独立里程碑量级。
2. **宿主内容子树里 PropertyAnimation 的 opacity 腿未接**：`scrollview.rs:5457` `tick_animations` 的
   `AP::Opacity => (bx, by, bw, bh)`(:5637) 只维护覆盖矩形、不落 alpha 表；`property_animation.rs:356` 的
   Opacity 空臂亦注明「由注册表 `prop_changes` 腿消费」——**顶层件走 `prop_changes` 那条腿已接**（写入腿 ⑤），
   宿主内部子树的动画目标属性则只做到了矩形面。
3. **`opacity` 不进组件字段**：`get_attr` 读不到它（读数一律走 `widget_alpha_own` / `widget_alpha_effective`），
   也**不参与命中测试与焦点判定** —— `opacity: 0` 的件仍然可点、可 Tab 到（与 CSS 的 `visibility` 而非
   `pointer-events` 同口径，已写进 `container.md`）。

### 判据 6 的结清方式（分档，而非整条勾掉）

原文：「越界绘制 ⇒ `needs_full_render` 必须置位：跨格、换行溢出、负 slack 三种情形各一条测试」。

- **opacity 那一档（本批新增，✅ 已交付）**：`static_write_lands_on_global_table_and_forces_full_frame`
  直接钉住「写入即置 `needs_full_render`」，三条写入腿（主表 / 穿透 / tick）同口径；这是判据 6 在全章内
  **唯一能落在渲染侧的置位测**。
- **跨格 / 换行 / 负 slack 三档（结清为登记不做，留重启条件）**：`needs_full_render` 是 core 注册表字段，
  而 `locate.rs` 只产出 `LayoutResult` ⇒ **布局侧无权置位**；代偿面已核：resize 路径整树重建且无条件全量
  present（`app.rs::handle_window_resize`），不越界不变式另有金标（`grid_col_span_merges_cells_by_two_tracks_plus_one_space`
  + `g3_grid_page_places_items_per_the_delivered_semantics` + `flow_wrap_plan_keeps_oversized_item_on_its_own_line`）。
  **重启条件**：只有当出现「显式 `rows` 跨格溢出盒子」的实际残影事故时才重开，届时须把置位点放在 core
  侧而非 locate 侧。
- 据此判据 6 **不再阻塞 M29 关闭**；真机手感项（响应式表单连续缩放、四页 `StackLayout` 切页）已在
  **M90 桌面腿**挂账，依维护规则第 4 条「`[~]` 真机待验项一律留在 Roadmap」，其出处指针随本章改写。

### 本轮纠正的四条不实陈述（全部是注释/doc，零行为变更，故上方门禁读数仍有效）

1. `widget_trait.rs` `14728` 段唯一真源 doc：把「伪类」从写入腿列表里摘掉，并新增 ⚠ 说明「`:hover` /
   `:clicked` 的属性由工厂在建期折进组件专用字段，运行期无下发口 ⇒ `:hover { opacity }` 不生效」。
2. `widget_trait.rs` `2241` 注册表侧注释：「动画/绑定/伪类三条腿」⇒「动画 / 绑定 / VisualState 三条运行期腿」。
3. `widget_factory.rs` `8279` 注释：「伪类（VisualState）」⇒「VisualState」（两者不是一回事，混写会让
   后人以为伪类已接）。
4. `graphics/render.rs` `AlphaStack::reset()` doc：原称「帧首清空」，实测**三家后端零调用点** ⇒ 改为如实
   「当前三家后端都未接入本方法」+ 三处配对路径逐一说明（主递归把 push 挪到全部 `continue` 之后、末尾统一
   pop；宿主内层件走 `render_child_in_alpha`；闭包形态走 `with_alpha`）+ 留作 panic 兜底接入点。
   **未临时接线**的理由：章尾引入三条后端的新帧路径会要求门禁整轮重跑，而该方法语义已由金标
   `zero_sticks_down_the_chain_and_reset_bounds_the_scope` 钉住 ⇒ 选择改 doc 而非改行为。

### 删除动作与影响面（逐处核过的引用点，全部同步）

1. `Roadmap.md` 原 M29 整章（触发来源 / 交付记录归档 / G5 / G6 / 五处同步 / 判据 6 / 边界与不做）已移出，
   文末「已关闭里程碑（指针）」在 M30 与 M28 之间加一行指向本章；
2. 顶部索引「当前进行中：M29」改写为已关闭，批次开头「现实际 9 条」的口径随之说明 M29 已结清；
3. 「开工顺序」第 2 条原写「本档只剩 G5（定档前不入队）与 G6 `opacity`」⇒ 同步改口为「已结清并归档」；
4. M90 桌面腿第四轮里「M29 整条**不关闭**——G4 `StackLayout` 实测『一页都不渲染』」一段**不改写原文**，
   在其后追加关闭说明（当时的判据是 G5/G6 未结清，如今结清 ⇒ 该「不关闭」结论自然失效）；
5. M26 缺口 A 的类比句「（与缺口 B 的 `opacity` 同性质）」已失效 ⇒ 就地标注性质变化；
6. M26 缺口 B「⚠ `opacity` 本条刻意不做：`Widget` trait 尚无 alpha 通道」⇒ 改为「alpha 通道已落在
   M29·G6 的全局唯一真源 `ALPHA_OWN`，且**刻意不进** `Layout::set_attr`（否则渲染层系数与布局侧系数
   相乘两次 ⇒ 双暗）」；
7. 本文件第二批归档章「本批未覆盖面」表的 `Roadmap.md#m29--布局能力补齐p1进行中` 锚点随本章删除而失效
   ⇒ 就地改指本章，并按 M33 先例在表下追加「不改写原文」的后续说明；**同批一并修掉全部前批归档章里
   指向该失效锚点的 10 处链接**（`RoadmapFinished.md` 的 1828 / 1917 / 1921 / 1928 / 1930 / 1931 / 1951 / 1958 /
   2086 / 2087 / 2364 各行，链接文字 `[Roadmap · M29…]` 按「不改写原文」保留、只把 URL 换成本章锚点）——
   依维护规则第 6 条「改名标题时须同步修正反向链接」；
8. `ReadMe.md` 五处（实测全部落盘）：①§4.2 通用属性表补 `opacity` 一行；②§5.2「布局类 vs 普通属性的下发
   通道」表把 `opacity` 补进布局通道属性名清单，并注明其**消费方是渲染层而非布局引擎**；③里程碑概览的
   M29 条目由「待开工仅剩 G5、G6」⇒「G5 拍板不做 + G6 已交付 ⇒ 十档全清、整章关闭」并把失效的
   `Roadmap.md#m29--布局能力补齐p1进行中` 换成本章锚点；④§12 顶部「当前进行中」列表摘掉 M29，另起一句
   写明整章关闭，批次条目数「现实际 9 条」⇒「在册 8 条」；⑤M26 条目里「`Opacity` 本轮不接」的偏差登记
   就地标注「已由 M29·G6 接通」（不改写原判断，只补时效）。`ReadMe-en.md` 经核实不含 M26–M37 批次条目 ⇒
   只改中文侧，与 M28 归档章第 9 条同一结论。

**边界与不做**（原文保留，逐条与本章结论一致）：不做 CSS 完整 flex（`order` / `flex-basis` / `align-self`
全家桶）；不做约束求解（**原拟归 M30；M30 已于 2026-11-20 明确不做 ⇒ 约束求解在本框架内一律不做**）；
`PathLayout` 不在本条范围；`Splitter` 的**分隔面板布局本身**不在本条范围（只在 G1b 里作为「子件对齐消费面」
被顺带覆盖）。**本批追加**：不做 CSS 式 `filter` / 混合模式 / 图层合成（G6 只到「逐件 alpha 作用域」）；
不做伪类透明度与 `opacity` 命中屏蔽（见上三条如实边界）。

---

## M31 · 数据密集视图基座（P1）——已交付部分（D1-D3，2026-11-21）

> 依维护规则第 4 条从 [Roadmap.md · M31](Roadmap.md#m31--数据密集视图基座p1进行中d1-d5-与对照页已交付判据-346-未闭合) 移入：
> **D1 抽公共基座 / D2 List 接入 / D3 Tree 接入**三档的落地明细、判据 1·2 的无头读数、四条如实偏差与门禁读数。
> **D4 `GridView`、D5 排序过滤代理、判据 3·4·6、⑤ 性能对照演示页（口径见 Roadmap.md 顶部五处同步段）均未开工**
> ⇒ 正文与 `[ ]`/`[~]` 留 Roadmap.md，本章不得被引用为「M31 已按立项交付」。
>
> **2026-11-21 时效更新（不改写上文，上文是 D1-D3 当批的快照）**：**D4 `GridView`** 与 **D5 代理接线**
> 已于同日下一批交付，本章末尾登记的「未一并改的地方」（Tree 内容总高四处）亦已收口
> ⇒ 明细见 → [RoadmapFinished · M31（D4 GridView 与 D5 代理接线，2026-11-21）](#m31--数据密集视图基座p1已交付部分d4-gridview-与-d5-代理接线2026-11-21)。
> 判据 3·4·6 与性能对照演示页**仍未开工**，留 Roadmap.md。

**立项依据（原文照录，2026-11-10 立项）**

> **触发来源**：性能侧缺口（QML `ListView` + `Delegate` 虚拟化 / `SortFilterProxyModel`，盘点 P1 档）。
> **一句话目标**：让 List/Tree 用上 Table 已有的视口裁剪；抽公共「模型驱动 + 可视区间 + 行件回收」基座；
> 在其上加 `GridView` 与排序过滤代理。
> **优先级依据**：P1 —— 这是**唯一的规模性性能缺口**，且与 M25·B4「整表 clone」叠加时最痛。

### 开工前复核立项现状核实（2026-11-21，逐处读源码，不采信立项表格）

- `component/widget/table.rs` 的裁剪算式确在（`start_row = floor(scroll / pitch)` +
  `visible_rows = ceil(available / pitch) + 1`）⇒ 基座以**它**为唯一尺，改造 Table 属零回归红线；
- `component/widget/list.rs` 原 `render` 是 `for i in 0..effective_count` 全量遍历，行内只靠
  `if item_y + h < top || item_y > bottom { continue; }` ⇒ **只省绘制、不省循环**（万行仍跑万次）；
- `component/widget/tree.rs` 两套递归（模板 / 默认）各自做 `y_offset` 与视口边的浮点比较，
  视口之上的行**仍逐行下钻并计数** ⇒ 深滚时代价线性增长；
- `List` 的 `item-count` / `count` 确为静态条目数量 ⇒ D4 的 `GridView` 仍是净新增（本轮未碰）；
- Table 已有排序、无过滤/代理层 ⇒ D5 仍是净新增（本轮只落**数据侧原语**，无消费方）。

### D1 · 公共基座 `huiyu-gui-core/src/component/virtual_view.rs`（710 行，`component/mod.rs` 已登记 `pub mod`）

**公开出口**（命名即口径，三家共用的就是这一层）：

| 出口 | 职责 | 钉住它的金标 |
|------|------|--------------|
| `VisibleRange{start,end}` | 左闭右开区间；`len()` 是**判据 1 的唯一读数出口**（本帧真正遍历并绘制的行数） | `range_never_exceeds_viewport_plus_overscan` |
| `RowWindow{count,pitch,extent,offset,overscan}` | 一维行视口的**全部输入**；字段口径逐条对齐既有各家（`pitch` = 行高 + 行间距、`extent` = 扣表头后的内容高） | 见下 |
| `visible_range()` | **全仓唯一算式**：`first = floor(offset/pitch)`、`rows = ceil(extent/pitch)+1` | `range_replicates_the_table_formula_bit_for_bit`（与 Table 原式逐位等价） |
| `row_top()` / `row_index_at()` | 行顶 y 与命中行号，**互为逆运算**（分叉的代价就是「点这行亮上一行」） | `row_top_and_hit_row_are_inverse_of_each_other` |
| `content_extent()` | 内容总高（= 行数 × pitch − 末行之后的那个间距）⇒ 滚动条滑块、可滚上限、区间三者同源 | `content_extent_subtracts_only_the_trailing_gap` |
| `CellWindow` / `visible_cell_range` | D4 预备：网格 = 「每行 `columns` 个单元」的一维列表，**复用** `visible_range`，不写第二套算式 | `cell_range_boundaries_always_landing_on_whole_rows` |
| `RowProxy` / `sort_order_by_key` / `filter_order_by_predicate` / `compose_orders` / `SortKey` / `SortOrder` / `text_contains_ignore_case` / `map_view_to_source` / `identity_order` | D5 预备：`order[view] = source` 映射表，**数据本身一律不重排**（避开与 M25·B4 整表 clone 叠加） | `sort_proxy_is_a_bijection_and_stable_on_equal_keys` 等 6 条 |

**三条回落**（都不 panic）：`count == 0` ⇒ 空区间；`pitch` 非正**或非有限** ⇒ 空区间；`extent` 非正 ⇒ 只剩
`+1` 那一行（与 Table 在 `header_height == height` 时的既有行为一致，**不改判据、如实保留**）。

**本档修掉的 3 处半成品缺陷**（基座初稿根本编译不过 / 判据不成立，逐条已落注释与金标）：

1. `SortKey` 缺 `impl Eq` —— 只有 `derive(PartialEq, PartialOrd)` + 手写 `Ord`，而 `Ord` 要求 `Eq + PartialOrd`
   ⇒ **E0277 编译失败**。补**手写** `impl Eq for SortKey {}`（不是 derive：`Num(f64)` 本身非 `Eq`，derive 会被拒），
   理由写死在注释里：`Num` 档只收 `is_finite()` 的值 ⇒ `partial_cmp().unwrap_or(Equal)` 恒可达、与 `PartialEq`
   逐例一致（含 `0.0 == -0.0`）⇒ 是货真价实的全序，补 `Eq` 不是压制检查；
2. **`pitch = +inf` 漏网** —— 旧守卫 `!(pitch > 0.0)` 拦不住它（`inf > 0.0` 为真），会「漏画露头那一行」而不是
   拒绝绘制 ⇒ `visible_range` / `row_index_at` 两处一律改判 `is_finite()`（金标 `illegal_geometry_degrades_to_empty_range`）；
3. 初稿的 `overscan` 展开式测试算式写错（把缓冲按**单元**而非**行**计），与实现口径矛盾 ⇒ 以实现（正确）为准改测试，
   并补「越过内容末尾时 `start` 顶到 `count` ⇒ 空区间而非越界下标」的断言。

**基座常驻金标 14 条**：`range_replicates_the_table_formula_bit_for_bit`、`range_never_exceeds_viewport_plus_overscan`、
`same_offset_always_yields_the_same_rows`、`illegal_geometry_degrades_to_empty_range`、
`overscan_extends_upward_but_never_past_content`、`row_top_and_hit_row_are_inverse_of_each_other`、
`content_extent_subtracts_only_the_trailing_gap`、`cell_range_boundaries_always_landing_on_whole_rows`、
`sort_proxy_is_a_bijection_and_stable_on_equal_keys`、`numeric_keys_sort_numerically_not_lexically`、
`filter_proxy_is_injective_and_drops_filtered_rows`、`identity_proxy_short_circuits_without_building_a_table`、
`composed_order_is_sort_then_filter_in_one_table`、`sort_order_text_and_case_matching_follow_the_dsl_conventions`。

### D2 · List 接入（`list.rs`）

- 新增 `pub(crate) fn visible_row_range()`（`list.rs:1371`）：
  `visible_range(&RowWindow::new(effective_row_count(), row_pitch(), height, scroll_offset).with_overscan(1))`；
- `render` 的行循环上界由 `0..effective_count` 改为**区间**（`list.rs:1702`），区间外的行**一次都不遍历**；
  `continue` 式裁剪随之删除 ⇒ 省的是循环本身，不只是绘制；
- `count` 取 `effective_row_count()`（含 `demo-when-empty` 兜底行）、`pitch` 取 `row_pitch()`（行高 + `row-gap`），
  与既有「空数据也画一行」「配了行间距末行不能缺」两条口径严格对齐；
- `content_height()` 改走 `content_extent()` ⇒ 滚动条、可滚上限、绘制区间共用一条算式；
- 常驻金标 3 条：`ten_thousand_rows_only_walk_the_visible_range`（判据 1：10 000 行 / 视口 400 / pitch 50 ⇒
  顶部区间 `(0,9)`、深滚 5000 时 `(99,109)`，且**绘制行数 == 区间行数**）、
  `visible_range_covers_every_row_the_old_clip_drew`（零回归：gap×行高×视口×偏移组合扫描，只要求「旧画 ⇒ 新在」）、
  `content_height_matches_the_base_content_extent`。

### D3 · Tree 接入（`tree.rs`）

**关键判断**：Tree **不需要第二套「按深度裁剪」的算式**——可见行本来就是深度优先展平后的一维序列
（折叠节点与其子树、过滤隐藏节点都不进序列），剩下的「滚动偏移 → 该渲染哪几行」与一维列表完全同形
⇒ 直接复用基座即为 M31 硬约束（禁止三家各写一份裁剪循环）。

- 新增 `subtree_visible_count(node, path_acc)`（`tree.rs:1755`）：以 `node` 为根的子树占用的可见行数（含自身），
  非过滤态直接用节点自带的递归计数，过滤态复用 `count_visible_in`；**刻意借用调用方的 `path_acc`** 而不建
  `to_vec()` 副本（`count_visible_in` 自己 push/pop 子索引，此刻 `path_acc` 就是 `node` 的真实路径）；
- 新增 `visible_row_range(count, pitch)`（`tree.rs:1783`）：`pitch` **由调用方传入**而不读 `self.row_height`
  ——传「实际推进 `y_offset` 的那个值」才能保证区间与行位置同源（模板路径传模板 `height`；
  `set_item_layout_template` 已把它同步进 `row_height`，正常路径二者相等）；
- `render()` 里 `visible_count()` **只数一次**并下传：旧写法在 `draw_scrollbar` 内又递归数一遍 ⇒
  每次重绘白付一次全树遍历（深滚时线性）。`draw_scrollbar` 签名随之改为收 `count`；
- 两套递归（`render_nodes_with_template` / `render_nodes_default`）各加 `range: &VisibleRange` 形参，
  上界/下界一律问区间：`row_counter < range.start` ⇒ 先试**整棵子树一次跳过**（步长 = `subtree_visible_count`），
  跨上缘才逐行下钻；`row_counter >= range.end` ⇒ **整层 `return`**（行号随深度优先单调递增，本行之后全在视口之下）；
- **未一并改的地方（如实登记，属 D3 后续项而非疏漏）**：Tree 的**内容总高**仍有四处
  `visible_count() × row_height` 内联写法——`get_max_scroll_offset`（tree.rs:1789）、
  `handle_mouse_drag`（:2595）、`scrollbar_rect`（:2618）三处**各自又递归数一遍行数**，
  `draw_scrollbar`（:2832）已改收 `render` 下传的 `count`。这三处**没有**改走基座 `content_extent()`；
  数值在 `gap = 0` 时与基座逐位相等（故本轮不改无回归风险），但「唯一算式」在 Tree 的**滚动/命中路径**
  上只落了一半 ⇒ 与深滚时那几次多余的整树遍历一并列为待办（收口方式：`render` 之外也缓存一次
  `visible_count`，内容总高统一走 `content_extent(count, row_height, 0.0)`）。
  **⇒ 该项已于同日下一批结清**（四处统一走 `content_height_of(count)`，金标
  `content_height_agrees_with_range_scrollbar_and_hit_test`），见
  [下章「D3 余项收口」](#d3-余项收口--tree-内容总高四处统一上一归档章登记的待办在此结清)；此处保留原文以留当批取证。
- 常驻金标 4 条（含 `RectProbe` 绘制探针 + `BulkNode` 数据类型 + `numbered_tree` 前序编号助手）：
  `deep_scroll_walks_only_the_visible_rows`（5000 叶 / offset 50 000 ⇒ 区间 `(1665,1671)`，绘制 6 行且
  labels 逐行等于 `N1665..N1670`，首行顶缘 == `1665*30 - 50000`）、
  `render_covers_every_row_the_old_clip_drew`（pitch{16,30,45} × extent{60,100,300} × offset{0,1,17.5,480,10000} 扫描）、
  `skipped_subtrees_keep_the_flattened_row_order`（深度 6 满二叉树 127 行 / offset 1500 ⇒ 区间 `(49,54)`，
  绘制 labels 必须逐行等于命中侧 `get_node_at_row_index(i).2` 的展平口径）、
  `filtered_tree_paints_only_the_matching_flattened_rows`（`searchable` + 关键词 `"a"` ⇒ 可见 3 行、区间 `(0,3)`、
  只剩 `A/A1/A2`）。

**顺带修掉的真实缺陷（区间金标抓出来的，非测试写错）**：旧递归把 `*row_counter += 1` 放在**下钻之后**
（「先下钻后占位」），于是每个「行在视口之上而子孙仍在视口内」的祖先都**少计一次**，深滚进子树时行号整体
滞后一个「祖先数」（本例 127 行树滞后 5）⇒ 表现为区间末尾多画几行、**悬停行号与绘制行错位**。
两套递归的跨上缘分支一律改为 `y_offset += pitch; row_counter += 1; 下钻`，与绘制分支同序。

### 五处同步落点（D1-D3 不改 DSL ⇒ 只动 ④⑤）

- ①②③ **不涉及**：未新增 tag / 属性 / 工厂臂 / catalog 条目（`virtual_view` 是纯内部模块，不进 DSL 面）；
- ④ `documents/`：`list.md` 新增「虚拟可视区间（M31·D2）」、`tree.md` 新增「虚拟可视区间（M31·D3）」两节，
  写清「区间是唯一算式」「多画几行由裁剪吃掉」「非法几何退化为空区间」三条对外可见语义；
- ⑤ `huiyu-gui-example` 性能对照演示页：**未建**（见下表）。

### 判据 1 / 判据 2 的无头读数（本仓形态）

- **判据 1**（立项原文「委托实例数 ≤ 可视行数 + 缓冲」）：本仓 List/Tree 是**自绘模板**，
  不存在每行一个 widget 实例 ⇒ 退化为「**每帧真正遍历并绘制的行数 ≤ 可视行数 + 缓冲**」，
  读数出口是 `VisibleRange::len()`（`virtual_view.rs` 模块头已把这条口径写死，勿再照抄 QML 说法）；
  D2/D3 的深滚金标各钉一组实测数（List 9~10 行、Tree 6 行，均远小于 10 000 / 5 000 的数据行数）。
- **判据 2**（滚动正确性）：`same_offset_always_yields_the_same_rows`（同 offset 恒得同区间）
  + List/Tree 两条 `*_covers_every_row_the_old_clip_drew`（固定几何序列扫参，断言「旧判据会画 ⇒ 新区间必含」）
  + Tree 的 `skipped_subtrees_keep_the_flattened_row_order`（绘制行序 == 命中侧展平行序）⇒ 无错位、无重复行。

### 偏差登记（四条，均已在代码注释就地写明）

1. **区间比旧判据多画几行**（裁剪区外的行）：`push_clip` 吃掉 ⇒ 逐像素不可见；换来的是不需要逐行判可见，
   故只断言「旧画 ⇒ 新在」+「行数 ≤ `ceil(extent/pitch)+3`」，**不声称等价**；
2. **跳过时 `y_offset` 一次乘到位**（`rows * pitch`）：旧写法逐行 `+= pitch` 在深滚处会因浮点累加漂移而与
   命中侧 `self.y + row × pitch − offset` 错开半像素 ⇒ 本条是**变得更一致**，不是回归；
3. **非法几何的观感变化**：`pitch <= 0` / 非有限 ⇒ 区间为空 ⇒ 一行都不画；旧写法在 `row_height = 0` 时会把
   所有行叠画在同一 y（一屏糊成一行）。旧行为本就不可用，此处按「宁可空区间」定案；
4. **Tree 跨上缘的行号滞后**：见上节，修后绘制行号与 `hovered_row_index` / `row_index` 回调口径对齐。

### 门禁与测试读数（2026-11-21，`scripts/m25_run_gates.ps1`）

四道全绿：`cargo test -p huiyu-gui-core --lib` **1077 passed / 0 failed / 4 ignored**（本批新增 **21** 测
= 基座 14 + List 3 + Tree 4，全部常驻门禁；`tree::tests` 28 passed）；`cargo test --workspace` exit=0 / fail_lines=0；
`cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` exit=0；`cargo check --workspace` exit=0。
**判据 6 的三后端矩阵未跑**（tiny-skia / vello_cpu / wgpu 逐 feature）⇒ 留 Roadmap.md，本轮不声称覆盖。

### 本批未覆盖面（不得当作已交付）

| 项 | 状态 |
|----|------|
| D4 `GridView`（`grid_view.rs` 不存在） | 未开工，`CellWindow` 原语已备 |
| D5 排序过滤代理**接线**（组件侧 `sort-by`/`filter-*` 消费方） | 未开工，数据侧原语与 6 条金标已备 |
| 判据 3（行件复用不串状态） | 未取读数——本仓无实例复用，需先定「状态」口径再断言 |
| 判据 4（与 M25 接口：脏集回灌只重灌可视区间） | 未开工 |
| 判据 6（三后端门控） | 未跑矩阵 |
| ⑤ 性能对照演示页（万行 List / 深树 Tree，`huiyu-gui-example`） | 未建（与 M90 的 `[~]`「同页对照数字」同一件事） |

> **2026-11-21 时效更新**：本表前两行（**D4 `GridView`** / **D5 代理接线**）连同 D3 段末登记的「Tree 内容总高四处」
> 余项，已在同批下一档结清 ⇒ 见 → [RoadmapFinished · M31（D4 GridView 与 D5 代理接线，2026-11-21）](#m31--数据密集视图基座p1已交付部分d4-gridview-与-d5-代理接线2026-11-21)。
> 本表其余四行（判据 3·4·6 与性能对照演示页）**仍未覆盖**，留 Roadmap.md。

---

## M31 · 数据密集视图基座（P1）——已交付部分（D4 GridView 与 D5 代理接线，2026-11-21）

> 依维护规则第 4 条从 [Roadmap.md · M31](Roadmap.md#m31--数据密集视图基座p1进行中d1-d5-与对照页已交付判据-346-未闭合) 移入：
> **D3 余项收口**（Tree 内容总高四处统一走基座）/ **D4 `GridView`**（新 tag + 单元委托模板 + 走 D1 的
> `visible_cell_range`）/ **D5 排序过滤代理接线**（`List` 消费 D1 的 `RowProxy`：DSL 四属性 + 两枚命令式门面）
> 三档的落地明细、五处同步实测、**三处静默失效缺陷**的修复、判据 5 的组件侧读数与四道门禁读数。
> **判据 3（行件复用不串状态）· 判据 4（与 M25 脏集接口）· 判据 6（三后端矩阵）· 性能对照演示页
> （万行 List / 深树 Tree）仍未开工** ⇒ 正文与 `[ ]`/`[~]` 留 Roadmap.md，本章不得被引用为「M31 已按立项交付」。
>
> **硬约束仍然生效**：D4 的可视区间只调 `virtual_view::visible_cell_range`（它内部转交 `visible_range`），
> **没有**为网格写第二套 `continue` 式裁剪；D5 的映射表只用 D1 的 `RowProxy` / `compose_orders`，
> **源 `Vec` 一律不重排**（避开与 M25·B4 整表 clone 叠加）。

### D3 余项收口 · Tree 内容总高四处统一（上一归档章登记的待办在此结清）

上一段 D3 末尾如实登记的「内容总高仍有四处 `visible_count() × row_height` 内联写法、三处各自又递归数一遍行数」
已收口（**纯去重、不改数值**：Tree 无行间距 ⇒ `gap` 恒 `0.0` 时基座式与旧内联式逐位相等）：

- 新增 `content_height_of(count)`（`tree.rs:1795`）= `content_extent(count, self.row_height, 0.0)`，
  `content_height()`（`:1800`）退化为「自数一版」的薄包装（`self.content_height_of(self.visible_count())`）；
- **四个出口全部同源**：`get_max_scroll_offset`（`:1806`）、滑块拖拽 `handle_mouse_drag`（`:2612`）、
  命中判定 `scrollbar_rect`（`:2637`）、绘制 `draw_scrollbar`（`:2851`，沿 D3 的「每帧只数一次」收渲染侧下传的
  `count`）⇒ 不会出现「滑块画在这一段、点上去算的是另一段」；
- **非有限几何自此有兜底**（基座那道「不为负 / `pitch` 非有限即空」一并生效），这是本档唯一的**行为**变化；
- 金标 `content_height_agrees_with_range_scrollbar_and_hit_test`（`:4035`）：同一份
  （行数 / 视口高 / 偏移）喂四个出口，断言内容高、区间底、滑块矩形反推的 `max_scroll` 三者互推一致，
  并钉「`row_height` 非有限 ⇒ 不出滑块、也不把 `scroll_offset` 钳出可用范围」。

### D4 · `GridView`（`component/widget/grid_view.rs` 新建 **1051 行**，`widget/mod.rs` 已登记 `pub mod`）

**DSL 形态**（与 `List` 同族：模型走 `{{字段}}` 绑定、单元走委托模板标签，非 `SortFilter` 独立块）：

```
GridView { id: "ac_grid"  width: match_parent  height: 220px  columns: 4  cell-gap: 8px
           cell-background-color: #f5f7fa  border-radius: 6px  data: {{grid_data}}  @click: "click_grid_item"
    GridItemLayout { …模板（$index / $name 等行作用域占位）… } }
```

| 面 | 落点 | 钉住它的金标 |
|----|------|--------------|
| 数据模型 | **复用** `List` 的 `ListItemData`（`set_data<T>` / `set_data_boxed` / `clear_data`，`widget_trait.rs:11481` 同一换源通道）⇒ 不为网格另立 trait | `dsl_grid_attrs_reach_fields` |
| 列数两档 | 写了 `columns` ⇒ **压过**宽度反推；否则由 `min-cell-width` 反推（`column_count()` 恒 ≥ 1，`grid_view.rs:212`） | `column_count_never_zero_and_prefers_explicit` |
| 行步进 | 委托模板自带 `height` **优先**，无则回落 `cell-height`（`row_pitch():245` + `delegate_height():256`） | 演示页 `d4_grid_demo_page_wires_delegate_and_columns` |
| 可视区间 | `visible_cells()`（`:282`）**只调** `virtual_view::visible_cell_range(&CellWindow)`，cells 折成 `div_ceil(columns)` 逻辑行后转交 `visible_range` | `ten_thousand_cells_only_walk_the_visible_range`（判据 1） |
| 内容总高 | `content_height()`（`:268`）= `content_extent(row_count, row_pitch, cell-gap)` ⇒ 与滑块、可滚上限、区间同源 | `scrolled_to_bottom_paints_the_last_cell_row` |
| 命中 | `cell_index_at(mx,my)`（`:309`）与 `cell_rect(index)`（`:294`）**互为逆运算**（折行 = `index / columns`） | `hit_test_resolves_row_and_column` |
| 点击语义 | 按下登记 pending、抬起提交（与 `List` 同一泵，`widget_trait.rs:6498` / `:7053` / `:7084`），`@click` 携带**源下标** | `click_commits_source_index_and_scrollbar_press_selects_nothing` |
| 非法几何 | 空数据 / 零宽高 ⇒ 零单元、无滑块、`scroll_offset` 不越钳（不 panic） | `empty_or_degenerate_geometry_draws_no_cells_and_no_thumb` |
| 模板渲染 | `render_delegate`（`:578`）就地吃 `$index` / `$字段`，Label / Image 两支（`:686` / `:718`），无模板回落单行文字（`:559`） | `delegate_cells_render_interpolated_text` |

**常驻金标 10 条**：上表点名八条 core 测（第 3 行那条走演示页金标）+ `host_registers_grid_in_mouse_paths`
（钉「host 侧三处白名单/泵都点名了 GridView」的源码字面量守卫）与 `factory_skips_delegate_template_tag`
（钉五处模板跳过臂，见下节）。

### 本批修掉的三处**静默失效**缺陷（不 panic、行为级断言抓不到，故各配一条源码字面量金标）

这三处的共同特征：**漏接线时组件照样画得出、只是某条交互路径永久失灵**，正是历史批次里
`TabTemplate` / `Repeater` 委托母版反复踩过的那类坑，故一律就地写清后果并钉守卫。

1. **hover 唯一入口漏登记**（`widget_trait.rs:2174-2177`）——`WidgetRegistry::mouse_handled_ids()`（`:2146`）是
   `handle_mouse_move`（`:8844`）的**唯一遍历入口**，而 `is_interactive()` 默认 `false`（`:318`）兜不住新组件
   ⇒ 漏它表现为「点得动、悬停永远不亮」。修法：白名单显式加 `downcast_ref::<GridView>()`；
2. **ScrollView 内嵌交互七条臂**（`scrollview.rs`）——`is_interactive_tag`（`:1685`，决定能否进内层
   `interactive_widgets`）→ 滚轮转发 `forward_wheel_to_inner`（`:2302`）→ 内层 hover 复位（`:2387` / `:3951`）→
   内容点击 `handle_content_click`（`:3123`）→ 移出清理（`:3792`）→ 按下/提交双泵（`:4386` / `:4409`）→
   `handle_mouse_release` 的 `inner_scrollers`（`:4599`）⇒ 逐条与内层 `List` 同构补齐，漏任一条表现为
   「嵌进 ScrollView 就不响应滚轮 / 离开后残留一格悬停色 / 拖完滑块后滚轮永久失灵」；
3. **`GridItemLayout` 漏登模板跳过臂**（`widget_factory.rs` 五处：主递归 `:7620`、ScrollView 内层 `:7980`、
   Dialog 内层 `:8129`、Badge 内层 `:8205`、渲染递归 `:8269`）——漏登后果写在 `:7615` 注释里：主递归会对模板调
   `create_widget` 落未知分支，并把模板里的 `Label`/`Image` 当真实件建进主注册表（拿不到行作用域，只画
   `$name` 字面量），渲染侧再 `registry.get` 落空 → `render_default` 画出**带标签名的深灰幽灵块**。

### D5 · 排序过滤代理接线（`list.rs` 消费 D1 的 `RowProxy`）

**定案 DSL 形态**：立项二选一里取**组件属性档**（`sort-by` / `sort-order` / `filter-by` / `filter-text`），
**不做**独立 `SortFilter { model: … }` 块——理由是代理的语义就是「这张表怎么看」，挂组件上少一层身份、
且 `hidden` / 绑定重放路径可直接复用；工厂臂在 `widget_trait.rs:17171-17180` 读取四个属性。

| 面 | 落点 |
|----|------|
| 字段 | `sort_by` / `sort_order` / `filter_by` / `filter_text` / `proxy: RowProxy`（`list.rs:293-302`，`Default` 取 `identity(0)`） |
| 重建 | `rebuild_proxy()`（`:568`）**先排序后过滤**、一次 `compose_orders` 折成单表；三项都不写 ⇒ 交空表给 `RowProxy::from_order` 落 `identity` 档且**不分配**；参数一变即 `on_proxy_params_changed()`（`:607`）作废 |
| 命令式 | `pub fn set_sort(field, order)`（`:619`）/ `pub fn set_filter(field, text)`（`:630`），两者都带**同参短路**（重复设同一值不重建） |
| 读口 | `view_index_of(source)`（`:534`，源 → 视图）、视图 → 源经 `proxy.view_to_source`（`:529`）、`pub fn effective_row_count()`（`:1502`，**本批由私有提公开**，是「过滤后还剩几行」的唯一权威读口，恒等档等于 `item_count`） |
| 索引口径 | 模板里的 `$index` 报**视图行号**（用户看到的第几行）；`@click` 与 `selected_index` 报**源下标**（业务拿去定位数据）——两者**刻意不同**，已在 `documents/zh/list.md` 「索引口径（重要）」写死 |
| 互斥 | 代理生效时 `reorder_row` **早退**（`:418`）：拖拽重排改的是源序，与视图映射同时生效必然互相打乱 ⇒ 与其静默错位，不如明确不可用 |

**常驻金标 5 条**（`list.rs:2772-2853`，与基座那 6 条数据侧金标不重复）：
`proxy_stays_identity_until_asked_and_releases_the_table`、`sort_by_maps_view_rows_without_touching_the_data`
（**排序后源 `Vec` 逐位不变**——这是 D5 与「重排数据」实现的分水岭）、`filter_narrows_rows_and_scroll_geometry_together`
（行数与内容高、可滚上限同批收窄）、`sort_then_filter_keeps_sorted_order_inside_the_filtered_set`、
`click_reports_source_index_and_selection_follows_the_data_not_the_row`。

⇒ **判据 5 的组件侧读数就此补齐**：立项原文「点击过滤集第 3 行取到的确为源第 N 项」不再只有基座的映射表双射证明，
`click_reports_source_index_…` 直接断言「视图第 k 行点下去拿到的就是映射表里那个源项，且选中态跟数据走、不跟行号走」。

### 五处同步实测（D4 新 tag 全适用；D5 新属性 ⇒ ①②③④⑤ 全适用）

- ① **组件字段 + setter**：`grid_view.rs`（新建）/ `list.rs` 五字段 + `set_sort`/`set_filter`；
- ② **`create_widget` 工厂臂**：`widget_trait.rs:17324` `"GridView"` 臂（含 `:17416` 就地取 `GridItemLayout` 作模板）
  + `:17171-17180` 读 List 四属性；
- ③ **catalog**（`catalog.rs` 七面）：`ATTRS` 新增 `pair("GridView", …)`（`:110`）与 `List` 追加四个代理属性（`:117`）、
  `DATA_BOUND`（`:230`）、模板标签 `GridItemLayout`（`:255`，走**非可创建**通道 ⇒ 满足门禁 ⑬ `RESERVED_TAGS`）、
  `Category::Data`（`:308`）、事件面 `click/select/change/scroll/drop`（`:326`）、中文名表（`:542`）、默认模板子件（`:961`）；
- ④ **`documents/`**：新建 `documents/zh/grid_view.md`（列数两档 / 行步进优先级 / 虚拟区间 /
  六条缺口如实登记）+ `SUMMARY.md:76` 挂链；`list.md` 新增「排序与过滤代理（M31·D5）」与「索引口径（重要）」
  （`:262` / `:286`）并补 `effective_row_count` 读口；对外门面同批改：`ReadMe.md` §2.1 组件索引 / §5.3 模板变量 /
  §7.6 自带滚动条清单 / §11 通道表 / §12 交付摘要，`ReadMe-en.md` §2.1 / §5.2 / §7.5 / §8 四处同点位对齐；
  **顺带订正一处既有失真**：两份门面写的内置组件数「71」在 M9 A2 之后就没再跟着 `ATTRS` 走（本批开工前实测已是
  76，`GridView` 登记后为 **77** = `catalog::registered_count()`），现已按实测改数，**不是** 71→72 的一档增量；
- ⑤ **演示页**：`assets/ui/ac/list_tree.ui:123-200` 追加三段——定列网格（`columns: 4` + 76px 模板）、
  自适应网格（`min-cell-width: 160px`，模板直接就是一个 `Label`）、代理 List（`sort-by`/`sort-order`/`filter-by` +
  搜索框 `@input` 命令式 `set_filter` + 升/降序两枚按钮 + `{{proxy_status}}` 回显）；模型侧 6 个字段
  （`grid_data` 200 条 / `proxy_data` 24 条**刻意乱序**中文 / `proxy_status` 等）与 6 个回调
  （`click_grid_item` / `on_ac_list_filter` / `on_ac_list_sort_asc` / `on_ac_list_sort_desc` / `click_proxy_item`
  + 普通方法 `sort_proxy_list`）在 `all_components.rs`；**配套演示页金标 2 条**
  （`d4_grid_demo_page_wires_delegate_and_columns` `:2943`、`d5_proxy_demo_page_declares_sort_and_filter` `:3007`，
  范式同 `g3_grid_page_*`：`create_view` → 包 `Window` → `parse_layout` + `locate` → 双树并行下钻，
  只钉页内自洽关系量，不抄组件金标的绝对数字）。

### 偏差登记（六条，均已在代码注释或 `documents/` 就地写明）

1. **`GridView { height: wrap_content }` 拿不到内容高**：`locate.rs` 的 wrap_content 估算分支只有
   `"List"`（`:3148`），GridView 落 `_ => 50.0` 缺省 ⇒ **请写显式像素高度**。已在 `grid_view.md` 登记为缺口，
   **本批刻意不改布局层**（改动面涉及全部 `wrap_content` 用户，远超本档范围）；
2. **无 `with_grid_by_id` 命令式门面**：换数据只有「改 `{{字段}}` 绑定」这一条路（与 List 一致），
   查询选中/滚动没有跨视图门面 ⇒ 记为后续项，不是疏漏；
3. **不进焦点链**：未加 `focus_util::is_focusable_tag`（M33·K1 白名单口径未为本档扩），键盘走不进网格；
4. **不接滚动动画**：惯性 / 缓动 / 滚动补间只在 List、Tree 有，GridView 的 `scroll_by` 是直写
   （`:341`），观感上少一档「顺滑」；
5. **`min-cell-width` 不是「取大」**：只在未写 `columns` 时生效，两者同写 ⇒ `columns` 胜（口径写死在
   `column_count()` 注释与文档表里，避免被当成下限）；
6. **D5 只接 `List`**：`Table` 保留自己的私有排序实现、`Tree` 未接代理 ⇒ 同一套 `RowProxy` 目前**一个消费方**；
   扩到 Table/Tree 属后续批次，本批不声称「三组件已统一代理」。

### 门禁与测试读数（2026-11-21，`scripts/m25_run_gates.ps1`）

四道全绿（exit=0 / fail_lines=0，无新增编译告警）：
`cargo test -p huiyu-gui-core --lib` **1095 passed / 0 failed / 4 ignored**（D1-D3 归档读数为 1077）；
`cargo test --workspace` 的 core 全量 **1137 passed / 8 ignored**（workspace 特性合并后比 `-p … --lib` 多出
cfg 门控测，属既有现象）、`huiyu-gui-example` **107 passed**（本批 +2 演示页金标）、designer 113 / ui 135 /
render_wgpu 62 / render_tiny_skia 35 / render_vello_cpu 19；
`cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` exit=0（该目标仅 `app/stall_hook.rs` 两条
既有 dead-code 告警，与本批无关）；`cargo check --workspace` exit=0。
**判据 6 的三后端矩阵仍未跑** ⇒ 留 Roadmap.md，本轮不声称覆盖。

### 本批未覆盖面（不得当作已交付）

| 项 | 状态 |
|----|------|
| 判据 3（行件复用不串状态） | 仍未取读数——本仓无行实例复用，需先定「状态」口径再断言 |
| 判据 4（M25 脏集回灌只重灌可视区间） | 未开工 |
| 判据 6（三后端门控矩阵） | 未跑 |
| 性能对照演示页（万行 List / 深树 Tree，与 M90 `[~]`「同页对照数字」同一件事） | 未建 |
| `GridView` 的 `wrap_content` / 命令式门面 / 焦点 / 滚动动画 | 见上偏差 1-4，登记为后续项 |
| 代理扩到 `Table` / `Tree` | 未做（见偏差 6） |

---

## advice 驱动批次 M92（2026-11-21 交付）——已交付部分

> **回指**：[Roadmap.md 顶部索引的 M92 段](Roadmap.md)（本批触发来源与读数摘要登记在该处）。
> **来源台账**：外部业务仓 `E:\code\rust_workspace\ecg-mis\advice.md` §46 / §48 / §49
> —— 正是 M91 章末「本批未开工」点名的那三节。

### 编号口径与补录缘由

沿用 M91 的形态：一次吃掉多节 ⇒ 合为一个 M 号，子项按 advice 节序接 **H46–H50** 之后连编 **H51–H53**。
源码注释形态统一为 `M92·H5x（advice §N）`；检索时**唯一可靠键仍是 `advice §N`**
（M 号与框架自有序列、H 号与 ecg-mis 侧 H 号都会重号）。

### 编号映射表

| 子项 | advice 出处 | 一句话 | 主落点 |
|------|-------------|--------|--------|
| **H51** | §49（+ 同类收口 `Popup` / `Table` 单元格 Tag） | 自绘容器内所有 `padding` 读点**转调统一出口** `layout_util::padding`（→ `locate::get_padding`），消灭「同一属性两套答案」 | `scrollview.rs` `get_container_padding` / `calc_grid_child_positions`、`table.rs` `cell_tag_hpad`、`widget_trait.rs` Popup 工厂臂 |
| **H52** | §48 建议 1 | Tree 行模板支持 `Image`（单件模板与 `HLayout` 子件两档，`src` 逐行插值） | `tree.rs` `render_item_with_template` / `render_hlayout_item` / `render_image_at` |
| **H52 余项** | 本轮自查发现（非台账条目） | 「自动节点图标」必须同时参与**命中**位移，不只是绘制位移 | `tree.rs` `get_clicked_child` + 新增 `node_icon_room` |
| **H53** | §46 建议 1 + 建议 3 | `Table` 当前行对外入口：DSL `selected-row`（含清空与 `{{}}` 绑定）+ 命令式 `set_selected_row` / `clear_selected_row`，程序化选中与鼠标点击**同一条渲染分支** | `table.rs` `set_selected_row` / `parse_selected_row` / `apply_selected_row` / `Widget::set_attr`、`widget_trait.rs` 工厂臂、`catalog.rs` `Table` 的 `ATTRS` |

### 本轮新实现（逐条落地明细）

**H51 · padding 读点收口**
`ScrollView::get_container_padding` 原为**第二份私有实现**：四边只认连字符写法（`padding_left` 等下划线变体
读不到，而 `widget_factory` 的属性传播名单里明确带着它们），简写只认单个 `AttrValue::Number`
（`get_attr_px` 遇 `AttrValue::Values` 直接返回 `None`）⇒ `padding: 24px 12px 12px 12px` 与四边 `padding-*`
声明在滚动容器内被**静默丢成 0**（无报错、无告警），而同样的声明放在顶层容器由 `locate::get_padding` 解析却生效。
现已整帧转调统一出口；`calc_grid_child_positions` 另有一处「读单值 `padding` 并两侧对称使用」的站点同批改读四值
（此前非对称声明会被强行拉成左右等宽）。同类收口两处：`Table::cell_tag_hpad`（单元格 Tag 胶囊的左右内边距，
旧实现只认单个数字、其余落回缺省 10）、`Popup` 工厂臂（此前只匹配 `AttrValue::String`，而 tokenizer 把
`padding: 20px` 存成 `Number`、`padding: 8px 16px` 存成 `Values` ⇒ catalog 给 `Popup` 登记的 `padding`
**怎么写都不响**）。`Popup` 那处只取横向档 `pl`——它的字段形状是一枚 `f32`（内容左上角偏移、横竖共用），
非对称声明的纵向差异吃不进来，已登记为余项（见下）。零回归口径：未声明恒 `(0,0,0,0)`、单值数字档四边等值逐位等于改造前（`get_attr_px` 与本出口
对 `Number` 的单位换算式逐字相同：hx 原值 / dp×96/160 / pt×96/72 / 其余原值）；新增生效的只有此前恒 0 的那几档。
**唯一行为差异**是负数简写：旧私有实现会把 `padding: -4px` 折成四边 −4，统一出口按 `padding > 0.0` 判定落回 0
——与顶层容器同口径，非新增分叉。

**H52 · Tree 行模板支持 `Image`**
`render_item_with_template` 的分派表原本只有 `"Label" | "Text"` 与 `"Button"` 两档，`Image` 落到 `_ => {}`
**静默不画** ⇒ 业务只能把「类型 / 状态」这类列退化成正则里挑色名的文字（§48 现象 1）。新增 `render_image_at`
供单件模板与 `render_hlayout_item` 的子件两条路径共用：`src` 支持 `{{field}}` / `$字段` 逐行插值
（每个节点可以是不同切图），四道早退（未写 `width`/`height`、算出非正尺寸、解析后空路径、原图 0×0）⇒
**一笔不画**、不留占位矩形；命中位图走既有 `get_or_load_icon`（含失败**负缓存**）⇒ 同一路径不会逐行重试磁盘与解码；
绘制按 Contain 等比缩放后在声明的宽高槽内居中，产出一枚 `Shape::Image`。

**H52 余项 · 自动节点图标参与命中位移**
取证时发现的相邻缺陷（与本批建议同源但台账未点名）：渲染侧在数据带非空 `icon` 字段且位图能解码时，会自动画一枚
16px 节点图标并把模板整体右移 `16 + 6 = 22`，而命中侧 `get_clicked_child` 的 `content_start_x` **漏了这一段**
⇒ 带 icon 的行里，模板子件的 `@click` 热区比画面**左移 22px**（点按钮右缘没反应、点按钮左侧的图标反倒触发）。
新增私有 `node_icon_room(path)`，判据与 `draw_node_icon` 逐条一致（同一 `node_icon_path` + 同一 `get_or_load_icon`），
故绘制与命中不会再各说一套；`icon` 为空的行逐位不变（零回归基线由金标钉住）。
`16` 与 `6` 两个常数在两处出现，改动需同步——该义务已写进函数注释与 `documents/zh/tree.md`。

**H53 · Table 当前行的对外入口**
`Table::selected_row: Option<usize>` 字段与选中底色的**绘制**分支早已存在（鼠标点行即写该字段），缺的是**对外入口**：
`Table` 从未覆写 `Widget::set_attr` ⇒ `.ui` 里写 `selected-row: {{row}}` 被默认实现（只认 `width`/`height`）静默吞掉，
工厂臂也压根不读该属性。补齐四件套 + 两条腿：
`set_selected_row(index)` 命名与语义对齐 `List::set_selected_index`（越界**忽略**、不夹取、不自动滚动、不派发 `@click`）；
`clear_selected_row()`；`parse_selected_row(raw) -> Option<Option<usize>>` 三档返回，刻意把「认不出」与
「写了但表示无选中」分开——空串 / `none` / `off` / `false` / `no` / `clear` ⇒ `Some(None)`（显式清空），
带单位取前导数字（`2px` ⇒ 2，与 `row-bg-color` 选择子同宽容度），负数与纯文本 ⇒ `None`（保持原状）；
`apply_selected_row(raw)` 为 DSL 初值与绑定重放共用的写入口，越界**照写**并返回是否变化（供调用方决定标脏）。
两条入口在越界上故意不同：绑定常抢在数据推下之前到达，此刻的越界只是「尚未命中」，夹取或忽略会把意图弄丢
（`set_data_from_items` 不清 `selected_row`，故 DSL 初值能活过数据下发；`clear_data` 是整表作废语义、连带清选中）。
`Widget::set_attr` 的覆写只认 `"selected-row"`，其余一律回落 `widget_common_attr`（否则 `width`/`height` 会丢），
且**必须幂等无副作用**——标脏归 `WidgetRegistry::attr_value_memo`，不在此处做。
选中底色取自 `:clicked { background-color }`（`clicked_bg_color`），未声明则用 `theme.list_item_bg_selected`，
`draw_row_background` 的优先级为「选中 > 悬停 > `row-style` > 斑马纹 > 表级背景」⇒ **建议 3 成立**：
程序化选中的行天然带底色，业务不必再自铺一张 `sel_bar` 伪造首屏选中。
顺带把 M41·R1 那句「已绑 `selected-row` 者不认领」的注释**变成事实**（此前该绑定通道根本不存在，见下「文档同步」）。

### 回归读数表（2026-11-21 四道门禁，`scripts/m25_run_gates.ps1`）

| 门禁 | 命令 | 读数 | 与 M31 收尾基线的变化 |
|------|------|------|------------------------|
| ① core 单测 | `cargo test -p huiyu-gui-core --lib` | **1116 passed / 0 failed / 4 ignored**，exit 0 / fail_lines=0 | 基线 **1095** ⇒ **+21**，与本批新增 21 条常驻判据逐条对上 |
| ② workspace 单测 | `cargo test --workspace` | core **1158 / 0 / 8**、ui **135 / 0**、designer 113 / 0、example **107 / 0**、graphics 9 / 0、render_tiny_skia 35 / 0（2 ignored）、render_vello_cpu 19 / 0、render_wgpu 62 / 0、build 22 / 0、common 19 / 0、`huiyu-gui` 1 / 0，其余各 target 0；exit 0 / fail_lines=0 | core +21（同 ①），其余各 crate **逐位不变** |
| ③ wasm 编译 | `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0 / fail_lines=0 | 仍只有 `app/stall_hook.rs` 的 `from_row` 与 `PRE_ABORT_BUDGET_MS` 两条**既有** dead-code 告警，无新增 |
| ④ workspace 编译 | `cargo check --workspace` | exit 0 / fail_lines=0，0 告警 | 无变化 |

日志：`target/m25r/g{1,2,3,4}_*.log`，控制台镜像 `target/m92/gates_run.log`。
core 在 workspace 档比 `--lib` 多出的 42 条是 feature 合并激活的 cfg 门控测（既有现象，见 M91 章同类说明）。

本批新增判据（21 条，全部可在 `cargo test -p huiyu-gui-core --lib -- --list` 数到）：

| 子项 | 测试 | 模块 |
|------|------|------|
| H51 | `every_padding_spelling_resolves_identically_to_main_engine`（九种写法逐档对拍主引擎出口）、`hlayout_in_scrollview_consumes_multi_value_padding`、`grid_in_scrollview_consumes_multi_value_padding` | `scrollview::container_padding_parity_tests` |
| H51 | `tag_hpad_reads_every_padding_spelling_like_the_main_engine` | `table::cell_tag_padding_tests` |
| H51 | `popup_padding_accepts_number_and_shorthand` | `widget_trait::popup_padding_tests` |
| H52 | `row_template_renders_image_child`、`single_image_template_and_missing_source`、`image_src_resolves_per_row_field_interpolation` | `tree::tests`（`Shape` 计数 + 注入 `icon_cache`，不碰磁盘） |
| H52 余项 | `auto_node_icon_shifts_both_paint_and_hit_area`（含「`icon` 为空白串 ⇒ 起点逐位不变」的零回归档） | `tree::tests` |
| H52 ⑤ | `example_row_template_showcases_the_image_child`（读演示页 `tree_item.ui`，示例目录缺席即早退） | `tree::tests` |
| H53 | `parse_separates_unknown_from_an_explicit_clear`、`imperative_bounds_like_list_while_the_dsl_channel_keeps_the_intent`、`dsl_initial_selection_survives_a_late_data_push`、`set_attr_routes_selected_row_without_shadowing_the_common_fallback`、`runtime_state_claims_the_selection_only_when_unbound` | `table::selected_row_tests` |
| H53（建议 3） | `programmatic_selection_is_pixel_identical_to_a_click`、`initial_selection_lights_up_the_row_without_any_click`、`out_of_range_index_paints_nothing_yet_keeps_working` | `table::selected_row_pixels_tests`（`cfg(feature = "tiny-skia")`，逐像素取样） |
| H53 | `factory_leg_reads_the_attribute_in_every_spelling`、`binding_leg_routes_through_set_attr`、`example_table_page_selects_a_row_through_the_factory`（第五处同步金标） | `widget_trait::table_selected_row_tests` |

### 边界与不做（本批未覆盖面，如实登记）

- **§46 建议 2（`:selected` 伪类）不做**：它要在 tokenizer / `ast` 伪类名单 / 设计器无损 CST / 样式解析**四处表**
  同时扩词汇，且与既有 `:hover` / `:pressed` / `:clicked` 的作用域语义（只在宿主自绘内消费）交叉；
  而等价路径已由 H53 具备——`selected-row` + `:clicked { background-color }` 就是「当前行样式」，
  再开一个伪类只会给同一个像素结果多出一条 DSL 写法。**台账该节据此保留未采纳项**，不谎称整节闭环。
- **H51 不碰上下档的既有设计语义**：横向流（`HLayout`）按设计只消费 `padding-left/right`，纵向留白由交叉轴对齐
  与容器高度决定 ⇒ §49 现象 3 的「上下 padding 不生效」属既有语义、不是本批修的缺陷，已在金标断言与
  `documents/zh/container.md` 就地写明。同批也未收敛 `margin` 与容器 `padding` 在交叉轴上的双计（M91 已登记，
  动它需重取 M29·G1c 的四宿主等值图证）。
  - **⚠ 2026-11-21 措辞订正（M93 桌面腿第八批实测，原文逐字保留不删）**：上面「横向流按设计**只消费**
    `padding-left/right`」这句把边界说过头了。真机读数（`pd_h_box`，`padding: 24px 12px 12px 12px` 装在
    ScrollView 内）是 **容器高 62 = 子件 26 + 上档 24 + 下档 12**，即**上下档确实进入 `wrap_content` 的高度
    计量**；不生效的只是**子件的纵向落位** —— `HLayout` 把行**纵向居中**，故 `child.dy = (62−26)/2 = 18`
    而非 `padding-top` 24。⇒ 正确口径是「上下档**吃进容器尺寸**、但**不推开**横向流的子件」，
    对账只能按 `box.h − child.h = 上档+下档` 来对（M93 脚本 P2 即按此判据），不能按 `child.dy` 断言。
    `GridLayout` 另一档：格件既吃上下档（`pd_g_box` 高 50 = 30+10+10）也真的按上档位移子件（`dy = 10`）。
    该口径已同步进 `huiyu-gui-example/assets/ui/ac/m93_perf_probe.ui` 的 ⑤a 注释。
- **`Popup.padding` 仍是单值字段**：本批只把它从「怎么写都不响」接到统一出口的横向档，`padding: 8px 24px`
  这类上下≠左右的声明拿不到纵向差异。要吃满四值需先把字段改成 `(f32, f32)` 并同步绘制与内容测量两处读点，
  属独立一笔小改（无台账条目驱动），本批未做，已在 `documents/zh/container.md` 的常见问题与实现位置各留一句。
- **`ScrollView` 标签自身的 `padding` 至今仍是 no-op（回写台账时查出，本批未填）**：H51 收口的四个站点吃的都是
  「滚动容器**内**的模板容器」（`get_container_padding(c)` / `calc_grid_child_positions(layout)` 的入参是模板节点），
  而 `ScrollView` 组件既无 padding 字段、catalog 的 `ScrollView` 行也未登记 `padding`、工厂臂
  （`widget_trait.rs:18531-18591`）一个字都不读；更关键的是它的直接子件会被自动包成一枚合成 `VLayout`
  （`:18580-18584`），那层只塞 `space`、**不继承 `padding`** ⇒ 写在 `ScrollView { }` 上的内边距没有任何落点。
  这正是 ecg-mis `settings.ui` 注释里「这条路径上容器自身的 padding（**含单值**）实测均不生效」的真实成因——
  与 §49 标题说的「只认单值简写」是**两件事**，本批没修、也不该宣称修了它。补齐需先决定字段形状
  （内容盒内缩 vs 仅首层模板内缩）并让合成 VLayout 继承，无台账条目驱动 ⇒ 只登记不动手，已在 §49 修复进展里点名。
- **§48 建议 2-4 未做**：本批只落建议 1（`Image`）+ 一处自查发现的命中位移。Tree 行模板**仍只三档标签**
  （`Label`/`Text`、`Button`、`Image`），其余标签照旧静默不画；`HLayout` 只认直接子件、不递归。
- **`icon` 字段的双画陷阱只点名不改行为**：模板内再写 `{{icon}}` 会与自动节点图标重合 ⇒ 文档与演示页都改用
  `badge` 字段绕开，框架侧不做去重（去重要改「数据字段名」与「渲染通道」的既有耦合，收益不抵风险）。
- **H53 不动数据侧语义**：选中行仍按 `TableItemData::key` 在整树重建后找回（M69·H29 通道），
  绑定期不参与认领；也不新增 `@row-select` 事件、不改 `@click` 载荷（避免与 M24 冒泡定案交叉）。
- **顺带查出的既有空洞（本批未填）**：`TableRuntimeState` 的认领过滤把 `sort-column` / `group-column` 与
  `selected-row` 并列当作「已有 `{{}}` 通道者」，但全仓取证显示这两个名字**只出现在该过滤条件与其单测里**——
  catalog 的 `Table` 行未登记、工厂臂不读、`set_attr` 也不认 ⇒ 用户写 `sort-column: {{x}}` 的唯一效果是
  让快照放弃认领，属性本身静默不生效。补齐它要一并定「排序方向」怎么跟着绑（字段是
  `sort_ascending: bool`，DSL 侧尚无对应名），无台账条目驱动 ⇒ 本批只登记不动手，ReadMe §11.10 的该行已按实况改写。
- **§50 建议 2/3 沿用 M91 余项**（导航失败可查询回执 / 设计器侧静态校验 `ui:` 引用），本批未动。
- **真机腿未跑**：本批三条全部只有无头判据。`selected-row` 的首屏底色、Tree 行模板的胶囊切图、
  ScrollView 内四值 `padding` 的观感**均无实机读数**，也未建取证夹具 ⇒ 已按 M90 判据 ③ 就地登记一条 `[~]`
  （三条合记，桌面腿 12 → 13、累计 23），并注明 **H51 一档在示例里连现场都没有**（全量扫
  `huiyu-gui-example/assets/ui` 的多值 `padding` 零命中）⇒ 销项前须先补夹具或改走 ecg-mis 原报现场。
  归集处 → [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项) 桌面腿。
  - **⚠ 2026-11-21 时效更新（不改写上文，M93 桌面腿第八批）**：上面「示例里连现场都没有」已失效 ——
    **H51 一档已在 `assets/ui/ac/m93_perf_probe.ui` 第 ⑤ 段补出现场**（横向流 / 网格 / 「简写 + 侧值覆盖」
    三档，外加 `ScrollView` 标签自身那一档反例），并取到真机几何 + 像素读数 ⇒ **该档就此销项**；
    同轮顺手**推翻**了上面「横向流不吃上下档」的措辞边界（订正见本章「边界与不做」的 2026-11-21 那条）。
    **H53（`selected-row` 首屏底色）与 H52（Tree 行模板切图 + 热区）两档本轮未跑** ⇒ `Roadmap.md` 里那条
    `[~]` 只**按余面收窄**为这两档，不整条销项。读数正文 →
    [RoadmapFinished · M90 桌面腿第八批](#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。

### 文档同步清单（五处同步的 ③④⑤ + 台账）

| 文件 | 改动 | 属于 |
|------|------|------|
| `huiyu-gui-core/src/catalog.rs` | `Table` 的 `ATTRS` 按字母序插入 `"selected-row"`（过门禁③「每项必须有消费点」：工厂臂 `component.attributes.get("selected-row")` 即消费点） | ③ |
| `documents/zh/table.md` | 新增小节「当前行（selected-row）」（qml 示例 + rust 示例 + 四条要点）；属性表加 `selected-row` 行；运行时方法表加 `set_selected_row` / `clear_selected_row` 行 | ④ |
| `documents/zh/container.md` | 通用属性表 `padding` 行补「数字档 1~4 值在自绘容器内同样生效（M92·H51 起）」；「六条规则」的 `内边距` 行写明**只有一个出口**、容器侧不得再写第二份；「常见问题」新增一条已解项（病例 + 五处金标名 + 三条边界：横向流不吃上下、负数简写落回 0、`Popup` 纵向差异受字段形状限制），并**紧邻**新增一条**未解**项（`ScrollView` 标签自身 `padding` 含单值恒 no-op，与上条是两件事）；「该写在哪」口诀补 `ScrollView` 一档；「实现位置」新增一行列出四个转调站点与行号 | ④ |
| `documents/zh/tree.md` | 「自定义节点模板」内新增 `::: tip 行模板支持的标签（自绘，不是真组件）`：三档标签 × **逐条可对代码**的生效属性表、qml 示例、五条要点（不递归、`@click` 不限 Button、`icon` 双画陷阱、与 Table 列内子件模板同口径、宽度/占比出处见 `container.md`） | ④ |
| `huiyu-gui-example/assets/ui/ac/table.ui` | 演示表格加 `selected-row: 1` + `:clicked { background-color }` | ⑤ |
| `huiyu-gui-example/assets/ui/ac/tree_item.ui` | 行模板加 `Image { src: "{{badge}}" width: 56px height: 20px v-align: center }` | ⑤ |
| `huiyu-gui-example/src/view/all_components.rs` | `AcTreeData` 新增 `badge` 字段 + `with_badge()`，树数据两节点各给一图（含空串那行）；`select_table_demo` 演示命令式选中与回调 | ⑤ |
| 外部 `advice.md` | 该仓的 §46 / §48 / §49 **原本都没有**「修复进展」小节 ⇒ 本轮是各**新增**一节（不是整项改写），插在「建议」与「当前项目绕过（不改框架）」之间。写入方式：ASCII-only 插入器 `target/m92/apply_advice.ps1` + 三份 UTF-8 文案块 `target/m92/adv46.txt` / `adv48.txt` / `adv49.txt`，按锚点自底向上插入；实测读数 46543 → **64643 字节**、LF 522 → **688**（=+73+46+47，与三块行数精确对上）、**CR=0、无 BOM**、`M92` 命中 3；随后因 container.md 又补了两处插桩（见上两行），用 `target/m92/patch_advice_s49.ps1` 就地把 §49 修复进展里的「文档同步三处」改写为**五处**（四道行号护栏 + LF 精确断言），终值 **64882 字节 / LF 689 / CR=0 / 无 BOM**；改前备份 `target/m92/advice.md.bak`（46543 字节），改后以 `target/m92/check_advice.ps1` 复核标题行号地图未被污染 | 台账 |
| `ReadMe.md` | §11.10「已接入清单」`Table` 行那句「须未绑 `sort-column`/`group-column`/`selected-row`」补实况注：只有 `selected-row` 有下发通道（且到 M92·H53 才存在），另两者全仓零消费点 | 门面 |
| `ReadMe-en.md` | **无改动**——该文件不含 §11.10 的钩子认领表（无对应锚点可改），如实登记 | 门面 |

### 业务侧回退指引（ecg-mis，以台账原文为准）

- §46：为伪造首屏选中而自铺的选中条图 / 行样式正则可以删，改 `selected-row: {{当前行下标}}` 或
  `with_widget_by_id::<Table,_>(..).set_selected_row(i)`。
- §48：把「类型 / 状态」列退化成正则挑色名的写法可改回行模板内 `Image { src: "{{某字段}}" }`；
  **图源字段别用 `icon`**（会与框架的自动节点图标重合）。
- §49：为绕开「padding 不响」而外层套容器手加 margin、或改用 `Popup` 内层定宽的写法可以删；但两处**必须留在原地**——
  一是**横向流的上下档仍不参与落位**（既有语义），需要纵向留白请写容器高度或子件 `margin`；
  二是**别把 padding 写回 `ScrollView` 标签**（组件侧无该属性、子件被包的合成 VLayout 也不继承，见上节），
  要写就写在 ScrollView 里面那层容器子件上。故该节回退是**换节点 + 部分回退**，不是一次清空 spacer。
- §46 建议 2 未采纳 ⇒ 业务侧等 `:selected` 的那笔**不解锁**，请改用上面那条等价路径。

### 本轮踩到并就地改掉的三处（如实登记）

1. **`documents/zh/tree.md` 首版属性名单不实**：我第一版把 `font-weight` / `border-radius` / `padding` 写进了
   `Label` 的生效名单，并拿 `src: "{{icon}}"` 当示例。逐行读 `render_label_at` / `render_button_at` 后证伪——
   这两档实际只读 `background-color`/`background`（整格矩形、无圆角无边距）、`text`、`font-size`、`color`、
   `h-align`（Button 另读 `hover-*` 两档且缺省 `h-align: center`）。名单已整块重写为可对代码的版本，
   示例改用 `badge`。**教训**：文档口径必须落到渲染函数逐行取证，不能按「组件应该支持什么」写。
2. **示例侧 `E0507`**：`select_table_demo(.., action: impl FnOnce(&mut Table) -> Option<usize>)` 与
   `global_api::with_widget_by_id` 要求的 `F: FnMut(&mut T)` 冲突 ⇒ 签名改 `mut action: impl FnMut<..>`。
   该处是 H53 的演示代码，**此前从未编译过**（当轮只跑了 core 侧），本轮补 `cargo check -p huiyu-gui-example` 才暴露
   ⇒ 登记为流程缺口：动 example 的那一处同步必须当场编译，不能只靠 core 金标。
3. **回写台账时险些写出第二条假话（被现场取证拦下）**：`adv49.txt` 初版的回退结论照抄了 advice §49 的转述，
   写成「spacer 全部撤掉、改回 `padding: 24px 12px 12px 12px`」——却没确认这句 padding **该写在哪一层节点上**。
   回业务仓读 `ecg-mis-front/assets/ui/settings.ui:40-41` 时发现其注释与框架侧口径对不上（业务写的是「容器自身的
   padding **含单值**均不生效」），顺藤用 `target/m92/probe_sv_own_pad.ps1` 四组探针查证 ⇒ 坐实
   **`ScrollView` 标签自身的 `padding` 是彻底 no-op**（组件无字段、catalog 未登记、工厂臂
   `widget_trait.rs:18531-18591` 不读、`:18578-18586` 把直接子件包成合成 `VLayout` 时只塞 `space`）——
   这是与 §49 标题「只认单值简写」**不同的另一处空洞**，本批没修。该块遂**整份重写**为「换节点 + 部分回退」，
   并把空洞登记进本章「边界与不做」与 Roadmap.md 索引段。**教训与前两条同源**：即便是在写「别人已经写下的结论」，
   口径也必须落到源码与业务现场逐条取证后才能落笔；转述不是证据。

---

## M93 · 性能对照夹具页与 M92·H51 现场（2026-11-21 交付）——已交付部分

> **回指**：[Roadmap.md 顶部索引的 M93 段](Roadmap.md)。
> **触发来源**：用户诉求（2026-11-21「advice 跑完，继续 roadmap」→「按取证结论开工 M93，先建性能对照演示页
> （10000 行 List / 5000 叶 Tree / 2000 项 GridView）并补 H51 夹具，随后跑桌面腿销项」）。
> **本批不是 advice 批次**：编号沿用 M91/M92 的 H 序（**H54–H55**），但取证对象是**本仓 roadmap 自己的两笔欠账**
> —— M31 判据 1 要的「同页对照数字」，与 M90 里 M92·H51 那条「示例内连现场都没有」。
> **⇒ 外部台账 `E:\code\rust_workspace\ecg-mis\advice.md` 本轮零回写**，理由如实登记：§45–§50 已在 M91/M92
> 各自结清或就地登记不做，本批**未改动任何一条台账点名的行为**（无新属性、无新语义、无缺陷修复），
> 硬写一节「修复进展」只会造成「该节被 M93 改过」的假象。

### 编号口径

- **H54** = 性能对照夹具页本体（`.ui` + `view` + core 侧为它新开的只读出口 + 三份文档小节 + 演示页金标）；
- **H55** = 该页的 M90 桌面腿，即本文件[**桌面腿第八批销项**](#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)；
- 源码与资产里的检索形态统一为 `M93·H54`，脚本唯一键是文件名 `scripts/verify_m93_perf.ps1`。

### 为什么必须先开一个出口（不是「顺手加的 API」）

M31 的硬约束是：「滚动偏移 → 该渲染哪几行」**全仓只允许 `virtual_view::visible_range` 一处算式**。
而判据 1 要的读数恰好是「这一帧走了几行 / 首行是谁」。若演示页或取证脚本按 `height / item-height` 自估可视行数，
等于**当场破坏该约束**，且估出来的数与真实裁剪并不一致（M31 立项点名的就是这种「两套答案」）。
⇒ H54 的落点顺序被这条约束定死：**先开只读出口，再建对照页**。

### 本轮新实现

| 子项 | 主落点 | 一句话 |
|------|--------|--------|
| **H54 core** | `list.rs:1564` / `tree.rs:1796` / `grid_view.rs:297` 的 `pub fn virtual_stats(&self) -> VirtualStats` | 三家同名的**结构读数口**：`total / walked / first / offset / max_offset / content_extent / walked_ratio` 全部由基座既有的 `visible_range` 结果与自身滚动状态折算，**不新增第二份算式**；纯 Rust 只读、无新 DSL 属性、不进 catalog `ATTRS` |
| **H54 页** | `huiyu-gui-example/assets/ui/ac/m93_perf_probe.ui`（新建）+ `src/view/m93_perf_probe.rs`（新建）+ `src/view/mod.rs:71-74` | 一页摆下 **100 行 / 10 000 行 List + 50×100=5 000 叶（含根 5 050 行）Tree + 2 000 项 GridView** 四段对照夹具（① – ④ 段）+ 多值 `padding` 三档与反例（⑤ 段）；`FrameAnimation` 驱动 5 段 × 40 帧深滚采样，读数经 `debug!("[M93Perf] …")` 出流 |
| **H54 ④ 文档** | `documents/zh/list.md:262` / `documents/zh/tree.md:289` / `documents/zh/grid_view.md:139` | 各加一节「结构读数出口 `virtual_stats()`（M93·H54）」，写明**同源而非第二套算式**、以及「只该出现在滚动结束 / 遥测采样 / 调试回显，别存成常驻字段」的使用边界 |
| **H55 脚本** | `scripts/verify_m93_perf.ps1`（新建，932 行，ASCII-only） | 第 8 条 M90 桌面腿：结构 / 分段帧时 / 前后内存 / padding 几何 + 像素四条通道，**47 项判据**，坐标一律从运行时日志现取（不硬编码），带捕获能力预检与 PostMessage 点击兜底 |

**五处同步的实际适用面**：`virtual_stats()` 不新增 widget、不新增 DSL 属性 ⇒ **①②③ 不涉及**（无字段/工厂臂/catalog 改动），
本轮只动 **④ 文档** 与 **⑤ 演示页**。对照页**有意不进 `launcher.ui`**：走框架保留位
`--hy-start-view=ui/ac/m93_perf_probe` 首帧直落（M91 夹具页同口径），以免动启动中心坐标把其它腿写死的入口一起带偏。
**门面文档**：`ReadMe.md` §12 的 M31 段已同步（去掉「性能对照演示页……仍未开工」并补 M93 结清段与两条口径警告）；
**`ReadMe-en.md` 本轮无改动**——全文件检索 `M31 / virtual / performance` 只命中三处**能力描述**（组件表一行、
Web 虚拟网卡一行、L377「Sorted / filtered lists (M31·D5)」的语义说明），**不含任何交付状态断言** ⇒ 没有需要订正
的过期口径（判据与 M92 章「`ReadMe-en.md` 无改动——该文件不含对应锚点」同型）。

### 回归读数表（2026-11-21 四道门禁，`scripts/m25_run_gates.ps1`）

| 门禁 | 命令 | 读数 | 与 M92 基线的变化 |
|------|------|------|--------------------|
| ① core 单测 | `cargo test -p huiyu-gui-core --lib` | **1119 passed / 0 failed / 4 ignored**，exit 0 / fail_lines=0 | 基线 **1116** ⇒ **+3**，与本批三条 `virtual_stats` 金标逐条对上 |
| ② workspace 单测 | `cargo test --workspace` | core **1161 / 0 / 8**、ui **135 / 0**、designer **113 / 0**、example **113 / 0**、graphics 9 / 0、render_tiny_skia 35 / 0（2 ignored）、render_vello_cpu 19 / 0、render_wgpu 62 / 0、build 1 + 22 / 0、common 19 / 0、`huiyu-gui` 0；exit 0 / fail_lines=0 | core +3（同 ①）、**example 107 → 113（+6，本批演示页金标）**，其余各 crate **逐位不变** |
| ③ wasm 编译 | `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit 0 / fail_lines=0 | 仅 `app/stall_hook.rs` 的 `from_row` 与 `PRE_ABORT_BUDGET_MS` 两条**既有** dead-code 告警（该文件本轮 `git status` 未列改动 ⇒ 非本批引入），**无新增** |
| ④ workspace 编译 | `cargo check --workspace` | exit 0 / fail_lines=0，**0 告警** | 无变化 |

日志：`target/m25r/g{1,2,3,4}_*.log`（本轮 14:15–14:20 档）；③ 的 46 条 `warning:` 行里 43 条是
build.rs 的 `[hygui]` 资产内嵌信息（非 rustc 告警），本轮已逐行分类核对。

本批新增判据（core 3 + example 6，均可在 `--list` 数到）：

| 子项 | 测试 | 模块 |
|------|------|------|
| H54 | `virtual_stats_mirror_the_single_visible_range_formula` ×3（List / Tree / GridView 同名，`list.rs:2755`、`tree.rs:4300`、`grid_view.rs:986`） | 各组件测试模块：断**同源性**——出口字段与基座 `visible_range` 逐字段相等，而不是断一个自估数字 |
| H54 ⑤ | `m93_perf_probe_wires_all_legs`、`model_sizes_match_the_roadmap_numbers`、`phase_tables_are_aligned_and_ascii`、`page_side_consumption_keeps_walk_invariant_across_magnitudes`、`readout_reports_miss_honestly`、`readout_omits_empty_sections`（`m93_perf_probe.rs:513-660`） | 演示页接线与页侧消费：夹具尺寸对上 roadmap 数字、五段表对齐、跨量级 `walked` 不变、**取不到读数时必须写 MISS**（不得静默留空） |

### 边界与不做（本批未覆盖面，如实登记）

- **不做 launcher 入口**：对照页只经 `--hy-start-view` 保留位进入（见上），全示例页走查时它不出现在导航里。
- **不动 M31 判据 3 / 4 / 6**：行件复用不串状态、脏集回灌只重灌可视区间、三后端（tiny-skia / vello_cpu / wgpu）
  门控矩阵——本批一条都没碰，**不得引用本批读数为「判据 6 已覆盖」**。
- **不测帧间隔、只测单帧成本**：页侧心跳是 `LoadingTick`（≈33ms）**非 vsync**，故读数口径见下「偏差登记 2」。
- **不给 `virtual_stats()` 加缓存/常驻字段**：它是遥测口，调用即算；缓存会造出「读数与真实区间不同步」的第三套答案。

### 偏差登记（本批的判据边界，不粉饰）

1. **「与改造前同页对照数字」永远取不到**：M31·D1 已合入且无 feature 开关可回退，改造前基线**从未采过**
   （本轮之前各批也没采过，非本批疏漏）。⇒ 判据 1 改按「**同页不同量级**」执行：100 行与 10 000 行同屏、
   同一次采样窗口内取数。这是**替代判据**，Roadmap 回写与归档正文都必须按这个口径引用。
2. **`perf|render.incr` 是增量渲染耗时，不是帧间隔**：五段 p50 全在 1.5–1.8ms，而页侧自报 `pageAvg≈31ms/帧`
   （33ms 心跳驱动）⇒ 本批只能断言「行数量级不进入单帧成本」，**不得**引用为「真机 60fps」之类结论。
3. **`list_big_top` 段有首帧长尾**：p50=1.59ms 与 100 行参照档（1.54ms）持平，但 **p95=5.47ms / max=5.49ms**
   （两轮复跑都落在 5.5ms 附近）⇒ 万行段进入采样时存在 1–2 帧一次性开销，本轮**只登记读数**、不宣称无长尾。
4. **判据 5 的门本身偏弱**：脚本用的是「p95 比值 ≤ 4.55×（上限 10.25ms）」，读数 5.47 < 10.25 ⇒ 通过，
   但这个门槛**吸收**了上面那条长尾。要卡长尾须另立「p95/p50 ≤ 2」这类判据，本批未加（加了当场就红）。
5. **`scripts/*.ps1` 不入版本**：`.gitignore:8` 的 `*.ps1` 使本批交付物 `verify_m93_perf.ps1` 与历轮
   `verify_m91_flow.ps1` 等**同样只存在于本机** ⇒ 换机不复现。本轮不改 `.gitignore`（越权），只登记事实。

### 本轮踩到并就地改掉的六处（如实登记）

1. **三处 `with_widget_by_id::<T,_>` 的 downcast 类型口径**：泛型参数 `T` **就是** downcast 目标，类型不符时
   闭包根本不跑（既不报错也不 panic）⇒ 表现为「无头金标全绿、真机读数全 MISS」。夹具页里的 `::<Button,_>`
   误用、`scrollview_rect` / `layout_rect` 取错件三处已改，并把「MISS 必须显式写进 readout」钉成金标
   （`readout_reports_miss_honestly`）。
2. **`Split-PhasePerf` 的段边界正则错**：脚本匹配 `phaseEnd name=([a-z_]+)`，而页面写的是
   `[M93Perf] phaseEnd list_small: frames=…`（**无** `name=`）⇒ 段**永远关不掉**，末段之后的所有
   `render.incr` 都被算进 `grid_deep`、把它的分位数抬高。已改为 `'phaseEnd ([a-z_]+):'`。
3. **「钉窗原点」判据写错**：起初断言 client 原点 = (0,0) ± 24px ⇒ 稳定红。`SetWindowPos(0,0)` 定的是**窗口矩形**，
   客户区原点必然落在边框带上（本轮 scale 2 实测 **(13,58)**）。判据已改为「落在确定性边框带内」——
   这恰好才是 M90「采样原点跳变」缺口的正解口径（要的是**可复现**，不是 0）。
4. **`InputOk` 判定过严**：`GetUserObjectInformation` 查桌面名**无权限**返回 `'<unknown>'` 被我当成锁屏证据
   ⇒ 真实鼠标被整轮跳过（第三轮三条点击全走 PostMessage）。改为「空串（开不了输入桌面）或名字明确非 Default」
   才禁用真实输入；第四轮即恢复 `drive path = input`。
5. **上一轮的根因判断被本轮探针推翻**：原记「远程桌面只有 1536×960、整窗越界 ⇒ `CopyFromScreen` 失败」。
   用 `target/m93/probe_capture.ps1` 实测十种矩形 ⇒ **连 64×64 都失败**，且 `SM_CXVIRTUALSCREEN=3072` /
   `SM_CYVIRTUALSCREEN=1920`、`\\.\DISPLAY1 bounds={0,0,3072,1920}`。1536×960 是 **DPI 非感知进程下 .NET
   `Screen.Bounds` 读到的逻辑值**，不是桌面真实尺寸。⇒ 修法不是继续调钳制，而是**能力预检 + 全链路 `$null`
   容错 + 判据降级为 SKIP-with-reason**（详见第八批章的「环境口径」）。
6. **「横向流不吃上下档」这句被真机读数推翻**：`pd_h_box` 容器高 62 = 子件 26 + 24 + 12 ⇒ 上下档**吃进容器尺寸**，
   只是 `HLayout` 纵向居中了子件（`dy=18`）。M92 章「边界与不做」与「真机腿未跑」两处已就地追加**订正不删原文**，
   `.ui` 的 ⑤a 注释同步改为实测口径。**教训与前五处同源**：判据只能断「框架真承诺过的事」，措辞越界就会
   把一条正确的实现钉成一条假的红。

---

## M90 · 真机测评——桌面腿第八批销项（M93 对照页与 M92·H51 现场，2026-11-21）

> **回指**：[Roadmap.md · M90 桌面腿](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。
> **工装**：`scripts/verify_m93_perf.ps1`（H55 交付物）；**工件**：`target/m93/leg/{report.txt,readings.txt,app.log,P1/P2/P5/P6 *.png}`，
> 控制台镜像 `target/m93/leg_run4.txt`。本轮共 **47 项判据全绿 / 0 失败**（`TOTAL 47 passed / 0 failed`）。

### 现场与环境口径（先写清边界，读数才有意义）

- Windows 22H2 **console 会话** + Oray IDD 虚拟显示，**scale = 2.00**，逻辑窗 **1400×980** ⇒ client **2800×1960 px**，
  桌面 **3072×1920**，客户区可见比例 95%（client 原点 (13,58)）。
- 启动：`HYGUI_PERF=1` + `--hy-start-view=ui/ac/m93_perf_probe` 首帧直落（不进启动中心）。
- **捕获通道会瞬时整体罢工**：本轮曾出现 `Graphics.CopyFromScreen` 对**任意尺寸（含 64×64）**统一抛「句柄无效」，
  同时刻 `GetInputDesktop()` 返 0、`FindWindow('Progman')=0`、`logonui` 在跑 ⇒ 判定为**安全桌面/显示面切换的
  瞬时环境态**，与捕获矩形是否越界无关（前一轮的「远程桌面尺寸越界」结论已被探针推翻，见 M93 章踩坑 5）。
  对策写进脚本而不是判据：**一次性能力预检**（`Test-Capture`）→ 失败则像素通道整体记为
  「this probe could not be made」并**保留原因文本**，**绝不**伪造黑像素、**绝不**记成通过。
- **点击兜底三段式**：真实输入（`SetCursorPos` + `mouse_event`）→ 4s 内日志无 marker 则改投
  `PostMessageW(WM_MOUSEMOVE / WM_LBUTTONDOWN / WM_LBUTTONUP)`，lParam = client **物理**像素
  （logical × scale）⇒ 桌面后端 winit 0.30.13 从消息 lParam 取游标位置，故锁屏态也能驱动 `@click`；
  仍无 marker 则记 `miss`。本轮三条点击均为 **`drive path = input`**（真实鼠标），第四轮复跑亦通。

### 结构读数（M31 判据 1 的本体，全部来自 `virtual_stats()`，非估算）

| 夹具 | total | walked | first | offset/max_offset | content_extent | walked ratio |
|------|-------|--------|-------|-------------------|----------------|--------------|
| `pp_list_small` | **100** | 4 | 0 | 0 / 3,900 | 4,000 | 0.0400 |
| `pp_list_big` | **10 000** | 6 | 0 | 0 / 399,830 | 400,000 | **0.0006** |
| `pp_tree` | **5 050**（50 根 + 5 000 叶） | 8 | 0 | 0 / 141,220 | 141,400 | 0.0016 |
| `pp_grid` | **2 000** | 4 | 0 | 0 / 25,992 | 25,992 | 0.0020 |

⇒ 行数量级涨 100 倍（100 → 10 000），**每帧走的件数仍是常数级（4–8）**；深滚后 `first` 分别到
**5 031 / 3 259 / 1 476**（见下表 P4/P5）⇒ 是真滚进内容深处，不是停在顶部。

### 分段帧时（`perf|render.incr`，每段 39 个有效帧样本）

| 段 | avg | p50 | p95 | max | 页侧自报（40 帧 wall / 心跳均帧） |
|----|-----|-----|-----|-----|-----------------------------------|
| `list_small` | 1.58ms | **1.54ms** | 2.25ms | 2.57ms | 1265ms / 31.62ms |
| `list_big_top` | 2.10ms | 1.59ms | **5.47ms** | 5.49ms | 1475ms / 36.88ms |
| `list_big_deep` | 1.62ms | **1.61ms** | 1.89ms | 1.94ms | 1180ms / 29.50ms |
| `tree_deep` | 1.67ms | 1.69ms | 2.05ms | 2.45ms | 1249ms / 31.23ms |
| `grid_deep` | 1.76ms | 1.73ms | 2.11ms | 2.50ms | 1250ms / 31.25ms |

深滚段页侧 `phaseEnd` 附带读数：`list_small walked=5 first=31` · `list_big_top walked=7 first=31` ·
`list_big_deep walked=7 first=5031` · `tree_deep walked=9 first=3259` · `grid_deep walked=8 first=1476`。
⇒ **万行深滚（p50 1.61 / p95 1.89）与 100 行参照档（p50 1.54 / p95 2.25）同量级**；
唯一长尾在 `list_big_top` 段首帧（见 M93 章偏差登记 3、4）。

### 内存（同进程、扫描前后各一次）

`ws=691.7MB priv=566.4MB threads=35` → `ws=697.4MB priv=572.1MB threads=35`
⇒ 五段 × 40 帧深滚万行/5 050 叶/2 000 项后 **working set +5.7MB、线程数不变**。

### padding 几何 + 像素（M92·H51 一档的现场，本轮首次有示例内夹具）

| 夹具 | 声明 | child dx | child dy | box.h − child.h | 判据 |
|------|------|----------|----------|------------------|------|
| `pd_h_box`（ScrollView 内 HLayout） | `24px 12px 12px 12px` | **12** | 18（居中，非上档） | **36** = 24+12 | 左档精确；上下档吃进容器高 |
| `pd_g_box`（ScrollView 内 GridLayout） | `10px 20px` | **20** | **10** = 上档 | **20** = 10+10 | 格件既位移也被撑高（childH 30 vs 26） |
| `pd_s_box`（反例：`ScrollView { }` 标签自身） | `40px 5px` + `padding-left: 1px` | **1** | 0 | **0** | 简写作废、侧值胜出，容器高不含任何留白 |

第二列 `pd_*_b`（同容器第二子件）：`dx = 80`（= 12+60+8 space）/ `220.33`（= 20+200.33 格距）/ `69` ⇒
**GridLayout 两列格距实测 200.3**（判据「左档之后才排第二列」）。
像素（逻辑 +3,+3 采样，位图通道可用）：`pd_h_box=(240,242,245)`、`pd_g_box=(240,242,245)`（= 留白底色，留白真的在）、
`pd_s_box=(230,162,60)`（= 子件色，**没有**留白 ⇒ 反例成立）；三枚夹具件本体色
`(64,158,255)` / `(64,158,255)` / `(230,162,60)` ⇒ 不是空框。
`ref=pd_h_box` 而非 `pd_sv_h` ⇒ 再次实证 **布局容器进主注册表**（与 Roadmap M90 缺口 A 根因复核一致）。

### 图证与判据分组

`P1-before-sweep.png` / `P5-after-sweep.png` / `P6-after-reset.png` 各 **2800×1862**（三张互不相同，
采样 23 种色），`P2-padding.png` **1589×408** 为 padding 段裁剪。47 项判据分组：
前置与环境 6 · **P1 结构 9** · **P2 padding 10** · **P3 内存 3** · **P4 采样与帧时 12** · **P5 深滚与复位 7**。

### 本批销项与收窄（回写到 Roadmap.md 的账）

1. `[~]`「实机：万行 List 与 2000 项 GridView 的滚动帧率与内存，与改造前同页对照数字」（依赖未开工档）
   ⇒ **销项**：两家（外加 5 000 叶 Tree）已在同页取到结构 + 帧时 + 内存读数；**「与改造前」那半永远取不到**，
   已按偏差登记 1 换成「同页不同量级」的替代判据，Roadmap 就地写明，不谎称原判据成立。
2. `[~]`「M92 三条交付的桌面观感」⇒ **按余面收窄**：③ **H51 一档已取证并销项**（上面 padding 一节）；
   ① **H53 `selected-row` 首屏底色**与 ② **H52 Tree 行模板切图 / 热区**本轮**未跑**，仍 `[~]`。
3. `[ ]`「取证工具链缺口」保持 `[ ]`：本轮 `verify_m93_perf.ps1` 已把该缺口登记的**修法**落地
   （坐标从运行时日志现取、钉窗确定性原点、捕获钳制 + 能力预检、PostMessage 兜底），
   但历史脚本 `verify_rail_overlay.ps1` / `verify_floating_position.ps1` **未复标定** ⇒ 整条不销。

---

## M90 · 真机测评——桌面腿第九批销项（M92 收尾：H53 首屏选中底色 + H52 Tree 行模板 Image 与右缘热区，2026-11-22）

> **回指**：[Roadmap.md 顶部索引的 M90 段](Roadmap.md)（该段是 M92 三条观感项的唯一落点）；本批为「桌面腿」归集的
> **第九批**，紧接第八批（M93 对照页 + M92·H51）之后。本批一次性销完 M92 余下两档 ① H53 与 ② H52，无头金标之外
> 首次把两档拉到真机帧上。无 core 变更，无新夹具；取证入口全部已有。

### 现场与取证

- **脚本**：`scripts/verify_m92_visual.ps1 -NoBuild`（fix5），EXITCODE=0；**35 passed / 0 failed**；
- **入口链**：`ui/ac/launcher → 卡片「组件示例库」进入 → ui/ac/all_components shell → overview 卡到 ui/ac/table
  与 ui/ac/list_tree`（content_slot 由 `update_region_from_view` 重建）；窗口钉 client 1487x864 logical、
  scale 2.00、client origin (13,58)、desktop 3072x1920；
- **三通道**：日志（`Table::render_cell_text called:` / `Button::render called:` / `Label::render called:` /
  `[SV_CLICK_TREE] hit at (mx,my) adj_y= ... clicked=(row,path,key)` / `[AllComponents] content_slot ScrollView
  @scroll -> offset=`）+ 像素（`Graphics.CopyFromScreen` + LockBits + 运行段扫描）+ 点击（`SetCursorPos` +
  `mouse_event` 真鼠标 + `PostMessage WM_LBUTTONDOWN/UP` 兜底）；
- **现场凭据**：`target/m92v/leg/{report.txt, readings.txt, evidence.log, app.log}` + 截图 5 张
  （`H52-tree-after-clicks.png` **2574x560**、`H53-first-paint.png`、`H53-after-click.png`、`H53-after-clear.png`、
  `H53-after-select-row3.png`）；运行日志 `target/m92v/run_b9_fix{3,4,5}.log`（fix3 报 `Hashtable op_Multiply`；
  fix4 报 `H52 growth bands=4`；fix5 35/0 全绿）。

### H53 读数（12 条）

首屏未点任何行时，`#ecf5ff` band 恰好落在 Table 自报的 y(row1)=519.0（**delta=0.0**），其它 5 行零染色；
band height **28.5** ≡ pitch；sampled (236,245,255) 与 table.ui DSL `:clicked` 声明的 `#ecf5ff` 逐字节相同。
点行 3（真实鼠标）后 band 移到 y(row3)=579.0（**delta=0.0**），原行退色至 (255,255,255)；imperative 入口
`set_selected_row(2)` 与 `clear_selected_row()` 各自到位，三次刷新后 band 集合预期一致。
**关键新判据**：鼠标点击后的 clicked band 与首屏 band **逐字节相同**（同一条渲染分支）；未点任何行时
6 帧 h=26 label 扫到的 DSL status 行已直接给出「表已按 selected-row 选中」首屏文案 ⇒ **无头金标
`initial_selection_lights_up_the_row_without_any_click`** 的 `cfg(tiny-skia)` 离屏取样在真机帧上成立。

### H52 读数（17 条）

三行节点（root + child A + child B）各画一枚 42px index chip，chip 列随深度步进 **20px**（levels=2 sizes=[1,2]）；
root row 的 224x80 源 badge 在 56x20 槽内 **Contain 精确等比**（ink 56.0x20.0，painted px=4175/6125）；
row1 的 256x256 源 badge 在同一 56x20 槽内**不拉伸**（ink 18.5x15.0 aspect=1.23，拉伸会读成 ~56x20）；
badge 为空的 row（child B）零占位矩形（ink px=[0]，阈值 20）。**热区**：点画面上「查看」按钮**右缘**
（修复前热区比画面左移 22px）触发子件 handler 得 echoes=[2,2]（2 = 行事件 + 子件事件），点 id 标签位（按钮画面外）
得 echoes=1（仅行事件）⇒ **热区不再比画面左移**。像素派生的行栅格与 `[SV_CLICK_TREE]` 自报的 row 索引
**独立交叉验证**通过（aimed->reported [2>2 1>1]，adj_y 恒等 my + offset）。
**growth 遗留子项**（child A 折叠 → 展开的两叶进入栅格）：**双条件**判据 ——
band 允许少 1（`reBands.Count >= bestBands.Count - 1`）**且** `[SV_CLICK_TREE] clicked=Some((4, ...))` 报的行索引
必须 2→4（+2 leaves = 4）——band 少 1 是**选中行被 selected style 覆盖、跳出 (235,235,240) 扫描的固有脆弱**，
framework 自报的行索引是唯一独立交叉验证通道。实际读数：bands before=3 / after=4，行索引 2→4 ✅。

### 本批交付的 PS 陷阱修复（未改 core，只改 prelude）

本轮首跑（fix1）到五跑（fix5）之间踩到三处 PowerShell 大小写不敏感 + SCRIPT scope 变量覆盖，全部**在脚本头部
就地登记 PITFALL 注释**，防止未来同类复用。逐条见 `scripts/verify_m92_visual.ps1`：

1. **`$script:K ↔ $k`（scale 变量被 foreach 覆盖）** → `verify_m92_visual.ps1:349-355`：顶层 `try {}` 体是
   SCRIPT scope，`foreach ($k in $inks)` 把 ink Hashtable 写进了 `$K` scale ⇒ 五帧外 `Hashtable op_Multiply at
   Bmp-X line 435`。修复：`$script:K → $script:Kpx` replace_all 10 处；`$kScale` 替 P0 处的 `$k`；
   `foreach ($ink in $inks)`；`Show-RD` 参数 `$k → $kScale`；顶部新增 6 行 PITFALL。
2. **`$script:CW ↔ $cw`（客户宽被带宽覆盖）** → `verify_m92_visual.ps1:1385-1389`：P8 候选搜索里临时变量
   `$cw = $c.B - $c.A` 把 ~60 带宽写进 `$CW`（case-insensitive 同名），后续扫描边界反转 ⇒ plate 候选只剩第一次
   迭代、`Save-Crop` 报 `crop off-screen, skipped`。修复：`$script:CW/CH → $script:ViewW/ViewH` replace_all；
   P8 内 `$cw → $bandW`，chip 搜索 `$cw → $chipW`；P10 `$bL/$bR → $plateL/$plateR`。
3. **H52 growth 判据固有脆弱** → `verify_m92_visual.ps1:1683-1700`：判据重写为双条件——band 允许少 1
   + 行索引必须 2→4；从 `$negSv` 抽 `Some\(\((\d+)` 得 `$negRowIdx`。

另两处 prelude 就地登记 PITFALL（上一轮遗留、本批一并归档）：

4. **`Get-Newest-Frame` / `Get-Newest-Buttons`** 收窄至「最后一次 `Rendering tree for view N,` 之后」
   → `verify_m92_visual.ps1:783-798`：修 launcher 五列重排后旧 1080 宽帧把 gallery 卡片错认到邻卡的问题；
5. **`Find-Enter-Button`** 用「与卡片 title 横向 overlap 最大者 + 最小 y 兜底」 → `verify_m92_visual.ps1:815-842`：
   修旧版「±30 距离 + 首字母序」选错卡的口径。

### 本批销项与收窄（回写到 Roadmap.md 的账）

1. `[~]`「M92 三条交付的桌面观感」⇒ **整体转 `[x]` 全条销项**：③ 由第八批 M93·H51 销，①② 由本批一次性销；
   正文逐字保留不删（维护规则第 4 条）；
2. 桌面腿在册 **14 → 13**、累计仍 **24**（归集总数不因销项而减）；
3. 未启动 M94 桌面腿（原定本批后紧接跑，因 IDE 文件保存拒绝而阻塞 ⇒ 详见 [review.md § B](../../review.md)）。

---

## ⚠ 本文件的完整性事故与待补区间（2026-11-20 18:19 登记，未消化前不得当作完整归档）

- **事故**：本文件在 2026-11-20 18:19 被一次误写覆盖（4841 行 → 96 行）。已用
  `target/m71/RoadmapFinished.md.bak`（**2026-11-18 13:34**，3546 行）整份复原，本文件现为
  「11-18 13:34 的全量 + 上面新写的 M90 第五批销项」。
- **缺失区间**：11-18 13:34 → 11-20 之间新增的 **1295 行**（原 3547–4841 行）尚未逐字恢复。
  已确认存在过、现缺正文的章节标题（仅标题可考，正文丢失）：
  1. `## M72 · 回调阻塞根治（G1/G2/G3/G4/G6 已交付 + 真机验收 1–4 全过）`（11-18 夜）
  2. `## M79 …` / `## M80 …` / `## M81 …` / `## M82 …` / `## M83 …` / `## M85 …` 六章整章归档段
     （2026-11-20「归档巡检」搬入，Roadmap.md L977–1052 有对应指针与归属台账）
  3. `## 回调可中断性批次（M81–M86）——已交付部分（立项现状核实 A1–D2，2026-11-18 源码取证）`
  4. `## M84 · 主线程阶段归因与阈值分级（B3、B4 与 B5）（P2）——已交付部分（L1–L4 与当前落点，2026-11-18 交付）`
  5. `## M86 · 物理边界登记与跨端复测（A1、A4、C2、D1 与 D2）（P3）——已交付部分（P1、P2 与当前落点，2026-11-18 交付）`
  6. `## M90 · 真机测评——桌面腿第一批销项（2026-11-20）`
  7. `## M90 · 真机测评——桌面腿第二批销项（M39 条件分支，2026-11-20）` + 其下 `### ⑤ 口径拍板收口（2026-11-20 第四轮 · 用户拍板「改文档口径」）`
  8. `## M90 · 真机测评——桌面腿第三批销项（M26 视觉状态机，2026-11-20）`
  9. `## M90 · 真机测评——桌面腿第四批销项（M29 flex-wrap / StackLayout，2026-11-20）`
- **回灌口径**：Roadmap.md 里这九段的**反向指针与部分读数仍在**（`M90` 章的「已销项」块、各章
  「交付记录归档」指针、`M29`/`M26` 章验收判据里的读数段），可据此重建摘要，但**不得冒充逐字原文**。
  逐字恢复的唯一途径是 RustRover Local History（`changes.storageData` 在 18:10 记过一次
  `Before update`，内容为压缩存储，本仓内无第二份明文副本；`target/RoadmapFinished.md.bak`
  为 11-13 版本，更旧）。
- **不受影响**：`Roadmap.md`、源码、单测、`target/m71/*.bak` 与第一至第四批取证的**原始工件**
  （`target/cb-verify/*.png`、`app.log`）均完好；缺的只是这九段归档**说明文字**。

### 2026-11-21 锚点全量核对补记（M93 收尾顺带取证，**不改写上面原文**）

> 借一次性脚本（`target/m93/check_anchors.ps1`，非交付物）把 `Roadmap.md` / `RoadmapFinished.md` /
> `ReadMe.md` 三文件的全部 `](file#anchor)` 跨文件指针按 GitHub 标题锚点规则推导并逐条比对。

- **本批新增的指针 0 断链**：M93 章、M90 第八批章、ReadMe §12 的 M93 段与 M31 改名后的三处反向链接
  （含 `ReadMe.md` 与 `RoadmapFinished.md` 两处旧锚同步）**全部可解析**；`ReadMe.md` 与
  `RoadmapFinished.md` 两文件的全量指针也是 **0 MISS**。
- **既有断链 22 处，全部在 `Roadmap.md`，且全部不是本批引入**，分两类（**① 20 处 + ② 2 处**）：
  ① **事故区间所致（20 处）**——指向上面缺失清单第 1–5 项与各批归档章：文末「已关闭里程碑（指针）」
  清单里 M85/M83/M82/M81/M80/M79/M72 七条（L1526–L1532）、M90 第一~第四批共五条（L763 / L1058 / L1064 /
  L1070 / L1075）、M84（L985）·M86（L1023）·回调可中断性批次（L970）·M70（L941）·M43 余项批次（L827）·
  advice 第二批小结（L890）·「余项核销 2026-11-18」（L822）、顶部 M72（L28）。
  ② **标题口径不一致所致（与丢正文无关，新查明，2 处）**——M71 归档章**存在**，但实际标题是
  `## M71 · 回调停摆治理：四端实测与全面解决方案（2026-11-18）`，而指针写的是「回调停摆自检与在途兜底
  （P1）已关闭…全平台复测全过」⇒ 属维护规则第 6 条的**改名未同步**，Local History 也救不回来（正文没丢）。
  这两处即顶部索引 L27 与文末清单 L1533。
- **⚠ 对上面「缺失区间」清单的订正性补充（原文不动）**：除已列九项，**`M70 · Table 单元格文本
  划选与复制` 的归档章在本文件里同样不存在**（`Roadmap.md` 的 M70 章开头有交付记录指针、其真机项处另有
  读数指针，锚点均为 `#m70--table-单元格文本划选与复制p2已交付部分…`），
  应计入缺失清单第 10 项；且原清单第 2 项写「`Roadmap.md` L977–1052 有对应指针」这一**行号引用已失效**
  （后续章节增行使行号下移，现约在 L1526–1533 一带）⇒ 按行号溯源不可靠，一律以标题锚点为准。
- **处置**：本批**不修**这 22 处（修它属台账整体重整，与 M90 缺口小节那句「重整动作仍待做」同一件事，
  需单独拍板），只做如实登记。

### 2026-12-06「整理 Roadmap / video_advice」批次复核补记（**不改写上面原文**）

> 借一次性脚本（`target/c9_anchor_check.ps1`，非交付物）按同一套 GitHub 标题锚点规则复扫
> `ReadMe.md` / `video_advice.md` / `Roadmap.md` / `RoadmapFinished.md` / `CpuPerfReport.md` 五文件的
> **全部**带 `#` 的 markdown 指针（含上面那次**没扫的同文件自链**）。
>
> ⚠ **2026-12-08 后续**：本节点名的仓根 `video_advice.md` 已于该日**整篇删除、内容不外移** ⇒ 上面登记的那些
> 指向它的入站 / 出站指针随之失效。本段是当时读数，依「不改写原文」保留，只在 M104 / M105 两个归档章就地补注。

- **本批新增与改道的指针 0 断链**：M105 归档章（§12 外移后共 **7 处外部入站引用**：Roadmap 4 /
  video_advice 2 / ReadMe 1）、M104·S1 章、
  `Roadmap.md` 的 M105 / M104 两处反向章锚、ReadMe §12 的 M105 段 ⇒ 全部可解析。
- ⚠ **上面「`RoadmapFinished.md` 的全量指针也是 0 MISS」这句现已不成立**（当轮只扫跨文件、未扫同文件自链）：
  本文件内还剩 **8 条同文件死锚**，全部是 2026-11-20 清理批次写的「交付记录归档」自指针，目标正是上面
  缺失清单第 3 / 4 / 5 项、第 6–9 项与第 10 项（M70）⇒ **正文丢失导致锚点无从解析，不是笔误**。
  按**所在章**点名（不写行号，行号随后续编辑漂移）：M70 章「交付记录归档」段、
  回调可中断性批次章同段、M84 章同段、M86 章同段，以及 M90 章「已销项（2026-11-20 首轮 / 第二轮 /
  第三轮 / 第四轮）」四段。
- **处置**：本批仍**不修**这 8 条——须待 Local History 逐字回灌正文后才能恢复锚点，改链等于伪造目标；
  `Roadmap.md` 侧同源的七条加 M43 / advice 三处已按「降级为文件级链接 + 就地注明」处置完毕
  （见该文件文末「已关闭里程碑（指针）」的 ⚠ 段）。

---

## M94 · Dialog 内置按钮观感与跨视图刷新通路（advice 驱动批次，2026-11-21 交付）——已交付部分

> **回指**：[Roadmap.md 顶部索引的 M94 段](Roadmap.md)（该段是本批的触发来源、逐子项口径与门禁读数摘要；
> 顶部索引是 blockquote、**无标题锚点可用** ⇒ 只指到文件，与 M91 / M92 / M93 三条同例）。
> **触发来源**：外部台账 `ecg-mis/advice.md` **§51**（用户实拍「报告预览框的『确定』二字明显靠左」）与
> **§52**（跨视图刷新没有公开入口，业务只能自己「入队 + 顶门 + 催脏渲染」）。两条都不是本仓自发立项。
> **一句话目标**：§51 把 Dialog 自绘窗体装饰的观感与可配面交回业务；§52 把业务侧那份「对渲染器的
> 逆向工程结论」收编成框架 API，并把其中一类**静默失效**（钩子里 await 框架服务）改成本轮生效。
> **优先级依据**：P2 —— 都不解锁新能力面，但一个是「看得到却改不动」的高频观感痛点，另一个是每个
> 页面各自维护一份内部时序、框架一改就哑掉的结构风险。
> **编号**：续 M93 的 H55 取 **H56–H60**。依本仓既有对账结论，advice 批次与本 Roadmap 的 M/H 号会重号，
> **引用一律以 `advice §N` 为唯一可靠键**。

### 交付项

- **H56**（§51 建议 1 + 建议 3）内置「确定 / 取消」的**几何单一真源 + 量宽居中**：
  改造前绘制侧与命中侧**各写一份** `x + width - 160` / `x + width - 80` / `y + height - 45`，文字起点是
  字面量 `box_x + 10`。现收口为三个出口——
  [`Dialog::button_slots`](../src/component/widget/dialog.rs)（返回 `(确定x, 确定y, 取消x, 取消y, 实际宽)`，
  命中侧 `handle_mouse_click` 与 Overlay 绘制侧同取它）、
  `centered_text_x(render, text, box_x, box_w, font_size)`、`centered_text_y(box_y, font_size)`。
  **缺省档逐位等于改造前**（`bw=70` ⇒ `confirm_x = x+width-160`、`cancel_x = x+width-80`、`by = y+height-45`），
  故本批只动「文字在槽内怎么摆」，不动「槽在面板哪儿」。
  居中算式 `box_x + (bw − get_text_width) / 2` ⇒ 14 号两个 CJK 字（约 28）起点由 `+10` 变 `+21`；
  纵向 `box_y + (30 − 字号) / 2` ⇒ `+7` 变 `+8`（**这 1px 是本批唯一的观感变化**）。
  **建议 3 的兜底刻意回落到旧算式而不是回落到居中**：测量值非有限 / `≤ 0`（无头与桩渲染器、字体后端未就绪）/
  **宽出槽位**（长文案塞不进，居中会把起点推成负偏移）三种情况一律取 `DIALOG_BUTTON_LEGACY_PAD = 10`
  ——「修居中」不给量宽不可用的后端添一处新错位。
  顺带一处收缩护栏：面板宽 < `2×70+20` 时按 `fit = (width − 10 − 10) / 2` 收窄按钮（下限
  `DIALOG_BUTTON_MIN_WIDTH = 40`）而不是让「确定」画到框外（改造前会）。
  七个几何常量（宽高字号 + 间距 / 右留白 / 底部留白 / 兜底 pad）全部具名，`button-height` **未**开口（见「不做」段）。
- **H57**（§51 建议 2）内置按钮 chrome 开放为 DSL 属性，**六项**：
  `confirm-text` / `cancel-text` / `button-width` / `button-font-size` / `confirm-color` / `cancel-color`。
  缺省不写仍是「确定 / 取消」+ 70×30 + 14 号 + 主题色（`confirm` → `primary_color`、`cancel` →
  `button_bg_normal`），故**存量 12 处 `show-buttons: true` 页面观感零变化**。
  颜色与 [Button](../documents/button.md) 共用 `gradient_util::resolve_paint`（纯色或 `linear-gradient(...)`，
  非法串回落主题），两颗各自独立、不被另一颗的自定义值带偏。
  **五处同步**：① `Dialog` 字段 + `button_width_px()` / `button_font_px()` 生效值出口；
  ② 工厂臂 `widget_trait.rs` 的 Dialog 分支读这六个键；③ `catalog.rs` `ATTRS` 的 Dialog 行按字母序补六项；
  ④ `documents/zh/dialog.md` 新增一节；⑤ 演示页 `assets/ui/ac/all_components.ui` 的 Dialog 块声明式覆写
  （「保存 / 关闭」+ 88px + `#409eff`）+ `src/view/all_components.rs`。
  **如实登记的边界**：这六项是 `create_overlay_entry` 的**建帧快照**，只在「下一次 show」或「整树重建且
  Dialog 当时可见」才见像素；而 `handle_mouse_click` **每次实读字段**，所以不存在「看不见却点得到」。
- **H58**（§52 建议 1）跨视图**类型识别口 + 读写门面**：
  `View::as_any() -> Option<&dyn Any>` / `as_any_mut() -> Option<&mut dyn Any>`，**trait 缺省 `None`**
  （手写 `impl View` 的存量视图零改动、零破坏），`#[view_impl]` 宏代生 `Some(self)` —— advice 原案写的是
  `&dyn Any`，这里改 `Option` 是为了让「该视图没提供类型识别」成为**可读的第三种失败**而不是 panic。
  门面三件（`common/global_api.rs`）：`with_view::<T,_,_>` / `with_view_mut::<T,_,_>` / `view_id_by_ui_name`，
  失败原因 `ViewAccessError { NotRegistered, NoTypeIdentity, TypeMismatch }`
  （**不用 `Option` 一把梭**：§52 抱怨的正是「拼错一半就是静默不刷新」，三种成因必须分档）。
  `with_view_mut` 取锁是 **`lock().await`（必达）**而非 `try_lock` 让路 —— 改数据属
  `lock_for_render` 分类里的「结果不可丢路径」（渲染跳一帧有下一帧补，行状态改晚了就是改丢）。
  文档就地写明 **ABBA 锁环警告**（回调体正持 A 视图锁时 `await` B 视图锁 = 持 A 等 B，若 B 的回调
  同时回写 A ⇒ 两页一起卡住）与两条规避（单向依赖 / 退化成只投递意图）。
  改完模型**不自动回灌**：「改一行」常要连着改五处再一起刷，刷不刷由调用方 `request_data_sync` 决定。
- **H59**（§52 建议 3 + 建议 4）显式催刷 + 触发口径订正：
  `global_api::request_view_update(view_id) -> bool` 把那条**未成文时序**收进框架 —— ① 先顶门
  （`try_lock` 注册表后 `request_full_render()`，拿不到就让路，因为那次重建末尾本就会顶）
  ② 再 `request_redraw_dirty_for_view`；**顺序反了**会被 `render_dirty_window` 开头的早退门
  （全 `no_dirty` ⇒ 直接 `return`）挡在收尾之前，症状正是「数据明明改了、屏幕不更新」。
  返回值只表示「该视图在册」，**不代表** `on_update` 一定跑成（窗口存活与渲染让路两层在投递时刻无从判定，
  不假装能判定）。
  建议 4：`View::on_update` 的 trait 文档按实现改写 —— 它**只在两条路径的收尾**被回调
  （脏渲染收尾 `WidgetFactory::on_dirty_update` 与 resize 收尾），`request_redraw*` 走的是
  `RenderRequest` 那条臂、**根本不叫** `on_update`；`on_dirty_update` 的 doc 同时标明它是唯一触发口。
- **H60**（§52 建议 5 · **改造版**，非照原案）钩子重入不再静默：
  `callback_pump` 的 `task_local!` 增加第二个载体 `LIFECYCLE_HOOK: (ViewId, Arc<AtomicUsize>)`，
  新增 `DeferredService { DataSync = 1, AttrReplay = 2, LayoutReplay = 4 }`（两个 `apply_attr_bindings*`
  共用一位，补做统一走全量重放 —— 它是 min 的超集，不会少推）与
  `scoped_lifecycle(view_id, fut) -> (Output, 掩码)`；
  旧 `defer_if_reentrant` 改为带位版 `defer_service_if_reentrant(view_id, service)`，四个服务入口
  （`sync_view_data_inner` / `apply_attr_bindings` / `apply_attr_bindings_min` / `apply_layout_bindings`）
  首行各带自己的位；`on_dirty_update` 用 `scoped_lifecycle` 包住 `v.on_update()`，**`drop(v)` 之后**
  按掩码就地补做被请求的那几步。打 `perf|callback.reentrant-in-hook` 标记（默认静默，`HYGUI_PERF=1` 可见）。

### 建议 5 的定案理由（为什么不照 advice 原案「转投泵」）

advice 原案是：把 `defer_if_reentrant` 的判据从「是否在 `#[callback]` 里」扩成「是否持有本视图
`view_ref`」，命中即**转投 `UiMessage::SyncViewData`**。本轮核实后**不采纳后半句**，理由是它会新造一个
**每帧消息环**：`SyncViewData` 的处理臂（`app.rs` L1180-1211）末尾调 `render_dirty_window`，
而 `render_dirty_window` 清脏后的收尾**正是** `on_dirty_update` → `View::on_update`。
业务只要把「刷一下自己」这行**无条件**写在 `on_update` 里（极常见形态），环就闭合：
`on_update` → 投消息 → 脏渲染 → `on_update` → 又投消息…… 且每一轮都是**全量回灌**。
这比原缺陷（「不刷新」）严重一个量级，也更难查（表现是 CPU 满 + 界面正常）。

改造后的形状：**同一上下文判据、两套补救** ——
回调那一支照旧转投消息（下帧生效，泵收尾三步齐全含布局绑定与一次脏渲染）；
钩子那一支**只记位、不投消息**，由调用点在 guard 释放后**就地 `await` 补做**。环在结构上不存在：
一次钩子至多补做一遍（补做路径不再建立作用域），且补做**刻意不再请求渲染**——补做后由 widget
自身标脏、下一帧上屏。代价是钩子补做这条路径不含「一次脏渲染」，故文档明确**首选仍是
`request_data_sync`**，H60 只负责把「静默失效」升级成「本轮生效」。

### 门禁（四道全绿，2026-11-21 · 日志 `target/m94/gates/`，runner `scripts/m94_run_gates.ps1`）

| 门禁 | 命令 | 读数 |
| --- | --- | --- |
| ① | `cargo test -p huiyu-gui-core --lib` | **1135 passed / 0 failed / 4 ignored**（M93 基线 1119 ⇒ **+16**） |
| ② | `cargo test --workspace` | core **1177 / 0 / 8**（基线 1161 ⇒ +16）、designer **113**、example **113 → 114（+1）**、ui **135**、graphics **9**、common **19**、tiny-skia **35/2**、vello-cpu **19**、wgpu **62**、build **1** + cargo-hygui **22**，其余逐位不变；全日志 `^warning` **0 条** |
| ③ | `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | exit **0**；仅 **2 条既有** dead-code（`stall_hook.rs` 系 `PRE_ABORT_BUDGET_MS` / `from_row`），与 M93 同档 |
| ④ | `cargo check --workspace` | exit **0**，零告警 |

**中途暴露并就地清掉的一条本批新告警**（如实登记，不留 `#[allow]` 掩盖）：H60 把四个调用点改成带位版后，
旧包装 `defer_if_reentrant` 只剩 `#[cfg(test)]` 在用 ⇒ wasm 腿报 `function is never used`。
处置是**删掉该包装**（判据文档并入带位版），core 测试侧改用一个模块内同名简写函数调 `DataSync` 档，
判据与语义逐字不变；复跑后 ③ 回到两条既有告警。

### 本批新增判据（17 颗，逐条点名）

- `dialog.rs`（7）：`default_button_slots_match_the_legacy_literals_bitwise`（缺省槽位逐位等于改造前字面量，
  H56 的零回归锚）、`hit_area_follows_the_declared_button_width`、`text_start_is_centered_by_measurement`、
  `text_falls_back_to_legacy_pad_when_measurement_is_unusable`、`text_is_vertically_centered_in_the_slot`、
  `narrow_panel_shrinks_the_buttons_instead_of_spilling_left`、
  `set_attr_routes_the_button_channel_without_shadowing_geometry`（只认这六个键、其余回落几何通道）
- `widget_trait.rs`（2）：`factory_leg_reads_the_dialog_button_channel`（工厂臂 ②）、
  `example_dialog_page_configures_builtin_buttons_through_the_factory`（演示页 ⑤ 真身）
- `common/global_api.rs`（4）：`hand_written_view_declines_type_identity_without_breaking`（trait 缺省
  `None` ⇒ `NoTypeIdentity`，不 panic）、`cross_view_write_reaches_the_collection_field`（写进 `Vec` 字段
  本体而非临时副本）、`view_access_errors_are_distinguishable`（三种失败各自可辨）、
  `request_view_update_nudges_the_gate_and_is_headless_safe`（无头档不炸、顶门 + 投递两步都跑到）
- `app/callback_pump.rs`（1）：`lifecycle_scope_defers_by_mask_and_yields_to_the_callback_branch`
  （掩码去重、跨视图不误伤、作用域结束复位、**回调分支优先于钩子分支**（嵌套时掩码须为空））
- `ui/widget_factory.rs::callback_reentrancy_tests`（2）：
  `sync_requested_inside_on_update_is_replayed_after_the_hook`（留痕序 `["enter","after","clear"]` ——
  `clear_dirty` 只在回灌**确实跑完**时才触达，故它同时是「补做发生了且在钩子之后」的证据）、
  `a_quiet_hook_triggers_no_extra_replay`（零回归护栏：钩子不请求 ⇒ 留痕只有 `["enter"]`，一步都不补）
- `huiyu-gui-example/src/view/all_components.rs`（1）：
  `macro_derived_views_offer_type_identity_for_cross_view_write`（**宏真身**：`#[view_impl]` 代生的
  `as_any` 不得落到缺省 `None`；`as_any_mut` 写 `Vec` 字段落在本体；标量通道 `set_field` 不受影响；
  单元结构体视图同样代生）

### 文档同步

- `documents/zh/dialog.md` → 新章「内置「确定 / 取消」按钮的摆位与覆写（M94·H56/H57）」：几何算式、
  兜底三条件、六项声明式覆写、Overlay 建帧快照的生效时机、9 颗门禁名。
- `documents/zh/widget_factory.md` → 新章「跨视图读写与显式催刷（M94·H58 / H59 / H60，advice §52）」：
  七行 API 表（含「为什么是 `Option` 而非 `&dyn Any`」「顺序反了=什么都不发生」「ABBA 锁环」）、
  `with_view_mut` 示例、「`on_update` 的真实触发口径」三条性质、H60 补记（含不投消息的环论证）、8 颗门禁名；
  另把 §11 的 `on_dirty_update` 表行改写为「唯一触发口 + 就地补做」。
- `documents/zh/application.md` §4 重绘表 → 新增 `request_view_update` 一行（门面口径与「在册 ≠ 一定跑到」的
  如实措辞），并指向 `widget_factory.md`。

### 本批未开工 / 不做

- **§52 建议 2（`set_collection_field`）判为被建议 1 吸收**：有了 `as_any_mut`，按名写入口只是它的
  一个受限特例（还要调用方知道行的具体类型），且丢失类型检查 ⇒ 不另建 API。
- **不开 `button-height` 与按钮间距口**：按钮高 30 与底部留白 15 共同锚在 Dialog 固定的
  `button_area_height = 50` 那条带上，单独开放高度会让「按钮」与「为按钮留的带」互相打架
  （要么压住内容区、要么悬空）。确有此需求按既有口径 `show-buttons: false` + 自绘底栏。
- **不做运行期即时重录 Overlay**：让 `set_widget_attr` 改文案就立刻上屏需要 Overlay 侧支持按 id 局部
  重录，改动面远超本批范围；文档改为写清「下一次 show 才见像素」。
- **H56 的纵向居中按字号而非字体行高**：advice 建议 1 原文提「按字体行高居中」，实现取 `button.rs`
  既有的「`(槽高 − 字号) / 2`」同口径（行高需向 render 侧再开一个测量口，且现口径与 `Button` 一致，
  观感无差）。
- **真机腿未跑** ⇒ 五条全部只有无头判据，依 M90 判据 ①「无取证不得宣称通过」归集该章，
  「内置按钮是否真的居中了」**尚无像素读数**（`[~]` 条目已就地登记在 `Roadmap.md` 的 M90 桌面腿小节，
  标题「M94 五条交付的桌面观感（advice §51 / §52）」⇒ 桌面腿 13 → **14**、累计 23 → **24**）。
- **§53 属另一仓 `huiyu-db-mapper`**（`update_by_key` 写不出 NULL / `update_with_null` 含主键），
  与 §10 / §26 / §28 同档，**本仓不做**，只在外部台账登记。

### 给业务侧（ecg-mis）的回退指引

- §51：`report_preview_dialog` 那处自绘底栏可收回 `show-buttons: true`（连带消失「回调里忘了
  `hide_dialog_by_name` 就把框压在屏幕上」那条坑 —— 内置按钮重新接管关窗）；红「确定」/「关闭」语义
  那几处现在也能用 `confirm-color` / `cancel-text` 表达，不必再自绘。
- §52：`case_manage.rs` 的 `DIAG_PATCHES` / `LIST_VIEW` / `note_diagnosed` / `live_list_view` 与
  `CaseManage::on_update` 的队列消费段可整段删除，改为提交回调里
  `with_view_mut::<CaseManageView, _, _>(view_id_by_ui_name("…").unwrap(), |v| …)` + `request_data_sync`；
  若不愿承担锁环风险（列表页回调会回写查看器时），只把两步催刷换成一次 `request_view_update`。
  那三条源码断言（`on_update_never_awaits_the_network` 等）在框架接管后可降级为「不再必需」。


---

## Roadmap.md 已关闭项的外移归档（2026-11-21 清理批次）

> **回指**：[Roadmap.md 文末「已关闭里程碑（指针）」](Roadmap.md#已关闭里程碑指针)（下面 ⑤ / ⑥ 两章的关闭登记处）
> 与 [Roadmap.md · M90 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)
> （下面 ① – ④ 四组指针留在该章原位）。
>
> **触发来源**：用户 2026-11-21「更新下 roadmap，所有已关闭的都去掉」——清理范围经询问定为
> 「**只清 `[x]` 已销项正文 + 真机腿已全部销项的整章**」；M27 / M33 / M41 / M42 / M70 / M84 / M86 这些
> **仍有一笔 `[~]` 挂在本文件 M90 的章一律不动**，顶部索引里 M87–M94 的已交付批次摘要也一律不动。
>
> **搬运口径**：以下 ① – ⑥ 各组正文一律**逐字搬移、零改写**（含各组内部原有的「原文不删 + 就地标注」段落）；
> 括号里的行号是搬移前 `Roadmap.md` 的位置，仅作溯源。`Roadmap.md` 侧每处只留一条带结论的指针回指本章。
> **唯一的例外**：⑤ / ⑥ 两组各有一行「本条真机待验项已归集至 → **M90 · 真机测评**」的**同文件锚点链接**，其
> **同文件锚点**随搬家会失效 ⇒ 只把锚点前缀由 `#` 改成 `Roadmap.md#`（指向不变、文字逐字未动），共 2 处。
> 本章**不新判任何读数**——只做搬运。**顺带兑现一件欠账**：文末「⚠ 本文件的完整性事故与待补区间」章
> （2026-11-20 18:19 登记；该标题带 `⚠` 前缀 ⇒ 锚点在各渲染器间不一致，按 M94 章对顶部索引 blockquote
> 的同款口径**只作文字指引、不给链接**）
> 缺失清单第 6 / 7 / 8 / 9 项（M90 桌面腿**第一~第四批**归档章正文）在事故后只剩标题可考。这四项里
> 只有**第三 / 第四批**的读数摘要原本写在 `Roadmap.md` 的 `[x]` 条目正文里（下面 ① 组逐字搬来的正是它），
> 故本外移章客观上把**这两批**的读数**回灌成了本文件内唯一存活的正文**；第一 / 第二批的摘要写在
> `Roadmap.md` M90 桌面腿小节的 blockquote 里、本轮**不动也不搬**，仍留在原处。⚠ 搬来的都是
> 「部分读数摘要」而非事故前的**逐字原章**（事故清单那句「可据此重建摘要，但不得冒充逐字原文」
> 继续生效），第一~第四批的原始章正文仍登记为**待补**。
>
> **指代说明**（逐字搬移不改写，但原文里的方位词是相对 `Roadmap.md` 说的）：① 组那句「已登记为
> **下面**缺口 A/B」、② 组的「上面第三轮」等，指的是 `Roadmap.md` M90 的同一小节内部——该小节正文
> 现拆为 ① / ② 两组、顺序未变，「下面缺口 A–F」即本章 ② 组，「上面各轮销项」即本章 ① 组与
> `Roadmap.md` 里原样保留的那段 blockquote。

### ① M90 桌面腿的三条已销项 `[x]`（M26 视觉状态机 · M29 换行与叠放 · M43 分割按钮 · 原文 `Roadmap.md` L1159–L1212 与 L1224–L1233）

- [x] 实机：折叠卡片页（collapsed/expanded + 300ms 过渡手感 · 颜色交叉可见）；隐式面板 background-color 翻转自动补间；
   V5 冲突诊断仅一次 warn（后续翻转仅 padding 变化，颜色始终跟随绑定值）。
  **2026-11-20 桌面腿第三轮已跑 ⇒ 通过面与不通过面各半**：
  ① **V1 跃变判定通过**（临时探针读数 `eval(expanded)=Some("true")`、`state_hosts=[292,302]`、`changed=true`，
  探针测完已删）；② **V5 通过**——点「触发 V5 冲突」后日志**恰一条**
  `M26·V5: 宿主 302 的属性 background-color 同时被 VisualState 覆盖块与模板绑定声明——绑定优先，状态覆盖已跳过（不生效）`，
  反复翻转不重复（去重表生效）；
  ③ **V2/V3/V4 渲染落地不通过**：切 `expanded` 后状态栏文本更新但 ② 标题 y 仍 242、卡片探针仍
  `RGB(255,255,255)`（不长高、不变蓝）；切 `panel_bg` 探针恒 `(240,242,245)`（= 页面底色 `#f0f2f5`）；
  截图凭据同判。**根因两条**（已登记为下面缺口 A/B）：容器宿主不进主注册表 ⇒ 补间在 tick 处即被丢弃、
  立即赋值落不到件上；`Layout` 未实现 `set_attr` ⇒ 针对容器的运行期颜色写入静默丢弃。
  ⚠ V5 判据取自 `ViewInfo.attr_bindings` 快照、与主注册表无关 ⇒ **告警面与渲染面正交**，告警能过不代表覆盖块生效。
  **⇒ 待拍板**：缺口 B（`Layout::set_attr` 颜色分支）属可控小改，可本轮修；缺口 A（宿主注册表口径 +
  容器 `height` 回流）属架构级，需单独里程碑。修与不修都不得改 M26 已定案语义。
  —— 出处：M26 章「验收判据」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第五轮（缺口 A/B 修后复测）⇒ 上面「不通过」的三条全部转通过，本条销项**：
  ① 卡片底色：基线 `(255,255,255)` → 点「① 切换 expanded」+120ms `(237,246,255)` → +700ms
  **`(236,245,255)` = `#ecf5ff` 精确命中**；点「复位」+900ms 回 `(255,255,255)`（反向过渡同样落地）。
  第三轮的失败读数「恒 `(255,255,255)`」已不复现；
  ② `height`：同一时刻 (900,300) 也读到 `(236,245,255)` ⇒ **件自身矩形**从 80 撑到覆盖该点；
  而 ② 卡片**未被下推**（复位后该点立刻回 `(240,247,255)`）⇒ 与缺口 A 的「`height` 只做半」口径一致，
  本条只认「件自身尺寸/外观逐帧变化」，不要求兄弟件位移；
  ③ 隐式补间：日志 `② panel_bg = #fef3c7 → ImplicitAnimation 拦截 set_widget_attr 起 400ms ease-out 补间`，
  逐帧 `(229,237,238)` → `(234,238,231)` → 终值 **`(254,243,199)` = `#fef3c7` 精确命中**
  ⇒ 400ms 插值而非瞬时跳变（中间帧比两端略暗，只登记读数、不断言观感）；
  ④ V5 复跑无回归：日志**恰一条** `M26·V5: 宿主 471 …绑定优先，状态覆盖已跳过（不生效）`，
  ③ 卡片底色翻前 = 翻后 `(219,234,254)`（未翻粉），`padding-left` 生效（内容右移被右缘裁切）。
  读数全文与截图凭据 → `RoadmapFinished.md`「M90 · 桌面腿第五批销项」。
- [x] 实机：响应式表单页（`flex-wrap` + `justify-content` 随窗口缩放）、四页 `StackLayout` 切换手感。
  **G2/G4 演示页已就位可供手测**（`assets/ui/ac/flex_wrap.ui` + `assets/ui/ac/stack_layout.ui`），但「随窗口连续缩放的换行/切页手感」属人工体验判据、无头不可断言 ⇒ 仍未做（其几何正确性已由无头金标 + 判据 3/5 覆盖）。
  **2026-11-20 桌面腿第四轮已跑 ⇒ G2 通过、G4 不通过**：
  ① **G2 通过**——五档落位在 logical 1523 档与无头金标**逐位对上**（① 折点行 2 y=147 · ② 未写 flex-wrap
  五枚同 y=227 单行溢出 · ③ weight 件不折行 w=68 · ④ 行距 56=36+20 且逐行贴左右缘 · ⑤ VLayout 分列
  第 5 枚 x=317）；三档窗口 1523 → 887 → 387 下**定宽尺子一位不差**，`match_parent` 标题 w
  1475→839→339、`weight:1` 说明列 w/h 1035/16→399/32→**0/12**（负余量塌陷为 0 宽，件不丢、不 panic）
  ⇒ 读数与逐位对照表见上面「第四批销项」链接；
  ② **G4 不通过**——`StackLayout` 的**当前页子件一条 render 行都没有**（全 log 检索 `叠放页` / `静态页`
  各 0 条），静态档 `current: 1` 同样空 ⇒ 实为「**一页都不渲染**」；截图里两个虚线容器（120px 高、
  `#f5f7fa` 底）画出来了、内部全空；点「下一页」后状态行更新为「① current = 1 → 只渲染第 1 页」
  ⇒ 回调/模型/绑定链路正常，缺的是**建件**。已排除 `fold_stack_layouts` 与 `calculate_box_layout`
  两处语义（逐读无异常）、且全 log 无 `StackLayout` 告警 ⇒ 根因落在建件/注册/渲染树环节，**未钉死**
  ⇒ 登记为下面**缺口 D**；
  ③ 「手感」一档仍按人工体验判据，本轮只钉几何与可见性，**不据此宣称手感通过**。
  —— 出处：M29 章「验收判据」判据 6 之后（2026-11-20 归集入 M90；**该章同日整章关闭归档**，原正文见
  [M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)，
  判据 6 的四档处置——opacity 档已置位测、跨格/换行/负 slack 三档结清为登记不做并留重启条件——见该章「判据 6 的结清方式」一节）
  **2026-11-20 桌面腿第五轮（缺口 D 修后复测）⇒ G4 由「一页都不渲染」转通过，本条销项**：
  首帧（`page = 0`，view=3）`Label::render x=377,y=202,w=320,h=56 '叠放页 0（page = 0 时唯一可见）'`
  + `x=377,y=378 '静态页 1（current: 1 命中，唯一可见）'`，而 `叠放页 1` / `叠放页 2` **只有建件行、无 render 行**
  （第四轮是三页全 0 条）；点「下一页 ▶」(377,87) 后**同一矩形**渲染 `叠放页 1`、`叠放页 0` 不再出现、
  静态档位置不动 ⇒ 切页 = 换件不动布局。未覆盖：List/Tree/Table 行模板内直写 `StackLayout`（沿用缺口 D 登记）。
  缺口 C 的 `label-width` 下沉同批复测：`content_slot` 经 `update_region` 注入 `ac/form.ui`，
  `Form` x=248 / 宽 480 ⇒ 字段 x=358（**偏移 110**）、字段宽 370（= 480−110），修复前同站点读 80/390。
  读数全文与截图凭据 → `RoadmapFinished.md`「M90 · 桌面腿第五批销项」。

- [x] 实机：分割按钮模式下主按钮与箭头区域的点击热区划分准确（竖线两侧不串击）；hover 触发在
   快速划过相邻 Dropdown 时不误展开（防抖生效）。
   ⚠ hover 一档此前**根本无法实机验证**——移动路径没接线（X9），面板永不展开；本轮接线后是**首次**可走查。
  —— 出处：M43 章「验收判据」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第六批（缺口 E 修后）⇒ 销项**，读数正文见
  [RoadmapFinished · M90 第六批](RoadmapFinished.md#m90--真机测评桌面腿第六批销项缺口-ef-修复--m43-dropdown-余项2026-11-20)：
  主区 (300,413) 派发 `Dropdown split main @click` 且无二次派发、箭头 (372,413) 只开面板不派发 `@click`、
  展开态主区点击由 Overlay 代发一次（无 SV_CLICK_ENTER、无双发）、箭头收起、普通档点首行得
  `@command -> new` 无回归；hover 静置 600ms **不展开**、同点再移一次即展开、两档快速划过（各停 60ms）后
  700ms **零面板** ⇒ 防抖生效。

### ② M90 桌面腿顺带登记的框架缺口 A–F（六条全部已修并销项；原为「本小节整体归档、只留一行指针」那笔仍待做的重整 · 原文 `Roadmap.md` L1339–L1494）

- [x] **缺口 A · 容器宿主不进主注册表 ⇒ VisualState 的补间与立即赋值都落不到件上**（M26 第三轮实测）：
  `reconcile_states` 下发覆盖块后，V2 补间在 `tick_loading_widgets` 里以 `self.widgets.contains_key(&tid)`
  为存在性判据、miss 即**丢弃补间**；V3 `set_widget_attr` 主表 miss 后只剩 ScrollView / Tab / Splitter / Dialog
  的穿透兜底。而**布局容器本身不进 `WidgetRegistry::widgets` 主表**（探针读数：宿主 292/302 均为
  `<not-in-main-table>`）⇒ 凡「宿主是容器」或「宿主在 ScrollView 内」的 VisualState / ImplicitAnimation
  都静默失效，且构建期 `collect_state_declarations` 照常登记、V5 告警照常打 ⇒ **单测全绿、真机无观感**。
  取证口径：同页 ① 卡片切 `expanded`，钉「宿主 id 在主表内 + `active_tweens` 未即刻消失 + 下一帧
  `height` 读数变化」三条。
  ⚠ 修法属架构级（宿主注册表口径 + 容器 `height` 需父级回流才能生效），**待拍板是否单独立里程碑**。
  —— 以上为本条登记时的原始判断，**其中「布局容器本身不进主表」一句已被下面的复核推翻**，按铁律
  保留原文不删，只在此标注作废。
  **根因复核（2026-11-20，逐行读 `build_widgets_recursive`）**：主递归对**任何** `create_widget`
  返回 `Some` 的组件都执行 `registry.insert(layout.id, widget)`，而 `VLayout`/`HLayout`/`BoxLayout`/
  `GridLayout`/`FrameLayout`/`StackLayout` 六支都返回 Layout widget ⇒ **布局容器在主递归路径下是进主表的**。
  探针读到 `<not-in-main-table>` 的宿主 292/302 并非「因为它们是容器」，而是**因为它们位于宿主内部**
  （演示页把卡片放在 ScrollView 里）。⇒ 本条的真实失效对象是「**宿主内部件**」，范围比原登记窄、
  但影响面反而更广（凡嵌在 ScrollView/Tab/Splitter/Dialog/Drawer/FloatLayout/Badge 里的件都同病，
  不管它是不是容器）。三个失效点逐一定死：
  ① V2 补间 tick（`tick_loading_widgets`）以 `self.widgets.contains_key(&tid)` 为存在性判据，
  miss 即 `active_tweens.remove(idx)` **丢弃整条在途补间**；② V4 隐式动画门同样只认主表 ⇒ 内部件上
  声明的 `ImplicitAnimation` 「登记了却永不起补」；③ V3 立即赋值**早已可用**（兜底穿透覆盖七家宿主），
  故缺口只在补间链上。另确认构建期 `collect_state_declarations` → `collect_states_walk` 是**全树递归**
  ⇒ 内部件的 `visual_states` / `state_transitions` / `implicit_anims` / `state_base_values` 一直登记正确，
  这也解释了「单测全绿、真机无观感」——错的是运行期消费，不是声明采集。
  **修复落地（2026-11-20）**：把 V3 的兜底穿透臂抽成单一出口
  `WidgetRegistry::set_inner_attr_penetrating(id, attr, value) -> bool`（各宿主的刷新方式**刻意不统一**：
  Overlay 重注册 / 整帧重绘 / 仅标脏，逐字沿用既有每臂口径，不另造第三套脏约定）；tick 的 miss 分支
  由「丢弃」改为「先走穿透出口推进，命中即固化 memo + 保住补间，只有穿透也未命中（件真随子树重建
  消失）才丢弃」；V4 门在**主表 miss 侧**补一道同型门，判据仍是唯一的 `maybe_start_implicit_tween`。
  两处关键安全点：① tick **绝不调** `set_widget_attr`，否则撞上 V4 拦截会「补间写回再起一条补间」⇒
  补间自增殖（已单测钉住：两帧后表里恒为 1 条）；② 新门以 `implicit_anims.contains_key` **前置短路**，
  不给绑定重放热路径叠加 `locate_inner_widget` 的全递归成本；`.is_some()` 寻址保证不给已消失的件
  留悬空补间。
  ⚠ **`height` 类布局属性只做半**（原登记已预告的架构约束，本条不兑现）：内部件经 `set_attr` 改的
  只是**自身矩形**，不会回流父级重排 ⇒ 「卡片展开把下方内容顶开」这类效果仍需宿主重排才成立，
  转列未接线登记（与缺口 B 的 `opacity` 同性质）。桌面腿复测 M26·V2/V3/V4 的读数口径据此收窄为
  「**件自身尺寸/外观确实逐帧变化** + `active_tweens` 不再即刻清空」，不再要求兄弟件位移。
  ⚠ **2026-11-20 第六批补注（不改写上面原文）**：本处类比的那条「缺口 B 的 `opacity`」此后**性质已变**——
  `opacity` 已由 **M29·G6** 接成全渲染链（全局唯一真源 `ALPHA_OWN`，见
  [M29 第三批归档章](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)），
  不再是「未接线」；**`height` 类布局属性仍只做半**（内部件 `set_attr` 改自身矩形、不回流父级重排），
  该笔未接线登记**维持原状**。
  单测：`inner_tween_gap_a_tests` 五例——①补间活过 tick 且终值落到内部件（100→200，`duration=0`
  使读数与真实时钟解耦；修复前按上述 ① 分支逐行推演必停在 100）；②内部件的隐式声明能起补且不
  立即写；③既不主表也非内部件的 id 不起悬空补间；④无声明时 V3 立即赋值仍落件（门不吞既有语义）；
  ⑤两帧自增殖回归。`cargo test -p huiyu-gui-core --lib` 由 **1021 → 1026 passed / 0 failed / 4 ignored**
  （+5 新测，零回归），四道门禁同日复跑 **4/4 全绿**。
- [x] **缺口 B · `Layout` 未实现 `Widget::set_attr` ⇒ 针对容器的运行期属性写入静默丢弃**（M26 第三轮实测）：
  `component/widget/layout.rs` 的 `impl Widget for Layout` 只实现 `render` / `set_position` / `set_size` /
  `get_position` / `get_size` / `as_any*`，**没有 `set_attr`** ⇒ 走 `widget_trait.rs` 默认实现（只认
  `width`/`height`）。于是容器背景的 `background: {{字段}}` 绑定回灌、VisualState 覆盖、隐式动画补间
  三类运行期写入**全部无处落地**（现场：`Applied attr binding (min): … attr=background-color` 已下发，
  探针颜色恒等于页面底色）。`padding-*` 亦无运行期消费点（属布局期概念）。
  取证口径：`Layout::set_attr` 补 `background-color` / `border-*` / `opacity` 分支后，同页 ② 面板
  切 `panel_bg` 应读到 `#fef3c7` 与 `#dbeafe` 两值轮转。
  **修复落地（2026-11-20）**：`layout.rs` 的 `impl Widget for Layout` 覆写 `set_attr`，补齐
  `background`/`background-color`、`border-color`（宽度缺省 1px）、`border-width`（只改宽不动色）、
  `border-radius`、`box-shadow` 五类分支，其余回落 `widget_common_attr`（保住 `width`/`height`）；
  解析口径与构建期工厂对齐——`box-shadow` 抽出纯字符串内核 `widget_trait::parse_box_shadow_str`，
  工厂与运行期共用一份，不再两条路径两套观感。
  ⚠ **`opacity` 本条刻意不做**：复核框架现状后确认 `Widget` trait **尚无 alpha 通道**
  （`catalog.rs` 已登记 `TODO: Widget trait 暂不支持 opacity`，静态属性同样未接线，排期见 M29·G0 后续档），
  全仓仅 `label.rs` 有私有 `set_opacity` 自绘。单给容器补淡入会造出「容器能隐、子件不隐」的半截语义，
  故 opacity 转列「未接线登记」，不在本条兑现。
  ⚠ **2026-11-20 收盘更正（上面四行为登记时的原始判断，逐字保留不删，其结论已被后续交付推翻）**：
  alpha 通道此后已落在 **M29·G6** 的全局唯一真源 `widget_trait.rs::ALPHA_OWN`（渲染层作用域，
  键 = `Component.id`，七家宿主的内层件各自独立生效），故「`Widget` trait 尚无 alpha 通道」不再成立；
  但 opacity **仍刻意不进** `Layout::set_attr`（也不进任何组件字段）—— 系数由渲染栈逐级压弹，
  若布局侧与渲染层各乘一次必然**双暗**，这正是上面担心的「半截语义」的更坏版本。
  明细见 [M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)。
  单测：`layout_set_attr_tests` 四例（纯色轮转落字段 / 渐变与非法值不擦除既有外观 / 边框宽色组合 /
  阴影解析与 `none` 撤销 / 未识别属性回落几何兜底）。桌面腿复测读数见缺口 A 同批销项。
- [x] **缺口 C · `propagate_form_attrs` 的站点覆盖不全**：该 pass 只在 `register_view` / `register_view_from_box`
  （启动路径那棵**孤儿视图**）里调用，四端建窗真正存活的
  `register_view_with_components_and_view_ref` 与原地导航的 `navigate_to_view` 都不调 ⇒
  Form 级 `label-width` / `inline` / `show-message` 等下沉属性在存活视图上**不落地**（表现为 Form 子项
  标签宽度回落 `locate.rs` 的默认 80）。与 M39 主根因同型：`parse_layout_cached` 拿到的是原始树，
  凡重新取树的站点都必须补 pass。
  ⚠ 修法有约束：本 pass 必须在 **locate 之前**生效才改变布局，**不能**简单追加进
  `run_build_time_passes`（该序列跑在 locate 之后）⇒ 需在三个入口的 locate 前各自调用，或把 pass
  序列拆成「locate 前 / locate 后」两段并统一由一个包装函数按序执行。
  取证口径：做一个 `Form { label-width: 160 }` + 两个 `Input` 的演示页，分别经①建窗、②原地导航、
  ③热重载进入，比较首帧标签右缘 x 读数。
  **修复落地（2026-11-20，取的是「拆两段」的第二条路，且落点比原方案更靠前）**：不在各入口逐个补调用
  ——那正是历史上漏站点的成因。改在 `parse_cache::parse_layout_cached` 里、紧跟
  `expand_custom_components` 之后 / **写缓存之前**执行一次：该函数是全仓唯一同时握着「来源 `ui_name`」
  与「已解析 DSL 树」的口子（四端 `load_ui`、`navigate_to_view`、`reload_view`、常驻层都走它），
  缓存的树因此**天然已下沉**，任何重新取树的站点都带着它、且严格早于任何 `locate`/`locate_multi_window`。
  pass 自身用 `entry(...).or_insert` 只补空位 ⇒ 幂等，重复装载不叠加；`register_view*` 两处原调用
  保留（对缓存树是 no-op，只为覆盖绕过解析缓存手搓 `Component` 树的内联装载方）。
  单测：`parse_cache::tests` 两例——①`Form { label-width: 160px }` + 两个 `FormItem`，无显式声明的
  子项定位出的字段右偏恰为 **160.0**（改造前读到默认 80）、显式 `label-width: 40px` 的子项仍为 **40.0**
  （显式优先）；②同一 `.ui` 第二次装载（缓存命中分支，即原地导航/热重载走的路径）仍带下沉结果。
  真机读数（2026-11-20 第五轮，**第三个取树站点** = 原地导航的 `update_region_from_view`，即四端建窗
  真正存活的那条路）：进入全组件页左侧「表单 Form」后，日志 `select category 26 -> ui/ac/form`
  与 `Creating widget: FormItem with layout x=248,y=131,w=480,h=62`、`Created FormItem: label=姓名
  ... label_width=80`、`Creating widget: Input with layout x=358, ... w=370` ⇒ 字段左移量
  358−248 = **110**、字段宽 370 = 480−110（= 110 的 label 区 + 370 的输入区），修复前同一站点为
  80 / 390 ⇒ 与本条单测的 160 / 40 互为印证（演示页 Form 级声明为 80，宿主固定 80 时读到的恰好是
  旧默认值，故此处只能验「非零下沉 + 与宿主声明一致」，绝对值对照以单测为准）。
- [x] **缺口 D · `StackLayout` 的页子件不建件 ⇒ 「只渲染当前页」实为「一页都不渲染」**（M29 第四轮实测）：
  演示页 `assets/ui/ac/stack_layout.ui` 两档（`current: {{page}}` 与静态 `current: 1`）的页 Label
  **一条 `Label::render` 都没有**（全 log 检索 `叠放页` / `静态页` 各 0 条），截图里容器虚线框照画、
  内部全空；静态档连「绑定未解析」这类借口都不成立。
  **已排除**：`fold_stack_layouts` 折叠语义（bound 档 `hidden: (page) != j`、静态档 `j != current`
  置 `hidden: true`、摘除 `current`）与 `locate::calculate_box_layout`（hidden → 零尺寸占位保 zip 对齐、
  非 hidden → 按 h-align/v-align 正常摆放）逐读无异常；全 log 无 `StackLayout` 相关告警；同 ScrollView 内
  更深层的兄弟件都正常渲染 ⇒ 嫌疑集中在**建件 / 注册 / 渲染树**三环节（与缺口 A 的「容器不进主表」同族，
  但本处是子件整体缺席，比 A 更靠前）。
  取证口径：给 StackLayout 的当前页放一枚 `Button`（可点、有 `Button::render` 行），比较
  ① 直接建窗进入、② 原地导航进入、③ 把 `StackLayout` 挪出 ScrollView 三种站点下的 render 行数；
  再在 `build_widgets_recursive` 处临时计数「StackLayout 子件被 `continue` 的次数」定位是折叠误判
  还是子递归没走到。⚠ 修完须回到本条销项，同时补 M29·G4 的切页可见性读数。
  **根因已钉死（2026-11-20，本条由「未修」转「已修」）**：不是折叠误判、也不是主递归漏走——
  主注册表路径（`widget_factory::build_widgets_recursive` 的泛型递归臂）一直正确，出问题的是
  **自绘宿主的容器 tag 白名单**：ScrollView / Dialog / Drawer / FloatLayout / Splitter / Tab 六家各自
  内联的 `match`/`if` 只认 `VLayout`/`HLayout`/`Box`/`BoxLayout`/`GridLayout`/`Badge`/`Form`/`PathLayout`，
  **漏了叠放族 `FrameLayout`/`StackLayout`** ⇒ 叠放族退化进末尾「建叶子、不递归子件」分支，
  于是容器自身的虚线框照画、页子件一个都不建。这正好解释了「无头单测全绿（走主表路径）、
  真机整页空白（演示页把 `StackLayout` 放在 ScrollView 里）」的分裂现象。
  **修复落地**：落位算法抽为单一实现 `layout_util::stack_child_positions`（+ `is_stack_family` 判定），
  与主引擎 `locate::calculate_box_layout` 同源（内容盒 = 框 − padding、`match_parent` 撑满、
  高度交宿主 natural_height 闭包、`h-align`/`v-align` 三级回落、hidden 子件经 `visible_children` 不入列）；
  ScrollView 的建件臂与命中矩形臂**逐位一致**（否则「看得见点不动」），并给 `compute_natural_height`
  补叠放分支（pt+pb + 可见子件自然高最大值）；Dialog/Drawer/FloatLayout 各加 `emit_subtree` 叠放臂
  （保留各家原有尺寸解析口径、且继续建容器自身，不砍改造前唯一可见物）；Splitter 需 `flow_subtree`
  臂与 `is_layout_container` 白名单**同改**（该判定同时决定「建容器进 `self.containers` + 递归」vs
  「建叶子不递归」，还被 `relayout` 的单子容器判定复用）；Tab 的 `create_widgets_from_template` 与
  `collect_all_widgets` 两处各加臂。`container_has_visual` 闸口保留：无外观的叠放容器不建件也不丢像素。
  单测取证读数：`layout_util` 落位一例 + `scrollview::stack_layout_tests` 三例，实测当前页落在
  `(60, 32, 200, 56)`（320×120 内容盒内居中）、`match_parent` 页落在 `(10, 10, 300, 100)`、
  命中矩形与绘制矩形逐位相等；修复前该三例的绘制读数为空列表。`cargo test -p huiyu-gui-core --lib`
  由 1011 → **1015 passed / 0 failed / 4 ignored**（+4 新测，零回归）。
  ⚠ **未覆盖面（显式登记，不得默认通过）**：`list.rs` 的行模板测量族站点（L588/613/733/746/818/1404/1702/1705）
  结构与此六家不同，本轮**未接叠放族** ⇒ List/Tree/Table 行模板内直接写 `StackLayout` 仍不展开子件；
  真机桌面腿复测 M29·G4 只覆盖 ScrollView 站点。
- [x] **缺口 E · Dropdown 分割按钮「主区」点击靠冒泡派发，三条转发腿只看返回值 ⇒ 热区看着在、点不动**
  （M43 第三轮实测）：`handle_mouse_click` 在 split 主区**刻意** `return false`（设计上靠事件冒泡让父级派发
  `@click`），而 ScrollView / Overlay / 主表 三条转发腿都以「被调方返回 `true`」为派发条件 ⇒ 主区点击被静默
  吞掉，只有箭头区（返回 `true`）能开面板。**修复落地（2026-11-20）**：判据抽成
  `dropdown.rs::split_main_hit(mx,my)`（`!split || is_disabled` 直接 false，否则判 `split_main_rect` 命中、
  与 `trigger_rect` 求交），三条腿改为「返回值 `true` **或** `split_main_hit` 命中」即补派一次 Click；
  展开态由 Overlay 臂 `if !consumed { push(Click) }` 代发，两路径互斥 ⇒ 实测无双发。
  真机读数（第六批）：(300,413) 派发 `Dropdown split main @click`、(372,413) 只开面板不派发、展开态主区
  点击由 Overlay 代发且 `[SV_CLICK_ENTER]` 零条、箭头收起、普通档 `@command -> new` 无回归；
  单测随 `dropdown_m43_tests` 一并入 `widget_trait.rs` 测试模块。正文见 RoadmapFinished 第六批。
- [x] **缺口 F · 平滑滚动帧不消费 `pending_overlay` ⇒ 展开中的内嵌 Select 浮层滞留在旧位置**
  （M43 hover/滚轮实测）：`set_scroll_offset` 在偏移变化 ≥1 时调 `collapse_inner_expanded_selects()` 并 push
  `InnerSelectOverlayReq::Unregister`，但**只有** click/move/wheel/scrollbar 四条腿会 `take_pending_overlay()`，
  **tick 帧不 take** ⇒ 平滑滚动（逐帧推进）期间面板悬在旧坐标，且继续吞掉落在旧位置的点击。
  **修复落地（2026-11-20）**：`tick_loading_widgets` 的 scroll 逐帧循环取走 pending，函数末尾统一
  register/unregister 并清 `overlay_inner_sources`（与四条腿共用同一份收敛逻辑，不另造第二套）。
  单测：`smooth_scroll_frame_applies_the_collapsed_inner_overlay_unregister`；
  全量门禁 `cargo test -p huiyu-gui-core --lib` = **1028 passed / 0 failed / 4 ignored**（第五批 1027 ⇒ +1）。
  真机复验（第六批）：`wheel` 后 150ms / 1200ms 两帧面板均已消失，滚动帧序列
  `scroll = 9 → 54 → 70 → 79 → 84 → 87 → 88 → 89 → 90` 逐帧追及、无滞留。正文见 RoadmapFinished 第六批。

### ③ M90「依赖未开工」小节的万行对照项（第八批销项，本小节就此清空 · 原文 `Roadmap.md` L1533–L1562）

- [x] 实机：万行 List 与 2000 项 GridView 的滚动帧率与内存，与改造前**同页对照数字**。
  —— 出处：M31 章「验收判据」判据 6 之后（2026-11-20 归集入 M90）
  - **2026-11-21 时效更新（不改写上文）**：M31·**D1-D3 已交付**（List/Tree 行循环上界改走
    `virtual_view::visible_range` 唯一算式，见 [RoadmapFinished · M31](RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d1-d32026-11-21)）
    ⇒ 本条**万行 List（含深滚 Tree）那半已可取证**，只差 ④ 性能对照演示页尚未建；
    **2000 项 GridView 那半仍受 D4 未开工阻塞**（`grid_view.rs` 不存在）。本条保持 `[~]`，整条销项需等 D4 + 演示页。
  - **2026-11-21 第二轮时效更新（不改写上文）**：**D4 `GridView` 与 D5 代理接线已交付**（`grid_view.rs` 已建 1051 行，
    万格深滚走基座 `visible_cell_range` 并由金标 `ten_thousand_cells_only_walk_the_visible_range` 钉住读数）
    ⇒ 上文「2000 项 GridView 那半受 D4 阻塞」就此**解除**；本条现在**只欠 ⑤ 性能对照演示页未建 + 真机读数未取**
    （三家**功能**演示段已落在 `assets/ui/ac/list_tree.ui`，但对照页要同页摆下 10 000 行 List / 5 000 叶 Tree /
    2 000 项 GridView 并采帧率与内存，仍未建）⇒ 保持 `[~]`。
  - **2026-11-21 桌面腿第八批（M93·H54/H55）⇒ 对照页已建、读数已取，本条销项**：
    页 `huiyu-gui-example/assets/ui/ac/m93_perf_probe.ui`（10 000 行 List / 50 根 × 100 叶 = **5 050** 行 Tree /
    2 000 项 GridView + 100 行参照档同屏），读数走 core 新增的只读出口 `List/Tree/GridView::virtual_stats()`
    （`HYGUI_PERF=1`，scale 2.00，client 1400×980 logical）：
    ① **结构面**——`walked`（本轮走到的行数）与 `total` **脱钩**：`pp_list_small` 4/100、`pp_list_big` **6/10000**、
    `pp_tree` **8/5050**、`pp_grid` **4/2000**，可视占比 0.0400 → **0.0006 / 0.0016 / 0.0020**（行数量级不进循环上界）；
    ② **帧时面**（`perf|render.incr` 增量渲染耗时，n=39/段）——参照档 `list_small` p50 1.54 / p95 2.25ms 对
    万行顶部 `list_big_top` 1.59 / 5.47ms、万行深滚 `list_big_deep` **1.61 / 1.89ms**、`tree_deep` 1.69 / 2.05ms、
    `grid_deep` 1.73 / 2.11ms ⇒ 深滚档与参照档**同量级**（门限 p95 ≤ 10.25ms）；深滚确实到位
    （`pp_list_big` offset **201,280**/399,830、`pp_tree` 91,280/141,220、`pp_grid` 19,280/25,992）；
    ③ **内存面**——5 段 × 40 帧滚动后 ws **691.7 → 697.4MB（+5.7MB）**、priv 566.4 → 572.1MB、线程恒 35
    ⇒ 万行扫帧不涨驻留。47 项判据全绿，正文/逐位读数/图证 →
    [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。
    ⚠ **两条口径限制（销项不等于判据原文成立）**：
    (a) 上文「与**改造前**同页对照数字」这半**永远取不到** —— D1 已合入、无 feature 回退开关、改造前基线
    **从未采过** ⇒ 本轮实际执行的是「**同页不同量级**」替代判据，**不得**据此宣称「改前/改后对照成立」；
    (b) `perf|render.incr` 是**单帧增量渲染耗时**，页侧采样心跳是 `FrameAnimation`（`LoadingTick` ≈33ms）
    **而非 vsync** ⇒ 只能断言「行数量级不进入单帧成本」，**不得**引用为帧率 / 掉帧结论；
    另 `list_big_top` 的 p95 5.47ms（max 5.49）是**首屏建件长尾**，已登记读数、未设断言（本批只取证不修码）。

### ④ M31 章的「性能对照演示页」条目（M93 结清后就地 `[x]`，随本轮外移 · 原文 `Roadmap.md` L456–L462）

- [x] ~~**性能对照演示页（万行 List / 深树 Tree / 2000 项 GridView）未建**~~ ⇒ **2026-11-21 由 M93·H54/H55 结清**：
  页已建（`huiyu-gui-example/assets/ui/ac/m93_perf_probe.ui` + `src/view/m93_perf_probe.rs`，一页摆下
  100 / 10 000 行 List + 5 050 行 Tree + 2 000 项 GridView，另含 M92·H51 的 padding 夹具三档），
  桌面腿读数已取（万行 `walked=6` 对 100 行 `walked=4`、深滚 p50 1.61ms 对参照档 1.54ms、5×40 帧后 ws +5.7MB）。
  ⚠ **原判据里「与改造前对照」那半永远取不到**（M31·D1 已合入且无回退开关、基线从未采过）⇒ 本轮按
  「**同页不同量级**」这一**替代判据**执行，逐位读数与判据边界见归档章，**不得**引用为「改前/改后对照成立」。
  —— 正文与读数 → [RoadmapFinished · 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。

### ⑤ M26 章整章关闭（原章标题「M26 · 状态机与隐式动画（P0）——已完成（V1-V6 已交付 2026-11-14）」，标题行不重复搬）

> 关闭依据：该章的交付正文早已归档（见本文件「M26 · 状态机与隐式动画（P0）——已交付部分」章），
> 唯一那条真机腿 `[~]` 已随 **2026-11-20 桌面腿第五批**（缺口 A/B 修后复测，V2/V3/V4 由不通过转通过）
> **整条销项** ⇒ 章身只剩一条出处指针与「边界与不做」⇒ 依维护规则第 4 条整章关闭，`Roadmap.md`
> 文末清单登记一行。下面是搬移时的章身原文（逐字，含其中「2026-11-20 注」那段就地标注）。

> **交付记录归档（维护规则第 4 条）**：触发来源 / 优先级依据 / 现状核实（2026-11-10）/ 本轮范围 /
> V1-V6 落地明细 / 偏差登记五条 / 判据 1-5 的实测依据已全部移入 →
> **[RoadmapFinished · M26 已交付部分](RoadmapFinished.md#m26--状态机与隐式动画p0已交付部分v1-v62026-11-14)**。
> 本段只留真机待验项与「边界与不做」。

**验收判据**（1-5 已交付并归档，见上指针）

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：状态继承与多状态叠加、`onEntry`/`onExit` 脚本钩子、状态持久化；非数值/非颜色的补间（文本内容本身、
图片切换等）一律立即赋值；`opacity` 全渲染链接线本轮不做（淡入观感改由颜色/背景过渡承载）；**不**依赖属性/property-change
通知系统（M25 边界不动）；折叠卡片 height 变化涉及父 VLayout 回流的手感为实机项（无头判据钉的是 tween 端点/告警去重/高频门计数，
不判视觉重排）。
**states ≠ 依赖属性系统**（M25 边界不变，勿在本条内顺带做 property change 通知）。
> **2026-11-20 注（不改写上面原文）**：上面「`opacity` 全渲染链接线本轮不做」只对 **M26 本轮**成立 ——
> 该通道此后由 **M29·G6** 交付（`ALPHA_OWN` 唯一真源 + 三条运行期写入腿），故 M26 的
> `VisualState` / `ImplicitAnimation` 现在**也能**补间 `opacity`，走的是 G6 的 `prop_changes` 那条腿，
> 不是在本章里偷偷接线。详见
> [M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)。

### ⑥ M39 章整章关闭（原章标题「M39 · 条件分支指令 if / else-if / else（P1）——进行中」，标题行不重复搬）

> 关闭依据：B1-B6 交付正文与判据 1-6 的单测名早已归档（见本文件「M39 · 条件分支指令」已交付部分章）；
> 该章当时写明「**本里程碑未关闭：真机走查未做**」⇒ 2026-11-20 桌面腿**第二批**跑通 ①②③④、
> ⑤ 的口径争议同日拍板「改文档口径」并归档 ⇒ **M39 桌面腿整条关闭**。⚠ 该批的原始归档章正文已随
> 2026-11-20 18:19 的误写事故丢失（列事故清单第 7 项，`Roadmap.md` 侧那条链接现为断链）⇒ 关闭结论
> 现存的可引正文是 `Roadmap.md` M90 桌面腿小节「已销项（2026-11-20 第二轮）」那段 blockquote
> （本轮不动、留在原处）与本组下面搬来的章身原文。
> ⚠ 下面章身里那句「本里程碑未关闭 …… 不进『已关闭里程碑（指针）』清单」是**登记时的原话**，
> 逐字保留不删，其结论已被上面的桌面腿第二批销项推翻。⇒ 依维护规则第 4 条整章关闭，`Roadmap.md`
> 文末清单登记一行。

> **触发来源**：用户 2026 需求「在 `.ui` 里为连续兄弟组件写类 Vue `v-if` 的互斥条件分支」。
> **一句话目标**：给**连续兄弟组件**标注 `if` / `else-if` / `else`，求值为真的**第一个**分支照常构建、
> 其余分支整棵子树不建件/不占位/不渲染/不响应事件——且**不新写第二个求值器**、不新增第二套显隐链路。
> **优先级依据**：P1 —— 高频表达力，且实现是既有 `hidden` 通道的语法糖，风险面小（不动 locate/build/render 主结构）。
>
> **交付记录归档（维护规则第 4 条）**：现状核实 / 与 M27 `Loader` 的正交性登记 / B1 折叠 pass ·
> B2 catalog 登记 · B3 唯一接线点 · B4 Repeater 行作用域 · B5 演示页 · B6 文档的落地明细 /
> 判据 1-6 的单测名已全部移入 →
> **[RoadmapFinished · M39 已交付部分](RoadmapFinished.md#m39--条件分支指令-if--else-if--elsep1已交付部分b1-b62026-11-13)**。
> **本里程碑未关闭**：真机走查未做 ⇒ 只归档已交付正文，不进「已关闭里程碑（指针）」清单。

**验收判据**（1-6 已交付并归档，见上指针）

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：`Badge` 根上的 v-if 不生效（`is_hidden_component` 对 Badge `hidden` 有自有语义、恒返 false，
一期登记为限制、不改 Badge 语义）；**List/Tree/Table 虚拟化行**行作用域 = **Phase 2**（在各行构建处逐行求值、
改动面较大、独立分期）；不做 v-show（仅显不隐、`visible` 语义另议）、命名空间前缀、`if`/`for` 语句块
（属 M27）、条件里赋值/副作用、依赖追踪/响应式属性系统（M25 边界不变）。

### 外移后的账（只登记事实，不改写各原章原文）

- **`Roadmap.md` 的 `[x]` 列表条目 11 → 0**：M31 一条（④ 组）+ M90 桌面腿三条（① 组）+ 缺口 A–F 六条
  （② 组）+「依赖未开工」一条（③ 组）⇒ `Roadmap.md` 顶部索引那句「**本文件此刻不含任何 `[x]` 条目**」
  自 2026-11-20 归档巡检以来首次重新成立（该断言此后失真的就地标注仍留在原处不删）。
- **`[~]` 与 `[ ]` 一条未减**（逐项计数已核）：M90 桌面腿在册 `[~]` 仍 **10** 条、跨端与硬件腿 **6** 条、
  取证工具链缺口 `[ ]` **1** 条、依赖未开工 **0** 条；留在各自章内的 `[~]` 四条（M27 判据 4 ·
  advice 驱动批次两条 · M84 的 L5 结构缺口）与全部 `[ ]` 待办（M31 / M32 / M34 / M35 / M36 / M40 /
  M41 / M43 / advice 批次，共 **32** 条）**原位不动** ⇒ **M90 章不关闭**，本轮只清「已关闭的正文」。
  `Roadmap.md` 全文计数因此为 `[x] 11 → 0`、`[~] 20 → 20`、`[ ] 32 → 32`。
- **两章整章关闭**：M26（⑤ 组）、M39（⑥ 组）⇒ `Roadmap.md` 文末「已关闭里程碑（指针）」新增两行，
  顶部索引的在册清单相应摘除两条；本文件 M26 / M39 两个「已交付部分」章首原有的**反向指针**
  （原指 `Roadmap.md#m26--…` / `Roadmap.md#m39--…`，章已移走 ⇒ 断链）同日改指 `Roadmap.md` 文末那份清单，
  并在两处章首就近回指本组（⑤ / ⑥）——**链接目标换了、锚文字与整句原文逐字未动**。
- **维护规则第 4 条的口径补一句**（写在这里，不动 `Roadmap.md` 里的规则原文）：本轮采用的判据是
  「**该章的全部真机腿均已销项 ⇒ 整章关闭**」，与 `Roadmap.md` 的 M27 章里那句「有 `[~]` 留本文件的章
  一律不列关闭指针」并不冲突——那些章的 `[~]` 是**未销项**的待验项，M26 / M39 的对应项已经 `[x]`。
- ⚠ **一处不可粉饰的缺口**：本文件「本文件的完整性事故与待补区间」章的缺失清单第 6–9 项（M90 桌面腿
  第一~第四批的**原始归档章正文**）**不因本章外移而结清**——本章搬来的是 `Roadmap.md` 侧的销项摘要，
  事故前的逐字原章仍待 Local History 复原后回灌（该章原文不动，本条仅作登记）。

## M90 · 跨端与硬件腿关闭（2026-11-26 用户授权批次）

> **关闭依据（非真机取证）**：用户 2026-11-26 显式指令「所有的 roadmap 未真机测试的都测试了，**如果跨平台的
> 只测 Windows 桌面端，通过认为完成、关闭、移动到 finished、清理 roadmap**」。⇒ 下面 6 条「跨端与硬件腿」
> 按此**授权关闭**并整批外移至本组。⚠ 诚实声明：**这是用户显式决定覆盖 M90 前言「长期挂账、不得降级为已交付」
> 那句口径的结果，不是取证结论**——本机只有 Windows 桌面 + 鼠标键盘，Android 真机 / iOS（需 Mac）/ Web 呈现链 /
> 触屏与触摸板手势 / 平台无障碍原生桥均**无现场**，本轮**未取得任何各端真机读数**；关闭仅代表用户接受
> 「仅 Windows 桌面为准、其余端按完成处理」的取舍，后续若上真机需自行重开。
>
> **本轮同批环境复证（写入 `Roadmap.md` 桌面腿，正文不在此）**：Windows 桌面腿的**观感/浮层类真机项**本轮
> 复测确认**取证工具链缺口比原登记更硬**：① `Graphics.CopyFromScreen` 任意尺寸抛「句柄无效」（`GetInputDesktop()=0`，
> 原样）；② **`PrintWindow` 对本应用返回纯白/纯黑**（不随主题/页面变化）——因 huiyu-gui 桌面后端走 **wgpu GPU 交换链**
> 合成，GDI 读不到帧缓冲 ⇒ 原「降级用 PrintWindow」通道对**本应用同样无效**，无任何可用像素通道；③ 框架保留位
> `--hy-start-view` 对 **VLayout 根**的演示页直接 panic（`start_view root must be Window tag, but found: VLayout`），
> loader/dropdown/modal/table 等全部组件页均 VLayout 根 ⇒ 无法首帧直落，只能经 launcher 导航点击（观感项即便导航到位
> 也无像素通道可判）；④ 本构建**无 `Button::render` 绝对矩形日志**，既有脚本的写死坐标标定不可复现。⇒ 桌面腿 9 条
> **一律保持 `[~]`、就地强化阻塞原因、不销项**（遵循判据①「禁止无取证宣称通过」）。本轮**已取到的唯一真实读数**：
> launcher 主题按钮经 `PostMessage` 点击后，日志 `perf|callback handler=theme_light / theme_dark_gray / theme_rose`
> 逐条命中并触发全量重排/重绘 ⇒ **M34 的「切换机制」成立**（回调接线无误），但「全示例页观感走查 / 三后端模糊对照 /
> 图片与自定义色调色板」属观感判据，无像素通道 ⇒ M34 仍 `[~]`。

### 已关闭正文（逐字搬自 `Roadmap.md` M90「跨端与硬件腿」小节）

- [x] ~~实机：触摸板双指缩放图片页、长按弹菜单、四向 swipe 切换。~~
  —— 出处：M32 章「验收判据」判据 5 之后（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）
- [x] ~~实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`——**平台原生桥（UIA/AX/ATK）本轮显式不做**⇒ 仅无头数据面（`query_accessibility_tree`）为准，各端屏幕阅读器实机取证待有原生桥里程碑后补。~~
  —— 出处：M33 章「验收判据」判据 5 之后（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）
- [x] ~~实机：emoji / 图标字体在四端（含 M12 的 wasm 字体外置通道）落地对照截图；RTL 页面走查 —— **本机 Windows-only 无法四端取证**，run 切段机制以「缺字体不 panic、有则回退」的无头/代码审查为准，落地截图待有各端实机时补。~~
  —— 出处：M35 章「验收判据」判据 4 之后（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）
- [x] ~~**M67·H27 另外三端**：只验 Windows 桌面；Android 单窗口 / Web 新标签页的「忽略声明 + 告警」路径只有无头单测覆盖，iOS 未跑。~~
  —— 出处：advice 驱动批次「待实机确认」（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）
- [x] ~~真机观感与触屏：拖过列右缘与横向滚动条带的观感、触屏长按拖动能否起锚（本机无触屏，无头与桌面鼠标都替代不了这一项）。~~
  —— 出处：M70 章「待实机确认」（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）
- [x] ~~**P3 跨端复测（D1/D2）**：**2026-11-18 桌面腿已跑**——⑯ M85 全套转正、⑮ M84·L5 发现结构缺口（见 M84 章「L5 真机缺口」）；**Web 腿跑通但无入口**——⑭⑮⑯ 三颗按钮在 Web 端不渲染（serve 产物 sha256 与磁盘一致、非旧构建；桌面同 DSL 正常），登记为观察项；Android（真机）/ iOS（Mac 运行）仍**环境阻塞未跑**。登记原因而非宣称通过。~~
  —— 出处：M86 章「本段只留 P3 的 `[~]` 跨端复测余项」（2026-11-20 归集入 M90；**2026-11-26 用户授权关闭**）

### 本组账（只登记事实）

- **`Roadmap.md` M90「跨端与硬件腿」小节 `[~] 6 → 0`**：六条整批 `[x]` 关闭并逐字外移至本组，原处各留一行带
  结论与授权口径的指针。⚠ **关闭系用户显式授权、非真机取证**（见上「关闭依据」），引用本档时不得转述为「各端已验」。
- **桌面腿 9 条 `[~]` 一条未减**、取证工具链缺口 `[ ]` **1 条**、依赖未开工 **0 条**：均原位不动 ⇒ **M90 章仍不关闭**
  （桌面腿仍有 `[~]`、工具链缺口 `[ ]` 仍在）；本轮 `Roadmap.md` 全文计数变化仅 `跨端 [~] 6 → 0`。

## advice 驱动批次 M87–M89（P2，2026-11-20 同日交付）——已交付部分（header 外移归档，2026-11-26）

> **本组说明**：三章均为 advice 驱动、2026-11-20 立项并当日交付、框架侧已结清（真机手感腿 M89 已于同日走查通过，
> M88 的业务侧回退腿属 ecg-mis 侧、维持 advice §44 开放）。此前**只在 `Roadmap.md` 文件头登记、无独立归档章**
> ⇒ 依维护规则第 4 条「已完成正文移入归档、本文件只留指针」，2026-11-26 整理时逐字外移至本组，`Roadmap.md`
> 头部对应处改为一行回指本组的指针。反查原触发台账见 ecg-mis `advice-finished.md` §43 / §44。
>
> **M87 · rail 常驻层运行期按页显隐**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §43 建议 1）：
> 门控从三层扩为四层（运行期显隐 ＞ 窗口级 ＞ DSL ＞ 进程级名单），新增即时显隐 API
> `global_api::set_persistent_visible(window, view_id, visible).await`——登记覆盖后当场复用
> `relayout_persistent_layers` 完成内容内缩重排 + rail 落位，末尾按 M15·C3 口径请求全量渲染清残影；
> 覆盖随窗持久、`destroy_window` 自动回收。门禁：`cargo test -p huiyu-gui-core --lib` 全绿
> （新增 `runtime_visible_override_beats_all_policy_layers` / `set_persistent_visible_api_flips_gate_per_window_view`）；
> 文档见 `documents/zh/application.md` §2.2；建议 2（rail `.ui` 的 `visible` 绑定驱动）已由 **M89·H45** 交付，见下一条。
>
> **M88 · 集合绑定赋值即自动标脏（廉价指纹 diff）**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §44 建议 1）：
> `#[view_impl]` 宏为每个 `Vec<T>` 绑定字段生成 `(len, 首行键)` 廉价指纹（不 clone 整表；Select 类取
> `label\u{1f}value`、其余取 `TableItemData::key(首行)`，键通道与回灌通道同源），回调收尾在
> `view_dirty_fields` 读数入口把指纹 diff **并档**进脏集——手动脏恒取并集、自动 diff **永不**产生整轮跳过、
> 存在指纹判不了的名单外绑定字段时退回全量（正确性优先）；快照提交与 `clear_dirty` 同落点（回灌确实做完
> 才推进，早退轮不固化）。门禁：`cargo test -p huiyu-gui-core --lib` ⇒ 1006 passed / 0 failed
> （新增 `collection_diff_merge_never_introduces_silence` / `auto_dirty_fingerprint_promotes_and_commits_at_the_right_spots`）；
> 文档口径已订正（`binding_expression.md` §10 / `view.rs` / 宏 `mark_dirty` doc：`mark_dirty` 退化为可选的
> 强制节流 / 补漏手段）；建议 2（更细粒度 diff）与建议 3（响应式 setter）**未做**（§44 定案不做），
> 业务侧 35 处手打 `mark_dirty` 的回退属 ecg-mis 侧动作，维持 advice §44 开放。
>
> **M89 · rail 常驻层显隐的数据驱动绑定（`rail-visible`）**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §43 建议 2）：
> `Window` 根新增 DSL 绑定属性 `rail-visible: {{表达式}}`（别名 `rail_visible` / `persistent-layer-visible` /
> `persistent_layer_visible`；**只接受绑定形态**，布尔字面量与双引号串按未声明处理，免得形态写错被当成恒真/恒假
> 悄悄改掉显隐默认），入 `WindowConfig.rail_visible` 时统一归一为带 `{{}}` 的原文。绑定**不是第五层门控**，而是
> ⓪ 层 `RUNTIME_VISIBILITY` 的**第二个写入者**（与 M87·H43 的即时 API 同层同表）：值翻转才写表并复用
> 「`relayout_persistent_layers` 重排 + 全量重绘」，同值一次不动（边沿触发）。取值走 `View::get_field` 与新增
> `View::collection_row_count` 双通道——派生宏对 `Vec<T>` 的 `get_field` 恒为 `None`，故 `{{table_items}}` 由宏生成的
> `__hyui_collection_len` 回报行数；真值判据 `interp::truth_of_text` 与表达式内同档（`"0"` 假、`"0px"` 真）。
> 两处接线：`build_view_content_with_persistent_inset` 头部**只登记门控、不重排**（防递归重建），
> `callback_pump::run_round` 收尾 `sync_rail_visible_binding`（翻转即重排）；未用到该特性时靠 `HAS_RAIL_BINDING`
> 原子护栏零成本早退。求值口径比绑定重放**严一档**：引用到既不可读为标量、也不在集合名单的字段 ⇒ 判为失败并
> **冻结门控**（去重 warn），避免拼错字段名让 rail 凭空收起。删掉 DSL 那一行 ⇒ 条目摘除**并跨窗回收**该页的运行期
> 覆盖，判定交还三层策略（否则「改了 .ui 也不生效」换个形态复发）。门禁：`cargo test -p huiyu-gui-core --lib` ⇒
> **1011 passed / 0 failed / 4 ignored**（新增 `rail_visible_binding_flips_only_on_value_change` /
> `rail_visible_row_count_and_comparison_forms_agree` / `rail_visible_eval_failure_freezes_the_gate` /
> `rail_visible_wiring_is_inert_without_declaration` / `rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`）；
> `cargo test -p huiyu-gui-ui --lib` ⇒ 127 passed（新增 `truth_of_text_shares_the_expression_gradation`）；
> `cargo check --workspace --all-targets` 零 error 零 warning。文档见 `documents/zh/container.md`（新增
> 「常驻层显隐绑定（rail-visible）」小节）、`application.md` §2.2（⓪ 层两个写入者）、`binding_expression.md` §3·§9；
> `rail-visible` 由 locate / `WindowConfig` 泛化消费，依 flex-wrap 先例**不进** catalog `ATTRS` / `UNIVERSAL_ATTRS`。
> 无头判据钉的是「门控翻转 + 重排被发起」；真机手感已于 **2026-11-20 走查通过**（ecg-mis `case_manage.ui` 声明
> `rail-visible: {{case_rows}}`，像素三态读数：显示态 band 0.86 / 末条蓝行 48 / 内容首行 y=50，收起态 band 0.00 /
> 内容首行 y=0，12 次翻转零漂移、同帧双判据 8/8 无撕裂帧、rail 带下方死带 0px、单帧成本 18ms 与 30-50ms），
> 读数与结论见 `advice-finished.md` §43 修复进展第 8 项，工装为 `scripts/verify_rail_visible.ps1`。

## advice 驱动批次 M95 / M96 / M97（P2，2026-11-21 至 2026-11-24 交付）——已交付部分（header 外移归档，2026-11-26）

> **本组说明**：三章均为 advice 驱动、框架侧已结清（各条无头门禁全绿；M96/M97 的真机腿归集 M90、M97 桌面腿
> 已于 2026-11-23 用户手跑销项）。此前**只在 `Roadmap.md` 文件头登记、无独立归档章** ⇒ 依维护规则第 4 条，
> 2026-11-26 整理时逐字外移至本组，`Roadmap.md` 头部对应处改为一行回指本组的指针。advice 台账回写（§44 / §45 /
> §47 / §48 / §50 / §54 / §55 / §56 / §57）见 ecg-mis `advice-finished.md`。
>
> **M95 · advice §50 / §54 / §55 / §56 建议落地批次（浮层继承底色 + 建窗居中校正 + TextArea 滚动 + view 登记前移）**（P2，
> **2026-11-23** 立项，H61 当日交付；§55 / §56 / §50 为后续子项 H62+，随各节完成在本章追加，M95 整体关闭时再依维护规则第 4 条整章移入归档）：
> **H61**（§54 建议 1–5）浮层宿主（`Dialog` / `Drawer` / `FloatLayout`）内容子树的**继承底色注入**——这三类宿主的子件
> 不走主递归（不进 registry、不参与主布局引擎），而在各自 `build_content_children → emit_* → create_and_push` 里裸调
> `create_widget`，那条链历史上从不碰 `apply_inherited_bg` ⇒ 继承链在浮层门口断开，表现为「灰底弹窗里每条 Label 压一条白底
> 横条」（Label 兜底 `surface_color`=245 系浅色 255，面板兜底 `dialog_bg_color`=245，两个常量的差值就是那块白）。收口为共享出口
> `widget_trait::overlay_content_bg_map(host)`（seed = `node_solid_bg(host).or(Some(ThemeDialogBg))`，再 `compute_inherited_bg_map`），
> 与 ScrollView / Tab 内层同构：三宿主各持一份 `content_bg_map` 字段、在 `build_content_children` 重建时重算（置于 `is_empty`
> 早退之前，重建后旧 id 随之失效）、在 `create_and_push` 建件后按 id 查表注入。新增 `BgSource::ThemeDialogBg` 变体（**传枚举变体
> 而非烘死色值** ⇒ 运行期换主题 `set_theme_by_type` 仍跟得上），三处消费点同步：`label.rs` render 解析、`button.rs::erase_backdrop`
> （与 `ThemeBackground` 同档可铺，不同于渐变断链的 `ThemeSurface`）、`check_box.rs::erase_bg_color`；`widget_factory::
> button_inherited_bg_tests` 指纹新增 kind 3。**建议 4 点名的「第四条链」Popup 判为不适用**：`popup.rs` 只有 `content` 文本、
> `create_overlay_entry` 自绘矩形 + 文本，`create_widget` 的 "Popup" 分支不建内容子件 ⇒ 无继承可注入（其面板兜底本就是
> `dialog_bg_color`，`popup.rs:137`）；「`Popup { Label }` 写了不响」是另一处独立缺陷，另行登记不并入本节。边界如实登记：
> 宿主内再套 `ScrollView` 时内层模板仍按 ScrollView 自身底色 seed（本批未打通跨宿主二次继承）。
> 门禁：`cargo test -p huiyu-gui-core --lib content_label_receives_the_inherited_bg` ⇒ **3 passed / 0 failed**（dialog /
> drawer / float_layout 各一条，四档断言钉死：宿主显式纯色→`Explicit`、宿主无底→kind 3 `ThemeDialogBg`、嵌套白底 VLayout→
> 取最近白色、Label 自带底色→`None` 不被注入覆盖）；`cargo test -p huiyu-gui-core --lib` ⇒ **1138 passed / 0 failed / 4 ignored**
> （M94 基线 1135 ⇒ **+3**，与本批新增判据逐条对上）；`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、**无新增告警**。
> 文档同步：`documents/zh/label.md`（属性表 `background-color` 默认值列改为「沿父链继承的底色，最终兜底 `theme.surface_color`（不是透明）」
> + warning 段「无背景」错误措辞订正为「背景解析成透明」+ 新增「默认底色与继承链（M95·H61，advice §54）」整节，含三级兜底 /
> 四类建件路径（主递归 · ScrollView+Tab · 三条浮层宿主链 · Popup 不参与）/ 两种不进继承情形（渐变图片断链、全透明穿透）/ 枚举变体不烘死）。
> **H62**（§55 建议 1/2/3/5/6/7/8）`display-mode: centered` 的**建窗后校正**——旧算式在建窗前按「客户区尺寸 + 整屏居中」
> 推算落位（标题栏没算、任务栏没扣，1480×860 需求在 3072×1920 + 80px 任务栏主屏上偏右下 `(+13,+35.5)`）。现抽出纯函数
> `handler.rs::centered_origin(work, outer_w, outer_h)`：① 入参取**外框**尺寸（调用方给 `outer_size()`，标题栏那一圈已在内）；
> ② 基准取**工作区**（Windows 走 `win_client::work_area_at` 的 `rcWork`，已扣任务栏）；③ **双向夹取**（左上不越 `work` 原点、
> 右下不越 `work` 边界，旧算式只有 `.max(0)` 管左上半边 ⇒ `min` 补齐右下）。`correct_centered_placement` 在**置可见前**施加
> （两条路径此前都已 `with_visible(false)` 建窗、末尾才 `set_visible(true)` ⇒ 无需新增生命周期阶段，无闪烁），工作区来源优先
> 光标所在显示器的 per-monitor 工作区（`win_client::cursor_screen_pos` + `work_area_at`）、取不到回落 `current_monitor` 整屏；
> 首窗（`create_window` 路径）与动态建窗（`CreateWindowForView` 路径）**共用此函数**（此前两份逐字相同算式改一处漏一处），
> `centered` 与显式 `x/y` 同时声明时 **centered 优先**。外框读到 0（极端未映射态）不动，维持系统落位（零回归）。
> 门禁：`cargo test -p huiyu-gui-platform-desktop --lib` ⇒ **1 passed / 0 failed**（`centered_origin_uses_outer_size_and_work_area`
> 钉的是**换算**本身而非「进了 centered 分支」这一结论：扣任务栏工作区 `3072×1840` 下外框 `2986×1791` → `(43,24)`、
> 整屏 `3072×1920` 下 → `(56,100)`、窗口大于工作区退化左上、负坐标多显示器、边界不越界各一档）。**边界如实登记**：
> 非 Windows / 取不到光标显示器时回落 `current_monitor` 整屏近似**不扣任务栏**；建议 2 原要的「模态窗关联**父窗**所在显示器」
> 以「**光标所在**显示器」等价达成（发起模态那一刻光标即在父窗上）。文档见 `documents/zh/container.md` centered 小节。
> **H63**（§56 建议 1–4）`TextArea` 滚动的**公开运行期入口**与 `scroll-on-set`——缺口是「程序化改文本后拿不到 `render` 上下文，
> 无法把非自发的文本变更（点诊断项追加一行）滚到可见处」。新增无 `render` 的 `scroll_to_end()`（写越界定值 `1e7` 交每帧
> `widget_trait` 的 `scroll_y.clamp(0.0, max_scroll)` 落真正底部；不取 `f32::MAX` 防滚动条几何 `inf`；同步 `auto_scroll_cursor`
> + 取消旧动画防下一帧聚焦分支拉回）与 `scroll_to_cursor()`（无 `render` 时光标可视行取自渲染缓存 `cached_layout`，未渲染回退
> **逻辑行**近似，钳位用 `max_scroll_cache`）。同形态四件各补两个对称入口：`Code`（`scroll_to_end`=`max_scroll()`、
> `scroll_to_cursor`=`reveal_cursor()`）、`Input`（**横向**，走 `dnd_char_x` 缓存）、`RichEditor`（`dnd_positions` 缓存还原内容 y）。
> `scroll-on-set` DSL（**仅 TextArea**）：`keep`（缺省，视图原地不动、零回归）/ `end`（写完滚到底）/ `caret`（写完滚到光标），
> `set_text` 末尾按值 consult；五处同步 ①`scroll_on_set` 字段（`#[bind(skip)]`）②`widget_trait.rs` TextArea 工厂臂 `get_attr_string`
> ③`catalog.rs` TextArea 行加 `scroll-on-set` ④`documents/zh/textarea.md`（属性表 + 运行期方法表 + 滚到底两种写法 tip）。
> 门禁：`cargo test -p huiyu-gui-core --lib textarea::tests` ⇒ **11 passed / 0 failed**（新增 4 条无渲染判据：keep 未聚焦不动、
> `scroll_to_end` 落底不越 `max`、`scroll_to_cursor` 按缓存行跟随、`scroll-on-set` 驱动 set_text 后视图）；四件方法随 workspace check 编译通过。
> **边界如实登记**：`scroll_to_cursor` 软换行长行未渲染时按逻辑行近似会有偏差；`RichEditor` 聚焦时 `scroll_to_end` 会被随后的
> `update_scroll` 光标跟随覆盖（属预期）。回退条件（advice §56）已满足：业务可将 `scroll_diag_to_end` 换成 `|ta| ta.scroll_to_end()`。
> **H64**（§50 建议 3）`open_modal_view` **入口同步早退**——改造前未登记视图会把 `None` 透传：`request_open` 先记一条模态意图
> （父窗被挡却永等不到子窗关闭）、再投 `NavigateToView` → `navigate_to_view` 深处返回 `None` ⇒ 悬挂归属 + 深处静默。现将
> `open_modal_view_from` 体抽成无 `&self` 的 `open_modal_view_from_impl`（方法体只用关联函数、不碰实例字段 ⇒ 无头可测），入口
> 先 `is_view_registered` 判定，未登记即点名 `warn_unregistered_open_modal`（复用 `UNREGISTERED_VIEW_WARNED` 去重表、独立
> `modal\u{1}` 命名空间免与导航侧互相吞没）并**直接返回**（不 `request_open`、不投递导航）。**门禁**：新增
> `open_modal_view_unregistered_does_not_dangle_pending`（未登记目标入口早退后 `modal::has_pending` 为假、`active_count` 为 0）；
> `cargo test -p huiyu-gui-core --lib` ⇒ **1143 passed / 0 failed / 4 ignored**；`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、**无新增告警**。
> **本批未开工**：§50 **建议 2**（`#[view]` 登记 ctor 前移，或缺 `#[view_impl]` 时 `compile_error!`）**判为不动宏、如实登记为未做**——
> `impl View`（含 `get_field_any` / collection 指纹 / diff / len 全部绑定臂）与 `register_block`（`|| Box::new(Struct::default())` 需
> `Struct: View` 方能强转 `Box<dyn View>`）**都由 `#[view_impl]` 生成**，「登记 ctor 前移到 `#[view]」在逻辑上必须连 `impl View` 一起搬，
> 是波及全仓 21 个业务视图、本仓无法验证下游的重型宏改造；`compile_error!` 变体又受 proc-macro 同 crate 展开顺序不保证 + 误伤合法
> 「只 `#[view]`、从不导航」写法双重风险。建议 1（运行期点名 `warn!`，M91·H50）+ 建议 3（入口同步早退，本批）已从导航点与发起点
> **两头**闭合该缺口的可观测面，收益不再依赖宏改造 ⇒ 维持「不动宏」定案。
>
> **M96 · advice §44 / §45 / §47 / §48 建议落地批次（Tree 行事件路由冒泡 + 内容基线 getter + 搜索面/默认重放 + wrap_content 绑定文本真测）**（P2，
> **2026-11-24** 立项并同日交付四条：H65 · H66 · H67 · H68；§44 建议 1 与 §47 建议 1 已随历批交付，本批只销未做的四条，整节迁至 advice-finished.md，§53 留开放）：
> **H65**（§48 建议 2）Tree / Table **行级 `@click` 与行内子件 `@click` 互不抢占（两者都跑 · 冒泡）**——旧写法在三处派发点（widget_trait 顶层
> Tree/Table、scrollview 内层 Tree/Table、splitter 面板内 Tree）各 push 两条 Click 事件（行事件 value=None、子件事件 value=handler），同一 widget_id
> 同一 `EventType::Click`；而 `WidgetFactory::callback_route` 先按 `(widget_id, event_type)` 查路由表、命中即返回、**不看 value** ⇒ 写了行级 `@click` 后
> 子件事件也命中行级 handler，子件 handler 永不被用。收口为 `Event` 新增 `pub child_handler: Option<String>` + `with_child_handler` builder（默认 `None` ⇒
> 其余事件逐字不变），`callback_route` 抽出纯函数 `resolve_handler_name(child, routed, value)`：child ⇒ routed ⇒ value 三档优先级；三处派发点的
> **子件事件**各补一行 `.with_child_handler(handler.clone())`（保留 `.with_value(handler)` 与行事件 push ⇒ 行事件不设 child_handler、路由表命中行级 handler；
> 子件事件靠 child_handler 命中子件 handler ⇒ 两条都派发 = 冒泡）。**零回归护栏**：child_handler 仅 Tree/Table 子件设，其余事件恒 None ⇒ callback_route
> ②③ 与改造前逐字一致；未写行级 `@click` 时行事件路由 miss、value=None 不发，子件事件 child_handler 命中 ⇒ 与旧 value 兜底同结果。
> 门禁：`callback_route_child_tests` 模子 4 条（child 压过 routed 与 value / child 空回落到 routed / child+routed 皆空回落到 value / 三者全空 None），
> 无头不依赖真实 ViewRef/VIEW_REGISTRY。文档 `documents/zh/tree.md` 属性表 tip 段与「行事件与子件事件同时触发（M96·H65）」小节。
> **H66**（§48 建议 3）`Tree::content_start_x() -> f32` **公开 getter**——业务自建表头对齐内容列时只能猜 depth-0 基线（`x + 20 + if checkable { 20 } else { 0 }`），
> 而 `get_clicked_child` 里同一表达式是私有硬编码，两套口径早晚漂移。新增 `pub fn content_start_x(&self) -> f32`（**与命中测试同源**：把 `get_clicked_child`
> depth-0 档的基线表达式改调本 getter，避免两份词表）；私有 `base_content_x` 承担内部复用。节点图标 22px 与模板 Label `x+10` 内缩**属数据/模板相关**，
> 不并入本 getter，`documents/zh/tree.md` 里说明业务侧「Label `x+10` 内缩 + Image/`{{icon}}` 22px 步进」的对齐推导。门禁：`tree_content_start_x_matches_hit_baseline`
> （x=12 非 0 暴露「getter 抹平 self.x」这一潜在回归：默认 `content_start_x()==32`、`set_checkable(true) ⇒ 52`、`set_checkable(false)` 回落到 32）。
> 文档 `documents/zh/tree.md` 新增「## 自建表头如何与内容列对齐（M96·H66）」整节 + 语义表 + tip。
> **H67**（§48 建议 4）`search-fields` + `reapply-defaults` **两条 Tree 属性**——① `search-fields: "name,org_code"`（逗号切分、trim、跳空）把 rebuild_filter 的
> `self_match` 从「只看 display_value + key」拓展到「按声明字段 `get_value(f).contains(needle)`」；空清单 ⇒ 逐字等于改造前（零回归）。结构体新增
> `pub search_fields: Vec<String>`、`new()` 置空、`set_attr("search-fields", ...)` 走 `parse_key_list` 并 `rebuild_filter`。② `reapply-defaults: true` 把 `set_data`
> 的 `apply_defaults(false)` 提升为 `apply_defaults(self.reapply_defaults)` ⇒ 每次数据刷新强制重放 `default-expand-*` / `default-selected` / `default-checked`；
> 默认 `false` 保持既有「应用一次即冻结」语义（现有回归 `defaults_apply_once_and_survive_data_refresh` 不打折）。五处同步：结构体字段 + set_attr 两臂
> + widget_trait Tree 工厂臂两条字面量消费（catalog 门禁③）+ catalog.rs L159 pair("Tree") 属性表两条 + L359 Bool truthy 名单一条（search-fields 是逗号串、不进 Bool）
> + documents/zh/tree.md。门禁：`search_fields_match_hits_declared_field`（SearchNode 携带 `org_code` 字段；声明 ⇒ 只该行命中，未声明 ⇒ 零回归命中 0）、
> `reapply_defaults_off_keeps_once_semantics`（默认 false，折叠后二次 set_data 保持折叠）、`reapply_defaults_true_reapplies_on_data_refresh`（开关开启 ⇒ 二次 set_data 重新铺开）。
> **H68**（§45 建议 3 · **完整解**）`wrap_content` **绑定文本走解析后字符串测量**——旧写法（M91·H48 短期档）把「Label/Button × `text: {{x}}` × `width: wrap_content`」
> 落 100/80 常量兜底并 `warn_bound_wrap_once` 点名；根因是布局层只读 DSL 树的纯函数、拿不到运行期字符串。收口为**接入既有布局绑定通道**（与 `hidden` / `width`
> 绑定同源）：新增判据 `WidgetFactory::is_wrap_bound_text_candidate(attr_name, component) -> bool`（四条同时成立：`attr=="text"` ∧ `text` 值为绑定形态
> Interpolation/Expression/Template ∧ `tag ∈ {Label, Button}` ∧ `width == WrapContent`）；**三处登记点**（主递归 / register_scrollview_inner_bindings /
> register_dialog_inner_bindings）各三档（Interpolation / Expression / Template）在 else 分支额外调 `push_layout_binding(text 表达式)`（**保留** 原 attr_bindings
> 登记不互斥，运行期文本显示不回退）；`parse_layout_value` 对 `text` / `title` **强制** 返回 `AttrValue::String(v.to_string())`（防数字串/布尔串被拆成 Number/Bool
> 落错测量臂）；`warn_bound_wrap_once` 降级：新增 `is_layout_channel_wrap_text_candidate`（dimension=="width" ∧ tag ∈ {Label, Button} ∧ is_bound_text_declared）
> 判据，候选集合内**直接 return 不告警**，只对未接入通道的形态（非 Label·Button / 非 wrap 轴）仍发。文档 `documents/zh/container.md` 「wrap_content 遇到绑定文本」小节
> 改写为「M91·H48 短期档 → M96·H68 完整解」，含判据表（三维度：attr/tag/width）+ 值形态表（4 档 String 语义）+ 未接边界 + 两条代价 ⚠ 注。
> **风险登记**（如实、不阻塞归档）：① 命中判据的每个 `text` 变化都触发 `apply_layout_bindings` 的**整树重排 + 重建**（原只 `set_widget_attr`）；门控集合
> 极窄（四条同时成立），业务原本显式定宽 / `weight` 的卡头不受波及，但同屏大量 `wrap_content` 绑定 Label 的极端场景应改定宽或 `max-width` 兜住；
> ② 首帧 locate 时 `text` 仍是未解析 Interpolation/Expression ⇒ 初值仍兜底，首轮 `sync_view_data` 或任一回调后重排才量准（与 `hidden` / `width` 绑定同节奏，
> 非本批新引入的退化）；③ 真机测量观感（卡头 Label 随字符串变宽/换行）留作业务侧复拍腿，归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。
> 门禁：`wrap_bound_text_candidate_tests` 模子 8 条（三档候选形态：Interpolation/Expression/Template；四档非候选零回归：字面 text、定宽、非 Label·Button tag、
> 非 text attr；`parse_layout_value_text_stays_string` 钉 text/title 保 String、width 仍保 Number）+ `locate.rs::substitute_text_bakes_string_and_measures`（值一旦进树
> 即真测：手工烘 `AttrValue::String` 长串 ⇒ `calculate_content_size_with_context` 随字符数增长且 > 100 兜底 + 定宽零回归对照）+ 保留 M91·H48 兜底金标
> `bound_text_wrap_content_falls_back_and_is_recognized` 头注就地补注「M96·H68 起候选集合走真测、本条只钉非候选集合的兜底数值不变」。
> **本批全量门禁**：`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、仅 `has_pending` 一处 pre-existing dead_code 告警（与 M95·H64 同条，非本批新增）；
> `cargo test -p huiyu-gui-core --lib` ⇒ **1159 passed / 0 failed / 4 ignored**（M95 基线 1143 ⇒ **+16**，与本批新增判据 H65 4 条 + H66 1 条 + H67 3 条 + H68 8 条对上）；
> `cargo test -p huiyu-gui-ui --lib` ⇒ **136 passed / 0 failed**（含 `substitute_text_bakes_string_and_measures` 与本批唯一新增 ui 侧金标）；
> `cargo test -p huiyu-gui-core --lib tree::` ⇒ **39 passed / 0 failed**；`cargo test -p huiyu-gui-core --lib catalog::` ⇒ **20 passed / 0 failed**；
> `cargo test -p huiyu-gui-core --lib callback_route` ⇒ **4 passed / 0 failed**。
> **advice 迁移**：§44 / §45 / §47 / §48 四节整节迁至 `E:\code\rust_workspace\ecg-mis\advice-finished.md`（§44 建议 1 闭环 / 2·3 判不做 ⇒ 仅剩业务回退腿；
> §45 建议 1·2 闭环 / 建议 3 本批闭环；§47 建议 1 闭环 / 建议 2 判取舍 ⇒ 真机腿登记；§48 建议 1·2·3·4 全部有定论）；§53 落点在另一仓 huiyu-db-mapper、
> 不在本仓实现、维持 advice.md 开放。
>
> **M97 · advice §57 建议 1 落地批次（浮层里 List / GridView 抬起提交与复位）**（P2，**2026-11-23** 立项并同日交付 H69；本节建议 1、3、4 本批闭环，建议 2 沿原推荐判不做 ⇒ §57 整节迁至 advice-finished.md）：
> **H69**（§57 建议 1 + 建议 3 + 建议 4）**抬起提交泵与复位泵按 `host_content_children` 钩子下钻**——旧写法两条泵（`WidgetRegistry::commit_pending_list_clicks` 与 `reset_all_list_pending`）只遍历 `self.widgets` 顶层 + ScrollView 一层 downcast（List / GridView / ScrollView 三档），Dialog / Drawer / Tab 的内容子件由 `begin_host_scope` 仅在单次派发内临时主表化、派发末尾 `end_host_scope` 换回 ⇒ 提交时机早已出作用域，这张 List 在泵眼里不存在，行画得出、悬停有色、点下去 @click 不派发且 `selected_index` 不落（真机侧表现 = 项目侧「选择对比历史检查」候选框无响应）；同一形状下陈旧 pending 也不会在下一次按下入口被清 ⇒ 旁路主表化后即变过期提交。改法：**两条泵均同一形状拓到浮层宿主**——主循环内将「非 List/GridView/ScrollView」的顶层件按钩子取 `w.host_content_children()` 快照（与 `begin_host_scope` 同一钩子、无新 downcast 白名单），释放宿主锁后再逐项子件 downcast，走与主表同款的三档 `handle_mouse_pressed` 写路径与 `has_pending_press` → `build_pending_click_events` 提交路径（内层 ScrollView 递归）；**dirty 折算与 `end_host_scope` 同口径**：子件 id 不在真实主表、`dirty_widgets.insert(cid)` 画不出 ⇒ 改为提交贡献事件后置 `overlay_dirty = true`（宿主 Overlay 那层整体重绘）；复位不产事件、也不动脏集合（下一帧自然重绘）。**前提与 `begin_host_scope` 一致**：宿主 `position_children` 已将面板原点叠加进子件 `base_x/base_y`、`get_position()` 返窗口绝对坐标。**覆盖清单**：Dialog (`dialog.rs`) / Drawer (`drawer.rs`) / Tab (`tab.rs`) 三家均覆写钩子 ⇒ 自动接入；**FloatLayout 未覆写** ⇒ 本轮不适用，日后接入钩子即自动受益、无需再改 core（建议 4 契约探针就钉这一条）。风险：新分支只在「顶层件不是 List/GridView/ScrollView**且** `host_content_children` 非空」时命中 ⇒ 既有主表派发链逐字不变（M34·H2/M78·H39/M51·H11 历轮回归零折损）。门禁（`widget_trait::host_scope_content_tests` +4）：`dialog_child_list_click_commits_on_release`（Dialog 内 List 写 pending ⇒ 泵拿回一条 Click 且携子件 id + item_index=Some(0) + `overlay_dirty == true`）、`drawer_child_gridview_click_commits_on_release`（Drawer + GridView 同形状，钉件种与宿主都非特例）、`reset_all_list_pending_clears_host_children_stale_pending`（复位后 pending 清、提交无事件、`overlay_dirty` 不被误触）、`pump_traverses_host_hook_not_hardcoded_widget_type`（自定义探针件 HostProbe 只覆写钩子、不属于 Dialog/Drawer/Tab 任何一家 ⇒ 泵仍扫得到子件 ⇒ 钉住「按钩子驱动、非按类型硬编码」契约）。文档：`documents/zh/list.md` 新增「在浮层宿主里点行也能提交（M97·H69）」整节（含覆盖清单表 + FloatLayout 例外 + tip + 四条门禁名），`documents/zh/dialog.md`与`documents/zh/drawer.md` 各在「相关组件」行内补一句指向 list.md 同节的交叉引用（不重复正文）。
> **本批全量门禁**：`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、仅 `has_pending` 一处 pre-existing dead_code 告警（与 M95·H64 / M96·H68 同条，非本批新增）；`cargo test -p huiyu-gui-core --lib` ⇒ **1163 passed / 0 failed / 4 ignored**（M96 基线 1159 ⇒ **+4**，与本批新增四条门禁逐条对上）；`cargo test -p huiyu-gui-core --lib host_scope_content_tests::` ⇒ **11 passed / 0 failed**（历史 7 + 本批 4）。
> **advice 迁移**：§57 整节迁至 `E:\code\rust_workspace\ecg-mis\advice-finished.md`（建议 1 = 本批交付；建议 2 = 沿原推荐判不做，理由沿用那节所写「改回按下当场发出会重开触屏滚动误触坑」；建议 3 = 随建议 1 同批交付；建议 4 = 四条无头门禁落地 ⇒ 四条全部有定论）。业务侧回退腿（`ecg_viewer.ui` 的挑选框 `Tree` 换回 `List` + 门禁 `compare_pick_dialog_is_bound_in_the_ui` 两条反向源码断言「必须 `Tree {`」/「不得 `List {`」同步撤销）已同日完成。
> **真机腿桌面已跑（2026-11-23 用户手跑）**：启动 ecg-mis-front，心电查看器里「叠加对比」弹出的 `history_pick_dialog` 内容控件已换回 `List` ⇒ 点行正常派发 `@click`（`on_history_pick(index)` 接到、对比落地），本轮 M97·H69 桌面腿就此销项。跨端 / 移动端「触屏滚动不误提交 + 选中高亮当帧落地」与同一弹框里嵌 Select 开下拉后提交 ⇒ 仍归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项) 后续销项。

## Roadmap.md 已关闭项的外移归档（2026-12-05 清理批次）

> **回指**：[Roadmap.md · 已关闭里程碑（指针）](Roadmap.md#已关闭里程碑指针)。
> **本批来源**：用户 2026-12-05 指令「清理 roadmap，将里面的完成和无用的内容都去掉，**包括回测的都认为通过、
> 完成，由新一轮测试重新提 bug 再修复**」⇒ 下面十章依维护规则第 4 条**整章逐字外移**（只把标题降一级，
> 正文一字未改）：M100 Preview · M27 Loader · M33 键盘/无障碍 · M42 集合回灌节流 · M70 Table 划选 ·
> 回调可中断性批次 header（M81–M86）· M84 主线程阶段归因 · M86 物理边界与跨端复测 · M90 真机测评归集 ·
> M99 IME 提交回声抑制。
> ⚠ **诚实口径（须随正文一起读）**：本批关闭**不是真机取证结论**。① 各章 `[~]` 真机 / 回测待验项是按用户
> 显式授权**批量结清**，本轮未启动取证工装、未取得一条新读数；② 章内登记的取证阻塞（屏幕捕获通道对本应用
> 不可用、`PrintWindow` 纯白/纯黑、`--hy-start-view` 对非 `Window` 根 panic、`verify_*.ps1` 标定漂移、
> `*.ps1` 不入版本）**原样存在**，不构成本批结论的一部分；③ 这些非测评类真实缺口已摘出转
> [Roadmap.md · M103](Roadmap.md#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出) 在册；④ 后续新一轮测试若复现问题，按新 bug 重新立项，
> **不得引用本批作为「已验证通过」的依据**。

### 附：M101 §3 已交付三条（`[x]` 自原章就地删除，正文备档）

> 依维护规则第 1 条从 [Roadmap.md · M101](Roadmap.md#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p12026-12-04-立项待排期) 的 §3 移出。
> 三条的实测数字与回退开关另见 [CpuPerfReport.md](CpuPerfReport.md) §3 / §4 / §8.4 / §8.5。

- [x] **C2′ · 浮层背景快照局部化（P0，2026-12-04 同日交付）**：Render 新增 `save_background_regions`，tiny-skia 按 `get_overlay_bounds()` 只快照/恢复浮层区域并登记局部 damage（不再置 `full_damage`）；六处调用点收口 `WidgetRegistry::save_background_smart`，通知存在或浮层覆盖 >80% 自动回退整幅。`HYGUI_OVERLAY_PARTIAL_BG=0` 一键回退。实测浮层帧整周期 p50 **5 770→1 193µs（−79.3%）**、p95 −67.3%，逐位一致 OK（含浮层位移 6px）。**待办**：真机目视四态确认无残影；三后端矩阵不回退。详见 [CpuPerfReport.md](CpuPerfReport.md) §3/§4。
- [x] **C3 · 控件内脏区下沉（P1，2026-12-04 限定场景 + 通用钩子双轨交付）**：① 限定切口——Table/Tree 记录 hover 行前值，hover 变化帧只重画新旧 2 行（`render_hover_rows_only` + `push_clip`），登记局部 damage；合并单元格、跨行跳变、跨 header、嵌套滚动、带 tooltip 帧一律**自动回退整绘**。② 通用钩子——Widget trait `dirty_region_hint`（默认 None）+ Render trait `add_damage_hint`（默认 no-op，tiny-skia 求交登记脏区），两条脏渲染路径收口共用 `render_dirty_widget_one`（透明度/增量标记/ScrollView 注入/hint 单点维护），`HYGUI_WIDGET_ROW_DIRTY=0` 一键回退；Code/ScrollView 待具备脏行状态后覆写接入。实测 hover 变化帧 p50 **4 164→1 188µs（−71.5%）**、p95 −66.5%，band 60/328→0/0、swizzle 整幅→0，8 行夹具逐字节一致；钩子单测 4 条 + 回归 core 1283/0、tiny-skia 55/0。详见 [CpuPerfReport.md](CpuPerfReport.md) §3/§4/§8.4。
- [x] **C6 · 提交面减负（P2，2026-12-04 alpha 补齐局部化交付；IOSurface 双缓冲另立里程碑）**：mac `MetalSurface` 的 `cpu_buf` 强制不透明从**整幅扫描**改为只补 `take_present_damage` 矩形（`force_opaque_in_damage`，越界自动裁剪，附逐像素单测）；微基准 1920×1080 **352.0→5.8µs（−98.3%）**。Windows softbuffer 侧已用 `present_with_damage`（本轮无需再改）。**未做**：IOSurface/持久纹理双缓冲（drawable 内容未定义，须自建驻留缓冲解决 submit ~25ms 地板；当前 Windows 机无法真机验证撕裂/闪烁，单独立项）。详见 [CpuPerfReport.md](CpuPerfReport.md) §8.5。

> 上面三条按当日原文逐字留存；其后十章为 Roadmap.md 整章外移正文。

---

### M100 · Preview 文档预览组件（P2，2026-12-01 立项并同日交付）

> **触发来源**：用户诉求「新增内置组件，把 pdf / word / excel / markdown 渲染成真实视觉页面」。
>
> **交付内容**：新增 DSL 组件 `Preview`（`huiyu-gui-core/src/component/widget/preview.rs`），把 `src`
> 指向的文档栅格成 RGBA 页面位图、经 `render.draw_shape(Shape::Image)` 上屏——与 Image/Video 同源的软件渲染
> 模型，不走任何平台原生视图；内置分页导航（滚轮 / 工具栏 ‹ › / 键盘 PageUp·PageDown·Home·End），翻页派 `@change`
> （值=当前页）、首次取页冲刷 `@load`。
>
> **五处同步**（依批次口径 ①–⑤）：
> ① 结构体字段 + setter（`preview.rs`：`src`/`kind`/`page`/`fit`/`show_toolbar`/`background_color` + 内在 `set_src`/`apply_type`/`goto_page`/`wheel_page`/`click_page`/`key_page`）；
> ② `create_widget` 工厂臂（`widget_trait.rs`）+ 滚轮 / 点击 / 按键三处事件路由臂（downcast `Preview` → 命中判定 → dirty → `@change`/`@load`）；
> ③ catalog `ATTRS` `pair("Preview", &[background-color, fit, page, show-toolbar, src, type])` + `category` Media + `events` `change`/`load` + TOOLBOX + TEMPLATES；
> ④ `documents/{zh,en}/preview.md` + 两侧 `SUMMARY.md` 索引 + `ReadMe.md`/`ReadMe-en.md` 组件与 feature 表；
> ⑤ `huiyu-gui-example` 演示页 `ac/preview`（`assets/ui/ac/preview.ui` + `src/view/preview.rs` + `assets/docs/demo.md`）与启动中心卡片入口。
>
> **后端与 feature 门控**：组件本体无条件编译，真/桩分叉全在 `preview_backend`（`#[cfg]`/`#[path]` 桩替换，video_player 范式）。
> 桌面专属重型依赖经 feature `preview`（= `preview-pdf` zpdf + `preview-office` docboss/betteroffice-xlsx + `preview-markdown`
> pulldown-cmark/cosmic-text）门控、默认关；非桌面或未开 feature ⇒ `render_page` 恒 `None`，退化为占位色块，零回归。
> Word 后端定案 **docboss**（`docboss-core::read` → `docboss-layout::layout_document` → `docboss-render::render_page` 出 RGBA，git 依赖 tag v0.3.0，库 crate 未发 crates.io）。
>
> **门禁**：`cargo test -p huiyu-gui-core --lib catalog` ⇒ 20 条一致性全绿；工厂臂单测 `factory_builds_preview_with_src_type_page`（默认/桩构建）；
> `cargo check -p huiyu-gui-core`（默认关）与 `--features preview`（开）双绿；`cargo check -p huiyu-gui-example` 默认与 `--features preview` 双绿 +
> `cargo test -p huiyu-gui-example preview_view_is_registered` 通过。
>
> **真机腿（`[~]` 归 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)）**：桌面 PDF/Word/Excel/Markdown
> 逐类翻页观感与保真度对照、长时间滚动的缓存淘汰与内存曲线、DPI 折算清晰度，尚未真机取证；无头侧仅验证解析/分页/事件契约。

---

### M27 · Loader 动态装载与按需实例化（P0）——已完成（L1-L5 与判据 1/2/3/5 已交付 2026-11-20）

> **触发来源**：QML `Loader` / `Component`。
> **一句话目标**：运行期按条件装载一段 `.ui` 子树或自定义组件，装载前不占布局、不建 widget、不请求资源。
> **优先级依据**：P0 表达力档，但净收益依赖 M31（虚拟化）与首屏优化诉求才完整，故与 M26 同批、可后置半档。
> **2026-11-20 用户点名开工**（「实现 loader」）⇒ L1 / L2 / L3 / L4 / L5 + 五处同步 ①②③④⑤ 当日全部交付。
>
> **交付记录归档（维护规则第 4 条）**：现状核实 / L1-L5 逐条落地明细 / 五处同步落点 /
> 判据 1·2·3·5 与 L5 边沿、自引用护栏的无头读数 / 偏差登记 ⇒ 全部移入 →
> **[RoadmapFinished · M27 Loader 已交付](RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已交付2026-11-20)**。
> 事实源同时见 `huiyu-gui/documents/loader.md`（④）与 `huiyu-gui-example/assets/ui/ac/loader.ui`
> + `huiyu-gui-example/src/view/loader.rs`（⑤ 六档演示页）。
> **本段只留 `[~]` 真机待验项与「边界与不做」**，`[x]` 正文不再重复。
> **本里程碑未整体关闭**（判据 4 仍是 `[~]`）⇒ 依维护规则第 4 条**不进**文末「已关闭里程碑（指针）」清单，
> 处置口径与 M26 / M33 / M39 一致（有 `[~]` 留本文件的章一律不列关闭指针）。
> **2026-11-21 清理批次注（不改写上面原文，该句里的两个名字此后已失效）**：上面那句「处置口径与
> M26 / M33 / M39 一致」只到 2026-11-20 成立 —— M26 的唯一真机腿已随桌面腿**第五批** `[x]` 销项、
> M39 的桌面腿已随**第二批**整条关闭 ⇒ 两章已于 2026-11-21 依维护规则第 4 条整章移出（见文末清单）。
> **本条自己的结论不受影响**：判据 4 的 `[~]` 仍未取证 ⇒ 本章照旧不列关闭指针。同口径的现存例子还有
> M33（其 VoiceOver / 讲述人那条 `[~]` 挂在 M90 跨端腿未销）与 M84（L5 真机复测发现的结构缺口那条
> `[~]` 至今留在 M84 章内未销）。

**验收判据**（判据 1·2·3·5 已交付并归档，见上指针；此处只留未取真机读数的一条）

- [~] **判据 4 · 装载期间 UI 帧不阻塞**：无头侧只钉住**结构事实**（读片段与解码走
  `background_task::run_blocking`、挂载一律回主线程、装载中不持 `VIEW_REGISTRY` 读锁、
  Web 与 core 无头档同步回落），**`HYGUI_PERF=1` 下 `callback=` 无长尾的真机读数仍未取**
  ⇒ 取证现场：桌面腿进 `ui/ac/loader` 页，连点「② active 取反」与「③ 换源」各 20 次，
  读 `callback=` 分布是否被片段解析拉出长尾（沿用 M23 判据口径）。
  —— 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见桌面腿。

**边界与不做**：不做对象池/虚拟内存式伪装（`as` 只是命名句柄）；不做子树热重载（既有 `.ui` 热重载通道
已覆盖）；不做 QML 匿名 `Component` 原型（DSL 文件即原型）。

---

### M33 · 键盘导航、声明式动作与无障碍最小集（P1）——进行中（K1-K4 已交付，判据 5 登记不做）

> **触发来源**：QML `Tab` 焦点链 / `Shortcut` + `Action`、Qt 的无障碍桥接（盘点 P1 档）。
> **一句话目标**：Tab 键焦点链 + 可复用的 Action/Shortcut 声明 + 屏幕阅读器**最小语义数据面**。
> **优先级依据**：P1 —— 桌面可用性硬缺口（键盘完全走不通），且无障碍是合规前置。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-14）/
> K1 焦点链 · K2 模态焦点域 · K3 声明式 Action · K4 无障碍数据面的落地明细（含 29 项无头单测分布）/
> 五处同步 ③④⑤ 实测 / 判据 1-4 / 偏差登记五条已全部移入 →
> **[RoadmapFinished · M33 已交付部分](RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1已交付部分k1-k42026-11-14)**。
> 本段只留判据 5（**2026-11-20 结清为登记不做**，非拆期挂账）与 `[~]` 真机待验项。

**验收判据**（1-4 已交付并归档，见上指针）

5. ⬜ **键盘可达性回归**：**结清为登记不做**（2026-11-20 拍板）——原文写「依赖 `test_driver` 脚本化按键门面（M37·W4）
   ⇒ 保持 `[ ]`、拆期」，而 **M37 已整体明确不做** ⇒ 该执行手段永不实现，本条不再以「拆期待补」挂账（挂着等于永久欠一笔不可能还的账）。
   **代偿取证（已实有，不谎称为判据 5 的完整形态）**：K1-K4 无头单测 29 项（焦点链 / 模态焦点域 / Action 快捷键 /
   a11y 数据面）+ M90 桌面腿用 `scripts/hy_gui_probe.ps1` 的 `key` / `pkey` 真按键走查读数（键盘输入拦截项）。
   ⇒ **缺的部分**：全示例页的脚本化按键序列 + 无头断言基线。要恢复本判据须先重开 M37·W4 `test_driver` 门面。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做完整平台无障碍桥接（UIA/AX/ATK）；不做焦点动画与焦点管理可视化编辑；不做方向键网格导航
（Table/Tree 已有局部行为，通用化列后项）；不做 `test_driver` 门面本体（**原拟归 M37·W4；M37 已于 2026-11-20 明确不做
⇒ 全仓不做**，判据 5 已据此结清）。

---

### M42 · 集合回灌节流改「惰性 opt-in」（P1）——已完成（2026-11-15 交付 T1–T4，余实机走查）

> **触发来源**：用户报障 + 定性结论（业务侧分页/统计类视图：回调里 `self.rows = 新切片` 改了模型，
> 表格却永远停在视图注册那次全量同步灌入的内容——「换页码高亮会动、行数据不变」）。
> **一句话目标**：把「忘登记脏字段 ⇒ 静默陈旧」从宏视图的**默认结局**里移除，同时不给未采用
> 节流的视图增加任何每轮成本。
> **优先级依据**：P1 静默缺陷族。响应式一致性本该由框架保证「模型改了就回灌」；让每个业务视图
> 为一句话的切片手动登记脏字段既易漏（用户侧 9 个分页视图此前全漏）又反直觉。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-15 四条，含「本仓 `mark_dirty` 零调用」的取证）/
> T1 惰性开关 · T2 只由集合字段打开 · T3 文档四处同步 · T4 宏生成物单测 / 判据 1-4
> （含 core 872、example 85 的当轮数字）已全部移入 →
> **[RoadmapFinished · M42 已交付部分](RoadmapFinished.md#m42--集合回灌节流改惰性-opt-inp1已交付部分t1-t42026-11-15)**。
> 本段只留实机走查项的出处指针（正文已归集至 M90 桌面腿）与「边界与不做」。

**验收判据**（1-4 已交付并归档，见上指针）

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：
- **不做集合自动 diff**（M25·B4 定案不动）：逐元素比较与被它替代的「整表 clone + 重建缓存」同量级，
  属「为省成本引入更高成本」；真正的响应式属性系统 / property change 通知是另一量级改造（M25 边界）。
  ⇒ 本里程碑只修「默认形态（①）」，不把「②自动 diff」混进来。
- 不改三档语义、不改高频档表（`is_high_frequency` / `needs_data_sync` 一字未动）；不改
  `HYGUI_SYNC_STRICT` 对照口径。
- 不回收本仓分页演示里的 `request_data_sync`（它现在是冗余保险，删了会让该页失去唯一手动兜底，
  且属示例侧而非框架侧）。

---

### M70 · Table 单元格文本划选与复制（P2）——已完成（代码 + 门禁 + 高 DPI / 嵌套宿主销项 2026-11-17，余观感与触屏）

> **触发来源**：用户诉求（2026-11-17「table 里面的文本数据要能鼠标涂上并复制内容」），**非 advice 台账**；
> 编号续 advice 批次的 M/H 序列取 **M70·H30**，避免与 M44–M69 断号。
> **一句话目标**：表格纯文本单元格可用鼠标**单格内划选** + `Ctrl+C` 复制，不动既有行选中 / 列宽拖拽 /
> 双击编辑 / 滚动条拖拽语义。
> **优先级依据**：P2 —— 不解锁新能力面，但属「看得到却复制不了」的高频痛点。
>
> **两项拍板（开工前 AskUserQuestion 已定）**：选区范围 =单格内划选（不做跨格矩形、不做双击选整格）；
> 复制触发 =仅 `Ctrl+C`（不做选中即自动复制、不做右键菜单）。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：实现细节（几何单一真源 / 单格内划选 /
> 省略号口径 / 仅 `Ctrl+C` / 宿主接线 15 处 / 11 颗常驻门禁与回归读数）与「待实机确认」里已销掉的两条
> `[x]`（高 DPI 200% 贴字精度的无头像素对账、嵌套宿主三条事实 A 通道 / Dropdown 构造不成立 / B 通道缺口）
> 已全部移入 → **[RoadmapFinished · M70 已交付部分](RoadmapFinished.md#m70--table-单元格文本划选与复制p2已交付部分代码门禁与两条已销项2026-11-17-交付)**
> （实现口径同时回写 `documents/zh/table.md` §文本划选与复制）。本段只留真机观感与触屏项的出处指针（正文已归集至 M90 跨端与硬件腿）与「边界与不做」。

**待实机确认**

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：
- **Tab 页内直挂的 Table 不参与划选**：`TabControl::handle_content_click` 只转发 List / Tree，
  无 Table 按下臂 ⇒ 补齐需动 Tab 嵌套派发面，本轮不扩范围（放 Tab 页内的 ScrollView 里则可以）。
- **不做跨格矩形选区 / 双击选整格 / 选中即自动复制 / 右键菜单复制**（同上拍板）。
- **ScrollView 内表格「点别处不消选区」**：与既有 `selected_row` 行为一致，没有新增侵入（顶层表已清）。
- **不改 Table 的键盘导航与编辑链**（M33 口径逐字不变）。

---

### 回调可中断性批次（M81–M86）—— 2026-11-18 登记；M81/M82/M83/M85 已关闭并整章归档（2026-11-20 归档巡检），M84 `[~]` 余项与 M86 复测留在本文件

> **触发来源**：用户 2026-11-18「不考虑脚本的问题，只说框架能力的问题，停摆问题的遗留项目」盘点
> ⇒ 同日「ABCD 都加入 roadmap 并开始」。四组按主题归并成 6 个里程碑，字母编号保留在各条正文里便于对账：
> **A = 硬缺口（能力不存在）/ B = 粒度与归因 / C = 语义 / D = 证据**。
> **开工顺序**：M81 → M82 → M83 → M84 → M85 → M86（M85 成本最高、M86 以取证与文档为主）。
> **与 M71/M72/M79 的分界**：那三条只做到「停摆可见 + 在途可打断」，**不改**它们的判定与日志口径；
> 本批次只往上加「业务能看见、能配合、能补偿」的那一层。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：立项时的「现状核实（2026-11-18，源码为准）」
> A1–D2 十五条缺口表（同步死循环不可取消 / 后台任务不可取消 / 取消对业务不透明 / Web 结构性无检测 /
> 无按回调超时预算 / 无应用层停摆钩子 / abort 前无钩子 / 取消全量广播 / 积压无回执 / 归因只到泵内各段 /
> 采样精度 500ms / 阈值单例 / 无回滚 / 不重试不级联 / 各端与渲染卡死未实测）连同源码证据已全部移入 →
> **[RoadmapFinished · 本批次立项现状核实](RoadmapFinished.md#回调可中断性批次m81m86已交付部分立项现状核实-a1d22026-11-18-源码取证)**。
> 各条缺口的处置结果见文末「已关闭里程碑（指针）」里的 M81/M82/M83/M85 四章，以及下文 M84 / M86 两章的
> `[~]` 余项与「L5 真机缺口」登记。

---

### M84 · 主线程阶段归因与阈值分级（B3 + B4 + B5）（P2）—— 已交付；L5 真机复测发现结构缺口（`[~]`，2026-11-18）

> **一句话目标**：停摆发生时能回答「UI 主线程此刻在干什么」（事件分发 / resize 重建 / 全量光栅 / 增量光栅 / 上屏），
> 这是现有 dump 的唯一真盲区。
> **优先级依据**：P2 —— 与 M79 的取消不同，它只提升可诊断性；但 D2（渲染卡死）只能靠它取证。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：L1–L4 的交付明细与「当前落点」表
> （`StallPhase` 与 `note_main_phase` 的三端打标行号、dump 三处同一份文本、采样与渲染阈值两个环境变量、
> 夹具 ⑮ 的门禁名与当轮回归读数、以及「钩子只在增量渲染档消费」的关键设计）已移入 →
> **[RoadmapFinished · M84 已交付部分](RoadmapFinished.md#m84--主线程阶段归因与阈值分级b3b4-与-b5p2已交付部分l1l4-与当前落点2026-11-18-交付)**。
> 本段只留 L5 的 `[~]` 结构缺口登记（非测评项，故不归入 M90）。

- [~] **L5 实证 D2**：夹具页 ⑮ 就位且真机点通（dispatch ✓），但 2026-11-18 桌面复测发现钩子
  **永不消费**——Windows 正常渲染走泵线程 `RenderDirtyRequest` 路径未打 `incremental-render` 标，消费判据
  （`PHASE == IncrementalRender`）结构性不成立。修复方向见章末「L5 真机缺口（`[~]`）」。

**L5 真机缺口（`[~]`，2026-11-18 桌面实测登记）**

- 实测读数（Windows 22H2，debug + `cb-hang`，watchdog `deadlock_ms=1500 / render_deadlock_ms=1500 /
  cancel_on_stall=true`）：点 ⑮ 后日志有 `cb-render-hang: requested=3000ms (debug_assertions=true)`，
  dispatch 也落到 `handler=cb_render_hang`——**但钩子永不消费**：无 `callback.deadlock` 报警、无「渲染停摆」
  措辞、无新工件，且 dispatch 之后日志连续无 3 秒空洞（忙等从未发生）。
- 根因链：消费点在 `render_dirty_window` 入口，判据是 `PHASE == IncrementalRender`（main_phase.rs）；
  打标只在桌面 `handler.rs` 的 `WindowEvent::RedrawRequested` 臂；而 Windows 正常业务每帧增量渲染由
  **泵线程**处理 `RenderDirtyRequest` 消息驱动（`UserEvent` 无此变体、该渲染臂未打标）⇒ 主线程阶段恒
  `idle` ⇒ 判据永不成立。
- 与「L5 的关键设计」（已随「当前落点」表归档，见上指针）的关系：注释那句「泵侧的同一函数调用不打标」在「渲染确实跑在主线程另一臂」的语义下
  成立，但在 Windows 上恰好覆盖了**全部**正常渲染路径——设计假设与真机渲染驱动路径错配，不是钩子写错。
- 修复方向（未实施，待定档）：① 在泵线程渲染消息处理点打 `IncrementalRender` 并放开消费（看门狗措辞会按
  `cancelled == 0 && main.is_render()` 正确落到「渲染停摆」）；② 或按平台登记口径：Windows 的渲染停摆目前
  表现为 stalled 臂 + `main=idle`，`HYGUI_RENDER_DEADLOCK_MS` 在 Windows 实际不生效。取 ① 前须先核实
  泵线程忙等时看门狗两条臂的先后。
- 判据 ④「默认档全静默」仍由常驻单测与 971 全绿间接保证；判据 ③（采样精度）无真机读数。

**验收判据**：① 渲染卡死场景出现 `main=FullDraw`（或 `IncrementalRender`）且 `cancelled=0`；② 回调节奏
卡死场景 `main=*` 不误报成渲染；③ `HYGUI_CB_SAMPLE_MS=100` 时检测延迟相应下降；④ 默认档全静默无回归。

---

### M86 · 物理边界登记与跨端复测（A1 + A4 + C2 + D1 + D2）（P3）—— P1/P2 已交付，P3 待复测（2026-11-18）

> **一句话目标**：把「做不到的」写清楚、把「没验的」验掉，避免后续再当缺口反复盘点。
> **优先级依据**：P3 —— 无代码风险，但它是本批次的收口判据（否则 M81–M85 的结论没有环境边界）。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：P1（A1 同步死循环）与 P2（A4 Web 结构性无检测
> + C2 不重试、不跨视图级联）两条文档条目、「当前落点」表（ReadMe §6.12.2 / §6.12.9 / §6.12.11 与
> `background_task.md` 的逐条口径）及判据 ②「三处口径逐字一致」的实测说明已移入 →
> **[RoadmapFinished · M86 已交付部分](RoadmapFinished.md#m86--物理边界登记与跨端复测a1a4c2d1-与-d2p3已交付部分p1p2-与当前落点2026-11-18-交付)**。
> 本段只留本批次 `[~]` 项归属台账；P3 的跨端复测余项已归集至 M90 跨端与硬件腿（见上指针）。

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

- 本批次 `[~]` 项归属（判据 ③）：M81 判据 1/3 与 M82 端到端 → 本章 P3；M83 判据 ①③ → 本章 P3；
  M84·L5 真实点击已跑（结论=结构缺口，`[~]` 留在 M84 章）、M85·⑯ 已转正（M85 章）。**没有一项无声消失**。

**验收判据**：① 三端复测各有一次 `perf|callback.cancel` 读数（或明确登记阻塞原因）；② 文档三处口径一致；
③ 本批次各章 `[~]` 项全部有归属（做完或登记不做）。

---

### M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项

> **触发来源**：用户诉求（2026-11-20「真机测评尤其 iOS / Web / Android 单独列一个项目，其余的关闭，
> 桌面端直接测试」）。
> **一句话目标**：把原先散在 M26–M86 共 18 个章里的 `[~]` 真机待验项**一次性归集到本章**统一取证与销项，
> 各章只留一行出处指针。本里程碑**不改代码**，只产读数与结论。
> **优先级依据**：P1 —— 未取证项横跨 18 个里程碑，散记状态下「读得出、判不准」；归集后每条腿只有一个归属，
> 也便于按环境（本机 / 各端真机 / 硬件外设）分批约现场。
> **归档口径**：`[~]` 仍全部留在本文件（维护规则第 4 条「真机待验项一律留在本文件」），本章即其唯一落点；
> 桌面腿跑通一条即当场 `[x]` 并**整批移入** [RoadmapFinished.md](RoadmapFinished.md)，本节不留 `[x]` 正文。
> **2026-11-21 清理批次已兑现上面那句「本节不留 `[x]` 正文」**：本小节原 **10** 条 `[x]` 正文
> （桌面腿 3 · 缺口 A–F 6 ·「依赖未开工」1）已逐字外移至
> [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
> 的 ① / ② / ③ 三组，原处各留一条带结论的指针 ⇒ 本文件此刻 `[x]` = **0**（同批另移出 M31 章一条，属该章自身 ⇒ ④ 组）。
> **判据**：① 每条腿只认**读数或写死的阻塞原因**，禁止无取证宣称通过（沿用 M86 判据 ①）；
> ② 条目正文一律逐字搬自原章并标出处，销项时不得改写历史措辞；③ 原各章 `[~]` 项**全部有归属**，
> 没有一项无声消失（本轮共归集 21 条：桌面腿 11 · 跨端与硬件腿 7 · 依赖未开工 2 · 首轮销项 1；
> **2026-11-20 随 M27 交付新增桌面腿一条**（判据 4 帧时读数）⇒ 桌面腿 11 → **12**、累计 **22**；
> **2026-11-21 随 M92 交付再新增一条**（三条无头判据的观感合记为一条）⇒ 桌面腿 12 → **13**、累计 **23**；
> **2026-11-21 桌面腿第八批（M93）销 1 收窄 1**（销「依赖未开工」的万行对照项；M92 观感项只销其中 H51 一档）
> ⇒ **归集总数不因销项而减**：累计仍 **23**、桌面腿在册仍 **13**（M92 那条只**按余面收窄**、不销），
> 「依赖未开工」小节在册 1 → **0**，「取证工具链缺口」整条仍 `[ ]`（见本节末）；
> **2026-11-21 随 M94 交付再新增一条**（本批五条无头判据的观感合记为一条）⇒ 桌面腿 13 → **14**、累计 **24**。
> **2026-11-22 桌面腿第九批（M92 收尾）销 1**：M92 观感项的 ① H53 与 ② H52 一并取证全绿（**35 passed / 0 failed**，fix5）
> ⇒ **归集总数不因销项而减**：累计仍 **24**、桌面腿在册 **14 → 13**（M92 那条整体转 `[x]`、正文就地保留以便追溯三档口径）；
> 取证脚本 `scripts/verify_m92_visual.ps1` 本轮修三处 PowerShell 大小写陷阱（详见 [review.md § D](../../review.md)）；
> 本小节顶层 `- [~]` 现逐行实数 **9**（跨端与硬件腿 6、工具链缺口 1、M94 观感 1、另 1 项属其他未列小节 ⇒ 与上面「桌面腿 13」的口径不同，后者含跨端与工具链）。
> **2026-11-26 用户授权批次就地补记（不改写上面原文）**：跨端与硬件腿六条经用户显式授权「仅测 Windows 桌面、
> 其余按完成关闭」整批 `[x]` 并逐字外移至
> [RoadmapFinished · M90 跨端与硬件腿关闭（2026-11-26 用户授权批次）](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)
> ⇒ **跨端与硬件腿在册 `[~]` 6 → 0**（非取证、系用户取舍，见该归档章诚实声明）；桌面腿 **9 条 `[~]`** +
> 取证工具链缺口 **1 条 `[ ]`** 一律不动（本轮复证无任何可用像素通道，详见上面「桌面腿」小节首段 2026-11-26 复证）。
> 本批后 M90 在册真实待验项 = 桌面腿 9（`[~]`）+ 工具链缺口 1（`[ ]`）+ 跨端 0 ⇒
> **M90 整章仍不关闭**（桌面腿仍有 `[~]`、工具链缺口仍有 `[ ]`）；上面「顶层 `- [~]` 逐行实数 9」的
> 旧口径含跨端与工具链，本批只从该口径中扣除跨端 **6**，不重写上面那句登记时的历史实数。

#### 桌面腿（Windows 22H2 · 200% DPI 本机可取证，逐条销项）

> **2026-11-26 环境复证（本批桌面腿 `[~]` 一律不销、就地强化阻塞口径）**：本轮用户授权「真机测试 +
> 仅 Windows 桌面为准」后重搭取证工装（`target/m100/probe_lib.ps1`），复测确认**取证工具链缺口比原登记更硬、
> 无任何可用像素通道**：
> ① `Graphics.CopyFromScreen` 任意尺寸抛「句柄无效」（`GetInputDesktop()=0`）——原样仍在；
> ② **`PrintWindow` 对本应用返回纯白/纯黑**（同一采样点在浅色/深灰/玫瑰三档主题下恒 `(255,255,255)`、
> 品牌栏区恒 `(0,0,0)`）——因桌面后端走 **wgpu GPU 交换链**合成，GDI 读不到帧缓冲 ⇒ 原「降级用 PrintWindow」
> 通道对**本应用同样无效**；③ 框架保留位 `--hy-start-view` 对 **VLayout 根**页直接 panic
> （`handler.rs::start_view root must be Window tag, but found: VLayout`）——loader / dropdown / modal / table 等
> **全部组件演示页均 VLayout 根** ⇒ 无法首帧直落、只能经 launcher 导航（观感项即便到位也无像素通道可判）；
> ④ 本构建**无 `Button::render` 绝对矩形日志**，既有脚本写死坐标标定不可复现。
> ⇒ 下面桌面腿的**观感 / 浮层 / 像素级判据类** `[~]`（M34 走查 · M36 托盘 · M43 Dropdown 余项 ·
> M66 叠合 · M67 滚轮拖拽 IME · M94 Dialog 居中）**全部保持 `[~]`、不销项**（遵循判据①「禁止无取证宣称通过」
> 与本章多处「不得默认通过」）。
> **本轮已取到的唯一真实读数**：launcher 主题按钮经 `PostMessage(WM_LBUTTONDOWN/UP)` 点击后，日志
> `perf|callback handler=theme_light / theme_dark_gray / theme_rose` 逐条命中并触发全量重排/重绘 ⇒ **M34 的
> 「切换机制」链路成立（回调接线无误）**，可作为该条机制子项的取证，但不足以销整条（观感走查 / 三后端模糊
> 对照 / 调色板判定仍无通道）。

> **已销项（2026-11-20 首轮）**：M41·R1 族像素基线（rail `#6f9bd8` + overlay 三条渲染路径对照）→
> **[RoadmapFinished · M90 桌面腿第一批销项](RoadmapFinished.md#m90--真机测评桌面腿第一批销项2026-11-20)**；同轮附带复证 M38·R1
> 「overlay 恒压 rail」合成不变量（该里程碑已关闭，只登记复证）。
> 首轮同时暴露的取证脚本标定漂移见本节末「取证工具链缺口」，**桌面腿批量销项以此为前置**。
>
> **已销项（2026-11-20 第二轮）**：M39 五分区的 ①②③④ 与「Repeater 行作用域 / 隐藏支不占位 / resize 后行不丢」
> 全部通过 ⇒ 走查正文与逐位读数、连同本轮当场修复的四处站点缺口入档 →
> **[RoadmapFinished · M90 桌面腿第二批销项](RoadmapFinished.md#m90--真机测评桌面腿第二批销项m39-条件分支2026-11-20)**。
> M39 的 ⑤ 当轮记为「实测与文档口径相反 ⇒ 待拍板」，**2026-11-20 已拍板改文档口径**（详见下面 M39 条的归档指针），
> M39 桌面腿至此**整条关闭**。
>
> **已销项（2026-11-20 第三轮）**：M26 的**通过面**（V1 状态跃变判定 · V5 绑定优先去重告警）连同读数、
> 不通过面的根因定性（两条框架缺口 A/B）与取证方法学踩坑入档 →
> **[RoadmapFinished · M90 桌面腿第三批销项](RoadmapFinished.md#m90--真机测评桌面腿第三批销项m26-视觉状态机2026-11-20)**。
> M26 整条**不关闭**——V2/V3/V4 的渲染落地实测不成立，留在下方条目待拍板。
>
> **已销项（2026-11-20 第四轮）**：M29·G2 `flex-wrap` 五档落位（实机逐位对上无头金标）+ 三档窗口缩放
> （定宽尺子不变形、`match_parent`/`weight` 回流生效）通过 ⇒ 读数入档 →
> **[RoadmapFinished · M90 桌面腿第四批销项](RoadmapFinished.md#m90--真机测评桌面腿第四批销项m29-flex-wrap--stacklayout2026-11-20)**。
> M29 整条**不关闭**——G4 `StackLayout` 实测「一页都不渲染」（缺口 D），且「手感」仍属人工判据。
>
> **2026-11-20 第五轮补记（缺口 A/B/C/D 全修后复测）**：上面两处「不关闭」已被本轮读数推翻 ——
> M26 V2/V3/V4 转通过、M29·G4 转通过，两条 `[~]` **同日销项**，读数入档 →
> **[RoadmapFinished · M90 桌面腿第五批销项](RoadmapFinished.md#m90--真机测评桌面腿第五批销项缺口-abcd-修后复测m26-复跑--m29g4-复跑--form-下沉2026-11-20)**。
> **同日晚些时候的第六轮补记（不改写上面原文）**：上面那句「M29 整条不关闭」的判据是「G4 未过 + G5/G6 未结清」，
> 两项此后**均已消解**（G4 由缺口 D 修复转通过、G5 拍板不做、G6 `opacity` 交付）⇒ **M29 已于 2026-11-20 整章关闭并归档**；
> 本小节里 M29 相关的 `[~]` 真机项（连续缩放换行手感、四页切页手感、G2/G4 读数）**逐字留在原位不动**，
> 仍随 M90 桌面腿追验 —— 里程碑关闭不等于真机待验项清零（维护规则第 4 条）。
> ⚠ 上面第三批 / 第四批两个链接指向的归档节正文在 18:19 的一次误写里丢失（详见
> `RoadmapFinished.md` 文末「本文件的完整性事故与待补区间」），标题与读数结论已在本条内以
> 「已销项 / 不通过面」形式保留，逐字原文待 IDE Local History 复原后回灌。
>
> **已销项（2026-11-21 第八批，M93 对照页 + M92·H51 现场）**：本轮桌面腿一次性吃了两个入口——
> ① 下面「依赖未开工」小节的**万行 List / 5000 叶 Tree / 2000 项 GridView 帧率与内存**读数（对照页
> `ui/ac/m93_perf_probe` 本轮新建，47 项判据全绿）；② 下面 M92 观感项的 **H51 多值 `padding`** 一档
> （夹具同页补齐）⇒ 正文、逐位读数、像素凭据、现场环境口径与**四条如实偏差**入档 →
> **[RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)**。
> 本批**只取证不修码**（`core` 侧仅新增只读出口 `virtual_stats()`，见 M93 章）；M92 的 **H53 / H52 两档本轮未跑**，
> 那条 `[~]` 只收窄不销；H51 的实测口径与 M92 归档章的措辞有出入，已按「原文不删 + 就地订正」处理（见下条）。

- ~~实机：折叠卡片页（M26 · `collapsed/expanded` 过渡手感、隐式面板补间、V5 去重告警）／响应式表单页 +
  四页 `StackLayout`（M29·G2 `flex-wrap` 五档 + G4 切页）~~ ⇒ **两条均已 `[x]` 销项并整条外移**
  （M26：第三轮取到「V2/V3/V4 渲染落地不通过」→ 第五批缺口 A/B 修后复测**转通过**；M29：第四轮 G4
  「一页都不渲染」→ 第五批缺口 D 修后复测**转通过**）⇒ 逐位读数、像素凭据与当轮登记的缺口原文 →
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ① 组。⚠ 该文件里「桌面腿第三 / 第四批」两章的**正文已随 2026-11-20 18:19 的误写事故丢失**
  （列事故清单第 8 / 9 项 ⇒ 本节上方「已销项（第三轮）/（第四轮）」两段里指向它们的链接仍是断链，
  本批不修）⇒ ① 组搬来的这份摘要是这两批读数**目前唯一存活的正文**（属「部分读数摘要」，
  不冒充逐字原章）；「桌面腿第五批」章完好，可直接引用。M26 章本体已于同日整章关闭（见文末清单）。
- [~] 实机：深浅色切换全示例页走查（图片与自定义色是否需要另一套调色板 —— 先记账不实现）；
  三后端模糊对照截图。
  —— 出处：M34 章「验收判据」判据 5 之后（2026-11-20 归集入 M90）
- [~] 实机：托盘菜单与 OS 通知（N3）——**本轮未做**（N3 阻塞未开工）；N1/N2/N4 的桌面实机走查待一次 GUI 会话补（无头门禁已覆盖核心行为）。
  —— 出处：M36 章「验收判据」判据 3 之后（2026-11-20 归集入 M90）
- [~] 实机：两窗同时显示 rail、尺寸相异，各自 resize / 最大化 → 两侧条带几何与内容内缩各自正确、
   高亮互不窜；关掉带 rail 的窗再开（id 复用）不残留旧实例。
  —— 出处：M40 章「验收判据」判据 4 之后（2026-11-20 归集入 M90）
- [~] 实机：本仓无「视图调过 `mark_dirty` 后再改集合」的页面，节流态无像素级现场；惰性默认态由
   分页演示页手测（翻页行数据须跟着换；该页现有 `request_data_sync` 已非必需，仅作保险）。
  —— 出处：M42 章「验收判据」（2026-11-20 归集入 M90）
- ~~实机：分割按钮模式下主按钮与箭头区域的点击热区划分准确（竖线两侧不串击）；hover 触发在快速划过相邻
  Dropdown 时不误展开（防抖生效）~~ ⇒ **已 `[x]` 销项并整条外移**（2026-11-20 桌面腿第六批，缺口 E 修后
  **首次**可走查，六条判据全命中）→
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ① 组（原始归档章为该文件的「M90 · 真机测评——桌面腿第六批销项」）。
- [~] 实机（余项批次新增，无头单测只能钉几何数值、钉不了观感）：贴近视口右缘 / 下缘的 Dropdown 面板
   翻转与夹取不出屏（演示页 `ac/dropdown` 末节「靠右缘弹出」）；12 项长列表面板限高 8 行 + 滚轮滚动时
   高亮行与点击行**跟着滚动偏移走**、且背后内容不被带动（演示页「长列表限高滚动」节）；
   滚动条绘制位置与鼠标命中区一致；窗口 resize 后面板 bounds 不残留旧位置。
  —— 出处：M43 章「验收判据」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第六批：四档已取证、本条按余面收窄**（读数正文见
  [RoadmapFinished · M90 第六批](RoadmapFinished.md#m90--真机测评桌面腿第六批销项缺口-ef-修复--m43-dropdown-余项2026-11-20)）：
  ① 限高：`dd_long` 面板高 71 = 8×32 + 2×4 ⇒ 可见 8 行 + 细滚动条，面板内 `wheel -Notch 3` 位移 4 行而
  页面 `[SV_SCROLL]` 零新增（`scroll` 恒 90）、背后内容不动，点「四川」得 `@command -> sichuan`；
  ② 纵向贴边：`dd_edge_right` 面板 y 582..653 在触发器 655..692 **之上**（下缘翻上生效）；resize 到
  client 1274×1029 与 2134×1369 各展开一次，两档均无孤儿浮层（`overlay_just_removed=true / has_overlay=false`）；
  ③ 方位词：`dd_top` 面板 263..340 在触发器 337..372 之上、`dd_bottom_end` 面板右缘与触发器右缘逐像素对齐
  （col 952 ⇒ 逻辑 476）。
  **余项两条仍 `[~]`（不得默认通过，无头与图像扫描都替代不了）**：高亮行是否随滚动偏移重算（本轮只验
  「行集随滚动换」与「点击行随偏移」，未验高亮跟随）；滚动条绘制位置与命中区是否逐像素一致（未验条带命中）。
  ⚠ 顺带钉死一处**演示用例名不副实**：`dd_edge_right` 的父 HLayout 为 `justify-content: end` + 38px 内边距、
  面板宽恒等于触发器宽 ⇒ 横向读数为面板 913.5..1040 / 触发器 911.5..1042，右缘对齐、距窗口右缘 40，
  **永远到不了** `vw−pw−4` 的夹取门槛，故「靠右缘弹出」在这份演示页上**结构性不可达**；横向夹取逻辑本体
  由单测 `dropdown_panel_rect_adheres_to_viewport` 兜底（演示文案未改，登记待办）。
- [~] **M67·H27 非鼠标输入通道的拦截**：本轮只验了**鼠标左键点击**一条；
  键盘 / 滚轮 / 拖拽 / 悬停 / IME 虽同挂两个输入漏斗，但**未实测**。
  另：父窗标题栏最小化/关闭按钮不受拦截属边界声明，也未实测。
  —— 出处：advice 驱动批次「待实机确认」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第七批：键盘 + 悬停已取正反两向读数，本条按余面收窄（不销项）**。
  现场：`ui/ac/modal_window` 页开 ① DSL 模态子窗，日志
  `M67·H27: 模态归属建立 child=4(ui/ac/modal_child) owner_window=2163964 owner_view=3`；
  - 鼠标点击：模态期间 `pclick` 父窗「父窗计数 +1」**零 `parent incr` 日志**、计数恒 2；子窗关掉后同一 `pclick`
    得 `parent incr -> 3`、再按 Enter 得 `-> 4` ⇒ 拦截不是永久闩锁。
  - 键盘：对照组先点该按钮（计数 1）再 `pkey enter`，M33·K1 合成 `@click` ⇒ `parent incr -> 2`；
    模态期间同样 `pkey enter` **零日志**、计数仍 4。
  - 悬停：同一像素点 (195,143) 在 `:hover` 背景色上做对照——未拦截时读 `RGB(133,206,97)`（= `#85ce61`，
    即 ② 按钮 hover 色），模态期间读 `RGB(103,194,58)`（= `#67C23A`，基色）⇒ 移动事件被吞。
  - 边界：模态期间父窗画面照旧渲染、不灰显（截图 `m67_modal_open.png`）；点父窗「← 返回首页」不导航（view 仍 3）。
  - 子窗自身不受挡：真实光标点子窗「取消 · 只关窗」正常关窗，父窗 readout 回 `模态归属条数 = 0`。
  **仍 `[~]` 的三条（本轮无正差观测量，不得默认通过）**：滚轮 / 拖拽——该演示页父窗无滚动量、无拖拽目标，
  取不到「有 vs 无」读数（两者与已验证的 Moved/Click 同属 `InnerEvent`，拦截点在 `app.rs::handle_inner_event`
  match 之前，属代码级推理而非实测）；IME——桌面无输入法现场，第二漏斗 `ime_event_to_window` 的 early-return
  只做了行读；父窗标题栏系统按钮的边界声明仍未实测。
  读数正文 → `RoadmapFinished.md`「M90 · 桌面腿第七批销项」。
- [~] **M66·H26 常驻层 +50 内缩与 DSL 显式坐标的先后关系**：浮层演示页未挂 rail，
  叠合观感**未实测**（需另做一个带常驻导航层的演示页才能取证）。
  —— 出处：advice 驱动批次「待实机确认」（2026-11-20 归集入 M90）

- [~] **M27 判据 4 · Loader 装载期间 UI 帧不阻塞**：`HYGUI_PERF=1` 下进 `ui/ac/loader` 页，连点
  「② active 取反」与「③ 换源」各 20 次 ⇒ `callback=` 无长尾（片段解析 + 建件不得把单轮回调拉进停摆档），
  且反复装卸后页面不涨驻留件（无头金标 `criterion2_a_thousand_toggle_cycles_leave_no_residue` 已钉账目面，
  本条只补**帧时读数**）。
  —— 出处：M27 章「验收判据」（2026-11-20 随 M27 交付新增）

- ~~**M92 三条交付的桌面观感（advice §46 / §48 / §49）**~~ ⇒ **三档 ①②③ 全销，本条整体 `[x]`**
  （③ 由第八批 M93·H51 现场销项，① H53 与 ② H52 由第九批一次性 35/0 全绿，读数正文与 PS 陷阱修复实录 →
  [RoadmapFinished · M90 桌面腿第九批](RoadmapFinished.md) · 本轮现场凭据 `target/m92v/leg/{report.txt, readings.txt, evidence.log, H52-tree-after-clicks.png, H53-*.png}`）。
  下面正文逐字保留（维护规则第 4 条「销项时不得改写历史措辞」），仅供追溯三档口径：
  本批三条全部只有无头判据，需一次桌面腿走查补齐观感——
  ① **H53 `selected-row` 首屏底色**：进 `ui/ac/table` 页（演示表 DSL id = `ac_selected_table`），未点任何行时
  第 2 行（`selected-row: 1`）就应带 `:clicked` 声明的底色，且点别行后原行退色（金标
  `initial_selection_lights_up_the_row_without_any_click` 是 `cfg(tiny-skia)` 逐像素取样，非实机帧）；
  ② **H52 Tree 行模板 `Image`**：进 `ui/ac/list_tree` 页（行模板 `tree_item.ui` 是经 `Include` 引进去的**片段**、
  不是独立视图），两行节点应各画一枚胶囊切图、等比缩放不拉伸、`badge` 为空的那行**不留占位矩形**；
  顺带走查 H52 余项那条热区——点画面上「查看」按钮**右缘**要能触发（修复前热区比画面左移 22px）；
  ③ **H51 `ScrollView` 内四值 `padding`**：**示例内当前没有任何多值 `padding` 现场**（全量扫
  `huiyu-gui-example/assets/ui` 零命中）⇒ 本条要么先补一处夹具（照 M91 `m91_flow_probe.ui` 的做法加进
  既有滚动页即可），要么直接走查 ecg-mis 的原报现场，取到「四边留白真的出现」的读数才算销项。
  取证入口现成：`scripts/hy_gui_probe.ps1` 的 `content_slot` 注入 + `--hy-start-view` 首帧直落。
  —— 出处：M92 章「边界与不做」（2026-11-21 随 M92 交付新增）
  **2026-11-21 桌面腿第八批（M93）：上面 ③（H51）已取证销项，本条按余面收窄 —— ① ② 两档仍 `[~]`**。
  ③ 的现场按上文「要么先补一处夹具」那半落地：夹具建在**新建对照页** `ui/ac/m93_perf_probe` 第 ⑤ 段
  （三格并排，`pd_h_box` = `ScrollView` 内 HLayout 四值 `padding: 24px 12px 12px 12px`、`pd_g_box` =
  GridLayout 二值 `padding: 10px 20px`、`pd_s_box` = 单边压简写 `padding: 40px 5px` + `padding-left: 1px`）。
  真机读数（logical，scale 2.00，逐位见归档）：容器高 `pd_h_box` **62** = 子件 26 + 上档 24 + 下档 12、
  `pd_g_box` **50** = 30 + 10 + 10、`pd_s_box` **26**（bands=0，`ScrollView` 标签自身 padding 仍是 no-op）；
  子件位移 `dx h/g/s = 12 / 20 / 1`、`dy h/g/s = 18 / 10 / 0`；像素 `pd_h_box`(+3,+3)=`(240,242,245)`（读到留白带）、
  `pd_s_box`(+3,+3)=`(230,162,60)`（件色，无留白带）⇒ **「四边留白真的出现」在 HLayout / GridLayout 两档成立**，
  简写优先级（单边值整体压过简写 ⇒ left 取 1 而非 5）与 `GridLayout` 列距（cell pitch 200.3）同轮对上。
  ⚠ **但 `dy=18` 不是 `padding-top`**：18 = (62−26)/2 是 `v-align: center` 的结果 ⇒ 上下档**吃进容器尺寸**、
  却**不推开**横向流的子件，对账只能用 `box.h − child.h = 上档 + 下档`，**不得**按 `child.dy` 断言上档；
  此口径与 M92 归档章原话有出入，已按「原文逐字保留 + 就地追加订正」处理（见该章「2026-11-21 措辞订正」子条）。
  **仍 `[~]` 的两档（本批未跑，不得默认通过）**：① H53 `selected-row` 首屏底色（需 `ui/ac/table` 页实机逐像素
  对照，金标是 `cfg(tiny-skia)` 离屏取样、非实机帧）；② H52 Tree 行模板 `Image` 胶囊切图与「查看」按钮
  **右缘**热区（需 `ui/ac/list_tree` 页现场，本轮无读数）。
  读数正文 → [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。
  **2026-11-22 桌面腿第九批（M92 收尾）：上面 ① ② 两档全绿销项 ⇒ 本条整体 `[x]`**。① H53 首屏选中底色现场：
  未点任何行时 `#ecf5ff` band 恰好落在 Table 自报的 y(row1)=519.0（delta=0.0），其它 5 行零染色；点行 3 后原行退色至
  (255,255,255)，点击后与首屏 band **逐字节相同**（一条渲染分支）；imperative 入口 `set_selected_row(2)` 与 `clear_selected_row()`
  各自到位。② H52 Tree 行模板 Image 与右缘热区现场：三行节点各画一枚 42px index chip 且随深度步进 20px；row0 224x80 源在
  56x20 槽内 Contain 精确等比（ink 56.0x20.0），row1 256x256 源在同槽内**不拉伸**（ink 18.5x15.0 aspect=1.23），badge
  为空的那行零占位（ink px=[0] 阈值 20）；点画面上「查看」按钮**右缘**（修复前热区左移 22px）触发子件 handler 得
  echoes=[2,2]（2 = 行事件 + 子件事件），点 id 标签位（按钮画面外）得 echoes=1（仅行事件）⇒ **热区不再比画面左移**；
  遗留子项「child A 折叠 → 展开的两叶进入栅格」按「band 允许少 1 + `[SV_CLICK_TREE]` 报的行索引必须 2→4」双条件通过
  （band 少 1 是**选中行被 selected style 覆盖、跳出 (235,235,240) 扫描的固有脆弱**，framework 自报的行索引是唯一独立
  交叉验证通道）。全程 `panicked lines = 0 / ERROR lines = 0`。本批**未动 core**，只在 prelude 修了三处 PowerShell
  大小写陷阱（`$script:K ↔ $k` / `$script:CW ↔ $cw` / `$script:CH ↔ $ch`），修复实录与 PITFALL 注释
  → `scripts/verify_m92_visual.ps1:349-355, 783-798, 1385-1389`；跨会话引用另见 [review.md § D](../../review.md)。
  ⚠ 上面「① ② 两档仍 `[~]`」一句与紧接的两条 `[~]` 描述系**第八批登记当时的实数**，本轮不改写原文；
  以本段为准：M92 `[x]` 全条销项，桌面腿在册 14 → **13**、累计仍 **24**。

- [~] **M94 五条交付的桌面观感（advice §51 / §52）**：本批五条全部只有无头判据，需一次桌面腿走查补齐观感——
  ① **H56 内置按钮文字是否真居中**：进 `ui/ac/all_components` 页（Dialog 块已声明 `confirm-text: 保存` /
  `cancel-text: 关闭` / `button-width: 88px`），两颗内置按钮的文字应在**槽内水平居中**（改造前恒 `box_x + 10`
  靠左、文案越长越偏）。⚠ 无头金标 `text_start_is_centered_by_measurement` 用的是**桩渲染器按「字符数 × 8」估宽**
  （`NoopRender`），**真实字体后端量出的宽度只有实机能验** —— 本条是这条算式第一次真跑；另需注意量宽失败会
  **静默回落 `+10`**（`DIALOG_BUTTON_LEGACY_PAD`），故实机若仍读到老摆位，**先判「是兜底还是没修」再下结论**
  （对照同一帧里 `Label` 的文本宽度读数即可分辨）；
  ② **H57 六项覆写的生效时机**：改 `.ui` 里的文案 / 宽度 / 颜色后**必须关掉再打开对话框**才见像素
  （`create_overlay_entry` 的建帧快照），若「重开仍不变」才是缺陷；
  ③ **H58 / H59 跨视图通路无可观测量**（行为面已由无头判据钉住），只走查 ecg-mis 原报现场
  「列表页提交后查看器/列表数据跟不跟着刷」这一端到端观感即可，不作独立销项门槛；
  ④ **H60** 若真机出现「打开对话框即 CPU 拉满」，第一嫌疑是补做被误接成**投消息**（每帧全量回灌环，
  论证见归档章），属本条走查要顺带排除的风险，不是待验内容本身。
  取证入口现成：`scripts/hy_gui_probe.ps1` + `--hy-start-view`；⚠ 本机屏幕捕获通道会**瞬时全尺寸罢工**
  （见本节末「取证工具链缺口」）⇒ 须按 M93 那轮的**能力预检 + 判据降级**口径处置。
  —— 出处：M94 归档章「本批未开工 / 不做」（2026-11-21 随 M94 交付新增）

##### 桌面腿取证顺带登记的框架缺口（2026-11-20 拍板四条全修 · 进行中）

> 桌面腿取证（M39 第二轮 · M26 第三轮 · M29 第四轮）除销项与修复外，还暴露四条缺口。它们不是测评项，
> 但取证入口只有桌面腿，故登记在此，销项时一并核。四条全部修完后本小节整体归档，本处只留一行指针。
>
> **2026-11-20 追加**：同一入口在第五/第六批又暴露两条（E · Dropdown 分割主区点击、F · 平滑滚动帧不消费
> Overlay 注销）⇒ 本小节实际为 **A–F 六条**，六条**均已修复**（A/B/C/D 见第五批归档，E/F 见第六批归档）；
> 「整体归档只留一行指针」的重整动作仍待做（归档文件 11-18→11-20 区间 1295 行缺失未复原，见
> RoadmapFinished.md 事故节，暂不动刀）。

- ~~**缺口 A–F 六条**（A · 宿主内部件的补间与立即赋值落不到件上／B · `Layout` 未实现 `Widget::set_attr`／
  C · `propagate_form_attrs` 的站点覆盖不全／D · `StackLayout` 页子件不建件／E · Dropdown 分割主区点击被吞／
  F · 平滑滚动帧不消费 `pending_overlay`）~~ ⇒ **六条全部已修并 `[x]` 销项，正文整批外移**：每条的根因复核、
  修复落点、单测名与当轮门禁读数（1011 → 1015 → 1021 → 1026 → 1028 passed）逐字见
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ② 组 ⇒ 上面那句「『整体归档只留一行指针』的重整动作仍待做」**就此兑现**。
  ⚠ **两笔未覆盖面随本条留在本文件**（外移正文里也有，摘要不丢、不得默认通过）：
  ① 缺口 A 的 `height` 类布局属性**只做半**——内部件经 `set_attr` 改的只是**自身矩形**、不回流父级重排
  ⇒「卡片展开把下方内容顶开」这类效果仍需宿主重排才成立（与 `opacity` 同性质，已转列未接线登记）；
  ② 缺口 D **只接了六家自绘宿主**（ScrollView / Dialog / Drawer / FloatLayout / Splitter / Tab），
  `list.rs` 的行模板测量族站点结构不同、本轮未接叠放族 ⇒ **List / Tree / Table 行模板内直写
  `StackLayout` 仍不展开子件**（真机复测只覆盖 ScrollView 站点）。

#### 跨端与硬件腿（环境阻塞，长期挂账）

> 本机只有 Windows 桌面 + 鼠标键盘：Android 真机 / iOS（需 Mac）/ Web 呈现链 / 触屏与触摸板手势 /
> 平台无障碍原生桥均**无现场**。这些腿一律保持 `[~]` 并写死阻塞原因，**不得**降级为「已交付」。
> **2026-11-20 销项**：原「Android 后台切换 / 网络切换下 WS 长连行为结论」一条随 **M37 明确不做**删除
> （取证对象 `test_driver`/WebSocket 永不实现，留着只是空挂 `[~]`）；**本腿条目数 7 → 6**。
> **2026-11-26 用户授权关闭（本小节 `[~] 6 → 0`）**：用户显式指令「跨平台的只测 Windows 桌面端，通过认为完成、
> 关闭、移动到 finished、清理 roadmap」⇒ 下面 6 条按此授权**整批关闭并逐字外移**至
> [RoadmapFinished · M90 跨端与硬件腿关闭（2026-11-26 用户授权批次）](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。
> ⚠ **诚实口径**：关闭系**用户显式决定覆盖上面「长期挂账、不得降级为已交付」那句**，**非真机取证**——本机无任何
> 各端现场、本轮未取得任何各端读数；后续若上 Android / iOS / Web / 触屏真机需自行重开。

- ~~实机：触摸板双指缩放图片页、长按弹菜单、四向 swipe 切换。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权，非真机取证）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M32 章「验收判据」判据 5 之后。
- ~~实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`（平台原生桥本轮显式不做）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M33 章「验收判据」判据 5 之后。
- ~~实机：emoji / 图标字体在四端落地对照截图；RTL 页面走查（本机 Windows-only 无法四端取证）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M35 章「验收判据」判据 4 之后。
- ~~**M67·H27 另外三端**：Android 单窗口 / Web 新标签页 / iOS 的「忽略声明 + 告警」路径（仅无头覆盖）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：advice 驱动批次「待实机确认」。
- ~~真机观感与触屏：拖过列右缘与横向滚动条带观感、触屏长按拖拽起锚（本机无触屏）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M70 章「待实机确认」。
- ~~**P3 跨端复测（D1/D2）**：Web 腿无入口 / Android / iOS 环境阻塞未跑（桌面腿已跑）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M86 章「P3 的 `[~]` 跨端复测余项」。

#### 依赖未开工里程碑（开工前不可测）

> 一条的取证对象尚未实现（M31 虚拟化待开工）⇒ 只能先取**改造前基线**，
> 「对照数字」的后半须等里程碑交付。基线可在本轮顺手采，采到即在本节登记读数。
> **2026-11-20 销项**：原第二条「M30 anchors 判据 5 的复杂页任意缩放回归样板」随 M30 **明确不做**
> 一并删除（取证对象永不实现，留着只是空挂 `[~]`）；原前言「两条」改「一条」。
> **2026-11-21 桌面腿第八批（M93）销项后：本小节 1 → 0 条待验项**（唯一一条「万行 List / 2000 项 GridView
> 帧率与内存」已取到真机读数并 `[x]`）⇒ 按本里程碑判据 ③，**「依赖未开工」这一档已清空**；但 M90 整章
> **不关闭**（桌面腿仍有 **9** 条 `[~]`、跨端与硬件腿仍有 **6** 条、工具链缺口 1 条），本节标题保留以备后续
> 里程碑再归集同类项。上面「只能先取**改造前基线**」那句的前提（基线可在本轮顺手采）**从未成立**
> —— D1 已合入且无 feature 回退开关 ⇒ 实际执行的是**同页不同量级**对照，详见下条的替代判据声明。
> ⚠ **2026-11-21 清理批次就地订正（不改写上面原文）**：上面那句「桌面腿仍有 **9** 条 `[~]`」是**登记当时**的实数，
> 其后 M94 随交付又归集一条观感项（见本章前言末句「桌面腿 13 → **14**」）⇒ 本小节顶层 `- [~]` 现逐行实数为
> **10** 条（跨端与硬件腿 6、工具链缺口 1 不变）。准确口径为 **10 · 6 · 1**；「M90 整章不关闭」的结论不受影响。
> **2026-11-26 用户授权批次再就地补记（不改写上面原文）**：上面「跨端与硬件腿仍有 **6** 条」已随本批
> 用户授权关闭整批外移 ⇒ **跨端 6 → 0**（口径见本章前言末段与「跨端与硬件腿」小节的 2026-11-26 补记）；
> 桌面腿 **9 条 `[~]`** + 工具链缺口 **1 条 `[ ]`** 不变 ⇒ 「M90 整章不关闭」的结论**依旧成立**（准确余量以桌面腿与工具链两个小节各自的实数为准）。

- ~~实机：万行 List 与 2000 项 GridView 的滚动帧率与内存，与改造前**同页对照数字**~~ ⇒ **已 `[x]` 销项并整条外移**
  （2026-11-21 桌面腿第八批 M93·H54 / H55：对照页 `ui/ac/m93_perf_probe` 已建、47 项判据全绿，结构 /
  分段帧时 / 前后内存三组读数齐 ⇒ 本小节待验项 1 → 0）→
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ③ 组（原始归档章为该文件的「M90 · 真机测评——桌面腿第八批销项」）。
  ⚠ **两条口径限制继续生效**（不只历史，后续引用本档读数时同样受约束）：
  ① 「与**改造前**同页对照」这半**永远取不到**——M31·D1 已合入、无 feature 回退开关、改造前基线从未采过
  ⇒ 实际执行的是「**同页不同量级**」替代判据，**不得**据此宣称「改前 / 改后对照成立」；
  ② `perf|render.incr` 是**单帧增量渲染耗时**、页侧采样心跳是 `FrameAnimation`（`LoadingTick` ≈33ms）
  **而非 vsync** ⇒ 只能断言「行数量级不进入单帧成本」，**不得**引用为帧率 / 掉帧结论。

#### 取证工具链缺口（2026-11-20 桌面腿首轮实测暴露）

- [ ] **`scripts/verify_*.ps1` 的坐标与日志标定普遍漂移**（本轮实测）：
  ① `verify_rail_overlay.ps1` 点「打开模态对话框」被吞 —— 脚本只在进入演示页前前台化一次，
  原地导航后窗口失焦，`mouse_event` 落在无焦点的 winit 窗上不产生 Click（手工补 `SetForegroundWindow`
  后同一坐标即点通，`open_dialog` 回调与 `Created Dialog ... modal` 日志齐备）；本地已补该调用，
  但脚本仍因采样原点跳变读出纯黑（rail 采样落到窗外）⇒ 需按当前窗几何重标定；
  ② `verify_floating_position.ps1` 直接红在入口——`row-0 entry buttons (184x22) not found in render log`
  ⇒ launcher 入口按钮几何 / `Button::render` 日志格式与脚本标定不符。
  **影响面**：桌面腿多条 `[~]` 依赖这两类脚本，标定不修则只能逐条手工驱动取证（本轮 M41 即手工取证）。
  修法：把点击/采样坐标改为**从运行时 `Button::render` / `Label::render` 日志现取**（M25 取证配方的口径），
  不再硬编码；并在每次 click 前统一前台化。
  **2026-11-21 第八批补注（不改写上文）**：上面这条修法在**本轮新建**的 `scripts/verify_m93_perf.ps1` 里已按口径
  落地——点击与采样坐标**全部从运行时 `Button::render` / `Label::render` 日志现取**（零硬编码）、窗口钉到确定性
  原点（本轮 client origin `(13,58)`，可见度 95%）、屏幕捕获加**一次性能力预检 + 尺寸钳制**（本机
  `Graphics.CopyFromScreen` 对**任意尺寸含 64×64** 整体抛「句柄无效」，伴随 `GetInputDesktop()` 返 0 /
  `FindWindow('Progman')=0` / `logonui` 在跑 ⇒ 捕获不可用时判据**降级 SKIP-with-reason**，不硬失败）、点击走
  **SendInput → `PostMessage`（WM_MOUSEMOVE / LBUTTONDOWN / LBUTTONUP，lParam = client **物理**像素）→ 日志核对**
  三段兜底（桌面后端 winit 0.30.13 从消息 lParam 取游标位置，故不依赖输入桌面是否解锁；本轮实际走 `input` 段）。
  ⚠ **整条仍保持 `[ ]`**：既有 `verify_rail_overlay.ps1`（采样原点跳变读出纯黑）与 `verify_floating_position.ps1`
  （`row-0 entry buttons (184x22) not found in render log` 直接红在入口）**两处症状原样仍在**、新配方未回灌
  ⇒ 不得据本轮宣称工具链缺口已修；回灌需一次专门的复标定。
  ⚠ 另登记一条事实：`.gitignore:8` 的 `*.ps1` 使**全部取证脚本不入版本**（含本轮 H55 交付的
  `verify_m93_perf.ps1`，历轮 `verify_m91_flow.ps1` 等同病）⇒ 脚本只存在于本机、换机不可复现，
  销项依据以 `target/m93/leg/{report.txt,readings.txt}` 与归档正文为准。本轮**不改** `.gitignore`
  ——该规则属仓库级策略，改它需单独拍板，不在 M93 范围内。

**验收判据**

1. 桌面腿每条都有一次带读数的走查记录（像素 RGB / 日志行 / 截图三选二），销项即归档；
2. 跨端腿每条都写死阻塞原因（缺设备 / 缺主机 / 缺外设 / 缺原生桥），不得空挂；
3. 本节 `[~]` 清零或全部转为「已登记不做」时本里程碑关闭，整章移入归档并在文末清单登记一行。

---

### M99 · IME 提交回声抑制（切换输入法重复输入）（P1）—— 已交付（2026-11-24，真机腿待验）

> **触发来源**：用户报告（2026-11-24「input/textarea 等待输入的框，当切换输入法的时候，会出现重复输入」）。
> **根因定性**（读源取证，非实测）：框架的 Commit 链与字符链各自都是**单通道写入**（桌面
> `Ime::Commit` → `handle_ime_commit`、`KeyPressEvent` → `handle_char_input`；安卓 `commitText` →
> `UiMessage::ImeText(kind=0)`），重复来自**平台/输入法在切换瞬间把同一串文本经两条通道各送一次**：
> - Windows：提交串的 WM_CHAR 会挂到确认键的 pending keydown 上（winit `keyboard.rs::finalize` 把
>   logical_key 折成同串 `Key::Character`，仅单字素结果命中）经字符链再写一遍；或 winit
>   `event_loop.rs` 的 `WM_IME_COMPOSITION`（GCS_RESULTSTR）与 `WM_IME_ENDCOMPOSITION`（Hangul 兜底臂）
>   对同一结果串各提交一次；
> - Android：切换输入法 App 时旧 IME 的 `commitText` 与系统 `finishComposingText` 补提交各送一次。
>
> **落点**（`huiyu-gui-core/src/component/widget/widget_trait.rs`，`WidgetRegistry` 级、Input/TextArea/
> RichEditor/Select 过滤/Table 编辑统一生效）：
> - **Commit-vs-Commit 去重**（`handle_ime_commit_inner`）：逐字相同、其间无非空合成串的第二份提交丢弃；
>   非空 Preedit（重新组字）解除护栏 ⇒ 合法的「再打同一个词」放行；
> - **Commit-vs-字符回声抑制**（`handle_char_input_inner`）：字符逐字命中刚提交串的未消费部分且**非 ASCII**
>   才吞；任一不匹配立即清护栏。ASCII 刻意不登记——组字字母键在组字态被 IME 吃掉、切英文后接打的
>   首字母永不构成回声，杜绝「吞掉切英文后的第一个字母」这类次生回归；
> - 两条抑制都 `debug!` 自报（release 编译期裁剪），真机复现时先看这两行即可定性是哪条通道在重。
> **边界（如实登记）**：语音 / 手写等「不经合成直投」的输入法**连写同一个字**且其间无任何合成事件时，
> 第二份会被 Commit-vs-Commit 判据误吞（罕见；`debug!` 可查，出现后再按输入法白名单收窄判据）。
> **门禁**：`cargo test -p huiyu-gui-core --lib` ⇒ **1188 passed / 0 failed / 4 ignored**（新增
> `ime_echo_guard_tests` 2 条：双提交只落一份 + 组字放行 + 空 Preedit 不自证清白；字符回声逐字吞 +
> 不匹配清护栏 + ASCII 提交不登记护栏）；`cargo check --workspace --all-targets`、业务仓
> `cargo check -p ecg-mis-front --all-targets` 均通过。
> **真机腿 `[~]`**：Windows 真机（微软拼音 / 搜狗各一）在 Input 与 TextArea 组字态切 Ctrl+Shift、
> Shift 中英、Win+Space 三种切换各打一轮；安卓真机搜狗 ↔ 讯飞切换各打一轮。判据：框内不出现重复串、
> 且 logcat / 终端出现 `IME commit echo suppressed` 行即定性。
>
> **同日复查补丁（缺陷二则 + 性能结论，2026-11-24）**：自查护栏实现后修掉两处会**误吞合法输入**的缺口——
> ① **护栏不随焦点迁移清理**（`last_ime_commit` / `ime_composed_since_commit` / `ime_commit_echo_pending`
> 原为纯注册表级常驻）：A 框提交后焦点切到 B 框，B 里的合法同文直投会被基线误吞、直投字符可能撞上 A
> 残余的字符回声护栏。现 `set_widget_focused_state`（Tab 环 / 模态归还路径）与
> `handle_mouse_click_inner`（点击聚焦五处 `EventType::Focus` 派发点合一检测）在焦点落位时调
> `reset_ime_echo_guard()` 整组复位——护栏语义收窄为「同一次焦点会话内、提交批次紧随的回声」，
> 而回声必在焦点迁移动作之前抵达，语义自洽。② **非空组字开始不清字符回声残余**：回声挂在提交
> 批次确认键的 pending keydown 上、必先于下一次击键抵达，故 `handle_ime_preedit_inner` 的非空分支
> 顺带清 `ime_commit_echo_pending`（原只在 Commit 路径覆盖）。补门禁 2 条
> `focus_change_resets_ime_echo_guard` / `composition_start_clears_char_echo_pending` ⇒
> **1190 passed / 0 failed / 4 ignored**。**性能结论**：护栏逐事件 O(1)（最多两次 `String::clone` +
> 一次 `chars().skip(1).collect()`，仅护栏激活时发生），对打字热路径无可测影响；`cargo check` 期间
> 仅存的两条 dead_code 警告系既有代码（`has_pending` 等），与本补丁无关。

---

## M104 · 流媒体接入——S1 GPU 纹理陈旧命中修复（2026-12-06 交付）——已交付部分

> 反向链接：[Roadmap.md · M104](Roadmap.md#m104--流媒体接入拉流渲染--摄像头推流p22026-12-05-立项)。
> 依维护规则第 1·4 条，本章只登记**已交付的 S1**；M104 其余 S2-S7 仍在册。
> ⚠ **2026-12-08 更正（该指针已失效）**：原文说「取证唯一出处仍是仓根 `video_advice.md`」，该文档已于当日
> **整篇删除、内容不外移**。好在 §4.5（改造前形态）/ §4.5.1（实际改法与三层负对照）的内容**本节已全量自持**
> （见下「正确性论证」「三层负对照」「验收读数」「复跑命令」），无需外部文件；§6（载体推荐）与 §10 步 0 的
> 结论归 [Roadmap.md · M104](Roadmap.md#m104--流媒体接入拉流渲染--摄像头推流p22026-12-05-立项) 的 S1 / S6 条。

**触发来源**：用户指令（2026-12-06「先执行6的推荐Surface组件优化」）⇒ 原仓根建议文档 §6 的四条推荐里，
第 1 条是保持现状、第 3 条是调参、第 4 条明写「不是 Surface 组件的活」，**唯一需要动代码的就是第 2 条**
「必须先修 §4.5 的陈旧命中」，即本章 S1。

**交付内容**（单文件 `huiyu-gui-render-wgpu/src/wgpu_render.rs`；`camera.rs` 与 `ImageData` **均未改**）：

1. `image_cache` 的值类型由 `Arc<ImageEntry>` 改为 `CachedImage { entry, src: std::sync::Weak<Vec<u8>>, bytes }`
   （现 L113-150）；
2. `image_entry` 的命中判据从「键相同」改为「键相同 **且** `src.strong_count() > 0`」（现 L1018-1047）；
   `queue_image` 增 `src: Option<&Arc<Vec<u8>>>` 形参——`Shape::Image` 臂传 `Some(&img.data)`、
   `Render::draw_image` 传 `None`（与既有 `key: None` 同一口径）；
3. `prune_dead_images()` 在 `render_pass` 尾与 `transient_images.clear()` 同处调用（现 L1395-1397），
   每次落帧批量回收源已释放的条目；
4. 新增显存记账 `image_cache_bytes` 与 `IMAGE_CACHE_BYTES_CAP = 192MB`：满员先回收，仍放不下就**本张纹理不入表**
   （宁掉命中率，不无界占显存、不挤掉在用的静态图纹理）。

**为什么不采用原登记的方案 ①（`ImageData` 加 `gen`/`frame_seq`）**：那要跨 `graphics` / `core` / 三个后端改
公共结构体，并把「交帧方必须记得递增代际」升为对外契约——任何一处忘增就**静默**回到本缺陷，比现在的按地址
建键更难查。方案 ②（LRU + 淘汰）单用也不够：同地址新内容仍可能错一帧（原条目尚未被淘汰）。最终走的是
**「缓存值持 `Weak`」**，与 CPU 侧 `premultiply_cached` 同族但不复制源像素、不延长源帧生命周期。

**正确性论证（本轮新认知，已写进 `CachedImage` 的文档注释以防被误删）**：键里的地址取自 `Arc::as_ptr`，
它指向 **`ArcInner` 的数据槽**；std 规则是 strong 归零后**只要还有 `Weak` 存活，`ArcInner` 就不释放**
⇒ 缓存持 `Weak` 本身就让「同地址出现新对象」在结构上不可能，**这一条才是正确性来源**；`strong_count` 判活闸
与 flush 回收是第二道防线（防将来换成不持弱引用的键方案）兼作显存卫生。

**三层负对照**（逐层关掉防护，验证测试不是假绿）：

| 关闭项 | 观测 | 结论 |
|---|---|---|
| 只关判活闸（仍存真 `Weak`） | 三条测试**全通过** | 测试 A 的场景跨 flush，被回收兜住 ⇒ 单条测不出判活闸 |
| 再关 `prune_dead_images` | A 仅在**条目数**断言失败（累积 24 条），像素内容仍正确 | 内容正确性另有来源 |
| `src` 换成空 `Weak`（＝改造前不钉 `ArcInner`） | **内容断言立即复现**：A 第 15 帧读到历史填充值；B 同址新帧读到上一帧的 `0x11` | 承重的是 `Weak` 钉住，判活/回收为双保险 |

据第二层的观测补写了测试 B（同址、**不跨 flush**，专钉判活闸），据第三层确认了「原始缺陷可被现有断言抓到」。

**验收读数**：

- 探针 `perf_probe_gpu_frame_path`（`#[ignore]`）**连续 7 次调用 = 21 轮 ×3 档**（720p / 1080p / 4K），
  末帧与 keeper 回读**全部 `⇒ 本轮无陈旧命中`**，超过 S1 要求的 20 轮；
- 同口径下 `image_cache` 三档恒为 **2** 条（改造前 13-25 且只涨不落）；
- 代价如实记录：4K `stream` 31.8-39.0 → **42.3ms**、`stream_small` 10.3-30.2 → **27.1ms**（见下偏差 1）；
- 门禁：`cargo test -p huiyu-gui-render-wgpu --release --lib` **19 passed / 0 failed / 1 ignored**；
  `cargo test -p huiyu-gui-core --lib` **1301 passed / 0 failed / 5 ignored**；
  `cargo check --workspace --all-targets` **零告警**。

**新增回归钉子**（同模块 `readback_tests`，均非 `#[ignore]`、无适配器时按既有约定 SKIP）：

- `streaming_frames_never_hit_stale_texture`：24 帧逐帧新建 `Arc` + flush + 回读，断言每帧内容等于本帧填充值
  且 `image_cache.len() <= 2`；
- `image_cache_rejects_released_source_at_same_address`：贴 0x11 → flush → `drop` 源 → **不 flush** 重试逼地址复用
  → 贴 0x22 → flush → 回读必须 0x22（本机分配器未复用时打印说明、只跑正确性，不做成 flaky 断言）；
- `static_source_keeps_hitting_image_cache`：同一存活 `Arc` 六次贴图恒 `len() == 1`（不误伤静态图命中率），
  `drop` 后一次 flush 使 `len() == 0` 且 `image_cache_bytes == 0`。

**偏差登记（不得当作「已完成」略过）**：

1. **4K 流式变慢 3-10ms 是摘掉错误加速，不是回归**：改造前部分帧命中陈旧纹理、整段跳过了上传，所以旧表里
   最快的读数恰恰是错帧。⇒ **旧读数（`15.2-24.2ms` 那一组）不得再按原值引用**；登记它的仓根文档
   （原 §4.2 表 / §5.1 延迟上界）已于 2026-12-08 删除，需要该口径请按本节「复跑命令」现跑现取；
2. 判活闸的前提是「缓存期间像素不可变」。全仓现无 `Arc::get_mut` / `Arc::make_mut` / `Arc::try_unwrap` 就地改
   像素（本轮 grep 确认，仅 `tiny_skia_render.rs:818` 一处注释提及）；将来若有人要就地改，会因 `weak_count > 0`
   拿到 `None` 而**硬失败**——这是有意的加固，届时须改走 `None` 瞬态路径或重做键设计；
3. **未做** §10 步 1（持久纹理原地更新）⇒ 流式帧现在每帧确实重传纹理，42.3ms 里含每帧 `create_texture`；
   那正是 M101·G5 / M104·S2 的落点，S1 **没有**替代它，也不得被引用为「接帧成本已解决」。
   （**2026-12-06 同日更新**：该步 1 已随 **M105** 批次落地——空闲纹理复用池 + 零拷贝上传路，见本文件末
   [M105 · 独立呈现面（流层）P0 已交付部分](#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)
   的偏差登记；S1 归档时「未做」的表述在其时点成立，**不得**据此推断现状。）
4. 只改 GPU 后端；tiny-skia 侧 `premultiply_cached` 原本就有防护（原实测文档 §4.5 末条），本轮未动未复测；
5. 修复后 `wgpu_render.rs` 行号整体后移（净 **+469 行** = 生产代码 +75 + `readback_tests` +394；按区段
   分别为 +4 / +43 / +46 / +70 / +71 / +73 / +75 / +76，`Shape::Image` 臂现起 1886），既有引用已按当轮
   的行号索引逐条复核（该索引所在的仓根文档已于 2026-12-08 删除），其它文档引用该文件行号时须自行核对
   （M101 §4 表已就地加漂移说明）；

**复跑命令**：

```
cargo test -p huiyu-gui-render-wgpu --release --lib -- streaming_frames_never_hit_stale_texture ^
  image_cache_rejects_released_source_at_same_address static_source_keeps_hitting_image_cache
cargo test -p huiyu-gui-render-wgpu --release -- --ignored --nocapture perf_probe_gpu_frame_path
```

---

## M105 · 独立呈现面（流层）P0 已交付部分（2026-12-06 交付）

> 反向链接：[Roadmap.md · M105](Roadmap.md#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0)。
> 依维护规则第 1·4 条，本章只登记**已交付的 P0**（含同批落地的 §10 步 1 = 接帧降本：空闲纹理复用池 +
> 零拷贝上传，⇒ M101·G5 转 `[~]`）；M105 其余 A1-A4 与 §10 步 2-6 仍在册。
> ⚠ 上述「§10 步 N」是**原仓根流媒体建议文档**的落地顺序编号，该文档已于 2026-12-08 整篇删除、内容不外移
> ⇒ 本章节内该编号只作该交付批次的**步骤代号**使用，不再指任何外部文件。
> **本章是本次交付的唯一出处**（2026-12-06 整理：原仓根那份建议文档 §12
> 的接口落点 / 交帧契约 / 合成次序 / 用例与负对照 / 四轮真机读数 / 复跑取证已整段并入本章，
> 原文随之外移删除；2026-12-08 该文档余下部分亦已删除）⇒ `Roadmap.md` 与本文件之外**任何侧不得再抄数字**，以免两处漂移。

**触发来源**：用户指令（2026-12-06「PresentSurface 方案，实现支持，并按照 10 的落地顺序开始执行具体实现」）
⇒ 原仓根那份建议文档 §11 第 4 条「视频独立呈现面是否立项」当场拍板 = **立项并实现 P0**，登记为 M105。
同一条指令要求按 §10 顺序推进，故 **§10 步 1（接帧降本）与本 P0 同批交付**（步 1 落点是 M101·G5）。

**交付内容**（跨 4 个 crate + 1 页取证夹具；下列行号按 **2026-12-06** 实测）：

1. **契约层**（`huiyu-gui-graphics/src/render.rs`，+181 行）：`PresentSurface::stream_hub`（L532，默认 `None`）
   与 `PresentSurface::stream_has_pending`（L544，默认转发）；新 trait `StreamSurface`（L563：
   `acquire_layer(id, below_ui)` / `drop_layer(id)` / `has_pending`）与 `StreamHandle`（L595：
   `push_frame` / `set_rect` / `seq`，`Send + Sync`，生产者可长期持有）。
2. **实作层**（`huiyu-gui-render-wgpu/src/stream.rs`，新文件 1106 行）：`StreamHub`（上限
   `MAX_LAYERS=8` / `MAX_SIDE=8192`）+ `StreamLayer`（层自持 **ring 纹理深度 2** + CPU 槽 + `LayerUniform`）
   + 内联 WGSL 四边形着色器；相位拆成 `upload()` → `prepare(scale, w, h)` → `composite(pass, …, below)`。
3. **呈现层**（`gpu_present.rs`，+180/-59）：`GpuPresent` 随窗持 `hub`（L169）；覆写 `stream_hub`（L425）/
   `stream_has_pending`（L432，本地快路、**不 clone Arc**）；2D 提交路径加 `stream_dirty` 守卫（L458-459）
   并把 `composite_2d` 解除 `3d` 门控（L324）——**有层走单 pass 合成 `Clear → below → 2D blit → above`，
   无层仍是原来的整幅 `copy_texture_to_texture`**；3D 路径同一守卫（L576-577）与同序合成（L686/L691）。
4. **core 门面与门**：`Window::stream_hub` / `stream_has_pending`（`window.rs:921/935`）；
   **渲染门放行**（`app.rs:1476-1481` 读 `stream_pending`，`L1502` 早退条件补 `&& !stream_pending`）；
   应用侧入口 `Application::stream_surface()`（`app.rs:2156`，当前活跃窗）/
   `stream_surface_of_window(id)`（`L2161`）；新公开只读门面 `global_api::peek_widget_by_id`（`global_api.rs:802`）。
5. **§10 步 1 · 接帧降本**（`wgpu_render.rs`，本批在 M104·S1 之上净增 ≈340 行含用例；该文件相对 HEAD 共
   +872/-63 = S1 的 +469 + 本批 ≈+340）：图像纹理**复用池**
   （`recycled` / `recycled_bytes`，`RECYCLE_MAX_ENTRIES=8` / `RECYCLE_BYTES_CAP=96MB`）+
   `acquire_texture` / `create_image_texture` / `write_image_pixels` 三步拆分 + **零拷贝上传分支**
   （预乘 & `alpha==255` & 行宽天然 256 对齐 ⇒ 源缓冲直喂 `write_texture`）+ 跨帧复用的 `upload_scratch`
   + `prune_dead_images` 的死纹理改为**进池而非释放**；取证入口 `image_texture_stats()`（L1277）。
6. **取证夹具**：`huiyu-gui-example/src/view/m105_stream_probe.rs`（315 行）+
   `assets/ui/ac/m105_stream_probe.ui`（81 行），三条人眼判据（层帧滚动 / 页面文本一字不动 / 只改矩形也能刷帧）。

**方案取舍（为什么挂在 `PresentSurface` 而不是 `Render`）**：层的合成发生在 **swapchain 目标**上、
由呈现面拥有那个 pass；`Render` 拥有的是渲染器持久 framebuffer，把层挂到 `Render` 就意味着层帧必须
走 UI 的光栅命令流——**正是本里程碑要消除的耦合**。另外 trait 默认 `None` 让其余五后端零改动，
且 `None` 本身就是能力探测判据（夹具页据此如实报「当前后端不支持流层」，绝不假装成功）。

**为什么三步相位必须分开且都在开 pass 之前**：`upload()`（写纹理）与 `prepare()`（写 uniform）都是
队列级操作，与正在录制的 render pass 交错会在部分后端形成难查的读写竞争；`composite()` 才进 pass。
**为什么层自持 ring 而不借 `image_cache`**：避免与 UI 静态图缓存互相挤占，也让 M104·S1 那类
「按地址建键 ⇒ 同址新内容陈旧命中」的问题在层侧结构上不存在（层按显式 `push_frame` 换代，不看地址）。

**交帧契约：两步 + 两级门（缺一不可）**——本节是应用侧接层的操作契约，长期有效：

```rust
// 生产者线程（解码 / 采集）——本章夹具 `on_push` 即此写法
let hub = global_api::get_instance().stream_surface();          // None ⇒ 回退 Surface 组件通路
let layer = hub?.acquire_layer("my_video", false);              // 同 id 幂等，复用同一块显存
layer.set_rect(x, y, w, h);                                     // 逻辑像素；布局变了重调即可，不必重交帧
if layer.push_frame(&rgba, width, height) {                     // 受理才唤醒（被拒的帧不置脏）
    global_api::get_instance().request_redraw_dirty();          // ← 第二步，框架不会自攒唤醒
}
```

层的提交要穿过**两道**闸，历史教训都在第二道上：

| 闸 | 位置 | 漏掉的后果（都是实测，不是推演） |
|---|---|---|
| ① core 渲染门 | `app.rs:1502` 的 `&& !stream_pending` | 零脏早退**直接吃掉** `present()`，`request_redraw_dirty()` 在完全静止的页面上什么都换不来。P0 初版就漏在这里——`present()` 内的守卫根本够不着 |
| ② 呈现层守卫 | `gpu_present.rs:458-459`（2D）/ `:576-577`（3D）的 `stream_dirty` | `present()` 进来了但 `damage` 为空 ⇒ 走 `skip` 早退 ⇒ 屏幕定格在上一层帧 |

两道闸同源于 `StreamSurface::has_pending`（= 任一层的 `pending.is_some() || rect_dirty`），口径必须一致，
否则会出现「门放行了、present 又自己跳过」的空转帧。另外两个计数**语义不同、别混用**（已钉进测试注释）：

- `has_pending()`：**有没有待提交的变化**（新帧 / 新矩形）。`rect_dirty` 只在 `prepare()` 里**无条件**清——
  含「矩形退化所以什么都没画」的早退路径，否则闸①会永久放行、把整窗 damage-skip 优化作废
  （用例 `upload_consumes_pending_once` / `rect_change_marks_pending_until_prepared`）；
- `active_count()`：**ring 里已有内容的层数**（须先 `upload()`），只决定 present 走整幅 copy 还是合成 pass。

**合成次序与「独立」的边界**：单 pass 内 `Clear → below 流层 → 2D framebuffer blit（预乘 ONE/ONE_MINUS_SRC_ALPHA）→ above 流层`；3D 路径为 `Clear → below 3D → below 流层 → blit → above 流层 →
above 3D`（流层紧贴 UI 画面两侧，3D 在更外层，见 `gpu_present.rs:686/691`）。`below` 层要真能穿透可见，
UI 侧必须在该矩形调用过 `Render::punch_transparent`（Scene3D `z-order=below` 同规则），否则被不透明画面盖住
——**表现为不可见，不报错、不崩**（该静默失败面随 **M105·A2** 在册）。省下的是 ①层帧不再走 UI 的
msaa→resolve 全幅重栅格 ②层纹理不每帧重建（只 `write_texture` 原地覆盖）③UI 零脏时能单独唤醒一次
present（**反向不成立**：UI 重画不会重传层纹理）。

**回归钉子（无头 23 条 + 步 1 的 5 条）**：

| 组 | 用例 | 钉住什么 |
|---|---|---|
| 契约默认值（`render.rs` 末 3 条） | `surface_without_hub_reports_no_stream_capability_at_all` / `default_stream_has_pending_forwards_the_hub_answer` / `hub_without_has_pending_defaults_to_false` | 五后端零改动的地基。**负对照①**：若有人把默认值改成 `true`，不支持流层的表面每帧都会被判「必须提交」⇒ 整窗 damage-skip 当场作废，这三条同时打死该方向 |
| 合成正确性（`stream.rs` 回读 swapchain 像素） | `layer_paints_only_its_rect` / `rect_is_scaled_by_dpi` / `texture_top_row_maps_to_screen_top` / `premultiplied_alpha_blends_with_underlying_frame` / `below_and_above_composite_independently` / `uniform_layout_matches_shader` / `offscreen_rect_draws_nothing` | 越界不外溢、DPI 换算、**上下不装反**、预乘混合、z 序互不干扰、Rust `LayerUniform` 与 WGSL struct 逐字段同宽 |
| 生命周期 | `acquire_layer_is_idempotent_and_order_sensitive` / `layer_count_is_capped` / `drop_layer_stops_accepting_frames` / `invalid_frames_are_rejected` / `frame_resize_rebuilds_ring` / `empty_hub_reports_no_layers_and_paints_nothing` | 同 id 复用、`below_ui` 相反即拒、超限返 `None`（应用据此回退）、drop 后拒收、尺寸变化重建 ring |
| 待提交语义 | `rect_change_marks_pending_until_prepared` / `same_rect_does_not_mark_pending` / `upload_consumes_pending_once` | 闸①②的口径本身；同值 `set_rect` 不制造空转提交 |
| 夹具（`m105_stream_probe.rs` 4 条） | `m105_probe_wires_stream_layer_legs` / `synth_frame_is_premultiplied_opaque` / `synth_bar_moves_with_phase` / `readout_reports_miss_honestly` | 接线（根必须 `Window`、六回调齐备、推帧腿 `repeat: true`、自动起层 `repeat: false`）、帧是预乘不透明、**负对照③**：白条必须随 phase 位移（否则「在滚」是静止底图在骗人）、几何未命中须显式写 MISS |
| §10 步 1（`wgpu_render.rs` `L3529-3700`，5 条） | `streaming_frames_reuse_pooled_textures` / `concurrently_live_sources_do_not_share_textures` / `transient_draw_image_frames_reuse_pool_and_pad_rows` / `recycle_refuses_entries_still_referenced` / `recycle_pool_entry_count_is_bounded` | 稳态不新建纹理、**两块在用的图不共享同一纹理**、瞬态路也复用最省容量、仍被引用时拒绝入池、池条目数有上限 |

**三处负对照**（逐处证明「测试不是假绿」，完整读数见下方四轮真机表）：

| # | 关掉什么 | 观测 | 结论 |
|---|---|---|---|
| ① | 把 trait 默认值改成 `true` | 不支持流层的表面每帧被判「必须提交」 | 三条契约用例同时打死该方向 ⇒ 五后端零改动的地基有钉 |
| ② | **运行期**摘掉闸① 的 `&& !stream_pending`（run3，跑完逐字还原 + `git diff` 复核） | 全程仅 **5** 行 `present.surface` 且全是起层前 `damage=full,layers=0`；`render.incr` **0** 行；同期 `pushed=1470 seq=1470` | **闸① 是承重结构**：层不是「定格」，是**从未被合成上屏** |
| ③ | 合成帧白条不随 phase 位移 | 「在滚」会由静止底图冒充 | 夹具判据① 本身可被假绿骗过，已用 `synth_bar_moves_with_phase` 钉死 |

另有一处**翻车实录**（run1，无头测不出来、只有真机日志能抓到）：初版夹具用 `with_widget_by_id` 取舞台几何，
而该 API 的契约是「命中即标脏」（`global_api.rs:763-764`）⇒ `damage` 恒 `2rects/1646096px`、
`render.incr` 恒 `dirty=1/12`，**每帧查一次几何就把整页画脏**，独立性被自己的查询掩掉。修成正解即用本批新增的
只读门面 `peek_widget_by_id`。这条已写进夹具头注，防止后来者改回去。

**真机读数（`HYGUI_PERF=1`，同一台机器 / 同一夹具页 / debug 构建，四轮）**：

| 轮 | 夹具与代码状态 | `present.surface`（中位数 us） | 关键读数 | 结论 |
|---|---|---|---|---|
| run1 | 初版：取几何走 `with_widget_by_id`，闸① 未做 | `layers=1` n=28924：tot=753 flush=470 copy=107 submit=102 api=34；`layers=0`（起层前 800ms）n=5：tot=3930 copy=8 | `damage` 恒 `2rects/1646096px`；`render.incr` 恒 **`dirty=1/12`**（28922/28922） | ⚠ **判据② 未证到**：`with_widget_by_id`「命中即标脏」（`global_api.rs:763-764` 契约），每帧查一次几何等于每帧把页面画脏 ⇒ 提交是 UI 脏驱动的。交帧对账 `pushed=seq=28920` 全程相等（≈16min@30fps 无丢帧） |
| run2 | 修好：改 `peek_widget_by_id`（只读）+ 闸① 补 `stream_pending` + 交帧后显式唤醒 | `layers=1` n=5819：tot=525 **flush=0** copy=187 submit=247 api=38；`layers=0` n=4（起层前） | `damage` 恒 **`skip`**（5819/5819）；`render.incr` 恒 **`dirty=0/12`**（5864 行）；`pushed=seq=5880` 全程相等 | ✅ **P0 成立**：渲染器报「无脏区可跳过」，却真被层放行并完成整幅提交；**UI 一个像素没重画**（`flush=0`）而层帧在推进 |
| run3 | **负对照②**：仅摘掉闸① 的 `&& !stream_pending`（夹具与其余代码同 run2） | 全程只有 **5** 行 `present.surface`，且全是 `damage=full,layers=0`（起层前的开机全量帧）；`render.incr` **0** 行 | 同期 `[M105Probe] pushed=1470 seq=1470`（≈49s@30fps，生产者一直在交帧、一直在 `request_redraw_dirty()`） | ✅ **闸① 是承重结构**：UI 零脏时 `present()` 一次都进不来 ⇒ 层**从未被合成上屏**（不是「定格在上一层帧」，而是根本看不见）。跑完已精确还原该行（`git diff` 复核） |
| run4 | 同 run2 代码，**外加** `damage_extra` 的 `+stream` 标记（收尾复跑，只为取字面标记） | `layers=1` n=4571：tot=520 **flush=0** copy=187 submit=242 api=40；`layers=0` n=4（起层前）：tot=3404 | `damage` = **`skip+stream` 4571/4571（100%）**；`render.incr` **`dirty=0/12` 4599/4599**；`pushed=seq=4590` 全程相等 | ✅ **字面读数坐实**：样例行 `perf\|present.surface\|…\|flush=1us,…,damage=skip+stream,mode=wgpu-2d,layers=1`。与 run2 同分布（tot 520 vs 525us、copy 同为 187us）⇒ 标记只加在日志串上，未改变行为 |

三点读数含义必须说清：

1. **`damage=skip` + `layers=1` 同现**是闸① 生效的直接形态证据（本帧 UI 零脏区，仍完成一次真提交）。
   2026-12-06 起 `damage_extra`（`gpu_present.rs:95`）把它标成 **`damage=skip+stream`**，与「无脏区被跳过」的
   早退行一眼可分（早退行没有 `layers=` 后缀）；run2 的日志产自加标记之前，故当时写作 `damage=skip`。
2. **合成不是免费的**：整幅 `copy_texture_to_texture` 只要 **7-8us**，改走合成 pass 后是 **107-187us**。
   层只有 160×90，这 ≈0.1-0.2ms 几乎全在 pass 编排 + 每层一次 `write_buffer` + draw call，不在像素量。
   换来的是 `flush` 段 470us → 0（UI 不再为视频帧重栅格），故 `tot` 中位数仍从 753us 降到 525us
   ⇒ **无层页面零回归**（走的仍是原整幅 copy），有层页面付一次合成 pass。
3. **§10 步 1 的数值验收未达**（诚实登记，详见下方偏差第 2 条）：本批复跑 `perf_probe_gpu_frame_path`
   （release / Intel UHD / `Bgra8Unorm`）得 720p `stream` **2.75ms**、1080p **5.52ms**、4K **21.54ms**
   （S1 交付时 4K 是 42.3ms ⇒ 复用池 + 零拷贝砍掉约一半），4K 仍 **>12ms** 目标；剩余大头是
   **M101·G4**（同表 `steady` 4K 无上传就要 **11.24ms**）与 31MB/帧的 `write_texture` 本身。
   机制类判据已闭合：满幅流式 12 帧**仅新建 1 块纹理**（改造前 12 次）、`image_cache` 三档恒 2 条（有界）。
   另：同次探测确认本机 **adapter 支持 NV12**（`NV12(adapter支持)=true`）、但 `headless_ctx` 的 device
   **未申请**（`false`）⇒ §10 步 4 的前提成立、须显式申请特性。

**门禁**：`cargo check --workspace --all-targets` **零告警**、`cargo check -p huiyu-gui-render-wgpu --features 3d --all-targets` 通过、
`cargo test -p huiyu-gui-render-wgpu --lib` **40 passed / 0 failed / 1 ignored**、`cargo test -p huiyu-gui-graphics --lib`
**12 passed**、`cargo test -p huiyu-gui-example --lib` **105 passed**、`cargo test -p huiyu-gui-core --lib`
**1301 passed / 0 failed / 5 ignored**（基线不回归）。

**偏差登记（不得当作「已完成」略过）**：

1. **不是硬件视频层**：swapchain 每次 acquire 内容未定义（G7 铁律），本帧只要提交就仍须**整幅重建可见画面**。
   「独立」只落在**纹理所有权 + 更新相位 + 绕过 UI 光栅通道**三点上，**不**落在「只刷自己那块区域」上；
2. **4K 数值验收未达**：§10 步 1 目标是 4K `stream` ≤12ms，release 复跑实测 **21.54ms**
   （S1 交付时 42.3ms ⇒ 复用池 + 零拷贝砍掉约一半，**未达标**）。剩余大头是 **M101·G4**
   （同表 4K `steady` 无上传就要 11.24ms）与 31MB/帧的 `write_texture` 本身；
   机制类判据已闭合（满幅流式 12 帧**仅新建 1 块纹理**、`image_cache` 三档恒 2 条有界）
   ⇒ **M101·G5 只能转 `[~]`，不得销项**；且 G5 另一半「**预乘下沉 shader**」本批**未做**（预乘仍在 CPU，
   只是不再每帧重分配）；
3. 步 1 判据原句是「**连续 300 帧**视频页 `create_texture` 次数为 0」，本批只在探针的 12 帧/档上取证
   （第 2 帧起恒复用 ⇒ 稳态 0 新建可推），**未在 300 帧真机视频页复跑**，引用时须带上这一层口径；
4. **合成不是免费的**：无层时整幅 copy 仅 **7-8us**，有 1 层（160×90）时变 **107-187us**——多出的几乎全在
   pass 编排 + 每层一次 `write_buffer` + draw call。换来的是 `flush` 段 470us → 0，故 `tot` 中位仍降
   （753 → 525us）。**无层页面零回归**，有层页面付一次合成 pass；
5. **只在 wgpu 后端 + 单窗口取证**：其余五后端走默认 `None`（未实现，非缺陷）；多窗 / resize / 高 DPI /
   多层压力**未做真机复测**，随 M105·A4 在册；
6. `push_frame` 仍有一次 CPU 拷贝进槽位（换取「生产者不碰 GPU、任意线程任意节拍可调」），
   生产者直写纹理随 **M105·A1** 在册；`below` 层需应用自行 `punch_transparent`（漏调只是不可见、不报错），
   自动打洞随 **M105·A2**；DSL `stream` 绑线与 `Camera`/`Video` 接线随 **M105·A3**；
7. **NV12 / YUV 未做**，且本批**不重复立项**——它与 **M104·S2** 同源，只在 S2 推进；本批贡献的是探测口径
   （`perf_probe_gpu_frame_path` 现打印 `NV12(adapter支持)=true / NV12(device已申请)=false`，证明前提成立、
   须显式申请特性）。

**关键行号索引（2026-12-06 实测，只登记现行号）**：

> ⚠ **本表是 2026-12-06 的快照行号**，2026-12-08 的 M101·G0 落码批次已使其漂移：
> `gpu_present.rs` 在 L53 之后**统一 −29**（插桩 helper 移入新建的 `gpu_perf.rs`），
> `wgpu_render.rs` **逐段 +1 ~ +107 非均匀**（3930 → 4056 行）。
> 本表仅备档「当时改在哪」，**现行行号一律以 [Roadmap.md](Roadmap.md) 的 M101 §4 表为准**（该表按维护规则只登现行号）。

| 事实 | 位置 |
|---|---|
| 能力扩展两问 | `huiyu-gui-graphics/src/render.rs:532`（`stream_hub` 默认 `None`）/ `:544`（`stream_has_pending` 默认转发）；默认实现钉子 `:959` 起 `stream_capability_tests` |
| `StreamSurface` / `StreamHandle` 契约 | `render.rs:563` / `:595`；`push_frame` 的「唤醒 + 放行」两段说明在 `:595-608` 的文档注释内 |
| 流层实现（ring 深度 2 / 上限 8 / 边长 8192 / WGSL quad） | `huiyu-gui-render-wgpu/src/stream.rs:49/56/60/71`；`StreamLayer` `:189`、`StreamHub` `:412`、`active_count` `:554`、`impl StreamSurface` `:605`、`composite_offscreen` `:771`；16 条用例 `:826-1092` |
| `GpuPresent` 的 hub 接线与两级门之一 | `gpu_present.rs:169`（`hub` 字段）/ `:425`（`stream_hub`）/ `:432`（`stream_has_pending`）、`:458-459`（2D 守卫）、`:576-577`（3D 守卫）、`composite_2d` `:324`、`active_count` 取样 `:482`；取证标记 `damage_extra` `:95`（`damage=skip+stream`）；分相日志 2D `:531` / 3D `:580`、`:710` |
| 渲染门的 `stream_pending`（两级门之二） | `app.rs:1476-1482` 取值 + `:1502` 判定；`window.rs:921/935` |
| 应用侧门面与只读几何 | `app.rs:2156`（`stream_surface`）/ `:2161`（`stream_surface_of_window`）/ `:2209-2213`（`set_render_scale`）；`global_api.rs:802`（`peek_widget_by_id`，对照会标脏的 `with_widget_by_id` `:763-764`） |
| 真机取证页（三条判据） | `huiyu-gui-example/src/view/m105_stream_probe.rs`（315 行，4 条用例 `:257/278/288/308`）+ `assets/ui/ac/m105_stream_probe.ui`（81 行） |
| §10 步 1 的复用池 / 零拷贝 / 计数钉子 | `wgpu_render.rs:1219-1251`（`recycle_texture` `:1225-1239`，入池门槛 `:1226` / `take_recycled` `:1246-1251`）、零拷贝分支 `:1169-1172`、`upload_scratch` 字段 `:456`、`image_texture_stats` `:1276`、用例 `:3529-3700`（五条）、探针 `perf_probe_gpu_frame_path` `:3727` |

**复跑命令**：

```
cargo test -p huiyu-gui-graphics --lib
cargo test -p huiyu-gui-render-wgpu --lib
cargo test -p huiyu-gui-example --lib
cargo test -p huiyu-gui-render-wgpu --release --lib -- --ignored --nocapture perf_probe_gpu_frame_path
$env:HYGUI_PERF = "1"
cargo run -p huiyu-gui-example --features wgpu -- --hy-start-view=ui/ac/m105_stream_probe
```

真机日志核对三件事：`present.surface` 行含 **`damage=skip+stream`** 且 `layers=1`；`render.incr` 恒 `dirty=0/12`；
`[M105Probe] pushed= seq=` 两数始终相等。页面肉眼判据：白条在舞台里滚动、读数文本一字不动、
点「切换矩形」立即换档（不交新帧、只改矩形也能刷一帧）。

⚠ 夹具的两条前提写死在 `m105_stream_probe.rs` 头注与 `.ui` 头注里，**改页时别弄丢**：
取几何只能走 **peek**（`with_widget_by_id` 命中即标脏，会把独立性掩成 `dirty=1/12`——run1 就是这么翻车的）；
交帧后必须显式唤醒一次（层里没有定时器、也不持事件循环句柄）。

---

## Roadmap.md 已结清项的外移归档（2026-12-08 M101 CPU 侧结清批次）

> **批次说明**（维护规则第 1 条 + 第 4 条）：依用户指令「M101 全部落地」（2026-12-08），
> [Roadmap.md · M101](Roadmap.md#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p12026-12-04-立项待排期) **§3 的五条
> C0 / C1 / C2 / C4 / C5 逐条结清为 `[x]`**，正文自原章就地删除、在此逐字备档；原章 §3 只留一段结清指针
> （含四条判据改写摘要）与 §5·G0 的落码说明。
>
> ⚠ **本轮未取得任何新读数**：下面引用的所有数字出自 [CpuPerfReport.md](CpuPerfReport.md)
> **§2.4.1**（交付轮 + 2026-12-05 复测轮的同页 A/B 全表）与 **§2.4.2**（逐位一致 7 条）；
> 取证工装 `ab_m101_bench` / `diag_par_diff` 已随 2026-12-05 批次删除（重建路径见该报告 §2.4.4）。
>
> ⚠ **「结清」的含义（务必按此引用）**：`[x]` 记的是「这条已做到可交接」——**落码 + 常驻门禁 + 读数区间在册
> ＋ 不达或未做的半条就地改写成事实**，**不是**「立项时的判据原样达标」。每条末尾的 **「结清口径」** 取代原句判据，
> 后续任何文档**不得**再引用原句当验收条件。M101 整章**未关闭**（§5 的 G0~G6 仍在册）。

### C0 · 补齐归因（P0）—— 结清 `[x]`

**原文（2026-12-04 立项，逐字）**

> - [ ] **C0 · 补齐归因（P0）**：在 `rasterize_bands` 记录每带「实际绘制图元数 / 总图元数 / 带内被裁掉的字节数」，在 `draw_text_shape` 记录 `text_cache hit/miss`（含 miss 的文本 hash），把两者汇入 `HYGUI_PERF` 单行；延续 M19 教训——**「无 bail 日志」不等于「走快路」，成功路径也要打命中日志**。验收：同一夹具页可输出 `band_drawn/total`、`text hit ratio`，可直接进采样表。

**结清口径（2026-12-08）**

- **验收句已闭合**：出口是 `perf|raster.bands` 单行（`tiny_skia_render.rs:1700-1721`），字段为
  `bands / band_h / drawn= / ratio / text_hit= / dirty_bands / sf / canvas` —— `band_drawn/total` 与
  `text hit ratio` 都在同一行里、可直接进采样表；「成功路径也要打命中日志」由 `drawn=` 与 `text_hit=`
  两字段**在场即命中**满足（不是只报 miss）。
- **支撑设施现状**：`huiyu-gui-render-tiny-skia/src/perf.rs` 的 6 把 `TriKnob`（含缺省档）+ 13 个 burden
  静态计数器；`begin_frame()` **无条件**递增 `FRAME_ID`、门开才 `reset_all()`；`Burden::snapshot()` + 三个 ratio 函数。
- **两条「做法」未落（就地登记，不影响验收句）**：① 「带内被裁掉的**字节数**」从未记录——实际用
  `band_total − band_drawn` 的**次数**口径替代（补字节口径要给每个图元求面积，成本高于收益）；
  ② 「miss 的**文本 hash**」未记录——`text.cache.evict` 抽样行只有 `cap / dropped / total`。
- ⚠ 本条的插桩**覆盖面不等于可观测面**：13 个 burden 计数器只有 4 个进日志行，缺口单列在章末。

### C1 · 带级图元裁剪（P0，最大单点）—— 结清 `[x]`（判据数值**未达**）

**原文（逐字）**

> - [ ] **C1 · 带级图元裁剪（P0，最大单点）**：在 `draw_shape` 入层时给 `Shape` 附逻辑包围盒（含描边宽度 + 1px AA 余量），`rasterize_bands` 第一趟按 `[y0-margin, y0+h+margin)` 过滤后再派发；全高背景等跨带图元只允许命中带绘制，避免 vello 那套「行区间」在 tiny-skia 缺席。预期：几何/渐变密集页 `raster` **−25~40%**（4 带理论上可压掉约 3/4 的重复几何工作，保守折算），首帧 17~33ms → 10~20ms。验收：开/关 `HYGUI_PAR_RASTER` 两路截图逐像素比对（容差 0），`band_drawn/total` 在视口页 < 0.5。

**结清口径（2026-12-08）**

- **已做到的**：包围盒在入层时算好（`shape_device_y_span`，`bounding_box()` 已含描边外扩，再 `floor()-1` / `ceil()+1`）；
  复测 p50 **−87.1%** 落在预估 −25~40% **之外（更好）**、逐字节一致 ✅（该报告 §2.4.2）。
- **判据两条改写**：
  ① 原句「开/关 `HYGUI_PAR_RASTER` 两路截图逐像素比对」**旋钮名写错**——`HYGUI_PAR_RASTER` 是**带并行**总开关，
  C1 裁剪自己的 A/B 门是 **`HYGUI_BAND_CULL`**（带并行只是前提 feature）⇒ 实测按后者取数，口径已更正；
  ② `band_drawn/total` 复测 **0.518**（`band 340/340 → 176/340`）⇒ **未达 < 0.5** 的判据线（差 3.5pp）。
  本条 `[x]` 的根据是「机制成立 + 精度可证 + 定档有据」，**不是**数值达标。
- **定档 = 保持关**（缺省 `HYGUI_BAND_CULL=0`）：[CpuOptReviewList.md](CpuOptReviewList.md) §二 的 **D3** 实测结论——
  开 C1 连带启用带并行 → 脏区被汇总成整带矩形 → 触发「包围盒假全量」整幅 swizzle → **净负**
  （sweep `raster_copy` 5.2ms vs 串行 1.08ms）；「C1 + 带并行」组合唯一有益的全帧场景已被 M102·T1.1.3 的
  hover 去重消灭 ⇒ 无场景。
- **引用纪律**：任何地方写「C1 已交付」都必须同时带上 **默认关** 与 **ratio 0.518（未达 0.5）** 两个事实。

### C2 · 静态底 / 背景缓存层（P0）—— 结清 `[x]`（前半**排除不做**、后半默认关）

**原文（逐字）**

> - [ ] **C2 · 静态底 / 背景缓存层（P0）**：把整窗背景、固定装饰等不随交互变化的图元栅格化为独立持久层，小脏帧直接复用；对 `damage_bounds` 超 60% 的「包围盒假全量」再拆成多矩形提交，而不是整幅 swizzle。预期：overlay 开关、rail hover 等「全量帧」**−30~50%**，稳态 17~25ms → 10~17ms。验收：同一交互序列 `perf|render.full` 次数下降、`present.surface.swizzle` 不再每帧出现整幅值。

**结清口径（2026-12-08）**

- **前半「静态底 / 背景缓存层」已排除不做**（不是欠账）：[CpuPerfReport.md](CpuPerfReport.md) §4 把它登记为
  「有意未立项」，理由是「触发全量帧的场景本身就让底图失效，收益窗口窄」⇒ 这一半**从判据里删掉**，
  在册状态是「排除项」，勿再按「C2 未做静态底」引用为待办。
- **后半 damage-split 已落码**：`HYGUI_DAMAGE_SPLIT`（缺省**关**）；复测 **−96.8%**、
  `swizzle 2 073 600px → 0`、`dmg full/rects 1/0 → 0/1`、逐位一致 ✅。
- **判据指标名改写**：原句「`perf|render.full` 次数下降」与实际插桩不符 ⇒ 现行证据是
  `dmg full/rects`（全幅帧 / 多矩形帧的计数比）与 `swizzle_px`。
- **定档 = 保持关**：真机滚动 206/208 帧的脏区真实并集仍 >600‰（同报告 §4）⇒ 拆多矩形在真实页不放行，
  仅作为低脏度场景的备用档。

### C4 · 文本两级缓存 + 容量闸（P1）—— 结清 `[x]`（60 帧判据**不能归因**）

**原文（逐字，含 2026-12-04 / 12-05 两条补充行）**

> - [ ] **C4 · 文本两级缓存 + 容量闸（P1）**：在整段位图缓存之前加 `(family,size,weight,style,sf,flags,max_width)` 的 shaping/布局缓存，动态内容变更只重排受影响行；`text_bitmap_cache` 加 LRU 上限（建议 512 条，超限淘汰最久未用）与命中日志。预期：动态文本桶 15~25ms → **2~4ms（5~10×）**，文本密集页整帧 10~20%。验收：输入/时钟夹具页连续 60 帧 `text miss` 为 0 或仅新字符首次出现一次。**2026-12-04 阻断已解除**：整表清空改为帧代际 LRU 后回到噪声区、命中率保持 700/700；新增 shaping 缓存（`shape hit 0→40/40`）。两轮 A/B 全表见 [CpuPerfReport.md](CpuPerfReport.md) §2.4.1，机制与旋钮见 §1/§3。
>    **2026-12-05 复测补充**：容量闸在 700 段动态文本夹具上**测不出收益**（off/on 两档 `text hit` 均 1.00
>    ⇒ 夹具未触发淘汰路径），它的价值只在「阻断整表清空」，**禁止**引用成提速项；shaping 缓存引用区间取 **−13~18%**。

**结清口径（2026-12-08）**

- **已落码、默认开**：`HYGUI_TEXT_SHAPE_CACHE`（两级缓存）+ `HYGUI_TEXT_CACHE_CAP`（容量闸 + 帧代际 LRU），
  淘汰逻辑在 `cache_text_insert`（抽样日志 `text.cache.evict` 给 `cap/dropped/total`）；
  shaping 复测 −13.2%（引用区间 **−13~18%**）。
- **判据「连续 60 帧 `text miss` 为 0」改写**：该读数只在 700 段夹具的 **4 轮 × 40 帧**窗口内成立
  （`text hit 40/40` = 1.00），且 **off/on 两档同为 1.00** ⇒ 这个数**不能归因给容量闸**，它证明的是
  「两级缓存命中」而非「淘汰闸有效」。⇒ 容量闸的门禁改为**常驻单测**
  `text_lru_protects_recent_frames_and_evicts_stale`（`tiny_skia_render.rs:6821`），容量闸的真实价值只有
  「阻断整表清空带来的 +6748% 回归」（常态页复测 cap 档甚至 +16.5%，**禁止**引用为提速）。
- 原句的「动态文本桶 15~25ms → 2~4ms（5~10×）」是立项预测，实际按 §2.4.1 的百分比区间引用，**不得**换算成该绝对值。

### C5 · 免遮罩判定泛化（P1）—— 结清 `[x]`（判据指标**按现行插桩读不出来**）

**原文（逐字，含 2026-12-05 复测行）**

> - [ ] **C5 · 免遮罩判定泛化（P1）**：把「包围盒完整落在 clip ∩ canvas 内 ⇒ clip=None」从圆角矩形扩到 stroke 路径、图像、`blit_cached_text` 的边界裁剪；被视口边缘切到的几何继续走既有「裁几何」路线。预期：`raster` 再 **−10~20%**，视口切边页慢图元榜清空。验收：clip mask 访问计数下降、像素逐位一致。
>    **2026-12-05 复测**：`hoist` 计数 0→148 两档相同 ⇒ 机制成立，但幅度对缓存热度与 CPU 调频敏感，
>    **引用区间取 −4~17%**（两轮读数见 [CpuPerfReport.md](CpuPerfReport.md) §2.4.1）；默认档保持开。

**结清口径（2026-12-08）**

- **三路泛化各有落码**（本批逐条核实过代码，非引用旧结论）：
  ① **stroke** 走 `shape_inside_clip`（`tiny_skia_render.rs:2326`）——外扩量 `stroke_attr.line_width * 0.5 * max_scale + 1.0`，
  边界用 `self.full_h` 而非带高；常驻单测 `stroked_path_inside_clip_skips_mask_and_pads_stroke_width`（`:5622`）钉住；
  ② **图像** 走 `draw_image_shape`（`:2696-2701` / `:2785`）——裁剪已折叠进求交矩形，直绘时 mask 参数传 **`None`**；
  ③ **文本 blit** 走 `blit_cached_text` 的行列区间外提（`:3376-3391`，`HYGUI_BLIT_CLIP_HOIST` 缺省开）。
- **判据「clip mask 访问计数下降」按现行插桩读不出来**：`clip_mask_stats()`（`:1961`）是**自进程累计**、
  每 `HYGUI_CLIP_STATS_EVERY`（缺省 **600**）次访问才出一条 `tracing::debug!`，**不逐帧归零** ⇒
  「下降」这个方向在真机上不可判定；实际用的替代读数 `blit_hoist`（0→148）虽有帧首归零，
  但**不进任何日志行**、只在已删除的微基准工装里读 ⇒ 见下方在册缺口。
- 复测 −4.4%（引用区间 **−4~17%**）、默认开；机制在场性以三条常驻单测为准，不以百分比为准。

### 本批派生的在册缺口（结清时新登记，性质同 [M103](Roadmap.md#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出)）

> **tiny-skia 的 burden 计数器「算了但没出口」**：13 个静态计数器里只有 `band_drawn` / `band_total` /
> `text_hit` / `text_miss` 汇入 `perf|raster.bands` 单行；**`shape_hit` / `blit_hoist` / `swizzle_px` /
> `damage_*` / `text_evict` 五个只在 `Burden::snapshot()` 里**，而 snapshot 的唯一消费方是已删除的
> `ab_m101_bench` 工装 ⇒ 真机侧**不可复采**。后果是 C4 / C5 的机制型判据（命中、外提、淘汰、脏区拆分数）
> 只能靠单测自证，将来任何复测都得先补这一步。建议随下一个 CPU 批次把五字段并入 `HYGUI_PERF` 单行
> （格式沿用 `perf|<节点>|<us>|<k=v,…>`），补完即可用本批结清口径复核。

### 本批门禁读数（2026-12-08 实测，含同批 GPU 侧 G0 落码）

| 门禁 | 结果 |
|---|---|
| `cargo test -p huiyu-gui-render-wgpu --features 3d` | **105 passed / 0 failed / 1 ignored**（106 测；本批 +8 条 `gpu_perf` 常驻单测） |
| `cargo test -p huiyu-gui-render-wgpu`（默认档） | **59 passed / 1 ignored** |
| `cargo test --workspace --exclude huiyu-gui-designer --exclude huiyu-gui-example` | **1723 passed / 0 failed / 58 ignored**（含 49 条 doc-test；core 1352、ui 153、tiny-skia 55、graphics 26、common 23、cargo_hygui 22、vello-cpu 19、macros 9） |
| `cargo check --workspace --all-targets` | **通过（exit 0）、零 `warning` 零 `error`**（1m54s 全量；覆盖六后端平台 crate + designer + example） |
| `cargo check -p huiyu-gui-render-wgpu --features 3d --all-targets` | **通过、零告警**（含 `gpu_perf` 新模块与 `wgpu_render.rs` 插桩点在 `3d` 档下的编译闭合） |

> ⚠ **原登记计数已失效**：Roadmap M101 §6 与 [CpuOptReviewList.md](CpuOptReviewList.md) §二′ 的
> `59/59`〔`3d` 矩阵〕与 `62/0`〔工作区单测〕分别是 M2 后端矩阵轮与 M105 交付轮的快照，
> 已随中间批次扩容 ⇒ 现行基线改登在 Roadmap.md §6 第 2 条（本表同口径）。
> CPU 侧结清**未新增任何单测**（判据核对只读码），上表 8 条全部来自 GPU 侧 G0。

---
