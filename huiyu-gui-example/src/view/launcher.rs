//! 启动中心（Launcher）
//!
//! 应用起始页，以卡片形式汇集各大示例应用的入口，避免把所有示例的导航按钮杂糅在一起。
//! 点击卡片按钮进入各自分类的 home 页：
//!
//! - `ac/launcher` → 组件示例库   `ac/all_components`      （VLayout 根，含侧滑抽屉 Drawer 页）
//! - `ac/launcher` → 健康体检系统 `exam/exam_home`         （Window 根）
//! - `ac/launcher` → 奇偶填充蒙版 `ac/evenodd_mask`        （VLayout 根，Canvas 绘图示例）
//! - `ac/launcher` → MouseArea 交互 `ac/mouse_area`         （VLayout 根，仿 QML MouseArea 覆盖层示例）
//! - `ac/launcher` → 事件冒泡与阻断 `ac/bubble_stop`        （VLayout 根，外层卡片 @click + 内层按钮三通道阻断，M24）
//! - `ac/launcher` → 摄像头预览   `ac/camera`              （VLayout 根，Camera + Surface + MP4 录像示例）
//! - `ac/launcher` → 网页嵌入     `ac/html`                （VLayout 根，Html + WebView 叠加示例）
//! - `ac/launcher` → 富文本编辑器 `ac/richtext`            （VLayout 根，RichEditor 示例）
//! - `ac/launcher` → 自定义组件   `ac/custom_component`      （VLayout 根，M22 A/B 双通道同屏对比）
//! - `ac/launcher` → 布局口径对比 `ac/layout_parity`         （VLayout 根，同一份 VLayout 落 Tab/Dialog/Drawer/Splitter 四处）
//! - `ac/launcher` → rail+弹层合成 `ac/rail_overlay_demo`    （VLayout 根，retain_persistent_on 门控保留的 rail + 全窗遮罩模态 Dialog，M38·R1 实机对照）
//! - `ac/launcher` → 麦克风采集   `ac/microphone`          （VLayout 根，Microphone + Progress 电平表 + WAV 录音）
//! - `ac/launcher` → 网卡信息     `ac/network`             （VLayout 根，Network 接口枚举与地址/状态）
//! - `ac/launcher` → USB 设备     `ac/usb`                 （VLayout 根，Usb 枚举/句柄/端点读写，v1 仅桌面）
//! - `ac/launcher` → 运行期权限   `ac/permissions`         （VLayout 根，网络/摄像头/麦克风授权页，Android 主用）
//! - `ac/launcher` → 无边框窗口   `ac/borderless_window`   （Window 根，borderless，唯一保留 Window 的示例）
//! - `ac/launcher` → 回调压力夹具 `ac/callback_stress`      （VLayout 根，「回调不阻塞 UI 渲染」四端验收页）
//! - `ac/launcher` → Repeater 重复器 `ac/repeater`          （VLayout 根，model 绑定 Vec · 委托逐项注入父布局）
//! - `ac/launcher` → 表达式绑定   `ac/binding_expression`    （VLayout 根，`{{}}` 写算术/比较/三元/函数/模板混排，M25）
//! - `ac/launcher` → 条件分支指令 `ac/conditional_branch`   （VLayout 根，`if / else-if / else` 兄弟互斥显隐，复用 hidden 通道）
//! - `ac/launcher` → 状态机与隐式动画 `ac/state_machine`       （VLayout 根，M26·V1-V5：VisualState 折叠 + VisualStateTransition 数值/颜色补间 + ImplicitAnimation + V5 绑定优先）
//! - `ac/launcher` → 窗级模态     `ac/modal_window`        （VLayout 根，M67·H27：Window modal/owner + 只挡父窗 + on_modal_result 回抛）
//! - `ac/launcher` → 浮层落位     `ac/floating_position`   （VLayout 根，M66·H26：单轴词 / custom / offset / 非法词告警）
//!
//! 导航约定：统一走 `navigate_to_view`，由**目标视图的根类型**决定导航方式：
//! 目标是 `Window` 根 → 新开一个顶层窗口；目标是非 `Window` 根（如 `ac/all_components` 的 `VLayout`）
//! → 在当前启动窗口内原地替换内容。除无边框窗口（borderless 只在建窗时生效，必须新开窗）外，
//! 所有组件示例页根都是 `VLayout`，进入/返回均在同一窗口内原地切换。
//! Android 单窗口（winit 后端只支持一个窗口）：`Window` 根同样原地替换——根是否为 `Window` 没有区别。
//!
//! 返回方向：各组件示例页顶栏均有「← 返回首页」按钮（`goto_examples_home`），
//! 走 `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口返回，不因目标是 `Window` 根而再弹一个启动中心窗口；
//! 无边框窗口示例不放返回按钮（它本身就是独立新窗，关掉即回）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::theme::set_theme_by_name;
use huiyu_gui::huiyu_gui_macros::view;

/// 进入目标 home 页：目标根为 `Window` 则新开窗口，否则在当前窗口内原地替换
///（Android 单窗口恒为原地替换，不区分根类型）。
fn enter(ui_name: &str) {
    debug!("launcher enter: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 切换全局主题并对当前窗口执行一次全量重绘（重绘时各组件按新主题的默认色重建）。
fn switch_theme(name: &str) {
    debug!("launcher switch theme: {}", name);
    if set_theme_by_name(name) {
        global_api::get_instance().request_redraw();
    } else {
        debug!("theme '{}' not registered", name);
    }
}

/// 启动中心视图模型
#[view("ui/ac/launcher.ui")]
pub struct Launcher;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl Launcher {
    #[callback] pub async fn goto_ac_home(&mut self) { enter("ui/ac/all_components"); }
    #[callback] pub async fn goto_exam_home(&mut self) { enter("ui/exam/exam_home"); }
    #[callback] pub async fn goto_evenodd_mask(&mut self) { enter("ui/ac/evenodd_mask"); }
    #[callback] pub async fn goto_mouse_area(&mut self) { enter("ui/ac/mouse_area"); }
    /// 事件冒泡与阻断演示：外层卡片 @click + 内层按钮（M24·Option C 真父链冒泡 + stop-propagation 三通道）
    #[callback] pub async fn goto_bubble_stop(&mut self) { enter("ui/ac/bubble_stop"); }
    #[callback] pub async fn goto_camera(&mut self) { enter("ui/ac/camera"); }
    #[callback] pub async fn goto_html(&mut self) { enter("ui/ac/html"); }
    #[callback] pub async fn goto_richtext(&mut self) { enter("ui/ac/richtext"); }
    #[callback] pub async fn goto_layout_bind(&mut self) { enter("ui/ac/layout_bind"); }
    /// 表达式绑定：`{{}}` 里写算术/比较/三元/函数与模板混排的独立演示页（M25·A 组，见 view/binding_expression.rs）
    #[callback] pub async fn goto_binding_expression(&mut self) { enter("ui/ac/binding_expression"); }
    /// 国际化 i18n：源串即 key + 中英切换（全视图 `{{tr}}` 重放不重建）+ tr_fmt 的独立演示页（M36·N1，见 view/i18n.rs）
    #[callback] pub async fn goto_i18n(&mut self) { enter("ui/ac/i18n"); }
    /// 设置持久化 Settings：计数/文本落盘、重启读回（桌面跨会话持久、其它端内存降级）的独立演示页（M36·N2，见 view/settings.rs）
    #[callback] pub async fn goto_settings(&mut self) { enter("ui/ac/settings"); }
    /// 条件分支指令：`if / else-if / else` 兄弟互斥显隐的独立演示页（见 view/conditional_branch.rs）
    #[callback] pub async fn goto_conditional_branch(&mut self) { enter("ui/ac/conditional_branch"); }
    /// 状态机与隐式动画：VisualState 折叠 + VisualStateTransition 数值/颜色补间 + ImplicitAnimation 拦截 set_widget_attr + V5 绑定优先去重告警的独立演示页（M26·V1-V5，五处同步的 ⑤，见 view/state_machine.rs）
    #[callback] pub async fn goto_state_machine(&mut self) { enter("ui/ac/state_machine"); }
    /// 键盘导航 / 声明式动作 / 无障碍：Tab/Shift-Tab 焦点链 + 模态封闭归还 + Action 三消费 + 无障碍树读数的独立演示页
    /// （M33，五处同步的 ⑤，见 view/focus_accessibility.rs）
    #[callback] pub async fn goto_focus_accessibility(&mut self) { enter("ui/ac/focus_accessibility"); }
    #[callback] pub async fn goto_layout_parity(&mut self) { enter("ui/ac/layout_parity"); }
    /// rail+overlay 合成演示：进入被 retain_persistent_on 门控保留 rail 的演示页（M38·R1 实机对照载体，见 view/rail_overlay_demo.rs）
    #[callback] pub async fn goto_rail_overlay(&mut self) { enter("ui/ac/rail_overlay_demo"); }
    /// 主轴分布与 gravity 简写：`justify-content` 六档 + `gravity` 逐轴回落链的独立演示页
    /// （M29·G1c，五处同步的 ⑤，见 view/layout_justify.rs）
    #[callback] pub async fn goto_layout_justify(&mut self) { enter("ui/ac/layout_justify"); }
    /// 换行 flex-wrap：`HLayout`/`VLayout` 主轴折行 + `line-spacing` 逐行分布的独立演示页
    /// （M29·G2，五处同步的 ⑤，见 view/flex_wrap.rs）
    #[callback] pub async fn goto_flex_wrap(&mut self) { enter("ui/ac/flex_wrap"); }
    /// 叠放 StackLayout：`current` 只渲染当前页的懒渲染演示页（绑定/静态两档）
    /// （M29·G4，五处同步的 ⑤，见 view/stack_layout.rs）
    #[callback] pub async fn goto_stack_layout(&mut self) { enter("ui/ac/stack_layout"); }
    /// 动态装载 Loader：运行期按 `active` 装载/卸载一段 `.ui` 片段的演示页
    /// （静态/绑定/换源/失败/占位/同源两处六档 + `on-loaded`/`on-unloaded` 边沿计数）
    /// （M27·L1-L5，五处同步的 ⑤，见 view/loader.rs）
    #[callback] pub async fn goto_loader(&mut self) { enter("ui/ac/loader"); }
    /// 通用透明度 opacity：渲染层系数的实机页（换算尺八档 + 级联 + 三条运行期写入腿 + 宿主内层件
    /// 独立生效；顶层件与 ScrollView 内层件互为肉眼对照，`opacity: 0` 仍可点 vs `hidden` 不建件）
    /// （M29·G6，五处同步的 ⑤，见 view/opacity.rs）
    #[callback] pub async fn goto_opacity(&mut self) { enter("ui/ac/opacity"); }
    /// 自绘容器对齐：`gravity`/`justify-content` 落进 List 行模板（宿主绘制循环）的演示页
    /// （M29·G1b，五处同步的 ⑤，见 view/layout_selfdraw.rs）
    #[callback] pub async fn goto_layout_selfdraw(&mut self) { enter("ui/ac/layout_selfdraw"); }
    /// 文本溢出与测量：`elide` 三档 × `max-lines`（六件通用）+ `measure_text` 读数的独立演示页
    /// （M35·P2/P4，五处同步的 ⑤，见 view/text_overflow.rs）
    #[callback] pub async fn goto_text_overflow(&mut self) { enter("ui/ac/text_overflow"); }
    /// advice §59/§62 框架侧验收页：Tree 搜索接入面（filter-text / search-match-key /
    /// visible_row_count / event.view_id / Input 只发 @clear）+ Table 多行单元格（max-lines
    /// 未声明·3·2 三档、elide、运行期 set_max_lines/set_attr、截断格悬停浮层）
    /// （五处同步的 ⑤，见 view/verify_59_62.rs）
    #[callback] pub async fn goto_verify_59_62(&mut self) { enter("ui/ac/verify_59_62"); }
    #[callback] pub async fn goto_custom_component(&mut self) { enter("ui/ac/custom_component"); }
    #[callback] pub async fn goto_microphone(&mut self) { enter("ui/ac/microphone"); }
    #[callback] pub async fn goto_network(&mut self) { enter("ui/ac/network"); }
    #[callback] pub async fn goto_usb(&mut self) { enter("ui/ac/usb"); }
    #[callback] pub async fn goto_permissions(&mut self) { enter("ui/ac/permissions"); }
    /// 回调压力夹具：验收「回调不阻塞 UI 渲染」用的一页读数（非组件展示，见 view/callback_stress.rs）
    #[callback] pub async fn goto_callback_stress(&mut self) { enter("ui/ac/callback_stress"); }
    /// Repeater 重复器：model 绑定视图 Vec 字段、委托逐项克隆注入父布局的独立示例页（见 view/repeater.rs）
    #[callback] pub async fn goto_repeater(&mut self) { enter("ui/ac/repeater"); }

    /// 窗级模态（M67·H27，advice §31）：本页根为 VLayout ⇒ 原地进入，故**父窗就是启动中心这个窗**；
    /// 页内五个入口分别开 DSL 声明 / API / owner 未命中 / 普通对照 / API 压 DSL 五种形态的子窗。
    #[callback] pub async fn goto_modal_window(&mut self) { enter("ui/ac/modal_window"); }

    /// 浮层落位（M66·H26，advice §33）：单轴词 / custom / offset / 非法词告警的实机走查页，
    /// 读数直取控件自身 x/y/w/h（落位唯一权威仍是 ui 侧 locate.rs，页面不另算一份）。
    #[callback] pub async fn goto_floating_position(&mut self) { enter("ui/ac/floating_position"); }

    /// 无边框窗口演示：`ac/borderless_window` 根为 Window → `navigate_to_view` 另开新窗——
    /// 系统边框仅建窗时生效，原地导航复用旧窗口时 borderless 属性不起作用。
    ///（Android 单窗口不建新窗、且无系统窗口装饰，本例仅桌面有意义。）
    #[callback] pub async fn goto_borderless_window(&mut self) {
        debug!("launcher open new window: ac/borderless_window");
        global_api::get_instance().navigate_to_view("ui/ac/borderless_window");
    }

    // 主题切换演示：三个预设 + 一个 DSL 自定义(ocean) + 一个 Rust 自定义(rose)
    #[callback] pub async fn theme_light(&mut self) { switch_theme("light"); }
    #[callback] pub async fn theme_gray(&mut self) { switch_theme("gray"); }
    #[callback] pub async fn theme_dark_gray(&mut self) { switch_theme("dark_gray"); }
    #[callback] pub async fn theme_ocean(&mut self) { switch_theme("ocean"); }
    #[callback] pub async fn theme_rose(&mut self) { switch_theme("rose"); }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn launcher_is_registered_and_window_root() {
        let v = global_api::create_view("ui/ac/launcher")
            .expect("view 'ac/launcher' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "launcher empty content");
        // 启动页根为 Window，可作为独立起始窗口。
        assert!(global_api::check_ui_is_window_root("ui/ac/launcher"));
    }
}
