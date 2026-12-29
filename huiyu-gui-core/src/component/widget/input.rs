//! 文本输入框控件模块
//! 提供单行/多行文本输入功能，支持光标管理、文本选择、IME输入、滚动和清除按钮

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_graphics::rect::Rect;
use crate::component::widget::widget_trait::{Widget, DndAuto};
use std::cell::{Cell, RefCell};

/// 步进按钮单个矩形（增大或减小）。
type StepButtonRect = Option<(f32, f32, f32, f32)>;
/// 文本输入框结构体
/// 一个功能完整的文本输入控件，支持文本编辑、光标移动、选择和IME输入
#[derive(Debug, huiyu_gui_macros::BindableWidget)]
pub struct Input {
    /// 输入框的唯一标识符
    #[bind(skip)]
    pub id: i64,
    /// 输入框的x坐标位置
    pub x: f32,
    /// 输入框的y坐标位置
    pub y: f32,
    /// 输入框的宽度
    pub width: f32,
    /// 输入框的高度
    pub height: f32,
    /// 控件的不透明度（0-255）
    pub opacity: u8,
    /// 控件是否可见
    pub visible: bool,
    /// 左内边距
    pub padding_left: f32,
    /// 右内边距
    pub padding_right: f32,
    /// 上内边距
    pub padding_top: f32,
    /// 下内边距
    pub padding_bottom: f32,
    /// 当前输入的文本内容（特殊：绑定时同步光标到末尾，故不参与字段宏，由 set_attr 手动处理）
    #[bind(skip)]
    pub text: String,
    /// 光标位置（字符索引）
    #[bind(skip)]
    pub cursor: usize,
    /// 选择起始位置（可选）
    #[bind(skip)]
    pub selection_start: Option<usize>,
    /// 选择结束位置（可选）
    #[bind(skip)]
    pub selection_end: Option<usize>,
    /// 文本对齐方式
    pub text_align: TextAlign,
    /// 字体大小
    pub font_size: f32,
    /// 字体家族名称
    pub font_family: String,
    /// 字体粗细
    pub font_weight: String,
    /// 是否获得焦点
    #[bind(skip)]
    pub is_focused: bool,
    /// 鼠标是否悬停
    #[bind(skip)]
    pub is_hovered: bool,
    /// 是否处于按下状态
    #[bind(skip)]
    pub is_pressed: bool,
    /// 是否只读模式
    #[bind("readonly")]
    pub is_readonly: bool,
    /// 是否多行模式
    pub is_multiline: bool,
    /// 是否显示清除按钮
    pub is_clearable: bool,
    /// 是否正在拖拽选择文本
    #[bind(skip)]
    pub is_dragging: bool,
    /// 拖拽开始时的光标位置
    #[bind(skip)]
    pub drag_start_cursor: usize,
    /// 背景颜色（可选）
    pub background_color: Option<ColorStyle>,
    /// 前景（文本）颜色
    #[bind("color")]
    pub foreground_color: Color,
    /// 光标颜色
    pub cursor_color: Color,
    /// 选中文本的高亮颜色
    pub selection_color: Color,
    /// 占位符文本（无输入时显示）
    pub placeholder: String,
    /// 占位符文本颜色
    pub placeholder_color: Color,
    /// 占位符字体大小
    pub placeholder_font_size: f32,
    /// 占位符字体家族
    pub placeholder_font_family: String,
    /// 占位符字体粗细
    pub placeholder_font_weight: String,
    /// 前缀图标（可选）
    pub prefix_icon: Option<String>,
    /// 前缀图标宽度
    pub prefix_icon_width: f32,
    /// 前缀图标高度
    pub prefix_icon_height: f32,
    /// 后缀图标（可选）
    pub suffix_icon: Option<String>,
    /// 后缀图标宽度
    pub suffix_icon_width: f32,
    /// 后缀图标高度
    pub suffix_icon_height: f32,
    /// 光标是否可见（用于闪烁效果）
    cursor_visible: Cell<bool>,
    /// 光标闪烁帧计数器（每帧递增，达到 interval 时切换可见性）
    cursor_blink_counter: Cell<u32>,
    /// 光标闪烁间隔（帧数，约 530ms / 50ms = ~10帧）
    #[bind(skip)]
    cursor_blink_interval: u32,
    /// 文本水平滚动偏移量
    #[bind(skip)]
    pub scroll_offset: f32,
    /// IME预编辑文本（输入法组合中的文本）
    #[bind(skip)]
    pub ime_preedit: Option<String>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态的背景颜色（可选）
    #[bind("hover-bg-color")]
    pub hover_bg_color: Option<String>,
    /// 悬停状态的边框颜色（可选）
    #[bind("hover-border-color")]
    pub hover_border_color: Option<String>,
    /// 是否为密码模式（文本渲染为圆点）
    #[bind("password")]
    pub is_password: bool,
    /// 是否在密码框右侧显示「眼睛」切换按钮（对应 DSL 独立属性 show-password-icon）。
    /// 语义三重解耦：password 决定「是否密码框」，show-password-icon 决定「是否出现切换按钮」，
    /// show-password 决定「是否以明文呈现」。password:true 不会自动出现眼睛按钮。
    pub show_password_icon: bool,
    /// 密码是否以明文呈现（对应 DSL show-password：true=显示明文，false=圆点遮罩）。
    /// 该值同时是用户点击眼睛按钮后的实际切换态；与 show_password_icon（是否显示按钮）区分。
    #[bind("show-password")]
    pub password_revealed: bool,
    /// 密文态（当前隐藏，password_revealed=false）显示的「眼睛」图标字形（对应 DSL password-hidden-icon）。
    /// 设为文本/emoji 后取代默认程序化眼睛绘制（此时该态不再画内置眼睛+斜杠）；未设则回退内置图标。
    pub password_hidden_icon: Option<String>,
    /// 明文态（当前显示，password_revealed=true）显示的图标字形（对应 DSL password-visible-icon）。
    /// 设为文本/emoji 后取代默认程序化眼睛绘制；未设则回退内置眼睛（无斜杠）。
    pub password_visible_icon: Option<String>,
    // ===== InputNumber（数字步进器）扩展 =====
    // DSL 标签 `InputNumber` 复用 Input 的全部文本编辑/焦点/键盘/IME/光标机制，
    // 仅额外渲染步进按钮（两种布局）并对输入做数值约束。is_number 由工厂按标签置 true。
    /// 是否为数字步进模式（InputNumber）。非 DSL 直接绑定项，由工厂按标签启用。
    #[bind(skip)]
    pub is_number: bool,
    /// 数值下界（对应 DSL min），默认负无穷（无下界）。
    pub min: f64,
    /// 数值上界（对应 DSL max），默认正无穷（无上界）。
    pub max: f64,
    /// 步进增量（对应 DSL step），默认 1。
    pub step: f64,
    /// 是否显示步进按钮（对应 DSL controls），默认 true。仅 is_number 时有意义。
    pub controls: bool,
    /// 步进按钮布局（对应 DSL controls-position）：
    /// 空/"left-right"=两侧 [−]`+`；"right"=右侧上下堆叠 [▲/▼]。
    pub controls_position: String,
    /// 小数位数（对应 DSL precision）；None 时按 step 的小数位自动推断。
    pub precision: Option<usize>,
    /// 步进按钮宽度（像素）；工厂按高度算出并预留到内边距，render/命中判定共用。
    #[bind(skip)]
    pub step_button_width: f32,
    /// 是否禁用（不可聚焦、不可输入、外观变暗）
    /// 特殊：禁用时需连带清除焦点/悬停/按下态，故不参与字段宏，由 set_attr 手动处理。
    #[bind(skip)]
    pub is_disabled: bool,
    /// 最大字符数限制
    pub maxlength: Option<usize>,
    /// 最小字符数（校验指示）
    pub minlength: Option<usize>,
    /// 获得焦点瞬间的文本快照，用于失焦时判断内容是否改变以决定是否派发 @change
    #[bind(skip)]
    pub text_on_focus: String,
    /// 异步粘贴回投认领态（仅 Web：Ctrl+V 发起剪贴板读取 Promise 后置位，
    /// 结果经主循环回投到 [`Input::apply_paste_result`）。桌面同步剪贴板不使用此位。
    #[bind(skip)]
    pub paste_pending: bool,
    /// **advice §7.2**：用户是否「正在编辑」本框 —— 聚焦中，且自上一次被推入文本以来又改过内容。
    ///
    /// 判据刻意取「有过编辑动作」而不是「框内文本 ≠ 模型值」：后者在一次成功回写之后就失效，
    /// 模型随后又被写回陈旧值时照样盖框（正是 7.2 描述的「输完自动刷回原来的名字」）。
    ///
    /// 生命周期（全部收在本文件内，无需应用侧配合）：
    /// - **置位**：各编辑原语真正改到文本时（打字 / 退格 / 删除 / 剪切 / 粘贴 / IME 上屏 /
    ///   清除按钮 / 数字步进）；
    /// - **复位**：焦点进出（[`Input::set_focused`]，失焦即「用户说完了」这一释放阀）、
    ///   以及一次**被接受**的文本推入（[`Input::set_attr`] 的 `text`/`value` 臂真的落了笔、
    ///   或 [`Input::set_text`] 主动写入）；
    /// - **消费**：仅在 `{{}}` 绑定重放的作用域内被读取（见
    ///   [`crate::ui::widget_factory::should_guard_text_edit`]）——应用侧显式 `set_widget_attr`
    ///   与 DSL 构建期初值一律照旧生效。
    #[bind(skip)]
    pub editing: bool,
    ///  残余：渲染期缓存的逐字符边界前缀像素宽（索引 0..=len，与 `display_before_cursor`
    /// 测量同源——密文态为圆点串宽）。供 DnD 总线在交互期无 render 反算「屏幕 x → 光标索引」；
    /// 空 = 尚未渲染、未就绪。与 TextArea `cached_layout` 同思路（单行只需一维前缀宽）。
    #[bind(skip)]
    dnd_char_x: RefCell<Vec<f32>>,
}

/// 文本对齐方式枚举
/// 定义文本在输入框中的水平对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    /// 左对齐
    Left,
    /// 居中对齐
    Center,
    /// 右对齐
    Right,
}

/// 步进方向（InputNumber 点击 +/− 或 ▲/▼ 按钮）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepDir {
    /// 增大（+ / ▲）
    Inc,
    /// 减小（− / ▼）
    Dec,
}

impl Default for Input {
    fn default() -> Self {
        let theme = crate::theme::get_theme();
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 32.0,
            opacity: 255,
            visible: true,
            padding_left: 6.0,
            padding_right: 6.0,
            padding_top: 6.0,
            padding_bottom: 6.0,
            text: String::new(),
            cursor: 0,
            selection_start: None,
            selection_end: None,
            text_align: TextAlign::Left,
            font_size: 12.0,
            font_family: "sans-serif".to_string(),
            font_weight: "normal".to_string(),
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            is_readonly: false,
            is_multiline: false,
            is_clearable: false,
            is_dragging: false,
            drag_start_cursor: 0,
            background_color: Some(ColorStyle::Color(theme.input_bg_normal)),
            foreground_color: theme.input_fg_color,
            cursor_color: theme.input_cursor_color,
            selection_color: theme.input_selection_color,
            placeholder: "Enter text...".to_string(),
            placeholder_color: theme.input_placeholder_color,
            placeholder_font_size: 12.0,
            placeholder_font_family: "sans-serif".to_string(),
            placeholder_font_weight: "normal".to_string(),
            prefix_icon: None,
            prefix_icon_width: 16.0,
            prefix_icon_height: 16.0,
            suffix_icon: None,
            suffix_icon_width: 16.0,
            suffix_icon_height: 16.0,
            cursor_visible: Cell::new(true),
            cursor_blink_counter: Cell::new(0),
            cursor_blink_interval: 10, // ~530ms at 50ms/frame
            scroll_offset: 0.0,
            ime_preedit: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            hover_border_color: None,
            is_password: false,
            show_password_icon: false,
            password_revealed: false,
            password_hidden_icon: None,
            password_visible_icon: None,
            is_number: false,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            controls: true,
            controls_position: String::new(),
            precision: None,
            step_button_width: 0.0,
            is_disabled: false,
            maxlength: None,
            minlength: None,
            text_on_focus: String::new(),
            paste_pending: false,
            editing: false,
            dnd_char_x: RefCell::new(Vec::new()),
        }
    }
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        if let Some(max) = self.maxlength {
            let truncated: String = text.chars().take(max).collect();
            self.text = truncated;
            self.cursor = self.text.chars().count();
        } else {
            self.text = text.to_string();
            self.cursor = text.chars().count();
        }
        self.selection_start = None;
        self.selection_end = None;
        // 这是一次**主动推入**且必然落笔（无早退），框内内容已与来者一致 ⇒ 编辑闩解除。
        self.editing = false;
    }

    /// **advice §7.2**：记下「用户刚改过框内文本」（各编辑原语在真正落笔后调用，幂等）。
    ///
    /// 公开只读查询见 [`Input::is_editing`]；置位点全部收敛在本文件的编辑原语里，
    /// 漏置一处只会退化成改动前的「照旧盖框」，不会引入新行为。
    ///
    /// **advice §8.1**：闩位也是「框内文本归用户所有」的唯一真源——`get_input_bindings`
    /// 只把闩着的框当 widget→model 反写来源，未闩（用户从未改过）的框不参与反写，
    /// 因此它不可能拿 DSL 初值/旧值把回调刚写的模型字段盖回去。
    fn mark_edited(&mut self) {
        self.editing = true;
    }

    /// 本框当前是否处于「用户正在编辑」态（焦点内且自上次推入后改过文本）。
    ///
    /// 应用侧可用 `global_api::peek_widget_by_id::<Input, _, _>("框的 id", |i| i.is_editing())`
    /// 只读查询（不标脏、不逼出重绘），据此弃掉自己那套「上次同步值」快照逻辑（`advice §7.2`）。
    pub fn is_editing(&self) -> bool {
        self.is_focused && self.editing
    }

    pub fn insert_char(&mut self, c: char) {
        if self.is_readonly {
            return;
        }

        // 数字模式：仅接受合法数值字符（数字/单个小数点/前导负号），拦截其余输入。
        if self.is_number && !self.is_number_char_allowed(c) {
            return;
        }

        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }

        if let Some(max) = self.maxlength
            && self.text.chars().count() >= max {
                return;
            }

        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert(byte_idx, c);
        self.cursor += 1;
        self.mark_edited();
    }

    pub fn backspace(&mut self) {
        if self.is_readonly {
            return;
        }

        // 有非空选区先删选区，且必须置于「光标边界守卫」之前：当选区锚点落在文本
        // 开头（cursor==0）时，原先的 cursor==0 守卫会提前 return 导致选区删不掉。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }

        if self.cursor == 0 {
            return;
        }

        let byte_idx = self.char_index_to_byte(self.cursor - 1);
        self.text.remove(byte_idx);
        self.cursor -= 1;
        self.mark_edited();
    }

    pub fn delete(&mut self) {
        if self.is_readonly {
            return;
        }

        // 同 backspace：有非空选区先删选区，再判边界守卫。若光标处于文本末尾
        // （cursor>=char_count）且有选区，旧顺序会提前 return 使选区删不掉。
        if self.has_nonempty_selection() {
            self.delete_selection();
            return;
        }

        let char_count = self.text.chars().count();
        if self.cursor >= char_count {
            return;
        }

        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.remove(byte_idx);
        self.mark_edited();
    }

    /// 是否存在「非空」选区（起终点均已是 Some 且不相等）。空选区（start==end）不算。
    fn has_nonempty_selection(&self) -> bool {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) => s != e,
            _ => false,
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let char_count = self.text.chars().count();
        if self.cursor < char_count {
            self.cursor += 1;
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor = self.text.chars().count();
    }

    fn char_index_to_byte(&self, char_idx: usize) -> usize {
        self.text.char_indices()
            .nth(char_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len())
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            let start_byte = self.char_index_to_byte(min);
            let end_byte = self.char_index_to_byte(max);
            self.text.drain(start_byte..end_byte);
            self.cursor = min;
            // 剪切（Ctrl+X）与拖拽搬运也走这里 ⇒ 有删即算用户改过（无选区时不置位）。
            self.mark_edited();
        }
        self.selection_start = None;
        self.selection_end = None;
    }

    /// 全选：光标移到末尾，选区覆盖整段文本。
    pub fn select_all(&mut self) {
        let len = self.text.chars().count();
        self.cursor = len;
        self.selection_start = Some(0);
        self.selection_end = Some(len);
    }

    /// 在光标处插入一段字符串（先删除现有选区），用于粘贴。
    /// 单行输入框：过滤掉换行/回车，避免粘贴多行文本破坏单行语义；并受 maxlength 约束。
    pub fn insert_str(&mut self, s: &str) {
        if self.is_readonly {
            return;
        }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        let filtered = s.replace(['\r', '\n'], "");
        let s = if let Some(max) = self.maxlength {
            let remaining = max.saturating_sub(self.text.chars().count());
            filtered.chars().take(remaining).collect::<String>()
        } else {
            filtered
        };
        if s.is_empty() {
            return;
        }
        // 数字模式：仅保留合法数值字符，与 insert_char 的输入约束保持一致。
        let s = if self.is_number {
            s.chars().filter(|c| self.is_number_char_allowed(*c)).collect::<String>()
        } else {
            s
        };
        if s.is_empty() {
            return;
        }
        let byte_idx = self.char_index_to_byte(self.cursor);
        self.text.insert_str(byte_idx, &s);
        self.cursor += s.chars().count();
        self.mark_edited();
    }

    /// 集中处理 Input 的键盘事件（含 Ctrl 组合键：全选/复制/剪切/粘贴），返回是否已处理（需重绘）。
    /// 调用方（registry）已保证仅在聚焦、非只读、非禁用时派发，故此处编辑类操作不再重复只读守卫。
    pub fn handle_key(&mut self, key: &str) -> bool {
        match key {
            "Backspace" => { self.backspace(); true }
            "Delete" => { self.delete(); true }
            "ArrowLeft" => { self.move_cursor_left(); true }
            "ArrowRight" => { self.move_cursor_right(); true }
            "Home" => { self.move_cursor_home(); true }
            "End" => { self.move_cursor_end(); true }
            "Ctrl+a" => { self.select_all(); true }
            "Ctrl+c" => {
                if let Some(t) = self.get_selected_text() { crate::platform::clipboard_put(&t); }
                true
            }
            "Ctrl+x" => {
                if let Some(t) = self.get_selected_text() {
                    crate::platform::clipboard_put(&t);
                    self.delete_selection();
                    true
                } else {
                    false
                }
            }
            "Ctrl+v" => {
                // Web：浏览器剪贴板读取只能是 Promise，发起异步请求并标记 pending，
                // 结果经主循环回投到 [`Input::apply_paste_result`]。
                #[cfg(target_arch = "wasm32")]
                {
                    if crate::platform::clipboard_needs_async_paste() {
                        crate::platform::request_paste();
                        self.paste_pending = true;
                        return true;
                    }
                }
                if let Some(t) = crate::platform::clipboard_get() {
                    self.insert_str(&t);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// 应用异步粘贴回投结果（仅 `paste_pending` 状态生效）：有选区先替换选区，
    /// 无选区在光标处插入。返回是否发生插入（需重绘）。
    pub fn apply_paste_result(&mut self, text: Option<String>) -> bool {
        if !self.paste_pending {
            return false;
        }
        self.paste_pending = false;
        if self.is_readonly {
            return false;
        }
        match text {
            Some(t) => { self.insert_str(&t); true }
            None => false,
        }
    }

    pub fn update_scroll_offset(&mut self, render: &dyn huiyu_gui_graphics::render::Render) {
        let border_width = 1.0f32;
        let visible_width = self.width - self.padding_left - self.padding_right - 2.0 * border_width;
        
        if visible_width <= 0.0 {
            return;
        }
        
        let mut text_width = render.get_text_width(&self.text, self.font_size);
        if let Some(ref preedit) = self.ime_preedit {
            text_width += render.get_text_width(preedit, self.font_size);
        }
        
        if text_width <= visible_width {
            self.scroll_offset = 0.0;
            return;
        }
        
        let mut cursor_x = if self.cursor == 0 {
            0.0
        } else {
            let text_before_cursor: String = self.text.chars().take(self.cursor).collect();
            render.get_text_width(&text_before_cursor, self.font_size)
        };
        
        if let Some(ref preedit) = self.ime_preedit {
            cursor_x += render.get_text_width(preedit, self.font_size);
        }
        
        let cursor_visible_x = cursor_x - self.scroll_offset;
        
        if cursor_visible_x > visible_width - 5.0 {
            self.scroll_offset = cursor_x - visible_width + 5.0;
        } else if cursor_visible_x < 5.0 {
            self.scroll_offset = (cursor_x - 5.0).max(0.0);
        }
        
        let max_scroll = text_width - visible_width;
        if self.scroll_offset > max_scroll {
            self.scroll_offset = max_scroll;
        }
        if self.scroll_offset < 0.0 {
            self.scroll_offset = 0.0;
        }
    }

    /// 把单行输入横向滚到末尾（光标/文本最右）的公开运行期入口（无需 `render`）。
    /// 总宽取自渲染缓存 `dnd_char_x` 末位（与滚轮那一路同口径）；缓存未就绪时为 0、自然空转。
    pub fn scroll_to_end(&mut self) {
        let total_w = self.dnd_char_x.borrow().last().copied().unwrap_or(0.0);
        let visible = (self.width - self.padding_left - self.padding_right - 2.0).max(0.0);
        self.scroll_offset = (total_w - visible).max(0.0);
    }

    /// 把单行输入横向滚到光标可见的公开运行期入口（无需 `render`）。
    /// 光标前缀宽取自 `dnd_char_x` 缓存，跟光标公式与 [`Input::update_scroll_offset`] 同口径（仅数据源换为缓存）。
    pub fn scroll_to_cursor(&mut self) {
        let (total_w, cursor_x) = {
            let cache = self.dnd_char_x.borrow();
            if cache.is_empty() {
                return;
            }
            let i = self.cursor.min(cache.len() - 1);
            (*cache.last().unwrap_or(&0.0), cache[i])
        };
        let visible = (self.width - self.padding_left - self.padding_right - 2.0).max(0.0);
        if visible <= 0.0 {
            return;
        }
        if total_w <= visible {
            self.scroll_offset = 0.0;
            return;
        }
        let mut off = self.scroll_offset;
        let cursor_visible_x = cursor_x - off;
        if cursor_visible_x > visible - 5.0 {
            off = cursor_x - visible + 5.0;
        } else if cursor_visible_x < 5.0 {
            off = (cursor_x - 5.0).max(0.0);
        }
        self.scroll_offset = off.clamp(0.0, total_w - visible);
    }

    pub fn set_ime_preedit(&mut self, preedit: Option<String>) {
        self.ime_preedit = preedit;
    }

    /// 回写兜底：widget→model 读取时，若仍有未上屏的合成串，返回
    /// `text` 在光标处插入 `ime_preedit` 后的值；无合成串时返回 `text` 本身。
    ///
    /// 失焦上屏（[`Input::finalize_ime_preedit`]）是主修法；本方法覆盖「未走失焦即回写」的
    /// 遗漏路径，保证回调读到的模型至少不丢正在组字的字符（屏幕上看到的 == 回调拿到的）。
    pub fn model_value_with_preedit(&self) -> String {
        match self.ime_preedit.as_deref() {
            Some(p) if !p.is_empty() => {
                let byte_idx = self.char_index_to_byte(self.cursor.min(self.text.chars().count()));
                let mut s = self.text.clone();
                s.insert_str(byte_idx, p);
                s
            }
            _ => self.text.clone(),
        }
    }

    pub fn commit_ime_text(&mut self, text: &str) {
        for c in text.chars() {
            self.insert_char(c);
        }
        self.ime_preedit = None;
    }

    /// 失焦 / 回调派发前对 IME 合成串（preedit）做收尾。
    ///
    /// `commit == true` 时把合成串按光标位置落进 `text`（走 [`Input::insert_char`]，天然受
    /// readonly / maxlength / 数字模式约束），再置空 preedit；`commit == false` 只丢弃合成串。
    /// 无论哪种，只要此前存在非空合成串就返回 `true`（调用方据此标脏 / 重绘）。
    ///
    /// 幂等：`take()` 使重复调用第二次即空转，故 [`Input::set_focused`] 与各失焦站点可安全叠加。
    pub fn finalize_ime_preedit(&mut self, commit: bool) -> bool {
        let preedit = match self.ime_preedit.take() {
            Some(p) if !p.is_empty() => p,
            _ => return false,
        };
        if commit {
            for c in preedit.chars() {
                self.insert_char(c);
            }
        }
        true
    }

    /// 返回当前光标（含 IME 合成串右缘）在**窗口逻辑坐标**下的矩形
    /// `(x, y, w, h)`，供上报 OS 输入法候选窗定位（`set_ime_cursor_area`）。
    ///
    /// 几何口径与 [`Input::render_cursor`] 逐字一致——同一处光标的绘制位即候选窗锚点：
    /// 文本原点减去横向滚动，加上光标前缀宽，再叠上正在组字的 preedit 宽（候选窗应贴在合成串之后）。
    pub fn ime_cursor_area(&self, render: &dyn huiyu_gui_graphics::render::Render) -> (f32, f32, f32, f32) {
        let border_width = 1.0f32;
        let text_x = self.x + self.padding_left + border_width - self.scroll_offset;
        let mut cursor_x = if self.text.is_empty() {
            text_x
        } else {
            text_x + render.get_text_width(&self.display_before_cursor(self.cursor), self.font_size)
        };
        if let Some(ref preedit) = self.ime_preedit {
            cursor_x += render.get_text_width(preedit, self.font_size);
        }
        let y = self.y + self.padding_top;
        let h = (self.height - self.padding_top - self.padding_bottom).max(1.0);
        (cursor_x, y, 2.0, h)
    }

    pub fn set_cursor_from_click(&mut self, click_x: f32, render: &dyn huiyu_gui_graphics::render::Render) {
        let border_width = 1.0f32;
        let text_start_x = self.x + self.padding_left + border_width;
        let relative_x = click_x - text_start_x + self.scroll_offset;
        
        tracing::debug!("set_cursor_from_click: click_x={}, text_start_x={}, scroll_offset={}, relative_x={}", 
                       click_x, text_start_x, self.scroll_offset, relative_x);
        
        if relative_x <= 0.0 {
            self.cursor = 0;
            tracing::debug!("set_cursor_from_click: cursor set to 0");
            return;
        }
        
        let chars: Vec<char> = self.text.chars().collect();
        let mut best_pos = 0;
        let mut best_diff = relative_x;
        
        for i in 0..=chars.len() {
            // 用与绘制同源的可见文本（密文态为圆点串）测量，保证点击定位与光标显示一致
            let text_before = self.display_before_cursor(i);
            let width = render.get_text_width(&text_before, self.font_size);
            let diff = (relative_x - width).abs();
            
            tracing::debug!("position {}: text_before='{}', width={}, diff={}", i, text_before, width, diff);
            
            if diff < best_diff {
                best_diff = diff;
                best_pos = i;
            }
        }
        
        self.cursor = best_pos;
        tracing::debug!("set_cursor_from_click: cursor set to {} (char position)", best_pos);
    }

    /// 无 `Render` 上下文的点击定位光标（advice #40）。
    /// `TabControl::handle_content_click` 下钻页内 Input 时拿不到 render，以字宽估算
    /// 取最近的字符插入位；满足「点进去即可继续编辑」的语义，精确定位留给 render 版。
    pub fn set_cursor_from_click_cached(&mut self, click_x: f32) {
        let text_start_x = self.x + self.padding_left + 1.0;
        let relative_x = click_x - text_start_x + self.scroll_offset;
        if relative_x <= 0.0 {
            self.cursor = 0;
            return;
        }
        let chars: Vec<char> = self.text.chars().collect();
        let mut best_pos = 0;
        let mut best_diff = relative_x;
        let mut acc = 0.0f32;
        for i in 0..=chars.len() {
            let diff = (relative_x - acc).abs();
            if diff < best_diff {
                best_diff = diff;
                best_pos = i;
            }
            if i < chars.len() {
                let ch = chars[i];
                let w = if ch.is_ascii() {
                    self.font_size * 0.55
                } else {
                    self.font_size
                };
                acc += w;
            }
        }
        self.cursor = best_pos;
    }

    pub fn start_drag_selection(&mut self, _render: &dyn huiyu_gui_graphics::render::Render) {
        self.start_drag_selection_cached();
        tracing::debug!("start_drag_selection: start_cursor={}", self.cursor);
    }

    /// 无 `Render` 上下文的起拖选（与 [`Self::start_drag_selection`] 同语义，供 Tab 页内下钻）。
    pub fn start_drag_selection_cached(&mut self) {
        self.is_dragging = true;
        self.drag_start_cursor = self.cursor;
        self.selection_start = Some(self.cursor);
        self.selection_end = Some(self.cursor);
    }
    
    pub fn update_drag_selection(&mut self, click_x: f32, render: &dyn huiyu_gui_graphics::render::Render) -> bool {
        if !self.is_dragging {
            return false;
        }
        
        let old_selection_end = self.selection_end;
        self.set_cursor_from_click(click_x, render);
        
        let new_selection_end = Some(self.cursor);
        if old_selection_end != new_selection_end {
            self.selection_start = Some(self.drag_start_cursor);
            self.selection_end = new_selection_end;
            tracing::debug!("update_drag_selection: start={}, end={}", self.drag_start_cursor, self.cursor);
            return true;
        }
        false
    }
    
    pub fn end_drag_selection(&mut self) -> Option<String> {
        if !self.is_dragging {
            return None;
        }
        
        self.is_dragging = false;
        let selected = self.get_selected_text();
        
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end)
            && start == end {
                self.selection_start = None;
                self.selection_end = None;
                tracing::debug!("end_drag_selection: no selection (start == end)");
                return None;
            }
        
        tracing::debug!("end_drag_selection: selected text='{}'", selected.as_ref().unwrap_or(&String::new()));
        selected
    }
    
    pub fn get_selected_text(&self) -> Option<String> {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            if start == end {
                return None;
            }
            let (min, max) = if start < end { (start, end) } else { (end, start) };
            let selected: String = self.text.chars().skip(min).take(max - min).collect();
            if selected.is_empty() {
                None
            } else {
                Some(selected)
            }
        } else {
            None
        }
    }
    
    pub fn clear_selection(&mut self) {
        self.selection_start = None;
        self.selection_end = None;
    }

    // ====================  残余：文字选区拖拽（缓存与反算）====================

    /// 渲染期刷新逐字符边界前缀宽缓存：`[i]` = 显示文本前 i 个字符的像素宽
    /// （与 [`Input::display_before_cursor`]、点击定位、选区高亮绘制同一测量口径）。
    fn capture_char_x(&self, render: &dyn huiyu_gui_graphics::render::Render) {
        let n = self.text.chars().count();
        let mut v = Vec::with_capacity(n + 1);
        for i in 0..=n {
            v.push(render.get_text_width(&self.display_before_cursor(i), self.font_size));
        }
        *self.dnd_char_x.borrow_mut() = v;
    }

    /// 文本原点屏幕绝对 x（含当前横向滚动）——与 `set_cursor_from_click` 同一几何口径
    /// （边框按固定 1.0 计，保持与既有点击定位/光标绘制一致）。
    fn dnd_text_origin_x(&self) -> f32 {
        self.x + self.padding_left + 1.0 - self.scroll_offset
    }

    /// 用缓存把屏幕 x 反算成光标 char 索引（最近边界归属）；缓存未就绪返回 `None`。
    fn caret_at_cached(&self, click_x: f32) -> Option<usize> {
        let cache = self.dnd_char_x.borrow();
        if cache.is_empty() {
            return None;
        }
        let rel = click_x - self.dnd_text_origin_x();
        let mut best = 0usize;
        let mut best_diff = (rel - cache.first().copied().unwrap_or(0.0)).abs();
        for (i, &cx) in cache.iter().enumerate() {
            let d = (rel - cx).abs();
            if d < best_diff {
                best_diff = d;
                best = i;
            }
        }
        Some(best.min(self.text.chars().count()))
    }

    /// 当前非空选区的屏幕包围盒 `(x, y, w, h)`；无选区、缓存未就绪或密文态返回 `None`
    /// （密文态禁拖出防把密码原文拖进别的控件）。
    fn selection_screen_rect(&self) -> Option<(f32, f32, f32, f32)> {
        if self.is_password && !self.password_revealed {
            return None;
        }
        let (a, b) = (self.selection_start?, self.selection_end?);
        if a == b {
            return None;
        }
        let (mn, mx) = if a < b { (a, b) } else { (b, a) };
        let cache = self.dnd_char_x.borrow();
        if cache.is_empty() {
            return None;
        }
        let origin = self.dnd_text_origin_x();
        let at = |i: usize| origin + cache.get(i).copied().unwrap_or_else(|| cache.last().copied().unwrap_or(0.0));
        let (x1, x2) = (at(mn), at(mx));
        Some((
            x1.min(x2),
            self.y + self.padding_top,
            (x2 - x1).max(1.0),
            (self.height - self.padding_top - self.padding_bottom).max(1.0),
        ))
    }

    /// 供注册表按下链判定：按下点是否应作为「拖起当前选区」交给 DnD 总线（而非原生拖动扩展选区）。
    pub fn press_starts_text_drag(&self, x: f32, y: f32) -> bool {
        if !self.has_nonempty_selection() {
            return false;
        }
        self.selection_screen_rect()
            .map(|(rx, ry, rw, rh)| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
            .unwrap_or(false)
    }

    // ==================== InputNumber（数字步进器）====================

    /// 数字模式下判断某字符是否允许插入：数字恒允许；小数点最多一个；负号仅当
    /// 下界为负且位于开头、文本尚无负号时允许。
    fn is_number_char_allowed(&self, c: char) -> bool {
        if c.is_ascii_digit() {
            return true;
        }
        if c == '.' {
            return !self.text.contains('.');
        }
        if c == '-' {
            return self.min < 0.0 && self.cursor == 0 && !self.text.contains('-');
        }
        false
    }

    /// 把当前文本解析为数值（空/非法返回 None）。
    fn parse_number(&self) -> Option<f64> {
        let t = self.text.trim();
        if t.is_empty() || t == "-" || t == "." || t == "-." {
            return None;
        }
        t.parse::<f64>().ok()
    }

    /// 把数值钳制到 [min, max]。
    fn clamp_number(&self, v: f64) -> f64 {
        v.max(self.min).min(self.max)
    }

    /// step 的小数位数（用于未显式配置 precision 时自动决定格式化精度）。
    fn step_decimals(&self) -> usize {
        let s = format!("{}", self.step);
        match s.split_once('.') {
            Some((_, frac)) => frac.chars().count(),
            None => 0,
        }
    }

    /// 按精度把数值格式化为文本（去掉多余的 -0）。
    fn format_number(&self, v: f64) -> String {
        let prec = self.precision.unwrap_or_else(|| self.step_decimals());
        let out = if prec == 0 {
            format!("{}", v.round() as i64)
        } else {
            format!("{:.*}", prec, v)
        };
        if out.chars().all(|c| c == '0' || c == '.' || c == '-') && out.starts_with('-') {
            // 归一化 -0 / -0.00 → 0 / 0.00
            return out[1..].to_string();
        }
        out
    }

    /// 以数值写回文本（光标置末尾、清选区）。
    pub(crate) fn set_text_number(&mut self, v: f64) {
        self.text = self.format_number(v);
        self.cursor = self.text.chars().count();
        self.selection_start = None;
        self.selection_end = None;
        // 调用方只有 `apply_step`（点 +/- 按钮）与 `normalize_number`（失焦/提交归一），
        // 都是用户动作引起的文本变化 ⇒ 计入编辑态（`advice §7.2`）。
        self.mark_edited();
    }

    /// 步进：在当前值上加/减一个 step，钳制到 `min,max` 后写回。空值视为 0 起算。
    pub fn apply_step(&mut self, dir: StepDir) {
        if !self.is_number {
            return;
        }
        let cur = self.parse_number().unwrap_or(0.0);
        let stepped = match dir {
            StepDir::Inc => cur + self.step,
            StepDir::Dec => cur - self.step,
        };
        self.set_text_number(self.clamp_number(stepped));
    }

    /// 失焦/提交时归一化：可解析则钳制+按精度格式化，不可解析（含空）则清空文本。
    pub fn normalize_number(&mut self) {
        if !self.is_number {
            return;
        }
        match self.parse_number() {
            Some(v) => {
                let c = self.clamp_number(v);
                // 仅当规范化后文本发生变化才重写，避免无谓移动光标
                if self.text != self.format_number(c) {
                    self.set_text_number(c);
                }
            }
            None => {
                if !self.text.is_empty() {
                    self.text.clear();
                    self.cursor = 0;
                    self.selection_start = None;
                    self.selection_end = None;
                    self.mark_edited();
                }
            }
        }
    }

    /// 步进按钮矩形：返回 (增大按钮, 减小按钮) 各自的 (x, y, w, h)；
    /// 非数字模式或未开启 controls 时返回 (None, None)。render 与命中判定共用同一几何。
    fn step_rects(&self) -> (StepButtonRect, StepButtonRect) {
        if !self.is_number || !self.controls {
            return (None, None);
        }
        let bw = self.step_button_width;
        if bw <= 0.0 {
            return (None, None);
        }
        if self.controls_position == "right" {
            // 右侧上下堆叠：上半=增大(▲)，下半=减小(▼)
            let rx = self.x + self.width - bw;
            let half = self.height / 2.0;
            (
                Some((rx, self.y, bw, half)),
                Some((rx, self.y + half, bw, half)),
            )
        } else {
            // 两侧布局：左侧=减小(−)，右侧=增大(+)
            (
                Some((self.x + self.width - bw, self.y, bw, self.height)),
                Some((self.x, self.y, bw, self.height)),
            )
        }
    }

    /// 点击是否落在某个步进按钮上，返回其步进方向。
    pub fn step_button_dir(&self, click_x: f32, click_y: f32) -> Option<StepDir> {
        let (inc, dec) = self.step_rects();
        let hit = |r: &(f32, f32, f32, f32)| {
            click_x >= r.0 && click_x <= r.0 + r.2 && click_y >= r.1 && click_y <= r.1 + r.3
        };
        if let Some(r) = inc
            && hit(&r) {
                return Some(StepDir::Inc);
            }
        if let Some(r) = dec
            && hit(&r) {
                return Some(StepDir::Dec);
            }
        None
    }

    /// 绘制步进按钮：分隔线 + 字形（− / + 或 ▲ / ▼）。禁用态以淡色呈现。
    fn render_stepper(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_number || !self.controls {
            return;
        }
        let (inc, dec) = self.step_rects();
        if inc.is_none() && dec.is_none() {
            return;
        }

        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();
        let glyph_color = if self.is_disabled {
            theme.input_fg_disabled
        } else {
            theme.input_placeholder_color
        };
        let sep_color = theme.input_border_normal;
        let bw = self.step_button_width;

        // 分隔线：按钮与文本区之间画竖线；右侧堆叠时再在上下两块之间画横线。
        let sep_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(sep_color)));
        let vline = |render: &mut dyn huiyu_gui_graphics::render::Render, x: f32| {
            let l = Line {
                p1: Point::new(x as i32, (self.y + 1.0) as i32),
                p2: Point::new(x as i32, (self.y + self.height - 1.0) as i32),
                width: 1.0,
                color: sep_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(l, sep_attr.clone())));
        };
        if self.controls_position == "right" {
            if let Some((rx, _, _, _)) = inc {
                vline(render, rx);
                let mid = self.y + self.height / 2.0;
                let hl = Line {
                    p1: Point::new(rx as i32, mid as i32),
                    p2: Point::new((rx + bw) as i32, mid as i32),
                    width: 1.0,
                    color: sep_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(hl, sep_attr.clone())));
            }
        } else {
            // 两侧：左块(dec/−)右缘、右块(inc/+)左缘各画一条竖线
            if let Some((lx, _, _, _)) = dec {
                vline(render, lx + bw);
            }
            if let Some((rx, _, _, _)) = inc {
                vline(render, rx);
            }
        }

        // 字形：− / + （两侧）或 ▲ / ▼ （右侧堆叠）
        let glyph_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(glyph_color)));
        let stroke = |render: &mut dyn huiyu_gui_graphics::render::Render,
                      (x1, y1, x2, y2): (f32, f32, f32, f32)| {
            let l = Line {
                p1: Point::new(x1 as i32, y1 as i32),
                p2: Point::new(x2 as i32, y2 as i32),
                width: 1.0,
                color: glyph_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(l, glyph_attr.clone())));
        };

        if self.controls_position == "right" {
            // inc=上半=增大(▲)；dec=下半=减小(▼)
            if let Some((x, y, w, h)) = inc {
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                let s = 3.5;
                stroke(render, (cx - s, cy + s * 0.5, cx, cy - s * 0.6));
                stroke(render, (cx, cy - s * 0.6, cx + s, cy + s * 0.5));
            }
            if let Some((x, y, w, h)) = dec {
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                let s = 3.5;
                stroke(render, (cx - s, cy - s * 0.5, cx, cy + s * 0.6));
                stroke(render, (cx, cy + s * 0.6, cx + s, cy - s * 0.5));
            }
        } else {
            // dec=左块=减小(−)；inc=右块=增大(+)
            if let Some((x, y, w, h)) = dec {
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                let s = 5.0;
                stroke(render, (cx - s, cy, cx + s, cy)); // −
            }
            if let Some((x, y, w, h)) = inc {
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                let s = 5.0;
                stroke(render, (cx - s, cy, cx + s, cy)); // + 横
                stroke(render, (cx, cy - s, cx, cy + s)); // + 竖
            }
        }
    }
}

impl Input {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        if !self.visible {
            return;
        }

        // 残余：渲染期缓存逐字符边界前缀宽，供文字选区拖拽总线交互期无 render 反算光标（与 TextArea 同法）。
        self.capture_char_x(render);

        let theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(1.0);

        let bg_style: ColorStyle = if self.is_disabled {
            ColorStyle::Color(Color::rgba(theme.input_bg_disabled.red, theme.input_bg_disabled.green, theme.input_bg_disabled.blue, self.opacity))
        } else if self.is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(hover_bg),
                    Color::rgba(theme.input_bg_hover.red, theme.input_bg_hover.green, theme.input_bg_hover.blue, self.opacity))
            } else {
                match &self.background_color {
                    Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
                    Some(cs) => cs.clone(),
                    None => ColorStyle::Color(Color::rgba(theme.input_bg_hover.red, theme.input_bg_hover.green, theme.input_bg_hover.blue, self.opacity)),
                }
            }
        } else {
            match &self.background_color {
                Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
                Some(cs) => cs.clone(),
                None => ColorStyle::Color(Color::rgba(theme.input_bg_normal.red, theme.input_bg_normal.green, theme.input_bg_normal.blue, self.opacity)),
            }
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if actual_border_width > 0.0 {
            // 统一使用外层+内层矩形方案，避免整数截断和 stroke 毛边问题
            // 边框 ColorStyle：border-color / hover-border-color 为 Option<String>，支持纯色与 linear-gradient 渐变。
            // 采用外层(边框)+内层(背景)矩形方案，渐变按外层矩形包围盒计算，在边框环带上自然呈现。
            let border_style = if self.is_disabled {
                ColorStyle::Color(theme.input_border_disabled)
            } else if self.border_color.is_some() {
                crate::ui::gradient_util::resolve_paint(self.border_color.as_ref(), theme.input_border_normal)
            } else if self.minlength.is_some_and(|min| self.text.chars().count() < min) {
                ColorStyle::Color(theme.input_border_error)
            } else if self.is_focused {
                ColorStyle::Color(theme.input_border_focused)
            } else if self.is_hovered {
                crate::ui::gradient_util::resolve_paint(self.hover_border_color.as_ref(), theme.input_border_hover)
            } else {
                ColorStyle::Color(theme.input_border_normal)
            };

            if radius > 0.0 {
                // 有圆角：外层圆角矩形（边框色）+ 内层圆角矩形（背景色）
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_radius_val = (radius - actual_border_width).max(0.0);
                    let inner_radius = Radius::new_with_same(Unit::Px(inner_radius_val as i32));
                    let inner_rect = Rectangle::new_with_radius(
                        inner_x as i32, inner_y as i32,
                        inner_w as i32, inner_h as i32,
                        inner_radius,
                    );
                    let inner_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                    render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                // 无圆角：外层矩形（边框色）+ 内层矩形（背景色）
                let outer_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(border_style));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = self.x + actual_border_width;
                let inner_y = self.y + actual_border_width;
                let inner_w = self.width - 2.0 * actual_border_width;
                let inner_h = self.height - 2.0 * actual_border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                    render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(inner_rect, inner_draw_attr)));
                }
            }
        } else {
            // 无边框：直接填充背景
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rounded_rect = Rectangle::new_with_radius(
                    self.x as i32, self.y as i32,
                    self.width as i32, self.height as i32,
                    rounded_radius,
                );
                let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rounded_rect, bg_draw_attr)));
            } else {
                let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(bg_rect, bg_draw_attr)));
            }
        }

        let text_x = self.x + self.padding_left + actual_border_width - self.scroll_offset;
        let text_y = self.y + (self.height - self.font_size) / 2.0;

        let clip_rect = Rect::new(
            self.x + actual_border_width,
            self.y + actual_border_width,
            self.width - 2.0 * actual_border_width,
            self.height - 2.0 * actual_border_width
        );

        // 光标先于文本绘制：竖线落在字形下层，只占字符间隙而不盖住字母像素
        // （此前光标画在文字之上，会挖掉光标处字母的左缘，看起来像占了一个字的宽度）。
        self.render_cursor(render);

        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let before_selection: String = self.text.chars().take(min).collect();
            let selection_text: String = self.text.chars().skip(min).take(max - min).collect();
            
            let before_width = render.get_text_width(&before_selection, self.font_size);
            let selection_width = render.get_text_width(&selection_text, self.font_size);
            
            let sel_rect = Rectangle {
                x: (text_x + before_width) as i32,
                y: (self.y + self.padding_top) as i32,
                width: selection_width as i32,
                height: (self.height - self.padding_top - self.padding_bottom) as i32,
                radius: None,
            };
            let sel_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(self.selection_color),
                }),
                clip_mask: Some(clip_rect.clone()),
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(sel_rect, sel_draw_attr)));
        }

        // 合成串只在「有焦点」时才算可见（失焦已在 set_focused 里上屏/清空，
        // 此处再以 is_focused 兜底，杜绝「无焦点 + 有 preedit」的灰字幽灵）。
        let visible_preedit = self.is_focused
            && self.ime_preedit.as_deref().is_some_and(|p| !p.is_empty());
        if self.text.is_empty() && !visible_preedit {
            let placeholder_y = self.y + (self.height - self.placeholder_font_size) / 2.0;
            let font = Font::new(self.placeholder_font_family.clone(), self.placeholder_font_size);
            let mut text = Text::new(text_x as i32, placeholder_y as i32, self.placeholder.clone());
            text.font = font;
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else {
            let font = Font::new(self.font_family.clone(), self.font_size);
            let display_text = if self.is_password && !self.password_revealed {
                "\u{2022}".repeat(self.text.chars().count())
            } else {
                self.text.clone()
            };
            let fg_color = if self.is_disabled {
                theme.input_fg_disabled
            } else {
                self.foreground_color
            };
            let mut text = Text::new(text_x as i32, text_y as i32, display_text);
            text.font = font.clone();
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg_color)))
                .clip_mask(clip_rect.clone());
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

            if visible_preedit
                && let Some(ref preedit) = self.ime_preedit {
                    let text_before_cursor: String = self.text.chars().take(self.cursor).collect();
                    let cursor_text_x = text_x + render.get_text_width(&text_before_cursor, self.font_size);
                    let mut preedit_text = Text::new(cursor_text_x as i32, text_y as i32, preedit.clone());
                    preedit_text.font = font;
                    // 合成串不再复用 placeholder 灰（旧值 #C8C8C8 与占位符同色系，
                    // 会被误读成「没输入」），改用正文色绘制，语义上与已上屏文本一致。
                    let preedit_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg_color)))
                        .clip_mask(clip_rect);
                    render.draw_shape(Shape::Text(ShapeAttr(preedit_text, preedit_draw_attr)));
                }
        }

        self.render_clear_button(render);
        self.render_password_toggle(render);
        self.render_stepper(render);
    }
    
    fn render_clear_button(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        // 悬停或聚焦时才显示清除按钮（与 is_clear_button_clicked 命中判定配合）
        if !self.is_clearable || self.is_disabled || self.text.is_empty() {
            return;
        }
        if !self.is_hovered && !self.is_focused {
            return;
        }

        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();

        let clear_btn_size = 16.0f32;
        let clear_btn_x = self.x + self.width - clear_btn_size - 8.0;
        let clear_btn_y = self.y + (self.height - clear_btn_size) / 2.0;

        // 背景圆形按钮
        let clear_bg_color = theme.input_clear_button_bg;
        let bg_circle = huiyu_gui_graphics::basic_shape::circle::Circle::new(
            clear_btn_x + clear_btn_size / 2.0,
            clear_btn_y + clear_btn_size / 2.0,
            clear_btn_size / 2.0,
        );
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(clear_bg_color)));
        render.draw_shape(Shape::Circle(huiyu_gui_graphics::shape::ShapeAttr(bg_circle, bg_draw_attr)));

        // × 图标：两条对角线
        let x_color = theme.input_clear_x_color;
        let line_width = 1.6f32;
        let pad = 4.5f32;
        let x_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(line_width as u32).color_style(ColorStyle::Color(x_color)));

        let diag1 = Line {
            p1: Point::new((clear_btn_x + pad) as i32, (clear_btn_y + pad) as i32),
            p2: Point::new((clear_btn_x + clear_btn_size - pad) as i32, (clear_btn_y + clear_btn_size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(huiyu_gui_graphics::shape::ShapeAttr(diag1, x_draw_attr.clone())));

        let diag2 = Line {
            p1: Point::new((clear_btn_x + clear_btn_size - pad) as i32, (clear_btn_y + pad) as i32),
            p2: Point::new((clear_btn_x + pad) as i32, (clear_btn_y + clear_btn_size - pad) as i32),
            width: line_width,
            color: x_color,
        };
        render.draw_shape(Shape::Line(huiyu_gui_graphics::shape::ShapeAttr(diag2, x_draw_attr)));
    }
    
    pub fn is_clear_button_clicked(&self, click_x: f32, click_y: f32) -> bool {
        if !self.is_clearable || self.text.is_empty() {
            return false;
        }
        
        let clear_btn_size = 16.0f32;
        let clear_btn_x = self.x + self.width - clear_btn_size - 8.0;
        let clear_btn_y = self.y + (self.height - clear_btn_size) / 2.0;
        
        click_x >= clear_btn_x && click_x <= clear_btn_x + clear_btn_size &&
        click_y >= clear_btn_y && click_y <= clear_btn_y + clear_btn_size
    }
    
    pub fn clear_text(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.scroll_offset = 0.0;
        self.selection_start = None;
        self.selection_end = None;
        // 点清除按钮同样是用户动作：清空后模型若还留着旧值，不该把框再填满（`advice §7.2`）。
        self.mark_edited();
    }

    /// 密码显隐切换图标（眼睛）的命中矩形 (x, y, size)；非密码模式、未开启 show-password-icon 或禁用时返回 None。
    /// 与 render_password_toggle / is_password_toggle_clicked 共用同一几何，保证绘制与命中一致。
    fn password_toggle_rect(&self) -> Option<(f32, f32, f32)> {
        if !self.is_password || !self.show_password_icon || self.is_disabled {
            return None;
        }
        let size = 16.0f32;
        let mut x = self.x + self.width - size - 8.0;
        // 清除按钮同时显示时（可清除 + 有内容 + 悬停/聚焦），图标左移避让，二者不重叠
        if self.is_clearable && !self.text.is_empty() && (self.is_hovered || self.is_focused) {
            x -= 20.0;
        }
        let y = self.y + (self.height - size) / 2.0;
        Some((x, y, size))
    }

    /// 点击是否落在密码显隐切换图标上
    pub fn is_password_toggle_clicked(&self, click_x: f32, click_y: f32) -> bool {
        if let Some((x, y, size)) = self.password_toggle_rect() {
            click_x >= x && click_x <= x + size && click_y >= y && click_y <= y + size
        } else {
            false
        }
    }

    /// 切换密码明文/密文显示
    pub fn toggle_password_visible(&mut self) {
        self.password_revealed = !self.password_revealed;
    }

    /// 绘制密码显隐切换图标（眼睛）：眼形椭圆轮廓 + 瞳孔；密文态（password_revealed=false）加一条斜杠，
    /// 直观表达「当前隐藏，点击显示 / 当前显示，点击隐藏」。
    fn render_password_toggle(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        let (bx, by, size) = match self.password_toggle_rect() {
            Some(r) => r,
            None => return,
        };

        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::circle::Circle;
        use huiyu_gui_graphics::basic_shape::ellipse::Ellipse;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();
        let color = theme.input_placeholder_color;
        let cx = bx + size / 2.0;
        let cy = by + size / 2.0;

        // 自定义图标优先：明文/密文两态分别可配（password-visible-icon / password-hidden-icon）。
        // 配置了当前态对应的字形（文本/emoji）则以字形绘制并取代内置眼睛；未配置回退下方程序化绘制。
        let custom_icon: Option<&str> = {
            let raw = if self.password_revealed {
                self.password_visible_icon.as_deref()
            } else {
                self.password_hidden_icon.as_deref()
            };
            raw.map(|s| s.trim()).filter(|s| !s.is_empty())
        };
        if let Some(icon) = custom_icon {
            let font = Font::new(self.font_family.clone(), size);
            let w = render.get_text_width(icon, size);
            let mut text = Text::new((cx - w / 2.0) as i32, (cy - size / 2.0) as i32, icon.to_string());
            text.font = font;
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, attr)));
            return;
        }

        // 眼形轮廓（横向椭圆描边）
        let eye = Ellipse {
            center: Point::new(cx as i32, cy as i32),
            radius_a: 6.5,
            radius_b: 4.0,
        };
        let eye_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Ellipse(ShapeAttr(eye, eye_attr)));

        // 瞳孔（始终绘制，表示这是一只眼睛）
        let pupil = Circle::new(cx, cy, 2.0);
        let pupil_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Circle(ShapeAttr(pupil, pupil_attr)));

        // 密文态：加一条从左上到右下的斜杠（visibility-off 语义）
        if !self.password_revealed {
            let slash = Line {
                p1: Point::new((cx - 6.5) as i32, (cy - 5.0) as i32),
                p2: Point::new((cx + 6.5) as i32, (cy + 5.0) as i32),
                width: 1.2,
                color,
            };
            let slash_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Line(ShapeAttr(slash, slash_attr)));
        }
    }
    
    /// 光标绘制与点击定位共用的「游标前可见文本」：密文态返回与 render 绘制同源的
    /// 圆点串（U+2022 × 游标位置），否则返回真实文本前缀。圆点宽度与真实字符宽度不同，
    /// 若测量仍用真实文本，光标位置/命中会与实际渲染的圆点串错位。
    fn display_before_cursor(&self, cursor: usize) -> String {
        if self.is_password && !self.password_revealed {
            "\u{2022}".repeat(cursor)
        } else {
            self.text.chars().take(cursor).collect()
        }
    }

    pub fn render_cursor(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        // 每帧整控件重绘：熄灭相位直接不画即可，无需再铺一块背景色矩形「擦掉」光标。
        // 旧实现在闪烁熄灭时仍画 2px 背景色矩形，既会挖掉光标处的字形像素
        // （视觉上光标位置占用了字母宽度），在渐变/半透明背景上还会露出恒亮色条。
        if !self.is_focused || self.is_disabled || !self.cursor_visible.get() {
            return;
        }

        let border_width = 1.0f32;
        let text_x = self.x + self.padding_left + border_width - self.scroll_offset;
        
        let mut cursor_x = if self.text.is_empty() {
            text_x
        } else {
            let text_before_cursor = self.display_before_cursor(self.cursor);
            text_x + render.get_text_width(&text_before_cursor, self.font_size)
        };
        
        if let Some(ref preedit) = self.ime_preedit {
            cursor_x += render.get_text_width(preedit, self.font_size);
        }
        
        let cursor_rect = Rectangle {
            x: cursor_x as i32,
            y: (self.y + self.padding_top) as i32,
            width: 2,
            height: (self.height - self.padding_top - self.padding_bottom) as i32,
            radius: None,
        };
        
        let color = self.cursor_color;

        let clip_rect = Rect::new(
            self.x + border_width,
            self.y + border_width,
            self.width - 2.0 * border_width,
            self.height - 2.0 * border_width
        );
        
        let cursor_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(color),
            }),
            clip_mask: Some(clip_rect),
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(cursor_rect, cursor_draw_attr)));
    }
    
    /// 帧同步驱动光标闪烁，由 tick_loading_widgets 每帧调用
    /// 返回 true 表示光标可见性发生了变化
    pub fn tick_cursor(&self) -> bool {
        if !self.is_focused || self.is_disabled {
            return false;
        }
        let count = self.cursor_blink_counter.get() + 1;
        if count >= self.cursor_blink_interval {
            self.cursor_blink_counter.set(0);
            self.cursor_visible.set(!self.cursor_visible.get());
            return true;
        }
        self.cursor_blink_counter.set(count);
        false
    }
    
    pub fn is_cursor_visible(&self) -> bool {
        self.cursor_visible.get()
    }
    
    pub fn set_focused(&mut self, focused: bool) {
        // 由未聚焦转为聚焦时，快照当前文本，供失焦时判断内容是否改变（决定是否派发 @change）
        if focused && !self.is_focused {
            self.text_on_focus = self.text.clone();
        }
        self.is_focused = focused;
        if focused {
            self.cursor_visible.set(true);
            self.cursor_blink_counter.set(0);
        } else {
            // 失焦先上屏——把残留的 IME 合成串落进 text，避免「灰字幽灵 + 模型为空」。
            // 各失焦站点（registry / 容器 clear_input_focus）均经本函数收口，故在此统一处理即可全覆盖。
            self.finalize_ime_preedit(true);
            // 失焦时隐藏光标
            self.cursor_visible.set(false);
        }
        // **advice §7.2 / §8.1**：获焦 = 新一轮编辑开始（此刻框与模型一致，重放照常归一），
        // 故在**获焦**时清闩；**失焦不清**——闩位还兼着「框内文本是用户打的，反写回模型时它说了算」
        // 这一重语义（`WidgetRegistry::get_input_bindings` 据此判断该不该把框内文本写回模型）。
        // 失焦后再清会把「用户改过」这件事一并抹掉，陈旧框就有机会在之后的某次点击里
        // 把旧文本反盖进新模型（advice §8.1 的伴生形态）。护栏本身靠 `is_editing()` 的
        // `is_focused` 条件已自动失效，不需要靠清闩来解除。
        if focused {
            self.editing = false;
        }
    }

}

/// Input 的运行期态快照载荷。
///
/// 这些都是「光标/选区/输入法/明暗文切换」这类只活在当前实例里的态，且字段全为
/// `#[bind(skip)]`（宏不认 ⇒ 无绑定通道）：重建后光标弹回开头、选区清空、密文态打回圆点，
/// 而注册表的 `focused_id` **并不随 `clear()` 清除**（件 id 跨重建稳定），于是新实例上出现
/// 「注册表认为有焦点、控件自报无焦点」的错位：看得见的光标消失、按键无处可去。
///
/// `text` 只在**未声明 `text`/`value` 绑定**时才认领：那两个属性名走的是 `set_attr` 手工分支
/// （绑定重放会下发模型新值），快照再带一份就会用旧全文盖掉模型，同时把光标弹回旧位置。
pub struct InputRuntimeState {
    /// 全文（仅无绑定时 Some；有绑定时归模型所有）
    pub text: Option<String>,
    /// 光标字符索引（回注按新文本长度钳制）
    pub cursor: usize,
    /// 选区起/止（已钳制回注）
    pub selection_start: Option<usize>,
    pub selection_end: Option<usize>,
    /// 文本水平滚动偏移
    pub scroll_offset: f32,
    /// 是否持有焦点（与注册表 `focused_id` 保持同口径）
    pub is_focused: bool,
    /// 获焦瞬间的文本快照（失焦时据此判断是否发 `@change`；焦点都搬了就不该丢它，
    /// 否则重建后首次失焦会误判「内容未变」而漏发，或误判「已变」而多推一次）
    pub text_on_focus: String,
    /// 输入法组合中的文本
    pub ime_preedit: Option<String>,
    /// 密文是否已切为明文（仅无 `show-password` 绑定时 Some）
    pub password_revealed: Option<bool>,
}

impl InputRuntimeState {
    /// 无任何编辑痕迹时不交载荷：绝大多数 Input 在重建前后都是空光标无焦点。
    fn is_idle(&self) -> bool {
        !self.is_focused
            && self.cursor == 0
            && self.selection_start.is_none()
            && self.selection_end.is_none()
            && self.scroll_offset == 0.0
            && self.text.is_none()
            && self.ime_preedit.is_none()
            && self.password_revealed != Some(true)
    }
}

impl Widget for Input {
    // =====  残余：文字选区拖拽（TextArea/RichEditor 同法，单行版）=====

    /// 仅当按下落在非空选区内时才是拖拽源（携带选区文本）；区外/无选区交原生拖动扩展选区。
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        if !self.has_nonempty_selection() {
            return None;
        }
        let rect = self.selection_screen_rect()?;
        if !(x >= rect.0 && x <= rect.0 + rect.2 && y >= rect.1 && y <= rect.1 + rect.3) {
            return None;
        }
        let text = self.get_selected_text()?;
        Some((self.selection_start.unwrap_or(0), text, rect))
    }

    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.get_selected_text().map(|s| Box::new(s) as Box<dyn std::any::Any + Send + Sync>)
    }

    /// 落点插入位：屏幕 x 用缓存前缀宽反算光标索引；落在组件框外或缓存未就绪则 `None`。
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        self.caret_at_cached(x)
    }

    /// 插入指示线：落点光标处一条 2px 竖线（组件全高）。
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let cache = self.dnd_char_x.borrow();
        if cache.is_empty() {
            return None;
        }
        let i = index.min(cache.len() - 1);
        let cx = self.dnd_text_origin_x() + cache[i];
        Some((cx - 1.0, self.y, 2.0, self.height))
    }

    /// 边缘自动滚动：拖拽悬停左/右缘时按 1/4 视宽步进横向滚动（上限由缓存推得，无需 render）。
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let before = self.scroll_offset;
        let total_w = self.dnd_char_x.borrow().last().copied().unwrap_or(0.0);
        let visible = (self.width - self.padding_left - self.padding_right - 2.0).max(0.0);
        let max_scroll = (total_w - visible).max(0.0);
        let step = (self.width * 0.25).max(24.0);
        if x < self.x + edge {
            self.scroll_offset = (self.scroll_offset - step).max(0.0);
        } else if x > self.x + self.width - edge {
            self.scroll_offset = (self.scroll_offset + step).min(max_scroll);
        } else {
            return false;
        }
        (self.scroll_offset - before).abs() > 0.01
    }

    fn dnd_requires_item_source(&self) -> bool {
        true
    }

    fn dnd_accepts_text(&self) -> bool {
        true
    }

    /// 同源移动：把当前选区文本搬到落点光标处。落点在选区内/紧贴视为不动（交应用侧 `@drop`）。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, x: f32, _y: f32) -> DndAuto {
        if self.is_readonly || self.is_disabled || (self.is_password && !self.password_revealed) {
            return DndAuto::Ignored;
        }
        let Some(text) = self.get_selected_text() else {
            return DndAuto::Ignored;
        };
        let Some(caret) = self.caret_at_cached(x) else {
            return DndAuto::Ignored;
        };
        let (s, e) = match (self.selection_start, self.selection_end) {
            (Some(a), Some(b)) if a != b => (a.min(b), a.max(b)),
            _ => return DndAuto::Ignored,
        };
        if caret >= s && caret <= e {
            return DndAuto::Ignored;
        }
        let sel_len = e - s;
        self.delete_selection(); // 光标停在 s，选区清空
        // 删除使 s 之后的索引整体前移 sel_len，据此校正落点。
        let new_caret = if caret > e { caret - sel_len } else { caret };
        self.cursor = new_caret.min(self.text.chars().count());
        self.insert_str(&text);
        DndAuto::Restructured
    }

    /// 跨控件复制：在落点光标处插入拖来的文字（有选区先替换）；`insert_str` 自带
    /// 换行过滤与 maxlength/数字模式约束。
    fn dnd_insert_text(&mut self, text: &str, x: f32, _y: f32) -> bool {
        if self.is_readonly || self.is_disabled || text.is_empty() {
            return false;
        }
        let Some(caret) = self.caret_at_cached(x) else {
            return false;
        };
        self.clear_selection();
        self.cursor = caret.min(self.text.chars().count());
        self.insert_str(text);
        true
    }

    ///  残余：文字拖拽落地后交回全文快照，总线据此补发 `@input`（与逐键输入同一条绑定链路）。
    fn dnd_text_snapshot(&self) -> Option<String> {
        Some(self.text.clone())
    }

    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        Input::render(self, render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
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

    // =====  运行期态自述：光标/选区/焦点/密文切换态随整树重建一同存活 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let bound = |name: &str| bound_attrs.iter().any(|a| a == name);
        let state = InputRuntimeState {
            // `text` 与 `value` 是同一个手工分支的两个名字，任一被绑就不认领
            text: (!bound("text") && !bound("value") && !self.text.is_empty())
                .then(|| self.text.clone()),
            cursor: self.cursor,
            selection_start: self.selection_start,
            selection_end: self.selection_end,
            scroll_offset: self.scroll_offset,
            is_focused: self.is_focused,
            text_on_focus: self.text_on_focus.clone(),
            ime_preedit: self.ime_preedit.clone(),
            password_revealed: (!bound("show-password") && self.password_revealed)
                .then_some(true),
        };
        if state.is_idle() {
            return None;
        }
        Some(Box::new(state))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<InputRuntimeState>() else { return };
        if let Some(text) = st.text {
            self.text = text;
        }
        // 长度钳制（取交集口径）：文本可能来自绑定重放而变长变短，旧索引越界会直接
        // 让后续 `&text[..cursor]` 类切片越界，故先钉回字符数以内。
        let len = self.text.chars().count();
        self.cursor = st.cursor.min(len);
        self.selection_start = st.selection_start.map(|v| v.min(len));
        self.selection_end = st.selection_end.map(|v| v.min(len));
        self.scroll_offset = st.scroll_offset.max(0.0);
        self.ime_preedit = st.ime_preedit;
        if let Some(revealed) = st.password_revealed {
            self.password_revealed = revealed;
        }
        if st.is_focused {
            self.is_focused = true;
            self.text_on_focus = st.text_on_focus;
            // 与 `set_focused(true)` 同法重置闪烁相位，否则回注后光标可能长期停在「不可见」半周期
            self.cursor_visible.set(true);
            self.cursor_blink_counter.set(0);
            // **advice §7.2**：重建前若「聚焦着且框内文本已不同于获焦快照」，用户就是还在编辑，
            // 把编辑闩一并搬过来——否则重建后第一轮重放就会拿陈旧模型值盖进框里，编辑态凭空丢一次。
            // 快照里没有 `editing` 位是刻意的：它本可由「焦点 + 文本 vs 获焦快照」推出，多存一份
            // 只会多一处会漂移的真相（且纯选区变化本就无需进快照）。
            self.editing = self.text != self.text_on_focus;
        }
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 需伴随副作用的两个属性手动处理（不走字段宏）：
        match attr_name {
            // DSL 构建期以 `value:` 书写初值，`{{}}` 动态绑定推送亦走 "value"，与 "text" 同义；
            // 同步把光标置到末尾，与用户输入后的行为一致。
            "text" | "value" => {
                // 绑定重放（每次事件回调后属性绑定会整表重推一遍）常把「未变的全文」推回来：
                // 此时不动文本也不动光标/选区，否则用户点在中段编辑会被逐键弹回末尾
                // （退格删到末尾字符、插入落到尾部），表现为「输不进去 / 改错位置」。
                if self.text == value {
                    return;
                }
                // IME 组字态防吸收：聚焦且正在组字时，model→widget 的绑定重放会把
                // `get_input_bindings` 回写的「text + 未上屏合成串」（见
                // `model_value_with_preedit`）原样推回本组件；此时 `ime_preedit` 仍挂着，
                // 一旦写进 `text`，屏显就变成 text(含合成串)+合成串 翻倍，且每轮重放
                // 再多一份——切换输入法时 OS 终止当前合成（Preedit("") + Commit(原始拼音)）
                // 派发回调触发属性重放，与新 IME 的组字交错，正是「切换输入法后内容
                // 重复翻倍」的根源。组字期间一律不接收 text 回写；合成结束（commit/失焦
                // 置空 preedit）后的下一轮重放值已不含合成串，照常落笔，无永久丢失。
                if self.is_focused
                    && self.ime_preedit.as_deref().is_some_and(|p| !p.is_empty())
                {
                    return;
                }
                // 焦点内且用户自上次推入后又改过文本 ⇒ **绑定重放**不得把模型值
                // 盖回框里（那正是「每输入完就自动刷回原来的名字、光标跳到末尾」的末端机制）。
                // 三个条件缺一即放行，见 `widget_factory::should_guard_text_edit`：护栏恒开（原
                // `HYGUI_INPUT_EDIT_GUARD` 环境变量已固化删除）；不在重放作用域（DSL 构建期初值、
                // 应用侧显式 `set_widget_attr`）⇒ 照旧落笔。
                if crate::ui::widget_factory::should_guard_text_edit(self.is_editing()) {
                    tracing::debug!(
                        "Input#{}：跳过绑定重放对 text 的覆盖（模型值={value:?}，框内={:?}）——\
                         焦点内且用户正在编辑",
                        self.id,
                        self.text
                    );
                    return;
                }
                self.text = value.to_string();
                self.cursor = value.chars().count();
                // 这次推入**被接受** ⇒ 框内内容与模型重新一致，编辑闩复位
                // （`editing` 的定义就是「自上次被接受的 `set_attr` 以来是否又有键入」）。
                self.editing = false;
                return;
            }
            // 禁用时需连带清除焦点/悬停/按下态。
            "disabled" => {
                self.is_disabled = crate::ui::attr_parse::parse_bool(value);
                if self.is_disabled {
                    self.is_focused = false;
                    self.is_hovered = false;
                    self.is_pressed = false;
                }
                return;
            }
            _ => {}
        }
        // 其余可解析字段（placeholder/color/background-color/border-color/font-size/
        // password/show-password/readonly/maxlength/minlength 等）交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use crate::component::widget::widget_trait::{WidgetPtr, WidgetRegistry};
    use crate::event::EventType;

    /// 构造一个可无 render 反算光标的 Input：文本原点屏 x = `x + 7`（padding_left 6 + 边框 1），
    /// 第 j 个插入位屏 x = `x + 7 + j*char_w`。默认 padding_top/bottom 6 → 选区带 y∈[6,26]。（缓存手播，绕过 render 测宽）
    fn line_input(text: &str, x: f32, char_w: f32) -> Input {
        let mut inp = Input { x, y: 0.0, width: 200.0, height: 32.0, text: text.to_string(), cursor: 0, ..Default::default() };
        let n = text.chars().count();
        let char_x: Vec<f32> = (0..=n).map(|j| j as f32 * char_w).collect();
        inp.dnd_char_x = RefCell::new(char_x);
        inp
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4); // "bcd"，选区屏 x 范围 [17, 47]
        let hit = Widget::hit_drag_item(&inp, 30.0, 13.0).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        assert!(Widget::hit_drag_item(&inp, 5.0, 13.0).is_none());
        let inp2 = line_input("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&inp2, 30.0, 13.0).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"，删后索引前移量据此校正。
    #[test]
    fn same_widget_move_forward_and_backward() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 7.0, 13.0), DndAuto::Restructured);
        assert_eq!(inp.text, "bcdae");
        assert!(inp.selection_start.is_none() && inp.selection_end.is_none(), "移动后应清选区");

        let mut inp2 = line_input("abcde", 0.0, 10.0);
        inp2.selection_start = Some(1);
        inp2.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp2, None, 57.0, 13.0), DndAuto::Restructured);
        assert_eq!(inp2.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管（交应用侧 `@drop`）。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 27.0, 13.0), DndAuto::Ignored); // 光标 2 在 [1,4] 内
        assert_eq!(inp.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut inp = line_input("XY", 200.0, 10.0); // 文本原点屏 x = 207
        assert!(Widget::dnd_insert_text(&mut inp, "bcd", 219.0, 13.0), "应插入并返回需重绘");
        assert_eq!(inp.text, "XbcdY");
        assert!(Widget::dnd_accepts_text(&inp));
    }

    /// 只读/禁用保护：既不同源移动也不同跨控件插入。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.is_readonly = true;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 7.0, 13.0), DndAuto::Ignored);
        assert!(!Widget::dnd_insert_text(&mut inp, "zz", 7.0, 13.0));
        assert_eq!(inp.text, "abcde");
    }

    /// 密文态密码框：选区不可拖出（防把密码原文拖进其它控件），也不报拖拽源。
    #[test]
    fn hidden_password_blocks_text_drag_out() {
        let mut inp = line_input("secret", 0.0, 10.0);
        inp.is_password = true;
        inp.password_revealed = false;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert!(Widget::hit_drag_item(&inp, 30.0, 13.0).is_none(), "密文态不报选区源");
        assert!(!inp.press_starts_text_drag(30.0, 13.0));
        inp.password_revealed = true;
        assert!(Widget::hit_drag_item(&inp, 30.0, 13.0).is_some(), "明文态恢复可拖");
    }

    /// 总线端到端·同源移动：只写 `draggable` 也能拖选区就地搬运；Restructured 不入模型回写队。
    #[test]
    fn bus_same_widget_drag_release_moves() {
        let mut reg = WidgetRegistry::new();
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(inp) as Box<dyn Widget>));
        reg.insert(20, ptr.clone());
        reg.set_drag_caps(20, true, false);

        reg.drag_begin_at(30.0, 13.0); // 落在选区内
        assert_eq!(reg.drag_source(), Some(20));
        let _ = reg.drag_move_events(7.0, 13.0); // 越过阈值→激活
        let evs = reg.drag_release_events(7.0, 13.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop), "同源应发 Drop");
        // 残余：落地后总线按快照补发 `@input`（与逐键输入同一条绑定链路），且排在 Drop 之后。
        let drop_at = evs.iter().position(|e| e.event_type == EventType::Drop).unwrap();
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("同源移动应补发 @input");
        assert!(
            evs.iter().position(|e| e.event_type == EventType::Input).unwrap() > drop_at,
            "@input 须排在 Drop 之后"
        );
        assert_eq!(input.widget_id, 20);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("bcdae"), "@input 携拖拽后全文");

        assert_eq!(ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "bcdae");
        assert!(reg.take_dnd_reorder().is_none(), "文字移动为 Restructured，不入模型回写队");
    }

    /// 总线端到端·跨控件复制：源 A 选区拖到目标 B（`drop-target`）→ B 插入、A 不变。
    #[test]
    fn bus_cross_widget_drag_release_copies() {
        let mut reg = WidgetRegistry::new();
        let mut a = line_input("abcde", 0.0, 10.0);
        a.selection_start = Some(1);
        a.selection_end = Some(4);
        let pa: WidgetPtr = Arc::new(Mutex::new(Box::new(a) as Box<dyn Widget>));
        reg.insert(30, pa.clone());
        reg.set_drag_caps(30, true, false);

        let b = line_input("XY", 200.0, 10.0);
        let pb: WidgetPtr = Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>));
        reg.insert(31, pb.clone());
        reg.set_drag_caps(31, false, true); // 仅为落点

        reg.drag_begin_at(30.0, 13.0);
        let _ = reg.drag_move_events(210.0, 13.0);
        let evs = reg.drag_release_events(219.0, 13.0); // 落在 B 光标 1
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("跨控件应发 Drop");
        assert_eq!(drop.widget_id, 31);
        // 残余：跨控件复制同样补发 `@input`，且挂**目标**控件 id。
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("跨控件复制应补发 @input");
        assert_eq!(input.widget_id, 31);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("XbcdY"));

        assert_eq!(pb.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "XbcdY", "目标应收到副本");
        assert_eq!(pa.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "abcde", "源不变（复制）");
    }

    /// 光标/选区/焦点/IME/明暗文态全部 `#[bind(skip)]`（绑定宏不认 ⇒ 无通道），
    /// 而注册表的 `focused_id` 不随 `clear()` 清除 ⇒ 不搬就会出现「注册表认为有焦点、
    /// 控件自报无焦点」的错位：光标看不见、按键无处可去。
    #[test]
    fn caret_selection_and_focus_survive_roundtrip() {
        let clean = line_input("", 0.0, 10.0);
        assert!(clean.runtime_state_snapshot(&[]).is_none(), "空文本 + 光标在原点 + 无焦点 = 初值，不交载荷");

        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.cursor = 3;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        inp.scroll_offset = 12.0;
        inp.set_focused(true);
        inp.ime_preedit = Some("拼".to_string());
        let st = inp.runtime_state_snapshot(&[]).expect("有编辑痕迹应交出载荷");
        {
            let p = st.downcast_ref::<InputRuntimeState>().unwrap();
            assert_eq!(p.text.as_deref(), Some("abcde"), "无绑定时全文也归快照");
            assert_eq!(p.cursor, 3);
            assert!(p.is_focused);
        }

        let mut fresh = line_input("abcde", 0.0, 10.0);
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.cursor, 3);
        assert_eq!((fresh.selection_start, fresh.selection_end), (Some(1), Some(4)));
        assert_eq!(fresh.scroll_offset, 12.0);
        assert!(fresh.is_focused, "焦点须跟注册表的 focused_id 同口径");
        assert_eq!(fresh.text_on_focus, "abcde", "获焦快照不得丢，否则重建后首次失焦会误判 @change");
        assert_eq!(fresh.ime_preedit.as_deref(), Some("拼"));
        assert!(fresh.is_cursor_visible(), "回注焦点需重置闪烁相位，否则光标长期停在不可见半周期");
    }

    /// 两条钳制口径：① 无绑定时快照带全文，旧索引仍成立；② 已绑 `text`/`value` 时
    /// 全文归模型（绑定重放下发的可能是更短的新值），旧索引越界会直接让后续
    /// `&text[..cursor]` 类切片 panic，故按新文本字符数钉回。
    #[test]
    fn text_ownership_and_index_clamping() {
        let mut inp = line_input("abcdefgh", 0.0, 10.0);
        inp.cursor = 8;
        inp.selection_start = Some(6);
        inp.selection_end = Some(8);

        let st = inp.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = line_input("ab", 0.0, 10.0);
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.text, "abcdefgh", "无绑定 → 旧全文由快照带走");
        assert_eq!(fresh.cursor, 8);

        let bound = vec!["value".to_string()];
        let st2 = inp.runtime_state_snapshot(&bound).unwrap();
        assert!(
            st2.downcast_ref::<InputRuntimeState>().unwrap().text.is_none(),
            "已绑 `value` → 全文归模型，不得认领"
        );
        let mut bound_fresh = line_input("ab", 0.0, 10.0);
        bound_fresh.restore_runtime_state(st2);
        assert_eq!(bound_fresh.text, "ab", "不得用旧全文盖掉绑定下发的模型新值");
        assert_eq!(bound_fresh.cursor, 2, "旧光标越界 → 钳到新文本末尾");
        assert_eq!(
            (bound_fresh.selection_start, bound_fresh.selection_end),
            (Some(2), Some(2)),
            "选区两端同样钳制"
        );
    }

    /// 明暗文切换态：`show-password` 是派生宏认识的 bool 字段 ⇒ 一旦绑上就不认领，
    /// 否则回注会把模型下发的显隐意图顶掉。
    #[test]
    fn password_reveal_respects_binding_channel() {
        let mut inp = line_input("secret", 0.0, 10.0);
        inp.is_password = true;
        inp.password_revealed = true;
        let st = inp.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(st.downcast_ref::<InputRuntimeState>().unwrap().password_revealed, Some(true));

        let mut fresh = line_input("secret", 0.0, 10.0);
        fresh.is_password = true;
        fresh.restore_runtime_state(st);
        assert!(fresh.password_revealed, "明暗文切换态应随重建保留（不能打回圆点）");

        let bound = vec!["show-password".to_string()];
        let st2 = inp.runtime_state_snapshot(&bound).unwrap();
        assert!(st2.downcast_ref::<InputRuntimeState>().unwrap().password_revealed.is_none());
    }

    /// 失焦必须把 IME 合成串上屏并清空 `ime_preedit`，且 `text` 含该串
    /// （判住「灰字残留 + 模型为空」这一必现缺陷）。
    #[test]
    fn blur_commits_ime_preedit_into_text() {
        let mut inp = line_input("", 0.0, 10.0);
        inp.set_focused(true);
        inp.ime_preedit = Some("拼".to_string());
        // 组字态：模型口径（回写兜底）已含合成串
        assert_eq!(inp.model_value_with_preedit(), "拼");
        // 失焦：合成串落进 text 且置空
        inp.set_focused(false);
        assert!(inp.ime_preedit.is_none(), "失焦后 ime_preedit 必须已上屏且为 None");
        assert_eq!(inp.text, "拼", "失焦后 text 必须含该合成串");
        // 无合成串时幂等：再次收尾不改文本、返回 false
        assert!(!inp.finalize_ime_preedit(true));
        assert_eq!(inp.text, "拼");
    }

    /// `finalize_ime_preedit(commit=false)` 只丢弃合成串、不上屏；`commit=true` 追加到光标处。
    #[test]
    fn finalize_ime_preedit_commit_and_discard() {
        let mut a = line_input("ab", 0.0, 10.0);
        a.cursor = 1;
        a.ime_preedit = Some("X".to_string());
        assert!(a.finalize_ime_preedit(false), "曾有非空合成串应返回 true");
        assert_eq!(a.text, "ab", "commit=false 不上屏");
        assert!(a.ime_preedit.is_none());

        let mut b = line_input("ab", 0.0, 10.0);
        b.cursor = 1;
        b.ime_preedit = Some("X".to_string());
        assert!(b.finalize_ime_preedit(true));
        assert_eq!(b.text, "aXb", "commit=true 应按光标位置落进 text");
        assert!(b.ime_preedit.is_none());
    }

    /// `model_value_with_preedit` 在光标处拼入合成串，无合成串时等价 `text`。
    #[test]
    fn model_value_with_preedit_inserts_at_caret() {
        let mut inp = line_input("hello", 0.0, 10.0);
        inp.cursor = 2;
        inp.ime_preedit = Some("世界".to_string());
        assert_eq!(inp.model_value_with_preedit(), "he世界llo");
        inp.ime_preedit = None;
        assert_eq!(inp.model_value_with_preedit(), "hello");
    }

    /// 组字态防吸收：聚焦且有非空合成串时，`set_attr("value")` 不得把
    /// 「text+合成串」的绑定重放回显写进 `text`——否则屏显翻倍、逐轮累加
    /// （切换输入法时 commit→回调→属性重放 与新 IME 组字交错的必现缺陷）。
    #[test]
    fn set_attr_value_ignored_while_composing() {
        let mut inp = line_input("", 0.0, 10.0);
        inp.set_focused(true);
        inp.ime_preedit = Some("li'ba".to_string());
        // 绑定重放推回的正是 `get_input_bindings` 回写的「text+合成串」
        inp.set_attr("value", "li'ba");
        assert_eq!(inp.text, "", "组字态下 text 不得吸收合成串");
        assert_eq!(inp.ime_preedit.as_deref(), Some("li'ba"), "合成串原样保留");
        // 再次重放（值已翻倍的形态）同样不得写进 text
        inp.set_attr("value", "li'bali'ba");
        assert_eq!(inp.text, "");

        // 合成结束（commit/失焦置空 preedit）后，同一回写照常落笔，无永久丢失
        inp.ime_preedit = None;
        inp.set_attr("value", "篱笆");
        assert_eq!(inp.text, "篱笆");
        assert_eq!(inp.cursor, 2);

        // 失焦态不受防吸收门影响：程序化赋值照常生效
        let mut unfocused = line_input("", 0.0, 10.0);
        unfocused.ime_preedit = Some("拼".to_string());
        unfocused.set_attr("text", "abc");
        assert_eq!(unfocused.text, "abc", "未聚焦时防吸收门不生效");
    }

    /// 记录绘制指令顺序与光标矩形的轻量探针（验证光标不覆盖文本、熄灭相位不画占位矩形）。
    struct CaretOrderProbe {
        order: Vec<&'static str>,
        caret_rect: Option<(i32, i32, i32, i32)>,
        caret_pos: Option<usize>,
        first_text_pos: Option<usize>,
    }

    impl CaretOrderProbe {
        fn new() -> Self {
            Self { order: Vec::new(), caret_rect: None, caret_pos: None, first_text_pos: None }
        }
    }

    impl huiyu_gui_graphics::render::Render for CaretOrderProbe {
        fn draw_shape(&mut self, shape: huiyu_gui_graphics::shape::Shape) {
            match shape {
                huiyu_gui_graphics::shape::Shape::Text(_) => {
                    if self.first_text_pos.is_none() {
                        self.first_text_pos = Some(self.order.len());
                    }
                    self.order.push("text");
                }
                huiyu_gui_graphics::shape::Shape::Rectangle(ShapeAttr(rect, attr)) => {
                    let is_caret = rect.width == 2
                        && attr.fill_attr.is_some_and(|f| match f.color_style {
                            ColorStyle::Color(c) => c == self_caret_color(),
                            _ => false,
                        });
                    if is_caret {
                        self.caret_rect = Some((rect.x, rect.y, rect.width, rect.height));
                        self.caret_pos = Some(self.order.len());
                        self.order.push("caret");
                    } else {
                        self.order.push("rect");
                    }
                }
                _ => self.order.push("other"),
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    fn self_caret_color() -> Color {
        Input::new().cursor_color
    }

    /// 光标闪烁不占用字母宽度：
    /// 亮相位光标位于文本下层（不挖掉字形像素），熄灭相位不画任何光标/擦除矩形。
    #[test]
    fn blinking_caret_never_occludes_text_or_draws_erase_rect() {
        let mut inp = Input::new();
        inp.x = 10.0;
        inp.y = 5.0;
        inp.text = "AB".into();
        inp.cursor = 1;
        inp.set_focused(true);
        assert!(inp.is_cursor_visible());

        let mut probe = CaretOrderProbe::new();
        inp.render(&mut probe);
        // 文本原点 x = 10 + padding_left 6 + border 1 = 17，前缀 "A" 宽 8 ⇒ 光标 x = 25。
        assert_eq!(probe.caret_rect, Some((25, 11, 2, 20)), "亮相位应画 2px 光标于正确字符间隙");
        assert!(probe.caret_pos.unwrap() < probe.first_text_pos.unwrap(),
            "光标须在文本下层，不得覆盖字母像素");

        // 走满一个闪烁周期进入熄灭相位
        for _ in 0..inp.cursor_blink_interval {
            inp.tick_cursor();
        }
        assert!(!inp.is_cursor_visible());
        let mut off_probe = CaretOrderProbe::new();
        inp.render(&mut off_probe);
        assert!(off_probe.caret_rect.is_none(), "熄灭相位不得再画光标或背景色擦除矩形");
        assert!(off_probe.first_text_pos.is_some(), "熄灭相位文本仍须完整绘制");
    }
}

/// **advice §7.2** 的常驻金标：编辑闩的生命周期 + `set_attr` 重放护栏的三条放行边界。
///
/// 这里刻意把「拦住」与「必须放行」两侧都钉住——只断言拦住，将来有人为了「修好」一个显示
/// 问题把护栏放宽成恒不覆盖，本文件其余用例（尤其 `set_attr_value_ignored_while_composing`
/// 里「合成结束后照常落笔」那一串）也不会报警。
#[cfg(test)]
mod edit_guard_tests {
    use super::*;
    use crate::ui::widget_factory::{AttrReplayScope, WidgetFactory};

    /// 造一个「用户已聚焦并敲过字」的框：返回 (控件, 用户敲出来的文本)。
    fn dirty_focused(typed_extra: &str) -> (Input, String) {
        let mut inp = Input::new();
        inp.text = "张三".to_string();
        inp.cursor = 2;
        inp.set_focused(true);
        for c in typed_extra.chars() {
            inp.insert_char(c);
        }
        let snapshot = inp.text.clone();
        (inp, snapshot)
    }

    /// 闩的置位/复位只跟着**编辑动作**与**焦点**走，与是否聚焦解耦。
    #[test]
    fn latch_follows_edits_and_focus() {
        let mut inp = Input::new();
        inp.insert_char('a');
        assert!(inp.editing, "键入应置位闩");
        assert!(!inp.is_editing(), "未聚焦 ⇒ 对外仍判「没在编辑」（护栏不该为此拦住）");

        inp.set_focused(true);
        assert!(!inp.is_editing(), "获焦瞬间复位：此刻框内还是模型原样，不能算「用户改过」");
        inp.insert_char('b');
        assert!(inp.is_editing());
        inp.backspace();
        assert!(inp.is_editing(), "退格同样是编辑");
        inp.clear_text();
        assert!(inp.is_editing(), "点清除按钮清空也是用户动作");
        inp.set_text("程序化写入");
        assert!(!inp.is_editing(), "主动推入必然落笔 ⇒ 闩复位");
        assert_eq!(inp.text, "程序化写入");
    }

    /// 核心断言：绑定重放作用域内，旧模型值不得盖掉焦点内正在编辑的框。
    #[test]
    fn replay_keeps_hands_off_editing_input() {
        let (mut inp, typed) = dirty_focused("三");
        assert!(inp.is_editing());
        let _scope = AttrReplayScope::new();
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, typed, "重放不得盖掉焦点内正在编辑的框（advice §7.2）");
        assert_eq!(inp.cursor, 3, "光标也不该被弹到模型值末尾");
    }

    /// 放行边界①：作用域外（DSL 构建期初值 / 应用侧显式 `set_widget_attr`）一律照旧落笔——
    /// 这是「需要强制归一时仍然办得到」的逃生通道，也是零回归的主路径。
    #[test]
    fn outside_scope_still_overwrites() {
        let (mut inp, dirty) = dirty_focused("!");
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, "李四", "作用域外必须强制归一");
        assert_ne!(inp.text, dirty);
        assert!(!inp.editing, "被接受的推入应把闩复位");
    }

    /// 放行边界②：未聚焦 ⇒ 重放照旧覆盖（用户没在敲，盖回去本来就是对的）。
    #[test]
    fn unfocused_replay_still_overwrites() {
        let mut inp = Input::new();
        inp.text = "old".to_string();
        let _scope = AttrReplayScope::new();
        inp.insert_char('x');
        assert!(inp.editing && !inp.is_editing(), "未聚焦：置位但不算正在编辑");
        inp.set_attr("value", "new");
        assert_eq!(inp.text, "new", "未聚焦时重放照旧覆盖（零回归）");
    }

    /// 放行边界③：失焦即「用户说完了」——下一轮重放必须能把模型值落回框里。
    #[test]
    fn blur_releases_guard() {
        let (mut inp, _typed) = dirty_focused("!");
        {
            let _scope = AttrReplayScope::new();
            inp.set_attr("value", "李四");
            assert_eq!(inp.text, "张三!", "护栏生效中");
        }
        inp.set_focused(false);
        let _scope = AttrReplayScope::new();
        inp.set_attr("value", "王五");
        assert_eq!(inp.text, "王五", "失焦即解除护栏");
    }

    /// 放行边界④：进程内旁路 `set_input_edit_guard(false)` ⇒ 行为逐字退回改动前
    /// （原 `HYGUI_INPUT_EDIT_GUARD` 环境变量已固化删除，仅保留进程内旁路）。
    /// 切档后务必立刻复位（进程级旋钮，本文件其余用例都依赖默认开档）。
    #[test]
    fn knob_off_restores_legacy_overwrite() {
        WidgetFactory::set_input_edit_guard(true);
        let (mut inp, _typed) = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        WidgetFactory::set_input_edit_guard(false);
        inp.set_attr("value", "旧模型");
        WidgetFactory::set_input_edit_guard(true);
        assert_eq!(inp.text, "旧模型", "旋钮关 ⇒ 逐字退回旧行为");
    }

    /// 「同值早退」刻意**不**清闩：清了会在「Timer 把现名又写回模型」这类场景里重新打开盖框
    /// 漏洞（先推一个与框内一致的值把闩抹掉，紧接着推陈旧值就畅通无阻了）。
    #[test]
    fn equal_value_early_return_keeps_latch() {
        let (mut inp, typed) = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        let same = inp.text.clone();
        inp.set_attr("value", &same);
        assert!(inp.editing, "同值早退不得把编辑闩抹掉");
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, typed, "同值早退之后，陈旧值的覆盖照样该被拦住");
    }
}
