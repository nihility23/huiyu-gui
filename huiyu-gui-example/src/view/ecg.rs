//! 心电图查看器示例（ECG Viewer）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ecg/ecg_home`）。页面复刻一张标准
//! 12 导联静息心电图的报告界面，**波形与全部测量参数均读取真实原始数据文件**
//! `assets/ecg/7.xml.aecg.xml`（HL7 CDA AnnotatedECG 标准格式，经 `include_str!` 编译期嵌入）：
//!
//! - **顶部工具条**：波速（25/50 mm/s）与增益（10/5/20 mm/mV）下拉即时重绘波形，
//!   调阅/设置/纠错/平行尺/测幅值/测参数按钮切换状态提示；
//! - **左侧画布**：粉红网格纸、12 导联真实 ECG 采样波形、每导联蓝色校准方波与导联标记、
//!   顶部逐搏心率标注、底部秒刻度时间轴，全部图元在单个 Canvas 内用绘图原语生成
//!   （同 `evenodd_mask` 的绘制驱动模式）；
//! - **右侧面板**：诊断项可勾选树（支持搜索过滤，勾选/展开状态经
//!   [`WidgetFactory::with_tree_by_id`] 命令式初始化）、测量参数表单与诊断结论
//!   （数值均取自文件标注：心率/PR/QRS/QT/QTc 及诊断语句）。
//!
//! 文件波形以 ADC 整数序列存储：真实电压(mV) = digit × scale(uV) / 1000，采样间隔 0.002s（500Hz）。

use std::sync::{Mutex, OnceLock};

use tracing::debug;
use huiyu_gui_common::{value, Value};
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::component::widget::canvas::Canvas;
use huiyu_gui_core::component::widget::file_dialog::{open_native, FileDialogMode};
use huiyu_gui_core::event::Event;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_macros::{SelectOption, view};

/// 原始波形数据文件（HL7 CDA AnnotatedECG），编译期嵌入二进制。
const ECG_XML: &str = include_str!("../../../assets/ecg/7.xml.aecg.xml");

/// 1 mm 对应的逻辑像素（网格纸物理刻度基准）
const PX_PER_MM: f32 = 4.0;
/// 每导联行内的波形起点（留出导联名 + 蓝色卡尺括号 + 校准方波）
const WAVE_START: f32 = 88.0;
/// 顶部心率标注带高度
const TOP_PAD: f32 = 26.0;
/// 底部时间轴带高度
const BOTTOM_PAD: f32 = 26.0;

/// 12 导联名称（标准排列顺序，与文件中 MDC_ECG_LEAD_* 顺序一致）
const LEADS: [&str; 12] = ["I", "II", "III", "aVR", "aVL", "aVF", "V1", "V2", "V3", "V4", "V5", "V6"];

/// 从原始文件解析出的心电图数据（波形 + 标注测量）。
pub struct EcgData {
    /// 每导联采样序列，单位 mV（已按 scale 换算），长度与 [`LEADS`] 对应
    pub leads: Vec<Vec<f32>>,
    /// 采样间隔（秒）
    pub dt: f32,
    /// 心率（bpm）
    pub hr: f32,
    /// PR 间期（ms）
    pub pr: f32,
    /// QRS 时限（ms）
    pub qrs: f32,
    /// QT 间期（ms）
    pub qt: f32,
    /// QTc 间期（ms）
    pub qtc: f32,
    /// 诊断结论语句
    pub diagnosis: String,
    /// 患者信息（姓名 性别 年龄）
    pub patient: String,
}

/// 解析结果全局缓存（首次访问时惰性解析内嵌文件；「调阅」加载新文件时整体覆盖）。
/// 用 `Mutex` 包裹以支持运行期替换数据源（波形数据量大，不适合放入 View 结构字段）。
static ECG_DATA: OnceLock<Mutex<EcgData>> = OnceLock::new();

/// 取得（并惰性解析）当前心电图数据的全局可变句柄。
/// 读取用解引用（`data.hr` / `data.leads` 等）；「调阅」新文件时整体覆盖（`*ecg_data() = new`）。
fn ecg_data() -> std::sync::MutexGuard<'static, EcgData> {
    ECG_DATA.get_or_init(|| Mutex::new(parse_ecg_xml(ECG_XML))).lock().unwrap()
}

/// 在 `anchor` 之后查找第一个 `attr="..."` 的属性值。
fn attr_after(hay: &str, anchor: &str, attr: &str) -> Option<String> {
    let idx = hay.find(anchor)?;
    let rest = &hay[idx..];
    let key = format!("{}=\"", attr);
    let s = rest.find(&key)? + key.len();
    let e = rest[s..].find('"')? + s;
    Some(rest[s..e].to_string())
}

/// 在 `anchor` 之后查找形如 `<value xsi:type="PQ" value="NN" ...>` 的数值。
fn pq_after(hay: &str, anchor: &str) -> Option<f32> {
    attr_after(hay, anchor, "value").and_then(|s| s.parse::<f32>().ok())
}

/// 提取 `<tag>...</tag>` 之间的文本（在 `anchor` 之后首次出现）。
fn element_text(hay: &str, anchor: &str, tag: &str) -> Option<String> {
    let from = if anchor.is_empty() { hay } else { &hay[hay.find(anchor)?..] };
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let s = from.find(&open)? + open.len();
    let e = from[s..].find(&close)? + s;
    Some(from[s..e].to_string())
}

/// 手写解析 HL7 CDA AnnotatedECG：仅取主记录（第一个 sequenceSet）的 12 导联波形与标注测量。
fn parse_ecg_xml(xml: &str) -> EcgData {
    // ---- 波形：限定在第一个 <sequenceSet>（10 秒主记录）内，derivedSeries 的单个代表波略过 ----
    let ss_start = xml.find("<sequenceSet>").unwrap_or(0);
    let ss_end = ss_start + xml[ss_start..].find("</sequenceSet>").unwrap_or(xml.len() - ss_start);
    let region = &xml[ss_start..ss_end];

    let dt = attr_after(region, "increment", "value")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(0.002);

    let mut leads: Vec<Vec<f32>> = Vec::new();
    for blk in region.split("<sequence>") .skip(1) {
        let blk = &blk[..blk.find("</sequence>").unwrap_or(blk.len())];
        // 跳过时间轴序列（TIME_ABSOLUTE 无 digits）
        if !blk.contains("<digits>") {
            continue;
        }
        let scale = attr_after(blk, "<scale", "value")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1.0);
        let digits = element_text(blk, "", "digits").unwrap_or_default();
        let samples: Vec<f32> = digits
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .map(|d| d * scale / 1000.0) // ADC 整数 × uV → mV
            .collect();
        leads.push(samples);
    }

    // ---- 标注测量（全文件搜索对应 MDC 码后的 PQ 值）----
    let hr = pq_after(xml, "MDC_ECG_HEART_RATE").unwrap_or(0.0);
    let pr = pq_after(xml, "MDC_ECG_TIME_PD_PR").unwrap_or(0.0);
    let qrs = pq_after(xml, "MDC_ECG_TIME_PD_QRS").unwrap_or(0.0);
    let qt = pq_after(xml, "MDC_ECG_TIME_PD_QT\"").unwrap_or(0.0);
    let qtc = pq_after(xml, "MDC_ECG_TIME_PD_QTc").unwrap_or(0.0);

    // ---- 诊断语句：去掉包裹的引号并压缩空白 ----
    let diagnosis = element_text_after(xml, "MDC_ECG_INTERPRETATION_STATEMENT", "ST")
        .map(|raw| {
            raw.replace('"', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_else(|| "未见诊断信息".to_string());

    // ---- 患者信息：姓名 + 性别 + 年龄 ----
    let name = element_text(xml, "subjectDemographicPerson", "name").unwrap_or_default();
    let gender = attr_after(xml, "administrativeGenderCode", "code")
        .map(|c| match c.as_str() { "F" => "女".to_string(), "M" => "男".to_string(), other => other.to_string() })
        .unwrap_or_default();
    let age = element_text(xml, "subjectDemographicPerson", "age").unwrap_or_default();
    let patient = format!("{} {} {}", name.trim(), gender, age.trim());

    EcgData { leads, dt, hr, pr, qrs, qt, qtc, diagnosis, patient }
}

/// 取 `<value xsi:type="ST">...</value>` 文本（在 anchor 之后）。
fn element_text_after(hay: &str, anchor: &str, st_type: &str) -> Option<String> {
    let from = &hay[hay.find(anchor)?..];
    let open = format!("xsi:type=\"{}\">", st_type);
    let s = from.find(&open)? + open.len();
    let e = from[s..].find("</value>")? + s;
    Some(from[s..e].to_string())
}

/// Select 下拉选项（波速/增益）
#[derive(SelectOption, Clone)]
pub struct EcgOption {
    #[label]
    pub label: String,
    #[value]
    pub value: String,
}
impl EcgOption {
    pub fn new(value: &str, label: &str) -> EcgOption {
        EcgOption { label: label.to_string(), value: value.to_string() }
    }
}

/// 诊断项树数据（结构与 all_components 的 AcTreeData 同构：#[key] id + name + children）
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct EcgTreeItem {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<EcgTreeItem>,
}
impl EcgTreeItem {
    pub fn new(id: u64, name: &str) -> EcgTreeItem {
        EcgTreeItem { id, name: name.to_string(), children: Vec::new() }
    }
    pub fn with_children(mut self, children: Vec<EcgTreeItem>) -> EcgTreeItem {
        self.children = children;
        self
    }
}
impl std::fmt::Display for EcgTreeItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EcgTreeItem(id={}, name={})", self.id, self.name)
    }
}
impl std::str::FromStr for EcgTreeItem {
    type Err = std::convert::Infallible;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(EcgTreeItem::default())
    }
}

/// 心电图查看器视图模型
#[view("ecg/ecg_home.ui")]
pub struct EcgViewer {
    /// 波速下拉选项（首项为默认 25 mm/s）
    pub speed_options: Vec<EcgOption>,
    /// 增益下拉选项（首项为默认 10 mm/mV）
    pub gain_options: Vec<EcgOption>,
    /// 诊断项树数据（搜索过滤后的当前展示集，`{{diag_tree}}` 绑定）
    pub diag_tree: Vec<EcgTreeItem>,
    /// 工具条状态提示（`{{ecg_status}}` 绑定，初始显示患者信息）
    pub ecg_status: String,
    /// 测量参数（取自文件标注）：心率 / RR / PR / QRS / QT / QTc
    pub hr_text: String,
    pub rr_text: String,
    pub pr_text: String,
    pub qrs_text: String,
    pub qt_text: String,
    pub qtc_text: String,
    /// 诊断结论文本（取自文件标注）
    pub diag_text: String,
    /// 当前波速（mm/s）：1 秒占 speed×PX_PER_MM 像素
    pub speed: f32,
    /// 当前增益（mm/mV）：1 mV 占 gain×PX_PER_MM 像素
    pub gain: f32,
    /// 上次绘制时的画布尺寸（on_update 检测 resize）
    pub painted_w: f32,
    pub painted_h: f32,
    /// 搜索过滤重绑数据后置位：下次 on_update 时重放展开/勾选状态
    pub tree_state_dirty: bool,
}

#[huiyu_gui_macros::view_impl]
impl EcgViewer {
    /// 视图创建：初始化下拉选项、诊断项树，并从原始文件读取测量参数与患者信息
    async fn on_create(&mut self) {
        debug!("[EcgViewer] View created");
        self.speed = 25.0;
        self.gain = 10.0;
        self.speed_options = vec![
            EcgOption::new("25", "25 mm/s"),
            EcgOption::new("50", "50 mm/s"),
        ];
        self.gain_options = vec![
            EcgOption::new("10", "10 mm/mV"),
            EcgOption::new("5", "5 mm/mV"),
            EcgOption::new("20", "20 mm/mV"),
        ];
        self.diag_tree = Self::full_tree();

        // 从解析出的真实标注填充右侧测量参数与诊断结论
        {
            let d = ecg_data();
            self.apply_data_fields(&d);
            self.ecg_status = if d.patient.trim().is_empty() {
                "静息心电图".to_string()
            } else {
                d.patient.clone()
            };
        }
    }

    /// 首帧渲染收尾：布局完成后初始化树的展开/勾选状态并绘制波形
    async fn on_render(&mut self) {
        self.apply_tree_state();
        self.repaint();
    }

    /// 脏渲染收尾：resize 后按新尺寸重画；搜索重绑数据后补放树状态
    async fn on_update(&mut self) {
        if self.tree_state_dirty {
            self.tree_state_dirty = false;
            self.expand_tree();
        }
        let (w, h) = WidgetFactory::read_canvas_by_id("ecg_canvas", |c| (c.width, c.height))
            .unwrap_or((0.0, 0.0));
        if w > 2.0 && h > 2.0 && ((w - self.painted_w).abs() > 0.5 || (h - self.painted_h).abs() > 0.5) {
            self.repaint();
        }
    }

    /// 返回首页
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[EcgViewer] back to launcher");
        Application::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    /// 波速切换（25/50 mm/s）：改变时间轴像素比例并重绘
    #[callback]
    async fn on_speed_change(&mut self, event: &Event) {
        if let Some(v) = event.value.as_ref().and_then(|v| v.as_str()).and_then(|s| s.parse::<f32>().ok()) {
            self.speed = v;
            self.ecg_status = format!("波速 {} mm/s", v);
            // 平行尺激活时同步刷新波速换算基准，使间期标注随波速实时更新
            let px_per_sec = v * PX_PER_MM;
            WidgetFactory::update_all_canvases(|canvas| {
                if canvas.id == "ecg_canvas" && canvas.ruler_mode {
                    canvas.ruler_px_per_sec = px_per_sec;
                }
            });
            self.repaint();
        }
    }

    /// 增益切换（5/10/20 mm/mV）：改变波形幅度像素比例并重绘
    #[callback]
    async fn on_gain_change(&mut self, event: &Event) {
        if let Some(v) = event.value.as_ref().and_then(|v| v.as_str()).and_then(|s| s.parse::<f32>().ok()) {
            self.gain = v;
            self.ecg_status = format!("增益 {} mm/mV", v);
            self.repaint();
        }
    }

    /// 工具条「调阅」：打开原生文件选择器，读取所选 ECG 文件（HL7 CDA AnnotatedECG / XML），
    /// 解析后整体替换全局数据、刷新右侧测量参数与诊断结论，并重绘波形。
    #[callback]
    async fn tool_review(&mut self) {
        let picked = open_native(
            &FileDialogMode::Open,
            "调阅心电图文件",
            &[("ECG 文件 (XML)", &["xml", "aecg", "ecg"][..]), ("所有文件", &["*"][..])][..],
        )
        .await;
        match picked {
            Some(path) => match std::fs::read_to_string(&path) {
                Ok(content) => {
                    let data = parse_ecg_xml(&content);
                    let name = std::path::Path::new(&path)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone());
                    // 有波形才视为加载成功，否则提示文件格式不符
                    if data.leads.iter().any(|l| !l.is_empty()) {
                        self.apply_data_fields(&data);
                        self.ecg_status = format!("已调阅：{}", name);
                        *ecg_data() = data;
                        self.repaint();
                        debug!("[EcgViewer] 调阅加载文件: {}", path);
                    } else {
                        self.ecg_status = format!("文件格式不符：{}", name);
                        debug!("[EcgViewer] 调阅文件无有效波形: {}", path);
                    }
                }
                Err(e) => {
                    self.ecg_status = format!("读取失败：{}", e);
                    debug!("[EcgViewer] 读取文件失败 {}: {}", path, e);
                }
            },
            None => {
                self.ecg_status = "已取消调阅".to_string();
                debug!("[EcgViewer] 调阅取消");
            }
        }
    }
    /// 工具条「设置」
    #[callback]
    async fn tool_settings(&mut self) { self.ecg_status = "设置：导联/打印".to_string(); }
    /// 工具条「纠错」
    #[callback]
    async fn tool_fix(&mut self) { self.ecg_status = "纠错：标记干扰".to_string(); }
    /// 工具条「平行尺」：在画布放置两条可拖动的竖向卡尺线，实时显示线间距对应的时间间期与换算心率。
    #[callback]
    async fn tool_ruler(&mut self) {
        let px_per_sec = self.speed * PX_PER_MM;
        WidgetFactory::update_all_canvases(|canvas| {
            if canvas.id == "ecg_canvas" {
                let x1 = canvas.x + canvas.width * 0.35;
                let x2 = canvas.x + canvas.width * 0.55;
                canvas.enable_ruler(x1, x2, px_per_sec);
            }
        });
        self.ecg_status = "平行尺：拖动卡尺线测量间期".to_string();
        Application::get_instance().request_redraw();
    }
    /// 工具条「测幅值」：令 ECG 画布进入测量模式（叠加半透明蒙版），随后按住拖拽框选范围。
    #[callback]
    async fn tool_measure_amp(&mut self) {
        WidgetFactory::update_all_canvases(|canvas| {
            if canvas.id == "ecg_canvas" {
                canvas.set_measure_mode(true);
                canvas.set_measure_result(None, None);
            }
        });
        self.ecg_status = "测幅值：在波形上按住拖拽框选范围".to_string();
        Application::get_instance().request_redraw();
    }

    /// 「测幅值」框选抬起回调：core 经 `@click` 携带选区矩形 "x0,y0,x1,y1"（绝对逻辑像素）。
    /// 取落在框内的波形采样点中幅值绝对值最大者为结果，标注峰值点并退出测量蒙版。
    #[callback]
    async fn on_amp_selected(&mut self, event: &Event) {
        let rect = event.value.as_ref().and_then(|v| v.as_str()).and_then(|s| {
            let p: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect();
            (p.len() == 4).then(|| (p[0], p[1], p[2], p[3]))
        });
        let (x0, y0, x1, y1) = match rect {
            Some(r) => r,
            None => return,
        };
        // 画布几何与 paint 使用同一坐标映射（px_per_sec/px_per_mv/row_h）
        let geo = WidgetFactory::read_canvas_by_id("ecg_canvas", |c| (c.x, c.y, c.width, c.height));
        let (cx, cy, _cw, ch) = match geo {
            Some(g) => g,
            None => return,
        };
        let px_per_sec = self.speed * PX_PER_MM;
        let px_per_mv = self.gain * PX_PER_MM;
        let plot_h = (ch - TOP_PAD - BOTTOM_PAD).max(120.0);
        let row_h = plot_h / 12.0;

        let data = ecg_data();
        // (|mV|, 峰值像素 x, 峰值像素 y)
        let mut best: Option<(f32, f32, f32)> = None;
        for i in 0..12 {
            let baseline = cy + TOP_PAD + row_h * (i as f32 + 0.5);
            let s = match data.leads.get(i) {
                Some(s) => s,
                None => continue,
            };
            for (idx, &v) in s.iter().enumerate() {
                let px = cx + WAVE_START + (idx as f32 * data.dt) * px_per_sec;
                if px < x0 || px > x1 {
                    continue;
                }
                let wy = baseline - v * px_per_mv;
                if wy < y0 || wy > y1 {
                    continue;
                }
                let amp = v.abs();
                if best.map_or(true, |(a, _, _)| amp > a) {
                    best = Some((amp, px, wy));
                }
            }
        }
        drop(data);

        match best {
            Some((amp, px, wy)) => {
                WidgetFactory::update_all_canvases(move |canvas| {
                    if canvas.id == "ecg_canvas" {
                        canvas.set_measure_mode(false);
                        canvas.set_measure_result(Some((x0, y0, x1, y1)), Some((px, wy)));
                    }
                });
                self.ecg_status = format!("测幅值：框内最大幅值 {:.3} mV", amp);
            }
            None => {
                WidgetFactory::update_all_canvases(|canvas| {
                    if canvas.id == "ecg_canvas" {
                        canvas.set_measure_mode(false);
                        canvas.set_measure_result(None, None);
                    }
                });
                self.ecg_status = "测幅值：框内无波形点，请重新框选".to_string();
            }
        }
        Application::get_instance().request_redraw();
        return;
    }
    /// 工具条「测参数」
    #[callback]
    async fn tool_measure_param(&mut self) { self.ecg_status = "测参数：点击波峰".to_string(); }

    /// 诊断项树勾选/选中：状态栏提示节点名
    #[callback]
    async fn on_tree_click(&mut self, key: Value, _item: value::ItemValue<EcgTreeItem>) {
        self.ecg_status = format!("诊断项：{}", key.as_str().unwrap_or_default());
    }

    /// 搜索诊断项：按**叶子项名称**实时过滤（@input 每键触发），命中的叶子保留其所属分组；
    /// 分组本身不作为匹配项（否则搜「心」会因分组名含「心」而展开全部，失去过滤意义）。
    /// 重绑数据后在 on_update 中展开全部命中结果。
    #[callback]
    async fn on_diag_search(&mut self, event: &Event) {
        let query = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let full = Self::full_tree();
        let filtered: Vec<EcgTreeItem> = if query.is_empty() {
            full
        } else {
            full.into_iter()
                .filter_map(|folder| {
                    let children: Vec<EcgTreeItem> = folder.children.iter()
                        .filter(|c| c.name.contains(&query))
                        .cloned()
                        .collect();
                    (!children.is_empty()).then(|| EcgTreeItem { children, ..folder })
                })
                .collect()
        };
        self.diag_tree = filtered;
        self.tree_state_dirty = true;
    }
}

/// 非回调逻辑：树状态初始化与画布绘制
impl EcgViewer {
    /// 依据给定数据刷新右侧测量参数与诊断结论（供 on_create 与「调阅」加载后复用）。
    fn apply_data_fields(&mut self, d: &EcgData) {
        let rr = if d.hr > 0.0 { (60000.0 / d.hr).round() } else { 0.0 };
        self.hr_text = format!("{}", d.hr.round() as i32);
        self.rr_text = format!("{}", rr as i32);
        self.pr_text = format!("{}", d.pr.round() as i32);
        self.qrs_text = format!("{}", d.qrs.round() as i32);
        self.qt_text = format!("{}", d.qt.round() as i32);
        self.qtc_text = format!("{}", d.qtc.round() as i32);
        self.diag_text = d.diagnosis.clone();
    }

    /// 完整诊断项树（两个分组：正常 / 异常）
    fn full_tree() -> Vec<EcgTreeItem> {
        vec![
            EcgTreeItem::new(1, "心电图正常").with_children(vec![
                EcgTreeItem::new(11, "窦性心律"),
                EcgTreeItem::new(12, "心电图正常范围"),
            ]),
            EcgTreeItem::new(2, "心电图异常").with_children(vec![
                EcgTreeItem::new(21, "窦性心动过速"),
                EcgTreeItem::new(22, "窦性心动过缓"),
                EcgTreeItem::new(23, "心房颤动"),
                EcgTreeItem::new(24, "室性早搏"),
                EcgTreeItem::new(25, "T波改变"),
                EcgTreeItem::new(26, "病理性Q波"),
            ]),
        ]
    }

    /// 初始化树状态（仅首帧）：全部展开 + 默认勾选「窦性心律」「T波改变」（与诊断结论对应）
    fn apply_tree_state(&self) {
        WidgetFactory::with_tree_by_id("diag_tree", |tree| {
            tree.expand_all();
            tree.set_checked_synced(&[0, 0], true);
            tree.set_checked_synced(&[1, 4], true);
        });
    }

    /// 搜索重绑数据后仅展开全部命中结果（不重放默认勾选：过滤后固定下标已失配）。
    fn expand_tree(&self) {
        WidgetFactory::with_tree_by_id("diag_tree", |tree| tree.expand_all());
    }

    /// 重绘 ECG 画布并请求一次全量重绘刷上屏幕（模式同 EvenOddMask::repaint：
    /// 清空脏子矩形走整画布路径，避免增量路径下网格/波形残影）。
    fn repaint(&mut self) {
        let (speed, gain) = (self.speed, self.gain);
        let mut painted = (0.0f32, 0.0f32);
        WidgetFactory::update_all_canvases(|canvas| {
            if canvas.id == "ecg_canvas" {
                Self::paint(canvas, speed, gain);
                painted = (canvas.width, canvas.height);
                canvas.clear_damage_rects();
            }
        });
        self.painted_w = painted.0;
        self.painted_h = painted.1;
        Application::get_instance().request_redraw();
    }

    /// 核心绘制：网格纸 → 12 导联真实采样波形（卡尺括号/校准方波/波形/导联名）→ 心率标注 → 时间轴
    fn paint(canvas: &mut Canvas, speed: f32, gain: f32) {
        canvas.clear_shapes();
        canvas.reset_transform();

        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        if w < 100.0 || h < 100.0 {
            return;
        }
        let data = ecg_data();
        let px_per_sec = speed * PX_PER_MM;
        let px_per_mv = gain * PX_PER_MM;
        let plot_h = (h - TOP_PAD - BOTTOM_PAD).max(120.0);
        let row_h = plot_h / 12.0;

        // ---- 粉红网格纸：1mm 细线 + 5mm 粗线（配色取自参考图采样）----
        let minor = Color::rgb(252, 213, 213);
        let major = Color::rgb(248, 165, 170);
        let mut gx = 0u32;
        loop {
            let px = x + gx as f32 * PX_PER_MM;
            if px > x + w { break; }
            let c = if gx % 5 == 0 { major } else { minor };
            canvas.draw_line(px as i32, y as i32, px as i32, (y + h) as i32, c, 1.0);
            gx += 1;
        }
        let mut gy = 0u32;
        loop {
            let py = y + gy as f32 * PX_PER_MM;
            if py > y + h { break; }
            let c = if gy % 5 == 0 { major } else { minor };
            canvas.draw_line(x as i32, py as i32, (x + w) as i32, py as i32, c, 1.0);
            gy += 1;
        }

        // ---- 12 导联真实波形 ----
        let blue = Color::rgb(0, 0, 255);
        let wave = Color::rgb(38, 30, 34);
        let mut beat_peaks: Vec<f32> = Vec::new(); // 心率标注的横向像素位置（来自 II 导联 R 峰）

        for i in 0..12 {
            let baseline = y + TOP_PAD + row_h * (i as f32 + 0.5);

            // 导联名（蓝色）
            canvas.draw_text((x + 6.0) as i32, (baseline + 5.0) as i32, LEADS[i].to_string(), 13.0, blue);
            // 蓝色卡尺括号「[」
            let bx = x + 38.0;
            canvas.draw_line(bx as i32, (baseline - 16.0) as i32, bx as i32, (baseline + 16.0) as i32, blue, 1.5);
            canvas.draw_line(bx as i32, (baseline - 16.0) as i32, (bx + 6.0) as i32, (baseline - 16.0) as i32, blue, 1.5);
            canvas.draw_line(bx as i32, (baseline + 16.0) as i32, (bx + 6.0) as i32, (baseline + 16.0) as i32, blue, 1.5);
            // 校准方波：1 mV 高、10px 宽（窄定标脉冲，参考图中为蓝色，独立于黑色波形）
            let cal_h = px_per_mv.min(row_h * 0.85);
            let (cx0, cx1) = (x + 50.0, x + 60.0);
            let cal_pts = vec![
                Point::new((x + 46.0) as i32, baseline as i32),
                Point::new(cx0 as i32, baseline as i32),
                Point::new(cx0 as i32, (baseline - cal_h) as i32),
                Point::new(cx1 as i32, (baseline - cal_h) as i32),
                Point::new(cx1 as i32, baseline as i32),
            ];
            canvas.draw_path(&cal_pts, blue, 1.2);

            // 真实采样：逐 1px 取对应时刻的采样值（越出数据长度则停止）
            let mut pts = vec![
                Point::new(cx1 as i32, baseline as i32),
                Point::new((x + WAVE_START) as i32, baseline as i32),
            ];
            if let Some(s) = data.leads.get(i) {
                let mut px = x + WAVE_START;
                while px < x + w - 4.0 {
                    let t = (px - x - WAVE_START) / px_per_sec;
                    let idx = (t / data.dt) as usize;
                    if idx >= s.len() { break; }
                    let wy = baseline - s[idx] * px_per_mv;
                    pts.push(Point::new(px as i32, wy as i32));
                    px += 1.0;
                }
            }
            canvas.draw_path(&pts, wave, 1.2);
        }

        // ---- 心率标注：在 II 导联（索引 1）检测 R 峰位置，顶部逐搏标注文件心率 ----
        let red = Color::rgb(214, 31, 29);
        let hr_label = if data.hr > 0.0 { format!("{}", data.hr.round() as i32) } else { "--".to_string() };
        if let Some(s) = data.leads.get(1) {
            let maxv = s.iter().cloned().fold(f32::MIN, f32::max);
            let thr = maxv * 0.7;
            let mut last_t = -1.0f32;
            for idx in 1..s.len().saturating_sub(1) {
                if s[idx] > thr && s[idx] >= s[idx - 1] && s[idx] > s[idx + 1] {
                    let t = idx as f32 * data.dt;
                    if t - last_t > 0.3 {
                        let px = x + WAVE_START + t * px_per_sec;
                        if px > x + w - 24.0 { break; }
                        beat_peaks.push(px);
                        last_t = t;
                    }
                }
            }
        }
        for px in &beat_peaks {
            canvas.draw_text((*px - 16.0) as i32, (y + 14.0) as i32, format!("♥ {}", hr_label), 12.0, red);
        }

        // ---- 底部时间轴：每整秒一个刻度 ----
        let dark = Color::rgb(50, 50, 50);
        let total_sec = ((w - WAVE_START) / px_per_sec).floor() as u32;
        for s in 0..=total_sec {
            let px = x + WAVE_START + s as f32 * px_per_sec;
            if px > x + w - 10.0 { break; }
            canvas.draw_line(px as i32, (y + h - BOTTOM_PAD + 4.0) as i32, px as i32, (y + h - BOTTOM_PAD + 9.0) as i32, dark, 1.0);
            canvas.draw_text((px - 8.0) as i32, (y + h - 14.0) as i32, format!("{}s", s), 12.0, dark);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    #[test]
    fn ecg_view_is_registered_and_window_root() {
        let v = WidgetFactory::create_view("ecg/ecg_home")
            .expect("view 'ecg/ecg_home' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "ecg_home empty content");
        // 根为 Window，可经 navigate_to_view_in_place 原地进入
        assert!(WidgetFactory::check_ui_is_window_root("ecg/ecg_home"));
        // 画布/树/回调齐备
        assert!(ui.contains("ecg_canvas"), "missing ecg_canvas");
        assert!(ui.contains("diag_tree"), "missing diag_tree");
        assert!(ui.contains("on_speed_change"), "missing on_speed_change callback");
        assert!(ui.contains("on_diag_search"), "missing on_diag_search callback");
    }

    #[test]
    fn parses_real_waveform_and_annotations() {
        let d = parse_ecg_xml(ECG_XML);
        // 12 导联全部解析出采样
        assert_eq!(d.leads.len(), 12, "expected 12 leads parsed");
        assert!(d.leads.iter().all(|l| l.len() > 100), "each lead should have many samples");
        // 采样间隔 500Hz
        assert!((d.dt - 0.002).abs() < 1e-6, "dt should be 0.002s, got {}", d.dt);
        // 标注测量与文件一致（心率 86 / PR 190 / QRS 89 / QT 364 / QTc 410）
        assert_eq!(d.hr.round() as i32, 86);
        assert_eq!(d.pr.round() as i32, 190);
        assert_eq!(d.qrs.round() as i32, 89);
        assert_eq!(d.qt.round() as i32, 364);
        assert_eq!(d.qtc.round() as i32, 410);
        // 诊断语句含关键片段
        assert!(d.diagnosis.contains("窦性心律"), "diagnosis={}", d.diagnosis);
    }
}
