//! 视图模块
//! 
//! 组织和管理所有示例视图的定义。
//! 
//! # 子模块
//! - `all_components`: 全部组件展示视图（含各组件分类片段）

pub mod launcher;
pub mod dropdown;
pub mod evenodd_mask;
pub mod mouse_area_demo;
pub mod bubble_stop;
pub mod camera;
pub mod microphone;
pub mod network;
pub mod usb;
pub mod permissions;
pub mod html;
// 文档预览 Preview 实机页（pdf/word/excel/markdown 真实视觉页面渲染 + 分页导航；桌面 + preview feature 才真出图，否则占位）
pub mod preview;
pub mod richtext;
pub mod layout_bind;
// 组表达式绑定实机页（算术/比较/三元/函数/模板混排 + 布局通道与内嵌件登记点）
pub mod binding_expression;
// 国际化实机页（源串即 key + 中英切换全视图重放不重建 + tr / tr_fmt）
pub mod i18n;
// 应用设置持久化实机页（计数 I64 + 文本 String 落盘、重启读回；桌面跨会话持久、其它端内存降级）
pub mod settings;
// 条件分支指令 if/else-if/else 实机页（兄弟互斥显隐，折叠复用 hidden 通道；含 Repeater 行作用域）
pub mod conditional_branch;
// 键盘导航 / 声明式动作 / 无障碍 实机页（焦点链 Tab/Shift-Tab + 模态封闭归还 + Action 三消费 + 无障碍树读数，五处同步的 ⑤）
pub mod focus_accessibility;
pub mod layout_parity;
// 通用透明度实机页（换算尺八档 + 级联 + 绑定/状态机/动画三条写入腿 + 宿主内层件独立生效
// + 与 hidden 的对照；顶层件与 ScrollView 内层件互为肉眼对照，五处同步的 ⑤）
pub mod opacity;
// 动态装载 Loader 实机页（运行期按 active 装载/卸载 .ui 片段：静态/绑定/换源/失败/占位/同源两处
// 六档 + on-loaded/on-unloaded 边沿计数，五处同步的 ⑤；片段见 assets/ui/part/loader_*.ui）
pub mod loader;
// 框架侧验收页（Tree 搜索五面 + Table 多行单元格/浮层多行，五处同步的 ⑤）
pub mod verify_59_62;
pub mod repeater;
pub mod custom_component;
pub mod borderless_window;
pub mod all_components;
pub mod exam;
// 实机对照：常驻 rail（框架独占导航层）+ rail 门控保留演示页（含全窗遮罩模态 Dialog）
pub mod rail;
pub mod rail_overlay_demo;
// 「回调不阻塞 UI 渲染」四端统一验收夹具（Phase 0 起建，逐阶段加读数）
pub mod callback_stress;
// `HYGUI_CALLBACK_GATE=fail` 的无人值守回放页（Window 根，拿 --hy-start-view 直落；
// 抽干后自行 exit，供 scripts/verify_cb_gate.ps1 连跑）
pub mod cb_gate_replay;
// 窗级模态实机页：父视图（五种声明形态 + 拦截判据 + 结果回抛读数）
pub mod modal_window;
// 窗级模态实机页：子窗三页（DSL 声明 / owner 未命中 / 未声明模态的对照窗）
pub mod modal_child;
// 浮层落位实机页：单轴词 / custom / offset / 非法词告警（读数直取控件落位）
pub mod floating_position;
// 真机腿： 主轴 weight 比例 /  百分比单次求解 /  绑定文本兜底
// /  切图缺省铺底 /  未登记视图点名，五段判据一次凑齐（经 --hy-start-view 直落，不进启动中心）
pub mod m91_flow_probe;
// （Roadmap  判据 1 +  的  现场）：性能对照夹具页——100/10000 行 List +
// 5000 叶 Tree + 2000 项 GridView 同页分五段滚动采样（结构读数取 virtual_stats()），
// 并补 ScrollView 内多值 padding 的三处桌面夹具（经 --hy-start-view 直落，不进启动中心）
pub mod m93_perf_probe;
// M105 真机腿（独立呈现面 / 流层 P0）：层帧滚动 + 页面零脏区仍上屏 + 仅改矩形即刷帧，
// 三条判据一页凑齐（经 --hy-start-view 直落且需 --features wgpu，不进启动中心）
pub mod m105_stream_probe;
// M101·G0 取证夹具（Roadmap §6 第 1 条要求的第二页）：动态文本 + 视频帧 + overlay 开关三腿分五段采样，
// 末段全关作负对照，专供 `HYGUI_PERF=1` 下读 `perf|gpu.raster` / `perf|gpu.copy` 分相
// （经 --hy-start-view 直落且需 --features wgpu，不进启动中心）
pub mod m101_gpu_probe;
// advice §6.1 实机演示页：StackLayout `current: {{page}}` 运行时切页契约（三档布局 +
// 未绑定 Input 演示「切走即重建」），顺带示范 §5.2 `#[default = "..."]` + `fn on_init` 用法
// （经 --hy-start-view 直落，不进启动中心；无需 --features wgpu）
pub mod m106_stack_layout_pages;
// M106·X3 判据 3 的有效靶页：单 Repeater + 行容器是裸 VLayout（不入宿主内层）+ 模板无布局族/
// 伪类行绑定 ⇒ 闸门应放行、采到 `perf|repeater.incremental` 那一档，供同 exe 两档逐帧像素 A/B
// （经 --hy-start-view 直落，不进启动中心）
pub mod m106_repeater_target;
// 模态引导演示页：主视图 on_modal_result 三档分桶 + 引导子窗（Window modal: true 根）
// 三出口；通过页内按钮手动 open_modal_view，不再提供起窗自动引导门面。
pub mod m107_bootstrap_guarded;
pub mod m107_bootstrap_guard;


pub mod rail_overlay_window;
