//! M10·档3：SwipeLayout 滑动操作容器
//! 列表项级水平滑出动作面板（前/后缘各可挂一组按钮），
//! 拖拽跟手、松手回弹/吸附展开、同时只允许一项处于展开态、点击动作项触发回调后自动收起。
//! 与既有侧滑抽屉区别：条目内嵌而非窗口级。
//!
//! UI 文件示例：
//! ```ui
//! SwipeLayout {
//!     item-height: 50
//!     action-width: 120
//!     Button { text: "删除" background-color: #f56c6c @click: "on_delete" }
//!     Label { text: "任务 1" height: 50 }
//!     Label { text: "任务 2" height: 50 }
//!     Label { text: "任务 3" height: 50 }
//! }
//! ```

use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::render::Render;

/// 滑动状态机
#[derive(Clone, Debug)]
pub enum SwipeState {
    /// 空闲
    Idle,
    /// 拖拽中
    Dragging {
        start_x: f32,
        start_y: f32,
        current_offset: f32,
        item_index: usize,
        direction_locked: bool,
        total_dy: f32,
    },
    /// 回弹/展开动画
    Snapping {
        from: f32,
        to: f32,
        start_time: u64,
        duration_ms: u64,
        item_index: usize,
    },
    /// 已展开
    Revealed {
        offset: f32,
        item_index: usize,
    },
}

/// 动作按钮信息（简化版，供渲染与命中）
#[derive(Clone, Debug)]
pub struct ActionItem {
    pub label: String,
    pub click_handler: Option<String>,
    pub background_color: Option<huiyu_gui_ui::style::color_style::ColorStyle>,
}

/// SwipeLayout 滑动操作容器
pub struct SwipeLayout {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 每行条目高度
    pub item_height: f32,
    /// 动作面板宽度
    pub action_width: f32,
    /// 后缘动作按钮（右滑露出）
    pub trailing_actions: Vec<ActionItem>,
    /// 前缘动作按钮（左滑露出）
    pub leading_actions: Vec<ActionItem>,
    /// 当前内容行文本列表（简化渲染）
    pub item_labels: Vec<String>,
    /// 内部状态机
    pub state: SwipeState,
    /// 当前各行偏移量（用于渲染）
    pub item_offsets: Vec<f32>,
    /// 已展开的行索引
    pub revealed_index: Option<usize>,
    /// 回弹动画时长（ms）
    pub snap_duration_ms: u64,
    /// 方向锁定 slop 阈值（px）
    pub slop_threshold: f32,
    /// 背景色
    pub background_color: Option<huiyu_gui_ui::style::color_style::ColorStyle>,
    /// 本次按下命中动作按钮时记录 (行索引, 回调名)，供宿主 ScrollView 取出后冒泡 @click；未命中为 None。
    pub pending_action: Option<(usize, String)>,
}

impl SwipeLayout {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            item_height: 50.0,
            action_width: 120.0,
            trailing_actions: Vec::new(),
            leading_actions: Vec::new(),
            item_labels: Vec::new(),
            state: SwipeState::Idle,
            item_offsets: Vec::new(),
            revealed_index: None,
            snap_duration_ms: 200,
            slop_threshold: 8.0,
            background_color: None,
            pending_action: None,
        }
    }

    /// 处理鼠标按下，返回 true 表示需要重绘
    pub fn handle_mouse_press(&mut self, mx: f32, my: f32) -> bool {
        self.pending_action = None;
        // 确定按中的行
        let rel_y = my - self.y;
        if rel_y < 0.0 || rel_y >= self.height {
            // 点击外部：若有已展开行则收起
            if let Some(idx) = self.revealed_index {
                self.start_snap(idx, 0.0);
                return true;
            }
            return false;
        }
        let row_idx = (rel_y / self.item_height) as usize;
        let row_idx = row_idx.min(self.item_offsets.len().saturating_sub(1));

        // 若该行已展开且点在动作按钮区域，触发动作
        if self.revealed_index == Some(row_idx) {
            let offset = self.item_offsets[row_idx];
            if offset < 0.0 {
                // 右滑展开：动作按钮在右侧
                let btn_x = self.x + self.width + offset;
                if mx >= btn_x {
                    // 命中动作按钮 → 记录回调名（供宿主派发 @click）后收起
                    if let Some(h) = self.trailing_actions.first().and_then(|a| a.click_handler.clone()) {
                        self.pending_action = Some((row_idx, h));
                    }
                    self.start_snap(row_idx, 0.0);
                    return true;
                }
            } else if offset > 0.0 {
                // 左滑展开：动作按钮在左侧
                let btn_right = self.x + offset;
                if mx <= btn_right {
                    if let Some(h) = self.leading_actions.first().and_then(|a| a.click_handler.clone()) {
                        self.pending_action = Some((row_idx, h));
                    }
                    self.start_snap(row_idx, 0.0);
                    return true;
                }
            }
            // 点击行内容区域也收起
            self.start_snap(row_idx, 0.0);
            return true;
        }

        // 开始拖拽
        self.state = SwipeState::Dragging {
            start_x: mx,
            start_y: my,
            current_offset: 0.0,
            item_index: row_idx,
            direction_locked: false,
            total_dy: 0.0,
        };
        false
    }

    /// 处理鼠标拖拽，返回 true 表示需要重绘
    pub fn handle_mouse_drag(&mut self, mx: f32, my: f32) -> bool {
        if let SwipeState::Dragging { start_x, start_y, ref mut current_offset, item_index, ref mut direction_locked, ref mut total_dy } = self.state {
            let dx = mx - start_x;
            let dy = (my - start_y).abs();
            *total_dy = dy;

            // slop 阈值方向判定：水平位移需大于 slop 且大于垂直位移 * 1.5
            if !*direction_locked {
                if dx.abs() > self.slop_threshold && dx.abs() > dy * 1.5 {
                    *direction_locked = true;
                } else {
                    return false; // 未锁定，不消费事件（让父 ScrollView 处理）
                }
            }

            // 跟手偏移
            let max_offset = self.action_width;
            *current_offset = dx.clamp(-max_offset, max_offset);
            self.item_offsets[item_index] = *current_offset;

            // 收起其他已展开行
            if let Some(ri) = self.revealed_index {
                if ri != item_index {
                    self.item_offsets[ri] = 0.0;
                    self.revealed_index = None;
                }
            }
            return true;
        }
        // Snapping/Revealed 状态下忽略拖拽
        false
    }

    /// 处理鼠标释放，返回 true 表示需要重绘
    pub fn handle_mouse_release(&mut self, _mx: f32, _my: f32) -> bool {
        if let SwipeState::Dragging { current_offset, item_index, direction_locked, .. } = self.state {
            if !direction_locked {
                self.state = SwipeState::Idle;
                return false;
            }
            // 吸附判定：偏移超过 action_width * 0.4 则展开，否则回弹
            let threshold = self.action_width * 0.4;
            let should_reveal = current_offset.abs() > threshold;
            let target = if should_reveal {
                if current_offset > 0.0 { self.action_width } else { -self.action_width }
            } else {
                0.0
            };
            self.start_snap(item_index, target);
            return true;
        }
        false
    }

    /// 帧驱动：Snapping 动画过渡
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if let SwipeState::Snapping { from, to, start_time, duration_ms, item_index } = self.state {
            let elapsed = now_ms.saturating_sub(start_time);
            let t = if duration_ms > 0 {
                (elapsed as f32 / duration_ms as f32).min(1.0)
            } else {
                1.0
            };
            // ease-out: t * (2 - t)
            let eased = t * (2.0 - t);
            let offset = from + (to - from) * eased;
            self.item_offsets[item_index] = offset;

            if t >= 1.0 {
                if to.abs() < 0.1 {
                    self.state = SwipeState::Idle;
                    self.revealed_index = None;
                } else {
                    self.state = SwipeState::Revealed { offset: to, item_index };
                    self.revealed_index = Some(item_index);
                }
            }
            return true;
        }
        false
    }

    /// 是否有活跃的动画（需要持续帧驱动）
    pub fn is_animating(&self) -> bool {
        matches!(self.state, SwipeState::Snapping { .. })
    }

    /// 当前是否需要消费鼠标事件（处于拖拽/展开状态时不透传给 ScrollView）
    pub fn is_consuming_events(&self) -> bool {
        match &self.state {
            SwipeState::Dragging { direction_locked, .. } => *direction_locked,
            SwipeState::Revealed { .. } => true,
            SwipeState::Snapping { .. } => true,
            SwipeState::Idle => false,
        }
    }

    fn start_snap(&mut self, item_index: usize, target_offset: f32) {
        let from = self.item_offsets.get(item_index).copied().unwrap_or(0.0);
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.state = SwipeState::Snapping {
            from,
            to: target_offset,
            start_time: now_ms,
            duration_ms: self.snap_duration_ms,
            item_index,
        };
        if target_offset.abs() < 0.1 {
            self.revealed_index = None;
        }
    }

    /// 确保 item_offsets 与行数同步
    pub fn ensure_offsets_capacity(&mut self) {
        let n = self.item_labels.len().max(1);
        self.item_offsets.resize(n, 0.0);
    }
}

/// 模块级绘制辅助：填充矩形
fn fill_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, color: huiyu_gui_ui::style::color::Color) {
    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui_ui::style::color_style::ColorStyle;

    let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
}

/// 模块级绘制辅助：文本
fn draw_label(
    render: &mut dyn Render,
    font_family: &str,
    x: f32,
    y: f32,
    s: String,
    color: huiyu_gui_ui::style::color::Color,
    size: f32,
) {
    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui_graphics::basic_shape::text::Text;
    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui_ui::style::color_style::ColorStyle;
    use huiyu_gui_ui::style::font::Font;

    let text = Text::new(x as i32, y as i32, s).with_font(Font::new(font_family.to_string(), size));
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Text(ShapeAttr(text, attr)));
}

impl Widget for SwipeLayout {
    fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::color::Color;

        let theme = crate::theme::get_theme();
        let font_family = theme.font_family.clone();

        // 裁剪到容器自身矩形：内容行随 offset 平移、动作面板均严格限制在容器内，
        // 杜绝滑出容器边界造成的残影/越界（如左滑时内容压到相邻组件之上）。
        render.push_clip_f32(self.x, self.y, self.width, self.height);

        // 绘制容器背景
        let bg = self.background_color.as_ref()
            .and_then(|cs| cs.solid_color())
            .unwrap_or(Color::rgb(245, 247, 250));
        fill_rect(render, self.x, self.y, self.width, self.height, bg);

        // 绘制每行
        let action_color = Color::rgb(245, 108, 108); // 删除红
        let fs = 14.0f32;
        // 文本垂直居中基准（与 Label 约定一致：Text 的 y 为文本框顶边，居中偏移 = (行高 - 字号)/2）
        let text_dy = (self.item_height - fs) / 2.0;
        for (i, label) in self.item_labels.iter().enumerate() {
            let offset = self.item_offsets.get(i).copied().unwrap_or(0.0);
            let row_y = self.y + i as f32 * self.item_height;
            let row_h = self.item_height;

            // 动作面板：始终按完整 action_width 贴边绘制（内容行随后覆盖未滑出部分），
            // 而非按当前 offset 宽度绘制——后者会在面板与内容之间留下窄空白/残影。
            if offset < -0.5 {
                // 左滑：右侧贴边露出面板
                let panel_x = self.x + self.width - self.action_width;
                fill_rect(render, panel_x, row_y, self.action_width, row_h, action_color);
                let tw = render.get_text_width("删除", fs);
                draw_label(
                    render, &font_family,
                    panel_x + (self.action_width - tw) / 2.0,
                    row_y + text_dy,
                    "删除".to_string(),
                    Color::rgb(255, 255, 255),
                    fs,
                );
            } else if offset > 0.5 {
                // 右滑：左侧贴边露出面板
                let panel_x = self.x;
                fill_rect(render, panel_x, row_y, self.action_width, row_h, action_color);
                let tw = render.get_text_width("删除", fs);
                draw_label(
                    render, &font_family,
                    panel_x + (self.action_width - tw) / 2.0,
                    row_y + text_dy,
                    "删除".to_string(),
                    Color::rgb(255, 255, 255),
                    fs,
                );
            }

            // 绘制内容行（带偏移，覆盖面板未滑出区域）
            let content_x = self.x + offset;
            fill_rect(render, content_x, row_y, self.width, row_h, Color::rgb(255, 255, 255));
            // 分隔线
            fill_rect(render, content_x, row_y + row_h - 1.0, self.width, 1.0, Color::rgb(220, 220, 220));
            // 文本
            draw_label(
                render, &font_family,
                content_x + 12.0,
                row_y + text_dy,
                label.clone(),
                Color::rgb(48, 49, 51),
                fs,
            );
        }

        // 撤销容器裁剪（与 push_clip_f32 成对）
        render.pop_clip();
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        // 确保 offsets 容量
        let needed = (height / self.item_height).ceil() as usize;
        if self.item_offsets.len() < needed {
            self.item_offsets.resize(needed, 0.0);
        }
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn is_interactive(&self) -> bool { true }
}
