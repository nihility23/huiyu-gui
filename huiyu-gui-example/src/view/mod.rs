//! 视图模块
//! 
//! 组织和管理所有示例视图的定义。
//! 
//! # 子模块
//! - `all_components`: 全部组件展示视图（含各组件分类片段）

pub mod launcher;
pub mod evenodd_mask;
pub mod mouse_area_demo;
pub mod bubble_stop;
pub mod camera;
pub mod microphone;
pub mod network;
pub mod usb;
pub mod permissions;
pub mod html;
pub mod richtext;
pub mod layout_bind;
// M25·A 组表达式绑定实机页（算术/比较/三元/函数/模板混排 + 布局通道与内嵌件登记点）
pub mod binding_expression;
// M36·N1 国际化实机页（源串即 key + 中英切换全视图重放不重建 + tr / tr_fmt）
pub mod i18n;
// M36·N2 应用设置持久化实机页（计数 I64 + 文本 String 落盘、重启读回；桌面跨会话持久、其它端内存降级）
pub mod settings;
// 条件分支指令 if/else-if/else 实机页（兄弟互斥显隐，折叠复用 hidden 通道；含 Repeater 行作用域）
pub mod conditional_branch;
// M33 键盘导航 / 声明式动作 / 无障碍 实机页（焦点链 Tab/Shift-Tab + 模态封闭归还 + Action 三消费 + 无障碍树读数，五处同步的 ⑤）
pub mod focus_accessibility;
// M26 状态机与隐式动画实机页（VisualState 折叠 + VisualStateTransition 数值/颜色补间 + ImplicitAnimation 拦截 set_widget_attr + V5 绑定优先去重告警，五处同步的 ⑤）
pub mod state_machine;
pub mod layout_parity;
// M29·G1c 主轴分布与 gravity 简写实机页（justify-content 六档 + gravity 逐轴回落链，五处同步的 ⑤）
pub mod layout_justify;
// M29·G2 换行 flex-wrap 实机页（HLayout/VLayout 折行 + line-spacing 逐行分布 + 四条退化，五处同步的 ⑤）
pub mod flex_wrap;
// M29·G4 叠放 StackLayout 实机页（current 只渲染当前页的懒渲染 + 绑定/静态两档，五处同步的 ⑤）
pub mod stack_layout;
// M29·G6 通用透明度实机页（换算尺八档 + 级联 + 绑定/状态机/动画三条写入腿 + 宿主内层件独立生效
// + 与 hidden 的对照；顶层件与 ScrollView 内层件互为肉眼对照，五处同步的 ⑤）
pub mod opacity;
// M27 动态装载 Loader 实机页（运行期按 active 装载/卸载 .ui 片段：静态/绑定/换源/失败/占位/同源两处
// 六档 + on-loaded/on-unloaded 边沿计数，五处同步的 ⑤；片段见 assets/ui/part/loader_*.ui）
pub mod loader;
// M29·G1b 自绘容器对齐实机页（gravity/justify-content 落进 List 行模板，页面侧金标读回宿主落位，五处同步的 ⑤）
pub mod layout_selfdraw;
// M35·P2/P4 文本溢出与测量实机页（elide 三档 × max-lines 六件通用 + measure_text 读数，五处同步的 ⑤）
pub mod text_overflow;
// advice §59/§62 框架侧验收页（Tree 搜索五面 + Table 多行单元格/浮层多行，五处同步的 ⑤）
pub mod verify_59_62;
pub mod repeater;
pub mod custom_component;
pub mod borderless_window;
pub mod all_components;
pub mod exam;
// M38·R1 实机对照：常驻 rail（框架独占导航层）+ rail 门控保留演示页（含全窗遮罩模态 Dialog）
pub mod rail;
pub mod rail_overlay_demo;
// 「回调不阻塞 UI 渲染」四端统一验收夹具（Phase 0 起建，逐阶段加读数）
pub mod callback_stress;
// M72·G5：`HYGUI_CALLBACK_GATE=fail` 的无人值守回放页（Window 根，拿 --hy-start-view 直落；
// 抽干后自行 exit，供 scripts/verify_cb_gate.ps1 连跑）
pub mod cb_gate_replay;
// M67·H27（advice §31）窗级模态实机页：父视图（五种声明形态 + 拦截判据 + 结果回抛读数）
pub mod modal_window;
// M67·H27（advice §31）窗级模态实机页：子窗三页（DSL 声明 / owner 未命中 / 未声明模态的对照窗）
pub mod modal_child;
// M66·H26（advice §33）浮层落位实机页：单轴词 / custom / offset / 非法词告警（读数直取控件落位）
pub mod floating_position;
// M91 真机腿（advice §45/§47/§50）：H46 主轴 weight 比例 / H47 百分比单次求解 / H48 绑定文本兜底
// / H49 切图缺省铺底 / H50 未登记视图点名，五段判据一次凑齐（经 --hy-start-view 直落，不进启动中心）
pub mod m91_flow_probe;
// M93·H54（Roadmap M31 判据 1 + M90 的 M92·H51 现场）：性能对照夹具页——100/10000 行 List +
// 5000 叶 Tree + 2000 项 GridView 同页分五段滚动采样（结构读数取 virtual_stats()），
// 并补 ScrollView 内多值 padding 的三处桌面夹具（经 --hy-start-view 直落，不进启动中心）
pub mod m93_perf_probe;

