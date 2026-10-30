//! 可视化设计器数据模型（Phase 4）：以结构化 [`DesignNode`] 树承载「画布」内容，
//! 序列化为 `.ui` 片段文本经 `Application::update_region("preview_slot", fragment)` 实时预览，
//! 并把片段回写磁盘 `assets/ui/canvas.ui`（crate 内 `huiyu-gui-designer/assets/ui/`）。
//!
//! 设计取舍（见实施计划「设计器：预览 + 属性编辑（非自由拖拽）」）：
//! - 组件箱点击 = 在画布根追加一段节点模板（不做画布拖放）；
//! - 预览 = 把当前节点树序列化成 `.ui` 片段，注入 ScrollView 插槽重排；
//! - 对象树 = 按路径给节点编号，展平成 Tree 行；选中节点按路径定位后编辑其属性；
//! - 属性编辑回写 = 改节点属性 → 重新序列化片段 → 刷新预览 + 落盘 canvas.ui。
//!
//! 之所以用结构化模型而非直接对磁盘文本做正则替换：文本级属性定位极易错位（缩进/引号/
//! 同名键），结构化模型可保证「所见即所得」与「回写文本」始终一致。

use huiyu_gui::huiyu_gui_macros::FieldAccessor;

/// 一个属性键值对。`value` 存 **DSL 字面量原文**（含引号/单位/颜色 `#`），序列化时原样写出：
/// 如文本属性 `text` 存 `"\"确定\""`（外层 Rust 字符串、内含 DSL 双引号），尺寸存 `120px`。
#[derive(Clone, Debug, PartialEq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct Prop {
    pub key: String,
    pub value: String,
}

impl Prop {
    pub fn new(key: &str, value: &str) -> Prop {
        Prop { key: key.to_string(), value: value.to_string() }
    }
}

/// 画布节点：组件标签 + 属性 + 子节点。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct DesignNode {
    pub tag: String,
    pub props: Vec<Prop>,
    pub children: Vec<DesignNode>,
}

impl DesignNode {
    pub fn new(tag: &str, props: Vec<Prop>) -> DesignNode {
        DesignNode { tag: tag.to_string(), props, children: Vec::new() }
    }

    /// 读取属性值原文。
    pub fn get(&self, key: &str) -> Option<&str> {
        self.props.iter().find(|p| p.key == key).map(|p| p.value.as_str())
    }

    /// 设置属性：已存在则覆盖，否则追加。
    pub fn set(&mut self, key: &str, value: &str) {
        match self.props.iter_mut().find(|p| p.key == key) {
            Some(p) => p.value = value.to_string(),
            None => self.props.push(Prop::new(key, value)),
        }
    }

    /// 删除属性。
    pub fn remove(&mut self, key: &str) {
        self.props.retain(|p| p.key != key);
    }
}

/// 组件箱条目（List 显示读 `value` 字段，见 list.rs `display_value`）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct PaletteItem {
    pub value: String,
    pub tag: String,
}

impl PaletteItem {
    pub fn new(label: &str, tag: &str) -> PaletteItem {
        PaletteItem { value: label.to_string(), tag: tag.to_string() }
    }
}

/// 对象树行节点（Tree 显示：`#[key] id` 存路径、`name` 存缩进后的标签名）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct DesignTreeNode {
    #[key]
    pub id: String,
    pub name: String,
    pub children: Vec<DesignTreeNode>,
}

/// 属性面板行（B3）：由 catalog 元数据 + 当前节点值派生，`Tree.data` 驱动、可点选回填。
/// `#[key] id` 存属性名（点行即以此名暂存待编辑）；`name` 为「类型标记 + 属性名 = 当前值」展示串；
/// `section` 标记该属性来源（`own`=组件专有、`universal`=框架通用），供分组排序与着色提示。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct DesignPropRow {
    #[key]
    pub id: String,
    pub name: String,
    /// `own` / `universal`：来源分组（供行样式区分）。
    pub section: String,
}

/// 组件箱清单：(显示名, 标签)。点击据标签取 [`make_template`] 生成新节点。
/// 按 [`crate 的 catalog::Category`] 分类分组排列（布局 / 容器 / 基础 / 表单 / 数据 / 反馈 / 导航 / 媒体），
/// 每项标签均为 `catalog::ATTRS` 中已登记、工厂可构造的主名（别名不入箱，避免重复）。
pub const PALETTE: &[(&str, &str)] = &[
    // —— 布局 Layout ——
    ("纵向布局 VLayout", "VLayout"),
    ("横向布局 HLayout", "HLayout"),
    ("盒式布局 BoxLayout", "BoxLayout"),
    ("网格布局 GridLayout", "GridLayout"),
    ("浮动布局 FloatLayout", "FloatLayout"),
    ("帧布局 FrameLayout", "FrameLayout"),
    ("分隔面板 Splitter", "Splitter"),
    ("路径布局 PathLayout", "PathLayout"),
    // —— 容器 Container ——
    ("滚动视图 ScrollView", "ScrollView"),
    ("选项卡 Tab", "Tab"),
    ("折叠面板 Collapse", "Collapse"),
    ("走马灯 Carousel", "Carousel"),
    ("自由画布 Canvas", "Canvas"),
    ("鼠标区域 MouseArea", "MouseArea"),
    ("曲面 Surface", "Surface"),
    // —— 基础 Basic ——
    ("标签 Label", "Label"),
    ("链接 Link", "Link"),
    ("分隔线 Divider", "Divider"),
    ("图片 Image", "Image"),
    ("徽标 Badge", "Badge"),
    ("二维码 QrCode", "QrCode"),
    ("条形码 Barcode", "Barcode"),
    ("代码块 Code", "Code"),
    ("提示气泡 Tooltip", "Tooltip"),
    // —— 表单 Form ——
    ("按钮 Button", "Button"),
    ("输入框 Input", "Input"),
    ("多行文本 TextArea", "TextArea"),
    ("富文本编辑器 RichEditor", "RichEditor"),
    ("复选框 CheckBox", "CheckBox"),
    ("开关 Switch", "Switch"),
    ("单选框 Radio", "Radio"),
    ("滑块 Slider", "Slider"),
    ("下拉选择 Select", "Select"),
    ("颜色选择器 ColorPicker", "ColorPicker"),
    ("日期选择器 DatePicker", "DatePicker"),
    ("级联选择器 Cascader", "Cascader"),
    ("树形选择器 TreeSelect", "TreeSelect"),
    ("上传 Upload", "Upload"),
    // —— 数据 Data ——
    ("列表 List", "List"),
    ("树形控件 Tree", "Tree"),
    ("表格 Table", "Table"),
    // —— 反馈 Feedback ——
    ("进度条 Progress", "Progress"),
    ("加载中 Loading", "Loading"),
    // —— 导航 Navigation ——
    ("步骤条 Steps", "Steps"),
    ("面包屑 Breadcrumb", "Breadcrumb"),
    ("菜单栏 MenuBar", "MenuBar"),
    ("工具栏 ToolBar", "ToolBar"),
    ("悬浮按钮 SpeedDial", "SpeedDial"),
    // —— 媒体 Media ——
    ("视频 Video", "Video"),
    ("音频 Audio", "Audio"),
    ("精灵动画 SpriteAnimation", "SpriteAnimation"),
    ("网页 Html", "Html"),
];

/// 叶子节点（无子）快捷构造。
fn leaf(tag: &str, props: Vec<Prop>) -> DesignNode {
    DesignNode::new(tag, props)
}

/// 容器节点快捷构造：附带示例子件，插入画布后一眼可见区域与嵌套结构。
fn container(tag: &str, props: Vec<Prop>, children: Vec<DesignNode>) -> DesignNode {
    let mut n = DesignNode::new(tag, props);
    n.children = children;
    n
}

/// 布局容器通用外观：浅色实线衬底（在深灰画布上一眼可见），`wrap_content` 高度随子件撑开。
fn box_props() -> Vec<Prop> {
    vec![
        Prop::new("width", "match_parent"),
        Prop::new("height", "wrap_content"),
        Prop::new("space", "8px"),
        Prop::new("padding", "12px"),
        Prop::new("background-color", "#eef1f6"),
        Prop::new("border", "1px solid #b8c2d0"),
        Prop::new("border-radius", "8px"),
    ]
}

/// 定高容器外观（FloatLayout 等需要显高才可见）。
fn fixed_box_props(h: i32) -> Vec<Prop> {
    vec![
        Prop::new("width", "match_parent"),
        Prop::new("height", &format!("{}px", h)),
        Prop::new("background-color", "#eef1f6"),
        Prop::new("border", "1px solid #b8c2d0"),
        Prop::new("border-radius", "8px"),
    ]
}

/// **叠放容器**（BoxLayout / FrameLayout）外观：必须**定高**——叠放布局不按子件顺序撑高，
/// `wrap_content` 会把容器塌成一行、子件全挤在同一处；并给容器级 `h-align`/`v-align` 作子件默认落位。
fn stack_props() -> Vec<Prop> {
    vec![
        Prop::new("width", "match_parent"),
        Prop::new("height", "160px"),
        Prop::new("h-align", "center"),
        Prop::new("v-align", "center"),
        Prop::new("background-color", "#eef1f6"),
        Prop::new("border", "1px solid #b8c2d0"),
        Prop::new("border-radius", "8px"),
    ]
}

/// 叠放演示子标签：用自身 `h-align`/`v-align` 与兄弟**错开落位**（叠放容器不认 x/y，
/// 若都默认左上角则文字重叠）。
fn align_label(text: &str, size: &str, color: &str, hv: &str, vv: &str) -> DesignNode {
    let mut n = leaf(
        "Label",
        vec![
            Prop::new("text", &format!("\"{}\"", text)),
            Prop::new("font-size", size),
            Prop::new("color", color),
            Prop::new("width", "wrap_content"),
            Prop::new("height", "wrap_content"),
        ],
    );
    n.set("h-align", hv);
    n.set("v-align", vv);
    n
}

/// 仅定宽定高的占位模板（供无子件语义的容器/媒体组件）。
fn sized(w: i32, h: i32) -> Vec<Prop> {
    vec![
        Prop::new("width", &format!("{}px", w)),
        Prop::new("height", &format!("{}px", h)),
        Prop::new("background-color", "#eef1f6"),
        Prop::new("border", "1px solid #b8c2d0"),
        Prop::new("border-radius", "8px"),
    ]
}

/// 示例子标签（容器模板内演示用）。
fn sample_label(text: &str) -> DesignNode {
    leaf("Label", vec![
        Prop::new("text", &format!("\"{}\"", text)),
        Prop::new("font-size", "14px"),
        Prop::new("color", "#1f2329"),
        Prop::new("width", "wrap_content"),
        Prop::new("height", "wrap_content"),
    ])
}

/// 带绝对坐标的子标签（FloatLayout/FrameLayout 叠放演示）。
fn pos_label(text: &str, x: &str, y: &str) -> DesignNode {
    let mut n = sample_label(text);
    n.set("x", x);
    n.set("y", y);
    n
}

/// 两枚示例子件（顺序布局容器演示）。
fn kids2(prefix: &str) -> Vec<DesignNode> {
    vec![
        sample_label(&format!("{} · 子项 1", prefix)),
        sample_label(&format!("{} · 子项 2", prefix)),
    ]
}

/// 按标签生成带合理默认属性的新节点（属性值均为可直接渲染的 DSL 字面量）。
/// 布局/容器类附带示例子件与可见衬底，插入画布即见区域；叶子类给最小可渲染属性。
pub fn make_template(tag: &str) -> DesignNode {
    match tag {
        // ===================== 布局 Layout =====================
        "VLayout" => container("VLayout", box_props(), kids2("纵向布局")),
        "HLayout" => container("HLayout", box_props(), kids2("横向布局")),
        // BoxLayout / FrameLayout 是**叠放**容器（子件共占同一区域、按 h-align/v-align 定位、后声明者盖上层），
        // 不能照搬线性布局的 wrap_content + 多个默认左上角子件（那样文字全叠在一起）；给定高 + 子件错开对齐。
        "BoxLayout" => container("BoxLayout", stack_props(), vec![
            align_label("盒式布局 · 叠放层", "15px", "#1f2329", "center", "center"),
            align_label("子件共占同一区域，按 h-align / v-align 定位", "11px", "#8a8a95", "center", "bottom"),
        ]),
        // GridLayout：单元格尺寸缺省按容器等分，故需定高 + 显式列数才不塌行。
        "GridLayout" => container("GridLayout", {
            let mut p = box_props();
            p.retain(|x| x.key != "height");
            p.push(Prop::new("height", "120px"));
            p.push(Prop::new("columns", "3"));
            p
        }, vec![
            sample_label("网格项 1"),
            sample_label("网格项 2"),
            sample_label("网格项 3"),
        ]),
        "FloatLayout" => container("FloatLayout", fixed_box_props(200), vec![
            pos_label("浮动子件", "16px", "16px"),
        ]),
        "FrameLayout" => container("FrameLayout", stack_props(), vec![
            align_label("帧布局 · 叠放层", "15px", "#1f2329", "center", "center"),
            align_label("与 BoxLayout 同义（后声明者覆盖在上层）", "11px", "#8a8a95", "center", "bottom"),
        ]),
        "Splitter" => container("Splitter", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "160px"),
            Prop::new("direction", "horizontal"),
            Prop::new("ratio", "0.5"),
            Prop::new("background-color", "#eef1f6"),
            Prop::new("border", "1px solid #b8c2d0"),
            Prop::new("border-radius", "8px"),
        ], kids2("分隔面板")),
        "PathLayout" => container("PathLayout", fixed_box_props(200), kids2("路径项")),
        // ===================== 容器 Container =====================
        "ScrollView" => container("ScrollView", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "200px"),
            Prop::new("background-color", "#f7f8fa"),
            Prop::new("border", "1px solid #d0d7e2"),
            Prop::new("border-radius", "8px"),
        ], vec![
            sample_label("滚动内容项 1"),
            sample_label("滚动内容项 2"),
            sample_label("滚动内容项 3"),
        ]),
        "Tab" => leaf("Tab", sized(320, 160)),
        "Collapse" => leaf("Collapse", vec![
            Prop::new("title", "\"折叠面板\""),
            Prop::new("content", "\"面板内容\""),
            Prop::new("width", "match_parent"),
            Prop::new("expanded", "true"),
        ]),
        "Carousel" => leaf("Carousel", sized(320, 160)),
        "Canvas" => leaf("Canvas", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "200px"),
            Prop::new("background-color", "#ffffff"),
            Prop::new("border", "1px solid #d0d7e2"),
        ]),
        "MouseArea" => leaf("MouseArea", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "120px"),
            Prop::new("background-color", "#eef1f6"),
        ]),
        "Surface" => leaf("Surface", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "160px"),
            Prop::new("background-color", "#e9edf3"),
            Prop::new("border-radius", "10px"),
        ]),
        // ===================== 基础 Basic =====================
        "Label" => leaf("Label", vec![
            Prop::new("text", "\"标签文本\""),
            Prop::new("font-size", "15px"),
            Prop::new("color", "#1f2329"),
        ]),
        "Link" => leaf("Link", vec![
            Prop::new("text", "\"超链接\""),
            Prop::new("href", "\"https://example.com\""),
            Prop::new("color", "#0a7fd4"),
        ]),
        "Divider" => leaf("Divider", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "1px"),
            Prop::new("orientation", "horizontal"),
            Prop::new("color", "#e4e7ed"),
        ]),
        "Image" => leaf("Image", vec![
            Prop::new("src", "\"assets/image/logo.png\""),
            Prop::new("width", "80px"),
            Prop::new("height", "80px"),
        ]),
        "Badge" => leaf("Badge", vec![
            Prop::new("value", "5"),
            Prop::new("background-color", "#f56c6c"),
            Prop::new("color", "#ffffff"),
        ]),
        "QrCode" => leaf("QrCode", vec![
            Prop::new("value", "\"https://huiyu.dev\""),
            Prop::new("width", "120px"),
            Prop::new("height", "120px"),
        ]),
        "Barcode" => leaf("Barcode", vec![
            Prop::new("value", "\"123456789012\""),
            Prop::new("width", "220px"),
            Prop::new("height", "70px"),
        ]),
        "Code" => leaf("Code", vec![
            Prop::new("language", "\"rust\""),
            Prop::new("text", "\"代码块示例\""),
            Prop::new("width", "match_parent"),
            Prop::new("height", "120px"),
        ]),
        "Tooltip" => leaf("Tooltip", vec![
            Prop::new("text", "\"提示内容\""),
            Prop::new("target-text", "\"悬停查看\""),
        ]),
        // ===================== 表单 Form =====================
        "Button" => leaf("Button", vec![
            Prop::new("text", "\"按钮\""),
            Prop::new("width", "120px"),
            Prop::new("height", "40px"),
            Prop::new("color", "#ffffff"),
            Prop::new("background-color", "#0a7fd4"),
            Prop::new("border-radius", "6px"),
        ]),
        "Input" => leaf("Input", vec![
            Prop::new("placeholder", "\"请输入\""),
            Prop::new("width", "220px"),
            Prop::new("height", "34px"),
        ]),
        "TextArea" => leaf("TextArea", vec![
            Prop::new("placeholder", "\"请输入内容\""),
            Prop::new("width", "match_parent"),
            Prop::new("height", "90px"),
            Prop::new("rows", "3"),
        ]),
        "RichEditor" => leaf("RichEditor", vec![
            Prop::new("placeholder", "\"富文本编辑\""),
            Prop::new("width", "match_parent"),
            Prop::new("height", "140px"),
        ]),
        "CheckBox" => leaf("CheckBox", vec![
            Prop::new("text", "\"复选项\""),
            Prop::new("checked", "true"),
        ]),
        "Switch" => leaf("Switch", vec![Prop::new("checked", "true")]),
        "Radio" => leaf("Radio", vec![
            Prop::new("width", "200px"),
            Prop::new("height", "32px"),
        ]),
        "Slider" => leaf("Slider", vec![
            Prop::new("value", "40"),
            Prop::new("width", "220px"),
        ]),
        "Select" => leaf("Select", vec![
            Prop::new("placeholder", "\"请选择\""),
            Prop::new("width", "200px"),
        ]),
        "ColorPicker" => leaf("ColorPicker", vec![
            Prop::new("color", "\"#0a7fd4\""),
            Prop::new("width", "120px"),
        ]),
        "DatePicker" => leaf("DatePicker", vec![
            Prop::new("placeholder", "\"选择日期\""),
            Prop::new("width", "200px"),
        ]),
        "Cascader" => leaf("Cascader", vec![
            Prop::new("placeholder", "\"请选择\""),
            Prop::new("width", "200px"),
        ]),
        "TreeSelect" => leaf("TreeSelect", vec![
            Prop::new("placeholder", "\"请选择\""),
            Prop::new("width", "200px"),
        ]),
        "Upload" => leaf("Upload", vec![
            Prop::new("width", "220px"),
            Prop::new("height", "120px"),
        ]),
        // ===================== 数据 Data =====================
        "List" => leaf("List", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "160px"),
            Prop::new("item-height", "36px"),
            Prop::new("background-color", "#f7f8fa"),
            Prop::new("border", "1px solid #d0d7e2"),
        ]),
        "Tree" => leaf("Tree", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "180px"),
            Prop::new("background-color", "#f7f8fa"),
            Prop::new("border", "1px solid #d0d7e2"),
        ]),
        "Table" => leaf("Table", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "180px"),
            Prop::new("header", "\"名称,数量,状态\""),
            Prop::new("background-color", "#f7f8fa"),
        ]),
        // ===================== 反馈 Feedback =====================
        "Progress" => leaf("Progress", vec![
            Prop::new("value", "60"),
            Prop::new("width", "220px"),
            Prop::new("height", "12px"),
        ]),
        "Loading" => leaf("Loading", vec![
            Prop::new("text", "\"加载中\""),
            Prop::new("color", "#0a7fd4"),
        ]),
        // ===================== 导航 Navigation =====================
        "Steps" => leaf("Steps", vec![
            Prop::new("current", "1"),
            Prop::new("width", "match_parent"),
        ]),
        "Breadcrumb" => leaf("Breadcrumb", vec![
            Prop::new("width", "match_parent"),
        ]),
        "MenuBar" => leaf("MenuBar", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "32px"),
            Prop::new("background-color", "#2d2d31"),
        ]),
        "ToolBar" => leaf("ToolBar", vec![
            Prop::new("width", "match_parent"),
            Prop::new("height", "40px"),
        ]),
        "SpeedDial" => leaf("SpeedDial", vec![
            Prop::new("icon", "\"assets/image/add-2.png\""),
            Prop::new("background-color", "#0a7fd4"),
        ]),
        // ===================== 媒体 Media =====================
        "Video" => leaf("Video", vec![
            Prop::new("src", "\"assets/video/demo.mp4\""),
            Prop::new("width", "320px"),
            Prop::new("height", "180px"),
        ]),
        "Audio" => leaf("Audio", vec![
            Prop::new("src", "\"assets/audio/demo.mp3\""),
        ]),
        "SpriteAnimation" => leaf("SpriteAnimation", vec![
            Prop::new("src", "\"assets/image/sprite.png\""),
            Prop::new("width", "120px"),
            Prop::new("height", "120px"),
        ]),
        "Html" => leaf("Html", vec![
            Prop::new("url", "\"https://example.com\""),
            Prop::new("width", "match_parent"),
            Prop::new("height", "240px"),
        ]),
        // ===================== 兜底：未知标签空属性 =====================
        _ => DesignNode::new(tag, Vec::new()),
    }
}

/// 初始画布（首次进入设计器时的种子内容）。
pub fn default_canvas() -> Vec<DesignNode> {
    let mut title = DesignNode::new("Label", vec![
        Prop::new("text", "\"Hello, Huiyu Studio\""),
        Prop::new("font-size", "22px"),
        Prop::new("font-weight", "bold"),
        Prop::new("color", "#1f2329"),
    ]);
    title.set("height", "wrap_content");
    vec![
        title,
        make_template("Button"),
        make_template("Divider"),
        make_template("Input"),
    ]
}

/// 把节点属性序列化为 ` key: value` 串（原样写出 value 字面量）。
fn ser_props(node: &DesignNode) -> String {
    let mut s = String::new();
    for p in &node.props {
        s.push_str(&format!(" {}: {}", p.key, p.value));
    }
    s
}

/// 递归序列化节点（缩进 4 空格；无子节点写单行，有子节点写块）。
fn ser_node(node: &DesignNode, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    if node.children.is_empty() {
        out.push_str(&format!("{}{} {{{}}}\n", pad, node.tag, ser_props(node)));
        return;
    }
    out.push_str(&format!("{}{} {{{}\n", pad, node.tag, ser_props(node)));
    for c in &node.children {
        ser_node(c, indent + 4, out);
    }
    out.push_str(&format!("{}}}\n", pad));
}

/// 把整棵画布序列化为可直接注入预览插槽的 `.ui` 片段（单根 VLayout 包裹）。
pub fn serialize_fragment(nodes: &[DesignNode]) -> String {
    let mut out = String::from("VLayout { width: match_parent height: match_parent space: 10px padding: 16px\n");
    for n in nodes {
        ser_node(n, 4, &mut out);
    }
    out.push_str("}\n");
    out
}

/// 单个模板节点 → 可被 CST 解析的 DSL 原文（供 B1 CST 画布 `add_node` 使用；不带布局上下文）。
pub fn template_text(tag: &str) -> String {
    template_text_in_layout(tag, "")
}

/// 模板节点按**目标容器布局类型**自适应尺寸后的 DSL 原文：拖拽落入某布局时「进去即贴合布局」。
/// - 纵向系容器（`VLayout` / `ScrollView` / `Splitter`）：子件 `width: match_parent`（撑满交叉轴 = 整行宽）；
/// - 横向布局 `HLayout`：子件 `height: match_parent`（撑满交叉轴 = 整列高）；
/// - 其余（`GridLayout` / `BoxLayout` / `FrameLayout` / `FloatLayout` / 未知 / 空串=画布根无上下文）：
///   保留 [`make_template`] 的默认定尺尺寸，不强行拉伸。
pub fn template_text_in_layout(tag: &str, parent_tag: &str) -> String {
    let mut node = make_template(tag);
    match parent_tag {
        "VLayout" | "ScrollView" | "Splitter" => node.set("width", "match_parent"),
        "HLayout" => node.set("height", "match_parent"),
        _ => {}
    }
    let mut s = String::new();
    ser_node(&node, 0, &mut s);
    s
}

/// 由路径（如 `"0.2.1"`）在节点树中定位可变节点。
pub fn node_at_mut<'a>(nodes: &'a mut Vec<DesignNode>, path: &str) -> Option<&'a mut DesignNode> {
    let idx: Vec<usize> = path.split('.').filter_map(|s| s.parse::<usize>().ok()).collect();
    if idx.is_empty() {
        return None;
    }
    let mut list = nodes;
    let mut k = 0;
    loop {
        // 用路径分段值 idx[k] 定位（而非循环计数 k），否则非 0 索引会错位。
        let node = list.get_mut(idx[k])?;
        if k + 1 == idx.len() {
            return Some(node);
        }
        list = &mut node.children;
        k += 1;
    }
}

/// 把节点树展平成 Tree 行（深度缩进 + 路径 id）。
pub fn flatten_tree(nodes: &[DesignNode], prefix: &str, out: &mut Vec<DesignTreeNode>) {
    for (i, n) in nodes.iter().enumerate() {
        let path = if prefix.is_empty() { format!("{}", i) } else { format!("{}.{}", prefix, i) };
        let depth = path.matches('.').count();
        let indent = "    ".repeat(depth);
        // 摘要：优先显示 text/placeholder 属性，便于识别节点。
        let hint = n
            .get("text")
            .or_else(|| n.get("placeholder"))
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_default();
        let name = if hint.is_empty() {
            format!("{}🧩 {}", indent, n.tag)
        } else {
            format!("{}🧩 {} · {}", indent, n.tag, hint)
        };
        let mut children = Vec::new();
        flatten_tree(&n.children, &path, &mut children);
        out.push(DesignTreeNode { id: path.clone(), name, children });
    }
}

/// 拼一段人类可读的属性清单（供属性面板展示选中节点当前属性）。
pub fn describe(node: &DesignNode) -> String {
    if node.props.is_empty() {
        return format!("{}\n（无属性）", node.tag);
    }
    let mut s = node.tag.clone();
    for p in &node.props {
        s.push_str(&format!("\n  {} = {}", p.key, p.value));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_wraps_root_and_emits_props() {
        let nodes = vec![make_template("Button")];
        let frag = serialize_fragment(&nodes);
        assert!(frag.starts_with("VLayout {"));
        assert!(frag.contains("Button {"));
        assert!(frag.contains("text: \"按钮\""));
        assert!(frag.contains("width: 120px"));
    }

    #[test]
    fn node_at_mut_sets_prop_by_path() {
        let mut nodes = default_canvas();
        // 路径 "0" 为播种的首个 Label
        {
            let n = node_at_mut(&mut nodes, "0").expect("node 0 exists");
            n.set("text", "\"改过的\"");
        }
        assert_eq!(node_at_mut(&mut nodes, "0").unwrap().get("text"), Some("\"改过的\""));
        // 非 0 顶层索引 + 嵌套路径均须正确定位（回归：曾用循环计数代替分段值致错位）
        assert_eq!(node_at_mut(&mut nodes, "2").unwrap().tag, "Divider");
        node_at_mut(&mut nodes, "1").unwrap().children.push(make_template("Label"));
        assert_eq!(node_at_mut(&mut nodes, "1.0").unwrap().tag, "Label");
        // 不存在的路径返回 None
        assert_eq!(node_at_mut(&mut nodes, "9").map(|_| ()), None);
        assert_eq!(node_at_mut(&mut nodes, "1.5").map(|_| ()), None);
    }

    #[test]
    fn flatten_assigns_paths_and_nesting() {
        let mut nodes = default_canvas();
        // 给首个节点挂一个子节点，验证路径 "0.0"
        node_at_mut(&mut nodes, "0").unwrap().children.push(make_template("Label"));
        let mut rows = Vec::new();
        flatten_tree(&nodes, "", &mut rows);
        // 顶层 4 个播种节点，且第 0 个含子节点 → 其 children 含路径 "0.0"
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].id, "0");
        assert_eq!(rows[0].children.len(), 1);
        assert_eq!(rows[0].children[0].id, "0.0");
    }

    #[test]
    fn set_inserts_then_overrides() {
        let mut n = make_template("Divider");
        n.set("color", "#ff0000");
        assert_eq!(n.get("color"), Some("#ff0000"));
        n.set("color", "#00ff00");
        assert_eq!(n.get("color"), Some("#00ff00"));
        assert_eq!(n.props.iter().filter(|p| p.key == "color").count(), 1);
        n.remove("color");
        assert_eq!(n.get("color"), None);
    }

    /// 门禁：控件库每一项的 tag 都必须是 catalog 已登记、工厂可构造的主名（别名经 canonical 归一）。
    /// 防止往 `PALETTE` 里塞进渲染不了的组件（新增条目时自动把关）。
    #[test]
    fn every_palette_tag_is_constructible() {
        let reg = huiyu_gui::core::catalog::registered_tags();
        let mut missing = Vec::new();
        for (_, tag) in PALETTE {
            let main = huiyu_gui::core::catalog::canonical(tag);
            if !reg.contains(main) {
                missing.push(*tag);
            }
        }
        assert!(missing.is_empty(), "控件库含未登记/不可构造 tag: {:?}", missing);
    }

    /// 门禁：控件库每项都应生成「有属性或有子件」的模板节点，保证插入画布后预览可见，
    /// 而非落到 `_ =>` 空属性兜底分支（新加 tag 忘了写模板时报警）。
    #[test]
    fn every_palette_tag_has_visible_template() {
        let mut invisible = Vec::new();
        for (_, tag) in PALETTE {
            let n = make_template(tag);
            assert_eq!(n.tag, *tag, "模板 tag 与请求不一致");
            if n.props.is_empty() && n.children.is_empty() {
                invisible.push(*tag);
            }
        }
        assert!(invisible.is_empty(), "以下控件模板无属性无子件、插入后不可见: {:?}", invisible);
    }

    /// 拖入布局时子件尺寸按**目标容器类型**自适应：
    /// - 纵向系（VLayout/ScrollView/Splitter）→ `width: match_parent`（高保留模板定尺）；
    /// - HLayout → `height: match_parent`（宽保留模板定尺）；
    /// - 其余（GridLayout/FloatLayout/空串=画布根无上下文）→ 保留模板默认定尺，不拉伸。
    #[test]
    fn template_text_in_layout_adapts_size_to_container() {
        let in_v = template_text_in_layout("Button", "VLayout");
        assert!(in_v.contains("width: match_parent"), "VLayout 子件应撑满整行宽: {in_v}");
        assert!(in_v.contains("height: 40px"), "VLayout 子件高应保留模板定尺: {in_v}");
        let in_h = template_text_in_layout("Button", "HLayout");
        assert!(in_h.contains("height: match_parent"), "HLayout 子件应撑满整列高: {in_h}");
        assert!(in_h.contains("width: 120px"), "HLayout 子件宽应保留模板定尺: {in_h}");
        // 不受控布局：与无上下文模板一致（保持默认定尺 120px）。
        let in_grid = template_text_in_layout("Button", "GridLayout");
        assert!(in_grid.contains("width: 120px") && !in_grid.contains("match_parent"), "网格子件不应被拉伸: {in_grid}");
        assert_eq!(template_text("Button"), in_grid, "空上下文 template_text 应等同不受控");
    }
}
