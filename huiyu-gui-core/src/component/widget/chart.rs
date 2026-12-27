//! 图表控件模块
//! 提供数据驱动的统计图表组件，支持柱状图(bar)、条形图(hbar)、折线图(line)、
//! 雷达图(radar)、饼图(pie)、散点图(scatter)、柱线叠加图(bar-line)、
//! 面积图(area)、环形图(donut)、仪表盘(gauge)、堆叠柱状图(stacked-bar)、
//! 玫瑰图(rose)、漏斗图(funnel)、热力图(heatmap)、瀑布图(waterfall)、
//! 气泡图(bubble)、K线图(kline)、堆叠面积图(stacked-area)与百分比堆叠柱(percent-bar)。
//! 数据经 DSL 字符串属性（categories/values/values2/points/colors/matrix）声明，
//! render 内部完成比例换算与全部绘制，无需宿主代码参与（自包含渲染，仿 Progress）。
//! 各类型均可经 `show-value` 开关显示实际数值，并经 `value-position`
//! （outside/inside）配置数值标签位置：柱状/条形可置于柱体上面或柱体里面，
//! 其余图表在数据标记旁显示数值。仪表盘/环形图支持 `center-text` 中心文字。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::arc::Arc;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 图表类型枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ChartType {
    /// 柱状图（垂直条形）
    Bar,
    /// 条形统计图（水平条形）
    HBar,
    /// 折线统计图
    Line,
    /// 雷达图
    Radar,
    /// 饼图
    Pie,
    /// 散点图
    Scatter,
    /// 柱状图与折线叠加图
    BarLine,
    /// 面积图（折线+下方填充区域）
    Area,
    /// 环形图（中空饼图）
    Donut,
    /// 仪表盘（半圆弧指示器）
    Gauge,
    /// 堆叠柱状图（多系列叠加）
    StackedBar,
    /// 玫瑰图（等角扇区、半径随值变化的 Nightingale 图）
    Rose,
    /// 漏斗图（梯形层叠转化漏斗）
    Funnel,
    /// 热力图（matrix 矩阵数据色阶网格）
    Heatmap,
    /// 瀑布图（累计增减浮动条形图）
    Waterfall,
    /// 气泡图（散点 + 第三维数值映射气泡面积）
    Bubble,
    /// K线图（蜡烛图，matrix 每行 4 列 open/close/low/high，红涨绿跌）
    Kline,
    /// 堆叠面积图（values + values2 两系列纵向堆叠填充）
    StackedArea,
    /// 百分比堆叠柱状图（每柱归一为 100%）
    PercentBar,
}

impl ChartType {
    /// 从 DSL 字符串解析图表类型（大小写不敏感，`_` 与 `-` 等价）
    pub fn from_dsl(s: &str) -> ChartType {
        match s.to_lowercase().replace('_', "-").as_str() {
            "hbar" | "barh" | "bar-horizontal" | "horizontal" | "horizontal-bar" => ChartType::HBar,
            "line" => ChartType::Line,
            "radar" => ChartType::Radar,
            "pie" => ChartType::Pie,
            "scatter" | "dot" => ChartType::Scatter,
            "bar-line" | "barline" | "overlay" => ChartType::BarLine,
            "area" => ChartType::Area,
            "donut" | "doughnut" | "ring" => ChartType::Donut,
            "gauge" | "meter" | "dial" => ChartType::Gauge,
            "stacked-bar" | "stackbar" | "stacked" => ChartType::StackedBar,
            "rose" | "nightingale" | "polar-bar" => ChartType::Rose,
            "funnel" => ChartType::Funnel,
            "heatmap" | "heat" | "heat-map" => ChartType::Heatmap,
            "waterfall" => ChartType::Waterfall,
            "bubble" | "bubbles" => ChartType::Bubble,
            "kline" | "candlestick" | "candle" | "k" => ChartType::Kline,
            "stacked-area" | "areastack" | "area-stacked" => ChartType::StackedArea,
            "percent-bar" | "percentage" | "percent" | "percent-stacked-bar" => ChartType::PercentBar,
            _ => ChartType::Bar,
        }
    }
}

/// 数值标签位置（相对数据标记，`value-position` 属性驱动）
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ValuePosition {
    /// 标记外侧：柱顶上方 / 条形右端外 / 数据点上方
    Outside,
    /// 标记内侧：柱体内部顶端 / 条形内部右端（以对比色绘制，空间不足时退化为外侧）
    Inside,
}

impl ValuePosition {
    /// 从 DSL 字符串解析数值位置（大小写不敏感，`_` 与 `-` 等价）
    pub fn from_dsl(s: &str) -> ValuePosition {
        match s.to_lowercase().replace('_', "-").as_str() {
            "inside" | "inner" | "in" => ValuePosition::Inside,
            _ => ValuePosition::Outside,
        }
    }
}

/// 默认配色（Element 风格系列色），colors 属性缺省时循环取色
pub fn default_palette() -> Vec<Color> {
    vec![
        Color::rgb(64, 158, 255),  // #409EFF
        Color::rgb(103, 194, 58),  // #67C23A
        Color::rgb(230, 162, 60),  // #E6A23C
        Color::rgb(245, 108, 108), // #F56C6C
        Color::rgb(146, 84, 222),  // #9254DE
        Color::rgb(19, 194, 194),  // #13C2C2
        Color::rgb(255, 133, 192), // #FF85C0
        Color::rgb(133, 165, 255), // #85A5FF
    ]
}

/// 图表控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Chart {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 图表类型
    pub chart_type: ChartType,
    /// 标题（可选，绘制在顶部居中）
    pub title: Option<String>,
    /// 类目轴标签（逗号分隔，条形/折线/雷达/柱线叠加的 X 轴数据）
    pub categories: Vec<String>,
    /// 主数据系列（逗号分隔数值）
    pub values: Vec<f32>,
    /// 第二数据系列（柱线叠加图的折线部分；折线图可与 values 同层叠加为多系列）
    pub values2: Vec<f32>,
    /// 第三数据系列（折线图三线叠加、与 values/values2 同层；其它图类当前忽略）
    pub values3: Vec<f32>,
    /// 散点数据 (x, y) 对；为空时散点图退化为 序号-数值 作点
    pub points: Vec<(f32, f32)>,
    /// 自定义系列色（colors 属性解析结果，空则用默认调色板）
    pub colors: Vec<Color>,
    /// 图表背景色（默认白色，适配浅色页面）
    pub background_color: Color,
    /// 数值轴上限覆盖（缺省自动取数据最大值并规整）
    pub max_value: Option<f32>,
    /// 主系列名称（图例显示，柱线叠加/散点用）
    pub series_name: Option<String>,
    /// 第二系列名称（柱线叠加折线部分图例）
    pub series_name2: Option<String>,
    /// 第三系列名称（折线图三线叠加图例）
    pub series_name3: Option<String>,
    /// 是否在数据点旁显示数值文本
    pub show_value: bool,
    /// 数值标签位置（柱体上面/条形右端=Outside，柱体内部/条形内部=Inside）
    pub value_position: ValuePosition,
    /// 环形图/仪表盘中心文字（可选）
    pub center_text: Option<String>,
    /// 仪表盘最小值（默认 0）
    pub gauge_min: f32,
    /// 仪表盘最大值（默认 100）
    pub gauge_max: f32,
    /// 热力图矩阵数据：行以 `;` 分隔、行内数值以 `,` 分隔（如 "1,2,3;4,5,6"）
    pub matrix: Vec<Vec<f32>>,
    /// 热力图行标签（categories-y 属性；缺省自动编号 R1..Rn）
    pub categories_y: Vec<String>,
    /// 气泡尺寸系列（bubble-size 属性，与 points 等长；缺省用 values，再缺省等径）
    pub sizes: Vec<f32>,
    /// 第四数据系列（`s4` / `b4`：堆叠柱第 4 段、分组柱第 4 组；其它图类忽略）
    pub values4: Vec<f32>,
    /// 叠加折线数值（`line-values`）：柱线叠加图声明后进入「多组柱 + 折线」模式
    /// （values..values4 当柱系列、本字段当折线），未声明时保持旧的「1 柱 + values2 折线」
    pub line_values: Vec<f32>,
    /// 叠加折线名称（`line-name`，图例用；缺省「折线」）
    pub line_name: Option<String>,
    /// 叠加折线颜色（`line-color`；缺省橙 #E6A23C，与多组柱的系列色区分开）
    pub line_color: Option<Color>,
    /// 系列名列表（`names` / `bar-names`，逗号分隔、按系列序）：堆叠段名与分组柱名都用它；
    /// 空则回退 `series-name*`，再回退「系列N」
    pub legend_names: Vec<String>,
    /// 横向条形图左侧类目列宽（`label-width`，px）：0 = 未声明，按旧的固定 64px 口径；
    /// >0 时进入「列宽可配」模式（长类目右对齐 + 超宽省略号截断 + 底部单系列图例）
    pub label_width: f32,
}

impl Chart {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            chart_type: ChartType::Bar,
            title: None,
            categories: Vec::new(),
            values: Vec::new(),
            values2: Vec::new(),
            values3: Vec::new(),
            points: Vec::new(),
            colors: Vec::new(),
            background_color: Color::rgb(255, 255, 255),
            max_value: None,
            series_name: None,
            series_name2: None,
            series_name3: None,
            show_value: true,
            value_position: ValuePosition::Outside,
            center_text: None,
            gauge_min: 0.0,
            gauge_max: 100.0,
            matrix: Vec::new(),
            categories_y: Vec::new(),
            sizes: Vec::new(),
            values4: Vec::new(),
            line_values: Vec::new(),
            line_name: None,
            line_color: None,
            legend_names: Vec::new(),
            label_width: 0.0,
        }
    }

    /// 取第 i 个系列颜色（colors 优先，循环取模）
    fn palette(&self, i: usize) -> Color {
        if !self.colors.is_empty() {
            self.colors[i % self.colors.len()]
        } else {
            let p = default_palette();
            p[i % p.len()]
        }
    }

    /// 数值轴上限：max-value 覆盖 > 数据最大值（含 values/values2/values3），
    /// 以约 5 段为目标 step-based 规整（[nice_axis_max]）。旧实现直接取 [nice_number] 会
    /// 把 6552 拉到 10000（上半图留大片空白）、把 140 拉到 200；新算法保持“整 tick 刻度”前提下
    /// 量级不变（6552 → 7000、140 → 140、37 → 40），实际数据贴顶。
    fn axis_max(&self, series: &[f32]) -> f32 {
        if let Some(m) = self.max_value
            && m > 0.0 {
                return m;
            }
        let raw = series.iter().cloned().fold(f32::MIN, f32::max);
        nice_axis_max(raw)
    }

    /// 折线图多系列采集器：按声明顺序返回非空系列（values/values2/values3），供
    /// `render_line` 逐条绘制 + `draw_legend` 逐条命名。多于三项需额外扩展时只修改本处。
    fn line_series(&self) -> Vec<&[f32]> {
        [&self.values[..], &self.values2[..], &self.values3[..]]
            .into_iter().filter(|s| !s.is_empty()).collect()
    }

    /// 折线图多系列命名器：与 [line_series] 同下标取 `series-name` / `series-name2` / `series-name3`，
    /// 缺省回退 `"系列N"`。命名与数据下标一一对应，无数据的中间位不占用图例位。
    fn line_series_names(&self) -> Vec<String> {
        let names = [&self.series_name, &self.series_name2, &self.series_name3];
        let datas = [&self.values, &self.values2, &self.values3];
        datas.iter().enumerate()
            .filter(|(_, d)| !d.is_empty())
            .map(|(i, _)| names[i].clone().unwrap_or_else(|| format!("系列{}", i + 1)))
            .collect()
    }

    /// 半透明色（雷达/折线区域填充用）
    fn alpha(color: Color, a: u8) -> Color {
        Color::rgba(color.red, color.green, color.blue, a)
    }

    /// 柱系列采集器：`values`/`values2`/`values3`/`values4` 的非空项按声明顺序返回，
    /// **保留原始下标**（配色 `palette(i)` 与命名 [`series_label`](Self::series_label) 都按它对齐，
    /// 中间槽位缺省不会让后面的系列串色/串名）。
    ///
    /// 只在「多组柱 + 折线」模式（[`line_values`](Self::line_values) 非空）与堆叠柱里使用；
    /// 旧的柱线叠加仍是 `values` 一柱 + `values2` 一线，不走本采集器。
    fn bar_series(&self) -> Vec<(usize, &[f32])> {
        [&self.values[..], &self.values2[..], &self.values3[..], &self.values4[..]]
            .into_iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty())
            .collect()
    }

    /// 系列显示名：`legend_names`（`names` / `bar-names`）优先，其次 `series-name*`，
    /// 都缺省时回退「系列N」。N 按**原始槽位**取（与配色同口径）。
    fn series_label(&self, i: usize) -> String {
        if let Some(n) = self.legend_names.get(i).filter(|s| !s.is_empty()) {
            return n.clone();
        }
        let named: [Option<&String>; 4] = [
            self.series_name.as_ref(),
            self.series_name2.as_ref(),
            self.series_name3.as_ref(),
            None,
        ];
        if let Some(Some(n)) = named.get(i) {
            return n.to_string();
        }
        format!("系列{}", i + 1)
    }

    /// 叠加折线的有效颜色：`line-color` > 橙 #E6A23C（与多组柱的系列色区分开）。
    fn line_stroke_color(&self) -> Color {
        self.line_color.unwrap_or(Color::rgb(230, 162, 60))
    }

    /// 叠加折线的有效名称：`line-name` > 「折线」。
    fn line_stroke_name(&self) -> String {
        self.line_name.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "折线".to_string())
    }

    /// 量级取整的轴上限（`⌈max/10^⌊lg max⌋⌉ · 10^⌊lg max⌋`，如 980 → 1000、1200 → 2000）。
    ///
    /// 这是「多组柱」「堆叠柱」「横向条形」三种图沿用业务自绘控件时的口径：它们的刻度是
    /// **整量级**（原型按 0-1000、每 200 一格），与 [nice_axis_max] 的 5 段 step 规整不同。
    /// `max-value` 显式覆盖优先；无数据时回退 100（与业务自绘控件一致）。
    fn magnitude_axis_max(&self, values: impl Iterator<Item = f32>) -> f32 {
        if let Some(m) = self.max_value
            && m > 0.0 {
                return m;
            }
        let max = values.fold(0.0f32, f32::max);
        if max <= 0.0 {
            return 100.0;
        }
        let mag = 10f32.powf(max.log10().floor());
        (max / mag).ceil() * mag
    }

    /// 按可用宽度截断文本，超长以「…」结尾（横向条形图的类目列宽固定，装不下就得截）。
    fn fit_text(render: &mut dyn Render, text: &str, size: f32, max_w: f32) -> String {
        if render.get_text_width(text, size) <= max_w {
            return text.to_string();
        }
        let mut chars: Vec<char> = text.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let s = format!("{}…", chars.iter().collect::<String>());
            if render.get_text_width(&s, size) <= max_w {
                return s;
            }
        }
        "…".to_string()
    }
}

/// 将原始最大值规整到 1/2/5×10^n 刻度（保证刻度标签为整数或一位小数）
fn nice_number(x: f32) -> f32 {
    if x <= 0.0 {
        return 1.0;
    }
    let exp = x.log10().floor();
    let base = 10f32.powf(exp);
    let f = x / base;
    let nf = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nf * base
}

/// 数值轴上限规整：以约 5 段为目标选 step（step 取 1/2/5×10^n）后向上取整到 step 的倍数。
///
/// 与 [nice_number] 区别：后者将「数据最大值」直接拉到 1/2/5×10^n（将 6552 → 10000 上半图
/// 大片空白）；本函数仅约束「刻度间隔」而不强制上限为 nice 数、实际上限 = `⌈raw/step⌉·step`
///（将 6552 → 7000、将 140 → 140、将 83 → 100、将 37 → 40），既保证标签为整又贴顶不留白。
fn nice_axis_max(raw: f32) -> f32 {
    if raw <= 0.0 {
        return 1.0;
    }
    let target_ticks = 5.0f32;
    let step_raw = raw / target_ticks;
    let exp = step_raw.log10().floor();
    let base = 10f32.powf(exp);
    let f = step_raw / base;
    let nf = if f < 1.5 {
        1.0
    } else if f < 3.0 {
        2.0
    } else if f < 7.0 {
        5.0
    } else {
        10.0
    };
    let step = nf * base;
    (raw / step).ceil() * step
}

/// 数值标签格式化：整数值不带小数点。
///
/// 近整数（误差 < 0.05）也按整数印：刻度值是 `axis_max * i / div` 的浮点乘除结果，
/// `140 × 3` 在 f32 里会得到 419.99997，直接判 `fract() == 0` 会印成「420.0」，
/// 与同一列的「140 / 280」打架。
fn fmt_num(v: f32) -> String {
    let rounded = v.round();
    if (v - rounded).abs() < 0.05 {
        format!("{}", rounded as i64)
    } else {
        format!("{:.1}", v)
    }
}

// ================= 基础绘制助手 =================

/// 填充矩形
fn fill_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
}

/// 描边线段
fn stroke_line(render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
    let line = Line {
        p1: Point::new(x1 as i32, y1 as i32),
        p2: Point::new(x2 as i32, y2 as i32),
        width,
        color,
    };
    let attr = DrawAttr::new()
        .stroke_attr(StrokeAttr::new().line_width(width.max(1.0) as u32).color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Line(ShapeAttr(line, attr)));
}

/// 填充圆
fn fill_circle(render: &mut dyn Render, cx: f32, cy: f32, r: f32, color: Color) {
    let circle = Circle::new(cx, cy, r);
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Circle(ShapeAttr(circle, attr)));
}

/// 填充多边形
fn fill_polygon(render: &mut dyn Render, pts: &[Point], color: Color) {
    let polygon = Polygon { points: pts.to_vec(), even_odd: false };
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Polygon(ShapeAttr(polygon, attr)));
}

/// 绘制文本（x, y 为左上角）
fn draw_text(render: &mut dyn Render, x: f32, y: f32, text: String, size: f32, color: Color) {
    let shape = Text::new(x as i32, y as i32, text).with_font(Font::new("Microsoft YaHei".to_string(), size));
    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Text(ShapeAttr(shape, attr)));
}

/// 水平居中绘制文本（cx 为中心 x）
fn draw_text_center(render: &mut dyn Render, cx: f32, y: f32, text: String, size: f32, color: Color) {
    let tw = render.get_text_width(&text, size);
    draw_text(render, cx - tw / 2.0, y, text, size, color);
}

/// 折线公共绘制：连线 + 圆点标记（坐标已换算为屏幕位置）
fn draw_polyline(render: &mut dyn Render, xs: &[f32], ys: &[f32], color: Color) {
    for i in 0..ys.len().saturating_sub(1) {
        stroke_line(render, xs[i], ys[i], xs[i + 1], ys[i + 1], color, 2.0);
    }
    for (cx, cy) in xs.iter().zip(ys.iter()) {
        fill_circle(render, *cx, *cy, 3.5, color);
    }
}

/// 右对齐绘制文本（rx 为右边界 x）
fn draw_text_right(render: &mut dyn Render, rx: f32, y: f32, text: String, size: f32, color: Color) {
    let tw = render.get_text_width(&text, size);
    draw_text(render, rx - tw, y, text, size, color);
}

// ================= 直角坐标系公共绘制 =================

/// 绘图区几何（除去内边距后的坐标框）
struct PlotArea {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl PlotArea {
    fn w(&self) -> f32 {
        (self.right - self.left).max(1.0)
    }
    fn h(&self) -> f32 {
        (self.bottom - self.top).max(1.0)
    }
}

const AXIS_COLOR: Color = Color { red: 192, green: 196, blue: 204, alpha: 255 };
const GRID_COLOR: Color = Color { red: 228, green: 231, blue: 237, alpha: 255 };
const LABEL_COLOR: Color = Color { red: 96, green: 98, blue: 102, alpha: 255 };
const TITLE_COLOR: Color = Color { red: 48, green: 49, blue: 51, alpha: 255 };
/// 标记内侧数值文本色（白色，与系列填充色形成对比）
const INSIDE_VALUE_COLOR: Color = Color { red: 255, green: 255, blue: 255, alpha: 255 };

/// 绘制标题（顶部居中）
fn draw_title(render: &mut dyn Render, x: f32, y: f32, w: f32, title: &str) {
    draw_text_center(render, x + w / 2.0, y + 8.0, title.to_string(), 15.0, TITLE_COLOR);
}

/// 绘制数值轴（水平网格线 + 左侧刻度标签），返回绘图区
fn draw_cartesian(render: &mut dyn Render, plot: &PlotArea, axis_max: f32) {
    let ticks = 4u32;
    for i in 0..=ticks {
        let t = i as f32 / ticks as f32;
        let gy = plot.bottom - plot.h() * t;
        let gv = axis_max * t;
        if i > 0 {
            stroke_line(render, plot.left, gy, plot.right, gy, GRID_COLOR, 1.0);
        }
        draw_text_right(render, plot.left - 6.0, gy - 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
    }
    // Y 轴与 X 轴基线
    stroke_line(render, plot.left, plot.top, plot.left, plot.bottom, AXIS_COLOR, 1.0);
    stroke_line(render, plot.left, plot.bottom, plot.right, plot.bottom, AXIS_COLOR, 1.0);
}

/// 绘制类目轴标签（横排于基线下方；类目过密时抽稀）
fn draw_category_labels(render: &mut dyn Render, plot: &PlotArea, categories: &[String], centers: &[f32]) {
    if categories.is_empty() || centers.is_empty() {
        return;
    }
    let max_labels = (plot.w() / 52.0).floor().max(1.0) as usize;
    let step = (categories.len() as f32 / max_labels as f32).ceil().max(1.0) as usize;
    for (i, c) in centers.iter().enumerate() {
        if i % step != 0 {
            continue;
        }
        if let Some(label) = categories.get(i) {
            draw_text_center(render, *c, plot.bottom + 6.0, label.clone(), 10.0, LABEL_COLOR);
        }
    }
}

/// 类目轴第 i 项的槽位中心（n 等分绘图区）
fn slot_center(plot: &PlotArea, i: usize, n: usize) -> f32 {
    let slot = plot.w() / n as f32;
    plot.left + slot * (i as f32 + 0.5)
}

// ================= Chart 渲染主入口 =================

impl Chart {
    pub fn render(&self, render: &mut dyn Render) {
        if self.width < 20.0 || self.height < 20.0 {
            return;
        }
        // 背景填充整个区域（清除增量渲染残影）
        fill_rect(render, self.x, self.y, self.width, self.height, self.background_color);

        if let Some(title) = &self.title {
            draw_title(render, self.x, self.y, self.width, title);
        }

        match self.chart_type {
            ChartType::Bar => self.render_bar(render, false),
            ChartType::HBar => self.render_hbar(render),
            ChartType::Line => self.render_line(render),
            ChartType::Radar => self.render_radar(render),
            ChartType::Pie => self.render_pie(render),
            ChartType::Scatter => self.render_scatter(render),
            ChartType::BarLine => self.render_bar(render, true),
            ChartType::Area => self.render_area(render),
            ChartType::Donut => self.render_donut(render),
            ChartType::Gauge => self.render_gauge(render),
            ChartType::StackedBar => self.render_stacked_bar(render),
            ChartType::Rose => self.render_rose(render),
            ChartType::Funnel => self.render_funnel(render),
            ChartType::Heatmap => self.render_heatmap(render),
            ChartType::Waterfall => self.render_waterfall(render),
            ChartType::Bubble => self.render_bubble(render),
            ChartType::Kline => self.render_kline(render),
            ChartType::StackedArea => self.render_stacked_area(render),
            ChartType::PercentBar => self.render_percent_bar(render),
        }
    }

    /// 绘图区（有标题时上边距加大）
    fn plot_area(&self, pad_left: f32, pad_bottom: f32) -> PlotArea {
        let top_pad = if self.title.is_some() { 34.0 } else { 14.0 };
        PlotArea {
            left: self.x + pad_left,
            top: self.y + top_pad,
            right: self.x + self.width - 16.0,
            bottom: self.y + self.height - pad_bottom,
        }
    }

    /// 柱状图数值标签：Outside 画在柱顶上方，Inside 画在柱体内部顶端（白字），
    /// 柱高不足以容纳文本时自动退化为外侧，避免数值被裁切。
    fn draw_bar_value(&self, render: &mut dyn Render, cx: f32, bar_top: f32, bar_h: f32, text: String) {
        match self.value_position {
            ValuePosition::Inside if bar_h >= 18.0 => {
                draw_text_center(render, cx, bar_top + 4.0, text, 10.0, INSIDE_VALUE_COLOR);
            }
            _ => {
                draw_text_center(render, cx, bar_top - 14.0, text, 10.0, LABEL_COLOR);
            }
        }
    }

    /// 条形图数值标签：Outside 画在条右端外侧，Inside 画在条内部右端（白字），
    /// 条长不足以容纳文本时自动退化为外侧。
    fn draw_hbar_value(&self, render: &mut dyn Render, bar_left: f32, cy: f32, bar_w: f32, text: String) {
        let tw = render.get_text_width(&text, 10.0);
        match self.value_position {
            ValuePosition::Inside if bar_w >= tw + 10.0 => {
                draw_text(render, bar_left + bar_w - tw - 5.0, cy - 7.0, text, 10.0, INSIDE_VALUE_COLOR);
            }
            _ => {
                draw_text(render, bar_left + bar_w + 5.0, cy - 7.0, text, 10.0, LABEL_COLOR);
            }
        }
    }

    /// 柱状图 / 柱线叠加图（overlay=true 时叠加折线）
    ///
    /// 两种形态：
    /// - **多组柱 + 折线**（声明了 `line-values`）：`values`..`values4` 当柱系列、`line-values` 当折线，
    ///   左右双刻度 + 5 段网格 + 底部居中图例，见 [`render_bar_line_multi`](Self::render_bar_line_multi)；
    /// - **旧形态**（未声明 `line-values`）：`values` 一柱 + `values2` 一线，右上角图例，行为不变。
    fn render_bar(&self, render: &mut dyn Render, overlay: bool) {
        if overlay && !self.line_values.is_empty() {
            return self.render_bar_line_multi(render);
        }
        let plot = self.plot_area(48.0, 26.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        // 叠加图的数值轴需覆盖两组数据
        let mut series = self.values.clone();
        if overlay {
            series.extend(self.values2.iter().cloned());
        }
        let axis_max = self.axis_max(&series);
        draw_cartesian(render, &plot, axis_max);

        // 柱体
        let slot = plot.w() / n as f32;
        let bw = if overlay { slot * 0.45 } else { slot * 0.6 }.min(64.0);
        let centers: Vec<f32> = (0..n).map(|i| slot_center(&plot, i, n)).collect();
        for (i, v) in self.values.iter().enumerate() {
            let color = self.palette(i);
            let bh = (v.max(0.0) / axis_max * plot.h()).min(plot.h());
            let bx = centers[i] - bw / 2.0;
            fill_rect(render, bx, plot.bottom - bh, bw, bh, color);
            if self.show_value {
                self.draw_bar_value(render, centers[i], plot.bottom - bh, bh, fmt_num(*v));
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);

        // 叠加折线（values2，与柱中心对齐，共用同一数值轴）
        if overlay && !self.values2.is_empty() {
            let ys: Vec<f32> = self.values2.iter()
                .map(|v| plot.bottom - v.max(0.0) / axis_max * plot.h())
                .collect();
            draw_polyline(render, &centers, &ys, self.palette(1));
            self.draw_legend(render, plot.right);
        }
    }

    /// 多组柱 + 叠加折线（`line-values` 声明后启用）。
    ///
    /// 柱系列取 `values`..`values4`（`b1`..`b4` / `s1`..`s4` 别名），折线取 `line-values`；
    /// 全部共用同一数值轴，柱内按系列分组、折线点落在类目槽心。图例在**底部居中**
    /// （柱=色块、折线=线段+圆点），左右两侧都标刻度——这些内边距（52/52/18/56）与字号
    /// 是从实际业务页面（统计分析的诊断时效图）里定下来的，回迁只为去掉业务侧自绘。
    fn render_bar_line_multi(&self, render: &mut dyn Render) {
        let bars = self.bar_series();
        let bar_len = bars.iter().map(|(_, v)| v.len()).max().unwrap_or(0);
        let n = self.categories.len().max(bar_len).max(self.line_values.len());
        if n == 0 {
            return;
        }
        let left = self.x + 52.0;
        let right = (self.x + self.width - 52.0).max(left + 1.0);
        let top = self.y + 18.0;
        let bottom = (self.y + self.height - 56.0).max(top + 1.0);
        let plot = PlotArea { left, top, right, bottom };
        let plot_w = plot.w();
        let plot_h = plot.h();
        let axis_max = self
            .magnitude_axis_max(
                bars.iter()
                    .flat_map(|(_, v)| v.iter().cloned())
                    .chain(self.line_values.iter().cloned()),
            )
            .max(1.0);
        let y_of = |v: f32| bottom - (v.max(0.0) / axis_max).min(1.0) * plot_h;

        // 网格线 + 左右两侧刻度（柱与折线共用同一数值轴，两侧标便于读数）
        let div = 5usize;
        for i in 0..=div {
            let t = i as f32 / div as f32;
            let gy = bottom - plot_h * t;
            let gv = axis_max * t;
            if i > 0 {
                stroke_line(render, left, gy, right, gy, GRID_COLOR, 1.0);
            }
            draw_text_right(render, left - 6.0, gy - 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
            draw_text(render, right + 6.0, gy - 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
        }
        stroke_line(render, left, top, left, bottom, AXIS_COLOR, 1.0);
        stroke_line(render, right, top, right, bottom, AXIS_COLOR, 1.0);
        stroke_line(render, left, bottom, right, bottom, AXIS_COLOR, 1.0);

        // 类目槽心
        let slot_w = plot_w / n as f32;
        let centers: Vec<f32> = (0..n).map(|i| left + slot_w * (i as f32 + 0.5)).collect();

        // 分组柱
        let nb = bars.len().max(1) as f32;
        let group_w = slot_w * 0.62;
        let bw = group_w / nb;
        for (ci, &cx) in centers.iter().enumerate() {
            let gx0 = cx - group_w / 2.0;
            for (gpos, (si, bvals)) in bars.iter().enumerate() {
                let v = bvals.get(ci).copied().unwrap_or(0.0);
                let bx = gx0 + gpos as f32 * bw;
                let by = y_of(v);
                fill_rect(render, bx, by, (bw - 1.0).max(1.0), bottom - by, self.palette(*si));
                if self.show_value {
                    draw_text_center(
                        render,
                        bx + (bw - 1.0) / 2.0,
                        by - 12.0,
                        fmt_num(v),
                        8.5,
                        self.palette(*si),
                    );
                }
            }
        }

        // 叠加折线
        let line_color = self.line_stroke_color();
        let ys: Vec<f32> = self.line_values.iter().map(|&v| y_of(v)).collect();
        if !ys.is_empty() {
            draw_polyline(render, &centers[..ys.len()], &ys, line_color);
            if self.show_value {
                for (i, &v) in self.line_values.iter().enumerate() {
                    if let (Some(&cx), Some(&cy)) = (centers.get(i), ys.get(i)) {
                        draw_text_center(render, cx, cy - 15.0, fmt_num(v), 9.0, line_color);
                    }
                }
            }
        }

        draw_category_labels(render, &plot, &self.categories, &centers);
        self.draw_bottom_legend(render, true);
    }

    /// 底部居中图例：柱系列为色块、末项折线（`with_line`）为线段 + 实心圆点。
    ///
    /// 只在多组柱 / 堆叠柱这两条「刻度与图例都在图内」的形态里用；其余图类仍是右上角图例。
    fn draw_bottom_legend(&self, render: &mut dyn Render, with_line: bool) {
        let mut items: Vec<(String, Color, bool)> = Vec::new();
        for (i, _) in self.bar_series() {
            items.push((self.series_label(i), self.palette(i), false));
        }
        if with_line && !self.line_values.is_empty() {
            items.push((self.line_stroke_name(), self.line_stroke_color(), true));
        }
        if items.is_empty() {
            return;
        }
        let ly = self.y + self.height - 22.0;
        let gap = 16.0f32;
        let mark_w = 24.0f32;
        let widths: Vec<f32> = items
            .iter()
            .map(|(nm, _, _)| mark_w + render.get_text_width(nm, 11.0) + gap)
            .collect();
        let total: f32 = widths.iter().sum();
        let mut lx = self.x + (self.width - total) / 2.0;
        for (k, (nm, color, is_line)) in items.iter().enumerate() {
            if *is_line {
                stroke_line(render, lx, ly + 5.0, lx + mark_w - 10.0, ly + 5.0, *color, 2.0);
                fill_circle(render, lx + (mark_w - 10.0) / 2.0, ly + 5.0, 3.0, *color);
            } else {
                fill_rect(render, lx, ly, 12.0, 10.0, *color);
            }
            draw_text(render, lx + mark_w, ly - 2.0, nm.clone(), 11.0, LABEL_COLOR);
            lx += widths[k];
        }
    }

    /// 条形统计图（水平）
    ///
    /// 声明 `label-width` 时进入「列宽可配」模式（长类目右对齐 + 超宽省略 + 底部单系列图例），
    /// 见 [`render_hbar_label_width`](Self::render_hbar_label_width)；未声明时保持旧的固定 64px 口径。
    fn render_hbar(&self, render: &mut dyn Render) {
        if self.label_width > 0.0 {
            return self.render_hbar_label_width(render);
        }
        let plot = self.plot_area(64.0, 14.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        let axis_max = self.axis_max(&self.values);
        let ticks = 4u32;
        for i in 1..=ticks {
            let t = i as f32 / ticks as f32;
            let gx = plot.left + plot.w() * t;
            stroke_line(render, gx, plot.top, gx, plot.bottom, GRID_COLOR, 1.0);
            draw_text_center(render, gx, plot.bottom + 4.0, fmt_num(axis_max * t), 10.0, LABEL_COLOR);
        }
        stroke_line(render, plot.left, plot.top, plot.left, plot.bottom, AXIS_COLOR, 1.0);
        stroke_line(render, plot.left, plot.bottom, plot.right, plot.bottom, AXIS_COLOR, 1.0);

        let slot = plot.h() / n as f32;
        let bh = (slot * 0.55).min(36.0);
        for (i, v) in self.values.iter().enumerate() {
            let color = self.palette(i);
            let cy = plot.top + slot * (i as f32 + 0.5);
            let bw = (v.max(0.0) / axis_max * plot.w()).min(plot.w());
            fill_rect(render, plot.left, cy - bh / 2.0, bw, bh, color);
            if let Some(label) = self.categories.get(i) {
                draw_text_right(render, plot.left - 6.0, cy - 7.0, label.clone(), 10.0, LABEL_COLOR);
            }
            if self.show_value {
                self.draw_hbar_value(render, plot.left, cy, bw, fmt_num(*v));
            }
        }
    }

    /// 列宽可配的横向条形图（`label-width` 声明后启用）。
    ///
    /// 与旧形态的差别：左侧类目列宽由 `label-width` 决定（旧口径固定 64px，长类目直接画出控件外）、
    /// 类目右对齐并在超宽时省略号截断、刻度固定 5 段且标签居中、支持底部单系列图例
    /// （图例名取 `names` 首项）。数值轴按 **5 的整数倍** 向上取整（0..25 每 5 一格），
    /// 与业务原型的刻度一致；`max-value` 显式给定时以它为准。
    fn render_hbar_label_width(&self, render: &mut dyn Render) {
        let n = self.values.len().max(self.categories.len());
        if n == 0 {
            return;
        }
        let lw = self.label_width.max(40.0);
        let left = self.x + lw + 12.0;
        let right = (self.x + self.width - 46.0).max(left + 1.0);
        let top = self.y + 16.0;
        let bottom = (self.y + self.height - 34.0).max(top + 1.0);
        let plot_w = (right - left).max(1.0);
        let plot_h = (bottom - top).max(1.0);
        let axis_max = match self.max_value {
            Some(m) if m > 0.0 => m,
            _ => {
                let max = self.values.iter().cloned().fold(0.0f32, f32::max);
                (((max / 5.0).ceil() * 5.0).max(5.0)).max(1.0)
            }
        };

        // 竖向网格 + 底部数值刻度
        let div = 5usize;
        for i in 0..=div {
            let t = i as f32 / div as f32;
            let gx = left + plot_w * t;
            let gv = axis_max * t;
            if i > 0 {
                stroke_line(render, gx, top, gx, bottom, GRID_COLOR, 1.0);
            }
            draw_text_center(render, gx, bottom + 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
        }
        stroke_line(render, left, top, left, bottom, AXIS_COLOR, 1.0);
        stroke_line(render, left, bottom, right, bottom, AXIS_COLOR, 1.0);

        let slot = plot_h / n as f32;
        let bh = (slot * 0.55).min(22.0);
        let color = self.palette(0);
        for i in 0..n {
            let v = self.values.get(i).copied().unwrap_or(0.0).max(0.0);
            let cy = top + slot * (i as f32 + 0.5);
            let bw = (v / axis_max * plot_w).min(plot_w);
            fill_rect(render, left, cy - bh / 2.0, bw, bh, color);
            if let Some(cat) = self.categories.get(i) {
                let label = Self::fit_text(render, cat, 11.0, lw - 4.0);
                draw_text_right(render, left - 8.0, cy - 7.0, label, 11.0, LABEL_COLOR);
            }
            if self.show_value {
                draw_text(render, left + bw + 6.0, cy - 7.0, fmt_num(v), 10.0, LABEL_COLOR);
            }
        }

        // 底部左侧图例：色块 + 名称（取 names 首项；空则只画条）
        if let Some(nm) = self.legend_names.first().or(self.series_name.as_ref()) {
            let ly = self.y + self.height - 20.0;
            fill_rect(render, self.x + 6.0, ly, 12.0, 10.0, color);
            draw_text(render, self.x + 22.0, ly - 2.0, nm.clone(), 11.0, LABEL_COLOR);
        }
    }

    /// 折线统计图（支持 N 系列叠加：values / values2 / values3 非空项依次取调色板颜色）
    ///
    /// 多系列共享同一类目轴与数值轴：x 位置按「非空系列中最长长度 n」均分，系列长度不足
    /// 时末尾直接短截（常见场景为 3 系列与 categories 同长）。数值轴上限 = 三系列合并最大值，
    /// 经 [nice_axis_max] 约 5 段 step 规整（避免 6552 拉到 10000）。图例仅在≥ 2 个非空
    /// 系列 或 单系列带 series-name 时输出（与历史行为一致）。
    fn render_line(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        let series_refs = self.line_series();
        if series_refs.is_empty() {
            return;
        }
        let n = series_refs.iter().map(|s| s.len()).max().unwrap_or(0);
        if n == 0 {
            return;
        }
        // 合并三系列作为数值轴上限参系，避免单系列归一时另一系列贴顶超出
        let merged: Vec<f32> = series_refs.iter().flat_map(|s| s.iter().cloned()).collect();
        let axis_max = self.axis_max(&merged);
        draw_cartesian(render, &plot, axis_max);

        // x 中心：长度 n 均匀铺满 plot 内宽度（单点居中）
        let centers: Vec<f32> = if n == 1 {
            vec![plot.left + plot.w() / 2.0]
        } else {
            (0..n).map(|i| plot.left + plot.w() * i as f32 / (n as f32 - 1.0)).collect()
        };

        // 逐系列绘制：同一坐标下 palette(i) 配色 + 可选数值标签
        for (si, sref) in series_refs.iter().enumerate() {
            let color = self.palette(si);
            let ys: Vec<f32> = sref.iter()
                .map(|v| plot.bottom - v.max(0.0) / axis_max * plot.h())
                .collect();
            let xs = &centers[..ys.len().min(centers.len())];
            draw_polyline(render, xs, &ys, color);
            if self.show_value {
                for (i, v) in sref.iter().enumerate() {
                    if i < centers.len() && i < ys.len() {
                        draw_text_center(render, centers[i], ys[i] - 16.0, fmt_num(*v), 10.0, LABEL_COLOR);
                    }
                }
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);

        // 图例：多于 1 个系列时自动开启；单系列仅在用户声明 series-name 时才开（避免无意义图例）
        let multi = series_refs.len() > 1;
        let named = self.series_name.is_some() || self.series_name2.is_some() || self.series_name3.is_some();
        if multi || named {
            self.draw_legend(render, plot.right);
        }
    }

    /// 雷达图
    fn render_radar(&self, render: &mut dyn Render) {
        let n = self.values.len().max(self.categories.len());
        if n < 3 {
            return;
        }
        let top_pad = if self.title.is_some() { 40.0 } else { 18.0 };
        let cx = self.x + self.width / 2.0;
        let cy = self.y + top_pad + (self.height - top_pad - 14.0) / 2.0;
        let radius = ((self.width - 110.0) / 2.0).min((self.height - top_pad - 34.0) / 2.0).max(10.0);
        let axis_max = self.axis_max(&self.values);

        let vertex = |i: usize, r: f32| -> Point {
            // 顶点从正上方起逆时针均分；y = cy - r·sin 与 Sector 角度约定一致
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * 2.0 * std::f32::consts::PI / n as f32;
            Point::new((cx + r * a.cos()) as i32, (cy - r * a.sin()) as i32)
        };

        // 同心网格（4 级环，描边用线段拼接）
        for lv in 1..=4u32 {
            let r = radius * lv as f32 / 4.0;
            let pts: Vec<Point> = (0..n).map(|i| vertex(i, r)).collect();
            for i in 0..n {
                let p1 = &pts[i];
                let p2 = &pts[(i + 1) % n];
                stroke_line(render, p1.x as f32, p1.y as f32, p2.x as f32, p2.y as f32, GRID_COLOR, 1.0);
            }
        }
        // 放射轴线
        for i in 0..n {
            let p = vertex(i, radius);
            stroke_line(render, cx, cy, p.x as f32, p.y as f32, AXIS_COLOR, 1.0);
        }

        // 数据多边形（半透明填充 + 描边 + 顶点标记）
        let color = self.palette(0);
        let data_pts: Vec<Point> = self.values.iter().enumerate()
            .map(|(i, v)| vertex(i, v.max(0.0) / axis_max * radius))
            .collect();
        fill_polygon(render, &data_pts, Self::alpha(color, 70));
        for i in 0..data_pts.len() {
            let p1 = &data_pts[i];
            let p2 = &data_pts[(i + 1) % data_pts.len()];
            stroke_line(render, p1.x as f32, p1.y as f32, p2.x as f32, p2.y as f32, color, 2.0);
            fill_circle(render, p1.x as f32, p1.y as f32, 3.0, color);
        }
        // 数值标签：各数据顶点上方
        if self.show_value {
            for (i, v) in self.values.iter().enumerate().take(n) {
                let p = vertex(i, v.max(0.0) / axis_max * radius);
                draw_text_center(render, p.x as f32, p.y as f32 - 14.0, fmt_num(*v), 10.0, LABEL_COLOR);
            }
        }

        // 轴端类目标签（按方位调整对齐方式）
        for i in 0..self.categories.len().min(n) {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * 2.0 * std::f32::consts::PI / n as f32;
            let lx = cx + (radius + 10.0) * a.cos();
            let ly = cy - (radius + 10.0) * a.sin() - 6.0;
            let label = self.categories[i].clone();
            let cos = a.cos();
            if cos > 0.3 {
                draw_text(render, lx, ly, label, 11.0, LABEL_COLOR);
            } else if cos < -0.3 {
                draw_text_right(render, lx, ly, label, 11.0, LABEL_COLOR);
            } else {
                draw_text_center(render, lx, ly, label, 11.0, LABEL_COLOR);
            }
        }
    }

    /// 饼图（Sector 角度约定：x=cx+r·cos(a)，y=cy-r·sin(a)，逆时针）
    fn render_pie(&self, render: &mut dyn Render) {
        let n = self.values.len();
        let total: f32 = self.values.iter().map(|v| v.max(0.0)).sum();
        if n == 0 || total <= 0.0 {
            return;
        }
        let top_pad = if self.title.is_some() { 38.0 } else { 16.0 };
        let legend_w = 150.0f32.min(self.width * 0.4);
        let pie_w = self.width - legend_w - 16.0;
        let cx = self.x + pie_w / 2.0 + 8.0;
        let cy = self.y + top_pad + (self.height - top_pad - 14.0) / 2.0;
        let radius = (pie_w / 2.0 - 12.0).min((self.height - top_pad - 14.0) / 2.0 - 6.0).max(10.0);

        let mut angle = std::f32::consts::FRAC_PI_2; // 从正上方开始
        let lx = self.x + pie_w + 16.0;
        let mut ly = self.y + top_pad + 4.0;
        for (i, v) in self.values.iter().enumerate() {
            let frac = v.max(0.0) / total;
            if frac > 0.0 {
                let start = angle;
                let end = angle + frac * 2.0 * std::f32::consts::PI;
                let sector = Sector::new(
                    Point::new(cx as i32, cy as i32),
                    radius as i32,
                    start,
                    end,
                );
                let color = self.palette(i);
                let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Sector(ShapeAttr(sector, attr)));

                // 数值：沿扇区中线方向绘制（Inside 画在扇面内部白字，Outside 画在弧缘外）
                if self.show_value {
                    let mid = (start + end) / 2.0;
                    match self.value_position {
                        ValuePosition::Inside => {
                            let lr = radius * 0.62;
                            let vx = cx + lr * mid.cos();
                            let vy = cy - lr * mid.sin() - 6.0;
                            draw_text_center(render, vx, vy, fmt_num(*v), 11.0, INSIDE_VALUE_COLOR);
                        }
                        ValuePosition::Outside => {
                            let lr = radius + 14.0;
                            let vx = cx + lr * mid.cos();
                            let vy = cy - lr * mid.sin() - 6.0;
                            draw_text_center(render, vx, vy, fmt_num(*v), 10.0, LABEL_COLOR);
                        }
                    }
                }

                // 图例：色块 + 类目名(百分比)
                fill_rect(render, lx, ly, 10.0, 10.0, color);
                let label = self.categories.get(i).cloned().unwrap_or_else(|| fmt_num(*v));
                let text = format!("{} {:.1}%", label, frac * 100.0);
                draw_text(render, lx + 16.0, ly - 2.0, text, 11.0, LABEL_COLOR);
                ly += 22.0;
            }
            angle += frac * 2.0 * std::f32::consts::PI;
        }
    }

    /// 散点图
    fn render_scatter(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        // 数据点：points 优先；为空时退化为 (序号+1, values)
        let data: Vec<(f32, f32)> = if !self.points.is_empty() {
            self.points.clone()
        } else {
            self.values.iter().enumerate().map(|(i, v)| ((i + 1) as f32, *v)).collect()
        };
        if data.is_empty() {
            return;
        }
        let x_raw = data.iter().map(|p| p.0).fold(f32::MIN, f32::max);
        let y_raw = data.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        let x_max = self.max_value.filter(|_| self.points.is_empty()).map(nice_number).unwrap_or_else(|| nice_number(x_raw));
        let y_max = nice_number(y_raw);
        draw_cartesian(render, &plot, y_max);
        // X 轴刻度
        for i in 1..=4u32 {
            let gx = plot.left + plot.w() * i as f32 / 4.0;
            draw_text_center(render, gx, plot.bottom + 6.0, fmt_num(x_max * i as f32 / 4.0), 10.0, LABEL_COLOR);
        }

        let color = self.palette(0);
        for (px, py) in &data {
            let sx = plot.left + (px.max(0.0) / x_max).min(1.0) * plot.w();
            let sy = plot.bottom - (py.max(0.0) / y_max).min(1.0) * plot.h();
            fill_circle(render, sx, sy, 4.0, Self::alpha(color, 200));
            if self.show_value {
                draw_text_center(render, sx, sy - 14.0, fmt_num(*py), 9.0, LABEL_COLOR);
            }
        }
        if self.series_name.is_some() {
            self.draw_legend(render, plot.right);
        }
    }

    /// 顶部右对齐图例（柱线叠加 / 带系列名的散点 / 多系列折线）
    fn draw_legend(&self, render: &mut dyn Render, right: f32) {
        // (颜色, 文本, 是否折线样式标记)
        let items: Vec<(Color, String, bool)> = match self.chart_type {
            ChartType::BarLine => vec![
                (self.palette(0), self.series_name.clone().unwrap_or_else(|| "柱状".to_string()), false),
                (self.palette(1), self.series_name2.clone().unwrap_or_else(|| "折线".to_string()), true),
            ],
            // 折线图多系列：非空 values/values2/values3 逐项入图例，命名取 `line_series_names`；
            // 标记样式统一为 `true`（线段 + 中点小圆），与图例内内定义一致。
            ChartType::Line => {
                let names = self.line_series_names();
                self.line_series().iter().enumerate()
                    .map(|(i, _)| (self.palette(i), names.get(i).cloned().unwrap_or_default(), true))
                    .collect()
            }
            ChartType::Scatter | ChartType::Bubble => self.series_name.clone()
                .map(|n| vec![(self.palette(0), n, false)])
                .unwrap_or_default(),
            ChartType::Area => self.series_name.clone()
                .map(|n| vec![(self.palette(0), n, true)])
                .unwrap_or_default(),
            _ => vec![],
        };
        let gap = 110.0f32;
        let ly = self.y + if self.title.is_some() { 10.0 } else { 6.0 };
        let mut lx = (right - gap * items.len() as f32).max(self.x + 8.0);
        for (color, text, is_line) in items {
            if text.is_empty() {
                lx += gap;
                continue;
            }
            if is_line {
                stroke_line(render, lx, ly + 5.0, lx + 14.0, ly + 5.0, color, 2.0);
                fill_circle(render, lx + 7.0, ly + 5.0, 2.5, color);
            } else {
                fill_rect(render, lx, ly, 10.0, 10.0, color);
            }
            draw_text(render, lx + 18.0, ly - 2.0, text, 11.0, LABEL_COLOR);
            lx += gap;
        }
    }

    // =================  新增图表类型 =================

    /// 面积图（折线 + 下方填充区域）
    fn render_area(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        let axis_max = self.axis_max(&self.values);
        draw_cartesian(render, &plot, axis_max);

        let centers: Vec<f32> = if n == 1 {
            vec![plot.left + plot.w() / 2.0]
        } else {
            (0..n).map(|i| plot.left + plot.w() * i as f32 / (n as f32 - 1.0)).collect()
        };
        let ys: Vec<f32> = self.values.iter()
            .map(|v| plot.bottom - v.max(0.0) / axis_max * plot.h())
            .collect();

        // 填充区域（折线下方到 X 轴基线）
        let color = self.palette(0);
        let fill_color = Self::alpha(color, 60);
        let mut poly_pts: Vec<Point> = Vec::with_capacity(n + 2);
        for (cx, cy) in centers.iter().zip(ys.iter()) {
            poly_pts.push(Point::new(*cx as i32, *cy as i32));
        }
        poly_pts.push(Point::new(*centers.last().unwrap() as i32, plot.bottom as i32));
        poly_pts.push(Point::new(*centers.first().unwrap() as i32, plot.bottom as i32));
        fill_polygon(render, &poly_pts, fill_color);

        // 折线 + 圆点标记
        draw_polyline(render, &centers, &ys, color);

        // 数值标签
        if self.show_value {
            for (i, v) in self.values.iter().enumerate() {
                draw_text_center(render, centers[i], ys[i] - 16.0, fmt_num(*v), 10.0, LABEL_COLOR);
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);
    }

    /// 环形图（中空饼图 + 中心文字）
    fn render_donut(&self, render: &mut dyn Render) {
        let n = self.values.len();
        let total: f32 = self.values.iter().map(|v| v.max(0.0)).sum();
        if n == 0 || total <= 0.0 {
            return;
        }
        let top_pad = if self.title.is_some() { 38.0 } else { 16.0 };
        let legend_w = 150.0f32.min(self.width * 0.4);
        let pie_w = self.width - legend_w - 16.0;
        let cx = self.x + pie_w / 2.0 + 8.0;
        let cy = self.y + top_pad + (self.height - top_pad - 14.0) / 2.0;
        let radius = (pie_w / 2.0 - 12.0).min((self.height - top_pad - 14.0) / 2.0 - 6.0).max(10.0);
        let inner_radius = radius * 0.55;

        let mut angle = std::f32::consts::FRAC_PI_2;
        let lx = self.x + pie_w + 16.0;
        let mut ly = self.y + top_pad + 4.0;
        for (i, v) in self.values.iter().enumerate() {
            let frac = v.max(0.0) / total;
            if frac > 0.0 {
                let start = angle;
                let end = angle + frac * 2.0 * std::f32::consts::PI;
                let sector = Sector::new(
                    Point::new(cx as i32, cy as i32),
                    radius as i32,
                    start,
                    end,
                );
                let color = self.palette(i);
                let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Sector(ShapeAttr(sector, attr)));

                // 图例
                fill_rect(render, lx, ly, 10.0, 10.0, color);
                let label = self.categories.get(i).cloned().unwrap_or_else(|| fmt_num(*v));
                let text = format!("{} {:.1}%", label, frac * 100.0);
                draw_text(render, lx + 16.0, ly - 2.0, text, 11.0, LABEL_COLOR);
                ly += 22.0;
            }
            angle += frac * 2.0 * std::f32::consts::PI;
        }

        // 中心白色圆（creating 空洞效果）
        let bg_circle = Circle::new(cx, cy, inner_radius);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.background_color)));
        render.draw_shape(Shape::Circle(ShapeAttr(bg_circle, bg_attr)));

        // 中心文字
        if let Some(ref ct) = self.center_text {
            draw_text_center(render, cx, cy - 8.0, ct.clone(), 16.0, TITLE_COLOR);
        } else {
            // 默认显示总数
            draw_text_center(render, cx, cy - 8.0, fmt_num(total), 16.0, TITLE_COLOR);
        }
    }

    /// 仪表盘（270° 弧形指示器）
    fn render_gauge(&self, render: &mut dyn Render) {
        let value = self.values.first().copied().unwrap_or(0.0);
        let range = (self.gauge_max - self.gauge_min).max(1.0);
        let ratio = ((value - self.gauge_min) / range).clamp(0.0, 1.0);

        let top_pad = if self.title.is_some() { 38.0 } else { 16.0 };
        let cx = self.x + self.width / 2.0;
        let cy = self.y + top_pad + (self.height - top_pad - 14.0) * 0.55;
        let radius = ((self.width - 40.0) / 2.0).min((self.height - top_pad - 30.0) * 0.7).max(20.0);

        // 仪表盘弧度：从 -π/4 (右下) 经 0(右) → π/2(顶) → π(左) → 5π/4 (左下) 共 270°
        let start_angle = -std::f32::consts::FRAC_PI_4; // 315°
        let sweep = 3.0 * std::f32::consts::FRAC_PI_2; // 270°
        let end_angle = start_angle + sweep;

        let arc_width = (radius * 0.18).clamp(6.0, 24.0);

        // 背景弧（灰色）
        let bg_arc = Arc {
            center: Point::new(cx as i32, cy as i32),
            radius: (radius - arc_width / 2.0) as u32,
            start_angle,
            end_angle,
        };
        let bg_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(arc_width as u32).color_style(ColorStyle::Color(GRID_COLOR)));
        render.draw_shape(Shape::Arc(ShapeAttr(bg_arc, bg_attr)));

        // 值弧（彩色）
        if ratio > 0.001 {
            let val_end = start_angle + ratio * sweep;
            let val_arc = Arc {
                center: Point::new(cx as i32, cy as i32),
                radius: (radius - arc_width / 2.0) as u32,
                start_angle,
                end_angle: val_end,
            };
            let color = self.palette(0);
            let val_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(arc_width as u32).color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Arc(ShapeAttr(val_arc, val_attr)));
        }

        // 中心文字
        let display_text = if let Some(ref ct) = self.center_text {
            ct.clone()
        } else {
            format!("{}%", (ratio * 100.0).round() as i32)
        };
        draw_text_center(render, cx, cy - 10.0, display_text, 22.0, TITLE_COLOR);

        // 范围标签（最小/最大）
        draw_text_center(render, cx - radius * 0.7, cy + radius * 0.55, fmt_num(self.gauge_min), 10.0, LABEL_COLOR);
        draw_text_center(render, cx + radius * 0.7, cy + radius * 0.55, fmt_num(self.gauge_max), 10.0, LABEL_COLOR);
    }

    /// 堆叠柱状图
    ///
    /// 两种形态：
    /// - **N 段 + 自定义图例**（声明了 `names` / `bar-names`，或用了 `s3`/`s4` 第三四段）：
    ///   每段柱内各自标数值、底部居中图例取自定义名，见 [`render_stacked_bar_multi`](Self::render_stacked_bar_multi)；
    /// - **旧形态**（`values` + `values2` 两段、无 `names`）：柱顶标总数 + 右上角双系列图例，行为不变。
    fn render_stacked_bar(&self, render: &mut dyn Render) {
        if !self.legend_names.is_empty() || !self.values3.is_empty() || !self.values4.is_empty() {
            return self.render_stacked_bar_multi(render);
        }
        let plot = self.plot_area(48.0, 26.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        // 堆叠后总数据 = values + values2
        let totals: Vec<f32> = (0..n).map(|i| {
            let a = self.values.get(i).copied().unwrap_or(0.0);
            let b = self.values2.get(i).copied().unwrap_or(0.0);
            a + b
        }).collect();
        let axis_max = self.axis_max(&totals);
        draw_cartesian(render, &plot, axis_max);

        let slot = plot.w() / n as f32;
        let bw = (slot * 0.6).min(64.0);
        let centers: Vec<f32> = (0..n).map(|i| slot_center(&plot, i, n)).collect();

        let color1 = self.palette(0);
        let color2 = self.second_color();

        for (i, &cx) in centers.iter().enumerate() {
            let bx = cx - bw / 2.0;
            let v1 = self.values.get(i).copied().unwrap_or(0.0).max(0.0);
            let v2 = self.values2.get(i).copied().unwrap_or(0.0).max(0.0);
            let h1 = v1 / axis_max * plot.h();
            let h2 = v2 / axis_max * plot.h();

            // 底部系列
            fill_rect(render, bx, plot.bottom - h1, bw, h1, color1);
            // 顶部系列（堆叠在其上）
            fill_rect(render, bx, plot.bottom - h1 - h2, bw, h2, color2);

            // 总数标签
            if self.show_value {
                let total = v1 + v2;
                draw_text_center(render, centers[i], plot.bottom - h1 - h2 - 14.0, fmt_num(total), 10.0, LABEL_COLOR);
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);

        // 图例（双系列方块图例，与堆叠面积/百分比堆叠柱共用）
        self.draw_two_series_legend(render, plot.right, "系列1", "系列2");
    }

    /// N 段堆叠柱（2~4 段，`names` / `bar-names` 给自定义图例名）。
    ///
    /// 与旧形态的差别正是业务侧当初要自绘的两个点：**每段柱内各自标数值**（白字，段高不足 16px
    /// 时不标，免得糊成一团），以及**图例名可配**（不再硬编码「系列1/系列2」）。柱高按各段
    /// 数值之和归一，故柱顶高度等于表上的总数。
    fn render_stacked_bar_multi(&self, render: &mut dyn Render) {
        let series: [&Vec<f32>; 4] = [&self.values, &self.values2, &self.values3, &self.values4];
        // 参与堆叠的段数：按最后一个非空槽位定（s4 空而 s3 有值 ⇒ 3 段）
        let count = series.iter().rposition(|s| !s.is_empty()).map(|i| i + 1).unwrap_or(0);
        if count == 0 {
            return;
        }
        let n = series[..count].iter().map(|s| s.len()).max().unwrap_or(0).max(self.categories.len());
        if n == 0 {
            return;
        }
        let left = self.x + 52.0;
        let right = (self.x + self.width - 14.0).max(left + 1.0);
        let top = self.y + 18.0;
        let bottom = (self.y + self.height - 52.0).max(top + 1.0);
        let plot = PlotArea { left, top, right, bottom };
        let plot_w = plot.w();
        let plot_h = plot.h();
        let axis_max = self
            .magnitude_axis_max(
                (0..n).map(|i| series[..count].iter().map(|s| s.get(i).copied().unwrap_or(0.0)).sum()),
            )
            .max(1.0);

        // 网格线 + 左侧刻度
        let div = 5usize;
        for i in 0..=div {
            let t = i as f32 / div as f32;
            let gy = bottom - plot_h * t;
            let gv = axis_max * t;
            if i > 0 {
                stroke_line(render, left, gy, right, gy, GRID_COLOR, 1.0);
            }
            draw_text_right(render, left - 6.0, gy - 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
        }
        stroke_line(render, left, top, left, bottom, AXIS_COLOR, 1.0);
        stroke_line(render, left, bottom, right, bottom, AXIS_COLOR, 1.0);

        let slot = plot_w / n as f32;
        let bw = (slot * 0.5).min(90.0);
        let centers: Vec<f32> = (0..n).map(|i| left + slot * (i as f32 + 0.5)).collect();
        for (i, &cx) in centers.iter().enumerate() {
            let bx = cx - bw / 2.0;
            let mut acc_h = 0.0f32;
            for (s, ser) in series.iter().enumerate().take(count) {
                let v = ser.get(i).copied().unwrap_or(0.0).max(0.0);
                let h = v / axis_max * plot_h;
                fill_rect(render, bx, bottom - acc_h - h, bw, h, self.palette(s));
                if self.show_value && h >= 16.0 {
                    draw_text_center(
                        render,
                        cx,
                        bottom - acc_h - h / 2.0 - 6.0,
                        fmt_num(v),
                        10.0,
                        INSIDE_VALUE_COLOR,
                    );
                }
                acc_h += h;
            }
        }

        draw_category_labels(render, &plot, &self.categories, &centers);

        // 底部居中图例：各堆叠段「色块 + 名称」（名称取 names / series-name* / 系列N）
        let ly = self.y + self.height - 22.0;
        let mark_w = 14.0f32;
        let gap = 20.0f32;
        let names: Vec<String> = (0..count).map(|i| self.series_label(i)).collect();
        let widths: Vec<f32> = names
            .iter()
            .map(|nm| mark_w + 6.0 + render.get_text_width(nm, 11.0) + gap)
            .collect();
        let total = widths.iter().sum::<f32>() - gap;
        let mut lx = self.x + (self.width - total) / 2.0;
        for (i, nm) in names.iter().enumerate() {
            fill_rect(render, lx, ly, 12.0, 10.0, self.palette(i));
            draw_text(render, lx + mark_w + 2.0, ly - 2.0, nm.clone(), 11.0, LABEL_COLOR);
            lx += widths[i];
        }
    }

    // =================  第二批新增图表类型 =================

    /// 玫瑰图（Nightingale：等角切分，扇区半径随数值变化）
    fn render_rose(&self, render: &mut dyn Render) {
        let n = self.values.len();
        if n == 0 {
            return;
        }
        let axis_max = self.axis_max(&self.values).max(1.0);
        let top_pad = if self.title.is_some() { 38.0 } else { 16.0 };
        let legend_w = 150.0f32.min(self.width * 0.4);
        let pie_w = self.width - legend_w - 16.0;
        let cx = self.x + pie_w / 2.0 + 8.0;
        let cy = self.y + top_pad + (self.height - top_pad - 14.0) / 2.0;
        let radius = (pie_w / 2.0 - 12.0).min((self.height - top_pad - 14.0) / 2.0 - 6.0).max(10.0);

        // 角度约定与饼图一致：正上方起逆时针；等角切分，半径映射数值
        let step = 2.0 * std::f32::consts::PI / n as f32;
        let mut angle = std::f32::consts::FRAC_PI_2;
        let lx = self.x + pie_w + 16.0;
        let mut ly = self.y + top_pad + 4.0;
        for (i, v) in self.values.iter().enumerate() {
            let r = (v.max(0.0) / axis_max * radius).max(2.0);
            let end = angle + step;
            let sector = Sector::new(Point::new(cx as i32, cy as i32), r as i32, angle, end);
            let color = self.palette(i);
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Sector(ShapeAttr(sector, attr)));

            // 数值标签：沿扇区中角方向、半径 0.72 处（白字叠在色块上）
            if self.show_value {
                let mid = (angle + end) / 2.0;
                let vx = cx + r * 0.72 * mid.cos();
                let vy = cy - r * 0.72 * mid.sin() - 5.0;
                draw_text_center(render, vx, vy, fmt_num(*v), 10.0, INSIDE_VALUE_COLOR);
            }

            // 图例：色块 + 类目（玫瑰图类目等角，图例按输入序对应扇区序）
            fill_rect(render, lx, ly, 10.0, 10.0, color);
            let label = self.categories.get(i).cloned().unwrap_or_else(|| fmt_num(*v));
            draw_text(render, lx + 16.0, ly - 2.0, label, 11.0, LABEL_COLOR);
            ly += 22.0;
            angle = end;
        }
    }

    /// 漏斗图（梯形层叠，顶宽 ∝ 当前值、底宽 ∝ 下一值）
    fn render_funnel(&self, render: &mut dyn Render) {
        let n = self.values.len();
        if n == 0 {
            return;
        }
        let vmax = self.axis_max(&self.values).max(1.0);
        let top_pad = if self.title.is_some() { 40.0 } else { 18.0 };
        let legend_w = 140.0f32.min(self.width * 0.36);
        let body_w = (self.width - legend_w - 28.0).max(40.0);
        let body_left = self.x + 12.0;
        let body_top = self.y + top_pad;
        let body_h = (self.height - top_pad - 16.0).max(24.0);
        let cx = body_left + body_w / 2.0;
        let layer_h = body_h / n as f32;

        let lx = self.x + body_w + 24.0;
        let mut ly = body_top;
        for (i, v) in self.values.iter().enumerate() {
            let top_w = v.max(0.0) / vmax * body_w;
            // 末层收口：底边 = 自身值 ×0.4，形成漏斗尾部
            let next = self.values.get(i + 1).copied().unwrap_or(v * 0.4);
            let bot_w = next.max(0.0) / vmax * body_w;
            let y0 = body_top + i as f32 * layer_h + 2.0;
            let y1 = body_top + (i + 1) as f32 * layer_h - 2.0;
            let pts = vec![
                Point::new((cx - top_w / 2.0) as i32, y0 as i32),
                Point::new((cx + top_w / 2.0) as i32, y0 as i32),
                Point::new((cx + bot_w / 2.0) as i32, y1 as i32),
                Point::new((cx - bot_w / 2.0) as i32, y1 as i32),
            ];
            let color = self.palette(i);
            fill_polygon(render, &pts, color);

            // 层内文字：类目 + 数值（白字，层高不足时省略）
            if layer_h >= 16.0 {
                let label = self.categories.get(i).cloned().unwrap_or_default();
                let text = match (label.is_empty(), self.show_value) {
                    (true, true) => fmt_num(*v),
                    (true, false) => String::new(),
                    (false, true) => format!("{} {}", label, fmt_num(*v)),
                    (false, false) => label,
                };
                if !text.is_empty() {
                    draw_text_center(render, cx, (y0 + y1) / 2.0 - 6.0, text, 11.0, INSIDE_VALUE_COLOR);
                }
            }

            // 图例：色块 + 类目 + 占首层百分比（转化漏斗常用语义）
            let first = self.values.first().copied().unwrap_or(1.0).max(1e-6);
            fill_rect(render, lx, ly, 10.0, 10.0, color);
            let label = self.categories.get(i).cloned().unwrap_or_default();
            let legend = format!("{} {:.1}%", label, v.max(0.0) / first * 100.0);
            draw_text(render, lx + 16.0, ly - 2.0, legend, 11.0, LABEL_COLOR);
            ly += layer_h.clamp(18.0, 26.0);
        }
    }

    /// 热力图（matrix 矩阵 → 色阶网格；列名 categories、行名 categories-y）
    fn render_heatmap(&self, render: &mut dyn Render) {
        let rows = self.matrix.len();
        if rows == 0 {
            return;
        }
        let cols = self.matrix.iter().map(|r| r.len()).max().unwrap_or(0);
        if cols == 0 {
            return;
        }
        // 色阶映射区间：全矩阵 min/max
        let mut vmin = f32::MAX;
        let mut vmax = f32::MIN;
        for row in &self.matrix {
            for v in row {
                vmin = vmin.min(*v);
                vmax = vmax.max(*v);
            }
        }
        let span = (vmax - vmin).max(1e-6);

        let plot = self.plot_area(56.0, 26.0);
        let cw = plot.w() / cols as f32;
        let ch = plot.h() / rows as f32;
        let base = self.palette(0);
        // 单元格：系列色按 t 线性透明度（白底上呈浅→深色阶），1px 缝隙分隔
        for (ri, row) in self.matrix.iter().enumerate() {
            for (ci, v) in row.iter().enumerate() {
                let t = (v - vmin) / span;
                let alpha = (28.0 + t * 227.0) as u8;
                let x0 = plot.left + ci as f32 * cw;
                let y0 = plot.top + ri as f32 * ch;
                fill_rect(render, x0, y0, (cw - 1.0).max(1.0), (ch - 1.0).max(1.0), Self::alpha(base, alpha));
                if self.show_value && cw >= 26.0 && ch >= 14.0 {
                    let tc = if t > 0.55 { INSIDE_VALUE_COLOR } else { LABEL_COLOR };
                    draw_text_center(render, x0 + cw / 2.0, y0 + ch / 2.0 - 5.0, fmt_num(*v), 9.0, tc);
                }
            }
            // 行标签（绘图区左侧右对齐；缺省自动编号）
            let rlabel = self.categories_y.get(ri)
                .cloned()
                .unwrap_or_else(|| format!("R{}", ri + 1));
            draw_text_right(render, plot.left - 6.0, plot.top + ri as f32 * ch + ch / 2.0 - 6.0, rlabel, 10.0, LABEL_COLOR);
        }
        // 列标签（复用类目轴抽稀逻辑）
        let centers: Vec<f32> = (0..cols).map(|ci| plot.left + cw * (ci as f32 + 0.5)).collect();
        draw_category_labels(render, &plot, &self.categories, &centers);
    }

    /// 瀑布图（values 为增减量，首尾浮动条逐段累计；正增/负减异色 + 衔接线）
    fn render_waterfall(&self, render: &mut dyn Render) {
        let n = self.values.len();
        if n == 0 {
            return;
        }
        // 每根柱的 (起点, 终点) 累计区间
        let mut cum = 0.0f32;
        let bars: Vec<(f32, f32)> = self.values.iter().map(|v| { let s = cum; cum = s + v; (s, cum) }).collect();
        // 数值轴范围：含 0 基线，上下界规整到 nice 数
        let hi_raw = bars.iter().map(|b| b.0.max(b.1)).fold(0.0f32, f32::max);
        let lo_raw = bars.iter().map(|b| b.0.min(b.1)).fold(0.0f32, f32::min);
        let hi = nice_number(hi_raw.max(1.0));
        let lo = if lo_raw < 0.0 { -nice_number(-lo_raw) } else { 0.0 };

        let plot = self.plot_area(48.0, 26.0);
        draw_cartesian_range(render, &plot, lo, hi);
        let y_of = |v: f32| plot.bottom - (v - lo) / (hi - lo) * plot.h();

        let slot = plot.w() / n as f32;
        let bw = (slot * 0.55).min(56.0);
        let centers: Vec<f32> = (0..n).map(|i| slot_center(&plot, i, n)).collect();
        for (i, (s, e)) in bars.iter().enumerate() {
            let v = self.values[i];
            let bx = centers[i] - bw / 2.0;
            let (top, bot) = (y_of(s.max(*e)), y_of(s.min(*e)));
            // 正增量用主系列色、负增量用警示红（palette(3) #F56C6C）
            let color = if v >= 0.0 { self.palette(0) } else { Color::rgb(245, 108, 108) };
            fill_rect(render, bx, top, bw, (bot - top).max(1.0), color);
            // 衔接线：上一柱终点高度水平延至本柱起点
            if i > 0 {
                stroke_line(render, centers[i - 1] + bw / 2.0, y_of(*s), bx, y_of(*s), AXIS_COLOR, 1.0);
            }
            if i == n - 1 {
                stroke_line(render, centers[i] + bw / 2.0, y_of(*e), plot.right, y_of(*e), AXIS_COLOR, 1.0);
            }
            // 数值标签：正值柱顶上方、负值柱底下方
            if self.show_value {
                if v >= 0.0 {
                    draw_text_center(render, centers[i], top - 14.0, fmt_num(v), 10.0, LABEL_COLOR);
                } else {
                    draw_text_center(render, centers[i], bot + 3.0, fmt_num(v), 10.0, LABEL_COLOR);
                }
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);
    }

    /// 第二系列色：colors 显式指定时取 palette(1)，缺省用 Element 绿（堆叠类图历史行为）
    fn second_color(&self) -> Color {
        if !self.colors.is_empty() { self.palette(1) } else { Color::rgb(103, 194, 58) }
    }

    /// 顶部右对齐双系列方块图例（堆叠柱/堆叠面积/百分比堆叠柱共用）
    fn draw_two_series_legend(&self, render: &mut dyn Render, right: f32, default1: &str, default2: &str) {
        let gap = 110.0f32;
        let ly = self.y + if self.title.is_some() { 10.0 } else { 6.0 };
        let mut lx = (right - gap * 2.0).max(self.x + 8.0);
        let name1 = self.series_name.clone().unwrap_or_else(|| default1.to_string());
        let name2 = self.series_name2.clone().unwrap_or_else(|| default2.to_string());
        fill_rect(render, lx, ly, 10.0, 10.0, self.palette(0));
        draw_text(render, lx + 18.0, ly - 2.0, name1, 11.0, LABEL_COLOR);
        lx += gap;
        fill_rect(render, lx, ly, 10.0, 10.0, self.second_color());
        draw_text(render, lx + 18.0, ly - 2.0, name2, 11.0, LABEL_COLOR);
    }

    // =================  第三批新增图表类型 =================

    /// 气泡图（散点同坐标系；第三维尺寸映射气泡面积，即半径 ∝ sqrt(size)）
    fn render_bubble(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        // 数据点：points 优先；为空时退化为 (序号+1, values)（与散点图一致）
        let data: Vec<(f32, f32)> = if !self.points.is_empty() {
            self.points.clone()
        } else {
            self.values.iter().enumerate().map(|(i, v)| ((i + 1) as f32, *v)).collect()
        };
        if data.is_empty() {
            return;
        }
        // 尺寸系列：bubble-size 优先；缺省用 y 值（变尺寸散点）
        let sizes: Vec<f32> = if !self.sizes.is_empty() {
            self.sizes.clone()
        } else {
            data.iter().map(|p| p.1).collect()
        };
        let smax = sizes.iter().cloned().fold(0.0f32, f32::max).max(1e-6);
        let x_raw = data.iter().map(|p| p.0).fold(f32::MIN, f32::max);
        let y_raw = data.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        let x_max = nice_number(x_raw);
        let y_max = nice_number(y_raw);
        draw_cartesian(render, &plot, y_max);
        for i in 1..=4u32 {
            let gx = plot.left + plot.w() * i as f32 / 4.0;
            draw_text_center(render, gx, plot.bottom + 6.0, fmt_num(x_max * i as f32 / 4.0), 10.0, LABEL_COLOR);
        }

        // 大气泡先画、小气泡后画，避免小气泡被大面积覆盖
        let mut order: Vec<usize> = (0..data.len()).collect();
        order.sort_by(|a, b| {
            let sa = sizes.get(*a).copied().unwrap_or(0.0);
            let sb = sizes.get(*b).copied().unwrap_or(0.0);
            sb.total_cmp(&sa)
        });
        let color = self.palette(0);
        for i in order {
            let (px, py) = data[i];
            let sx = plot.left + (px.max(0.0) / x_max).min(1.0) * plot.w();
            let sy = plot.bottom - (py.max(0.0) / y_max).min(1.0) * plot.h();
            // 面积正比于值：r = sqrt(s/smax) × 最大半径（半透明叠色）
            let s = sizes.get(i).copied().unwrap_or(0.0).max(0.0);
            let r = (s / smax).sqrt() * 20.0 + 2.5;
            fill_circle(render, sx, sy, r, Self::alpha(color, 120));
            if self.show_value && r >= 11.0 {
                draw_text_center(render, sx, sy - 6.0, fmt_num(s), 9.0, LABEL_COLOR);
            }
        }
        if self.series_name.is_some() {
            self.draw_legend(render, plot.right);
        }
    }

    /// K线图（蜡烛图）：matrix 每行 4 列 [open, close, low, high]，categories 作时间轴标签；
    /// 不足 4 列的行跳过；涨（close≥open）红/跌绿（A 股惯例），colors[0]/[1] 可覆盖涨跌色
    fn render_kline(&self, render: &mut dyn Render) {
        let rows = kline_rows(&self.matrix);
        if rows.is_empty() {
            return;
        }
        let plot = self.plot_area(48.0, 26.0);
        // 数值轴：[low, high] 实际范围 ± 8% 留白（价格类数据不做 nice 规整以免压缩蜡烛体）
        let hi_raw = rows.iter().map(|r| r[3]).fold(f32::MIN, f32::max);
        let lo_raw = rows.iter().map(|r| r[2]).fold(f32::MAX, f32::min);
        let span = (hi_raw - lo_raw).max(hi_raw.abs() * 0.02).max(1e-6);
        let hi = hi_raw + span * 0.08;
        let lo = (lo_raw - span * 0.08).max(0.0);
        draw_cartesian_range(render, &plot, lo, hi);
        let y_of = |v: f32| plot.bottom - ((v - lo) / (hi - lo).max(1e-6) * plot.h()).min(plot.h());

        let n = rows.len();
        let slot = plot.w() / n as f32;
        let bw = (slot * 0.55).clamp(2.0, 18.0);
        let centers: Vec<f32> = (0..n).map(|i| slot_center(&plot, i, n)).collect();
        let up_color = self.colors.first().copied().unwrap_or(Color::rgb(224, 86, 86));
        let down_color = self.colors.get(1).copied().unwrap_or(Color::rgb(80, 170, 90));
        for (i, r) in rows.iter().enumerate() {
            let (open, close, low, high) = (r[0], r[1], r[2], r[3]);
            let cx = centers[i];
            let color = if close >= open { up_color } else { down_color };
            // 影线 low—high
            stroke_line(render, cx, y_of(high), cx, y_of(low), color, 1.0);
            // 实体 open—close（平盘时退化为 1px 横线）
            let top = y_of(open.max(close));
            let body_h = (y_of(open.min(close)) - top).max(1.0);
            fill_rect(render, cx - bw / 2.0, top, bw, body_h, color);
            // 数值标签：收盘价（槽位足够宽才显示，避免密集重叠）
            if self.show_value && slot >= 30.0 {
                draw_text_center(render, cx, y_of(high) - 13.0, fmt_num(close), 9.0, LABEL_COLOR);
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);
    }

    /// 堆叠面积图（values 底系列 + values2 顶系列纵向堆叠填充）
    fn render_stacked_area(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        let v1: Vec<f32> = self.values.iter().map(|v| v.max(0.0)).collect();
        let v2: Vec<f32> = (0..n).map(|i| self.values2.get(i).copied().unwrap_or(0.0).max(0.0)).collect();
        let totals: Vec<f32> = (0..n).map(|i| v1[i] + v2[i]).collect();
        let axis_max = self.axis_max(&totals);
        draw_cartesian(render, &plot, axis_max);

        let centers: Vec<f32> = if n == 1 {
            vec![plot.left + plot.w() / 2.0]
        } else {
            (0..n).map(|i| plot.left + plot.w() * i as f32 / (n as f32 - 1.0)).collect()
        };
        let y_of = |v: f32| plot.bottom - v / axis_max * plot.h();

        // 底系列：基线 → v1 线
        let c1 = self.palette(0);
        let mut poly: Vec<Point> = Vec::with_capacity(n + 2);
        for i in 0..n {
            poly.push(Point::new(centers[i] as i32, y_of(v1[i]) as i32));
        }
        poly.push(Point::new(centers[n - 1] as i32, plot.bottom as i32));
        poly.push(Point::new(centers[0] as i32, plot.bottom as i32));
        fill_polygon(render, &poly, Self::alpha(c1, 90));
        let ys1: Vec<f32> = v1.iter().map(|v| y_of(*v)).collect();
        draw_polyline(render, &centers, &ys1, c1);

        // 顶系列：v1 线 → v1+v2 线（反向闭合多边形）
        if v2.iter().any(|v| *v > 0.0) {
            let c2 = self.second_color();
            let mut poly2: Vec<Point> = Vec::with_capacity(2 * n);
            for i in 0..n {
                poly2.push(Point::new(centers[i] as i32, y_of(v1[i]) as i32));
            }
            for i in (0..n).rev() {
                poly2.push(Point::new(centers[i] as i32, y_of(totals[i]) as i32));
            }
            fill_polygon(render, &poly2, Self::alpha(c2, 90));
            let ys_top: Vec<f32> = totals.iter().map(|v| y_of(*v)).collect();
            draw_polyline(render, &centers, &ys_top, c2);
        }

        // 总量标签（顶线上方）
        if self.show_value {
            for i in 0..n {
                draw_text_center(render, centers[i], y_of(totals[i]) - 16.0, fmt_num(totals[i]), 10.0, LABEL_COLOR);
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);
        self.draw_two_series_legend(render, plot.right, "系列1", "系列2");
    }

    /// 百分比堆叠柱（values + values2 每柱归一 100%，Y 轴固定 0-100，段内标百分比）
    fn render_percent_bar(&self, render: &mut dyn Render) {
        let plot = self.plot_area(48.0, 26.0);
        let n = self.values.len();
        if n == 0 {
            return;
        }
        // Y 轴固定百分比量程（draw_cartesian 刻度 0/25/50/75/100）
        draw_cartesian(render, &plot, 100.0);

        let slot = plot.w() / n as f32;
        let bw = (slot * 0.6).min(64.0);
        let centers: Vec<f32> = (0..n).map(|i| slot_center(&plot, i, n)).collect();
        let c1 = self.palette(0);
        let c2 = self.second_color();
        for (i, &cx) in centers.iter().enumerate() {
            let v1 = self.values.get(i).copied().unwrap_or(0.0).max(0.0);
            let v2 = self.values2.get(i).copied().unwrap_or(0.0).max(0.0);
            let total = (v1 + v2).max(1e-6);
            let p1 = v1 / total;
            let h1 = p1 * plot.h();
            let bx = cx - bw / 2.0;
            // 底段 v1、顶段 v2 填满整柱（高 = plot.h - h1）
            fill_rect(render, bx, plot.bottom - h1, bw, h1, c1);
            fill_rect(render, bx, plot.top, bw, plot.h() - h1, c2);
            // 段内百分比（段高足够才显示）
            if self.show_value {
                if h1 >= 16.0 {
                    draw_text_center(render, centers[i], plot.bottom - h1 / 2.0 - 6.0,
                        format!("{:.0}%", p1 * 100.0), 10.0, INSIDE_VALUE_COLOR);
                }
                let h2 = plot.h() - h1;
                if h2 >= 16.0 {
                    draw_text_center(render, centers[i], plot.top + h2 / 2.0 - 6.0,
                        format!("{:.0}%", (1.0 - p1) * 100.0), 10.0, INSIDE_VALUE_COLOR);
                }
            }
        }
        draw_category_labels(render, &plot, &self.categories, &centers);
        self.draw_two_series_legend(render, plot.right, "系列1", "系列2");
    }
}

/// 带下界的双向数值轴（瀑布图用：支持 lo<0 的范围，4 级刻度 + 0 基线加粗）
fn draw_cartesian_range(render: &mut dyn Render, plot: &PlotArea, lo: f32, hi: f32) {
    let ticks = 4u32;
    for i in 0..=ticks {
        let t = i as f32 / ticks as f32;
        let gy = plot.bottom - plot.h() * t;
        let gv = lo + (hi - lo) * t;
        if i > 0 {
            stroke_line(render, plot.left, gy, plot.right, gy, GRID_COLOR, 1.0);
        }
        draw_text_right(render, plot.left - 6.0, gy - 6.0, fmt_num(gv), 10.0, LABEL_COLOR);
    }
    // 0 基线（范围跨负时显式绘出，浮动柱视觉上从基线生长）
    if lo < 0.0 {
        let zy = plot.bottom - (0.0 - lo) / (hi - lo) * plot.h();
        stroke_line(render, plot.left, zy, plot.right, zy, AXIS_COLOR, 1.0);
    }
    stroke_line(render, plot.left, plot.top, plot.left, plot.bottom, AXIS_COLOR, 1.0);
    stroke_line(render, plot.left, plot.bottom, plot.right, plot.bottom, AXIS_COLOR, 1.0);
}

impl Widget for Chart {
    fn render(&self, render: &mut dyn Render) {
        Chart::render(self, render);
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

    /// {{}} 数据绑定入口：支持运行期整体替换数据系列
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::widget_trait::parse_color;
        // 枚举字段与需自定义列表解析的字段（宏按类型自动跳过）仍手动处理
        match attr_name {
            "type" => {
                self.chart_type = ChartType::from_dsl(value);
                return;
            }
            "categories" => {
                self.categories = split_list(value);
                return;
            }
            "values" => {
                self.values = split_numbers(value);
                return;
            }
            "values2" => {
                self.values2 = split_numbers(value);
                return;
            }
            "values3" => {
                self.values3 = split_numbers(value);
                return;
            }
            "values4" => {
                self.values4 = split_numbers(value);
                return;
            }
            // 分组柱 / 堆叠柱的系列槽位别名：`b1`..`b4`（分组柱）、`s1`..`s4`（堆叠段）
            // 与 `values`..`values4` 是同一组槽位，只是语义化命名，便于 `.ui` 自解释。
            "b1" | "s1" => {
                self.values = split_numbers(value);
                return;
            }
            "b2" | "s2" => {
                self.values2 = split_numbers(value);
                return;
            }
            "b3" | "s3" => {
                self.values3 = split_numbers(value);
                return;
            }
            "b4" | "s4" => {
                self.values4 = split_numbers(value);
                return;
            }
            "names" | "bar-names" | "bar_names" => {
                self.legend_names = split_list(value);
                return;
            }
            "bar-colors" | "bar_colors" => {
                self.colors = split_list(value).iter().filter_map(|s| parse_color(s)).collect();
                return;
            }
            "line-values" | "line_values" => {
                self.line_values = split_numbers(value);
                return;
            }
            "line-name" | "line_name" => {
                self.line_name = if value.trim().is_empty() { None } else { Some(value.trim().to_string()) };
                return;
            }
            "line-color" | "line_color" => {
                self.line_color = parse_color(value.trim());
                return;
            }
            "label-width" | "label_width" => {
                if let Ok(v) = value.trim().parse::<f32>() {
                    self.label_width = v;
                }
                return;
            }
            "points" => {
                self.points = split_points(value);
                return;
            }
            "colors" => {
                self.colors = split_list(value).iter().filter_map(|s| parse_color(s)).collect();
                return;
            }
            "value-position" | "value_position" => {
                self.value_position = ValuePosition::from_dsl(value);
                return;
            }
            "center-text" | "center_text" => {
                self.center_text = if value.is_empty() { None } else { Some(value.to_string()) };
                return;
            }
            "gauge-min" | "gauge_min" => {
                if let Ok(v) = value.parse::<f32>() { self.gauge_min = v; }
                return;
            }
            "gauge-max" | "gauge_max" => {
                if let Ok(v) = value.parse::<f32>() { self.gauge_max = v; }
                return;
            }
            "matrix" => {
                self.matrix = split_matrix(value);
                return;
            }
            "categories-y" | "categories_y" => {
                self.categories_y = split_list(value);
                return;
            }
            "bubble-size" | "bubble_size" => {
                self.sizes = split_numbers(value);
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

/// 逗号分隔字符串 → 去空白项列表
pub fn split_list(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

/// 逗号分隔 → 数值列表（非法项跳过）
pub fn split_numbers(s: &str) -> Vec<f32> {
    s.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect()
}

/// "x,y;x,y" 或 "x,y,x,y;..." → 散点坐标对列表
pub fn split_points(s: &str) -> Vec<(f32, f32)> {
    s.split(';')
        .filter_map(|pair| {
            let mut it = pair.split(',');
            let x = it.next()?.trim().parse::<f32>().ok()?;
            let y = it.next()?.trim().parse::<f32>().ok()?;
            Some((x, y))
        })
        .collect()
}

/// "1,2,3;4,5,6" → 热力图矩阵（`;` 分行、`,` 分列；空行过滤，非法项跳过）
pub fn split_matrix(s: &str) -> Vec<Vec<f32>> {
    s.split(';').map(split_numbers).filter(|row| !row.is_empty()).collect()
}

/// K线数据行：从 matrix 提取 [open, close, low, high] 四列齐全的行（不足 4 列跳过）
pub fn kline_rows(matrix: &[Vec<f32>]) -> Vec<[f32; 4]> {
    matrix.iter().filter(|r| r.len() >= 4).map(|r| [r[0], r[1], r[2], r[3]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_type_from_str_aliases() {
        assert_eq!(ChartType::from_dsl("bar"), ChartType::Bar);
        assert_eq!(ChartType::from_dsl("hbar"), ChartType::HBar);
        assert_eq!(ChartType::from_dsl("bar_horizontal"), ChartType::HBar);
        assert_eq!(ChartType::from_dsl("line"), ChartType::Line);
        assert_eq!(ChartType::from_dsl("radar"), ChartType::Radar);
        assert_eq!(ChartType::from_dsl("pie"), ChartType::Pie);
        assert_eq!(ChartType::from_dsl("scatter"), ChartType::Scatter);
        assert_eq!(ChartType::from_dsl("bar_line"), ChartType::BarLine);
        assert_eq!(ChartType::from_dsl("barline"), ChartType::BarLine);
        assert_eq!(ChartType::from_dsl("area"), ChartType::Area);
        assert_eq!(ChartType::from_dsl("donut"), ChartType::Donut);
        assert_eq!(ChartType::from_dsl("doughnut"), ChartType::Donut);
        assert_eq!(ChartType::from_dsl("ring"), ChartType::Donut);
        assert_eq!(ChartType::from_dsl("gauge"), ChartType::Gauge);
        assert_eq!(ChartType::from_dsl("meter"), ChartType::Gauge);
        assert_eq!(ChartType::from_dsl("dial"), ChartType::Gauge);
        assert_eq!(ChartType::from_dsl("stacked-bar"), ChartType::StackedBar);
        assert_eq!(ChartType::from_dsl("stacked_bar"), ChartType::StackedBar);
        assert_eq!(ChartType::from_dsl("stackbar"), ChartType::StackedBar);
        assert_eq!(ChartType::from_dsl("rose"), ChartType::Rose);
        assert_eq!(ChartType::from_dsl("nightingale"), ChartType::Rose);
        assert_eq!(ChartType::from_dsl("polar_bar"), ChartType::Rose);
        assert_eq!(ChartType::from_dsl("funnel"), ChartType::Funnel);
        assert_eq!(ChartType::from_dsl("heatmap"), ChartType::Heatmap);
        assert_eq!(ChartType::from_dsl("heat"), ChartType::Heatmap);
        assert_eq!(ChartType::from_dsl("waterfall"), ChartType::Waterfall);
        assert_eq!(ChartType::from_dsl("bubble"), ChartType::Bubble);
        assert_eq!(ChartType::from_dsl("kline"), ChartType::Kline);
        assert_eq!(ChartType::from_dsl("candlestick"), ChartType::Kline);
        assert_eq!(ChartType::from_dsl("candle"), ChartType::Kline);
        assert_eq!(ChartType::from_dsl("stacked_area"), ChartType::StackedArea);
        assert_eq!(ChartType::from_dsl("areastack"), ChartType::StackedArea);
        assert_eq!(ChartType::from_dsl("percent-bar"), ChartType::PercentBar);
        assert_eq!(ChartType::from_dsl("percentage"), ChartType::PercentBar);
        assert_eq!(ChartType::from_dsl("unknown"), ChartType::Bar);
    }

    #[test]
    fn nice_number_rounds_up_to_1_2_5() {
        assert_eq!(nice_number(83.0), 100.0);
        assert_eq!(nice_number(37.0), 50.0);
        assert_eq!(nice_number(140.0), 200.0);
        assert_eq!(nice_number(4.6), 5.0);
        assert_eq!(nice_number(0.0), 1.0);
    }

    /// `nice_axis_max` 新轴上限：以约 5 段为目标选 step（1/2/5×10^n）后 ceil 到 step 的倍数。
    /// 与 [nice_number] 旧行为对比：6552 旧 10000→新 7000，上半图不再大片空白；
    /// 140 旧 200→新 140（step=20 直接贴顶），与 37 旧 50→新 40 同理；100、500 本身在 step 上保持不动。
    #[test]
    fn nice_axis_max_targets_5_ticks_and_ceil_to_step() {
        assert_eq!(nice_axis_max(6552.0), 7000.0);
        assert_eq!(nice_axis_max(140.0), 140.0);
        assert_eq!(nice_axis_max(37.0), 40.0);
        assert_eq!(nice_axis_max(83.0), 100.0);
        assert_eq!(nice_axis_max(4.6), 5.0);
        assert_eq!(nice_axis_max(100.0), 100.0);
        assert_eq!(nice_axis_max(500.0), 500.0);
        assert_eq!(nice_axis_max(0.0), 1.0);
        assert_eq!(nice_axis_max(-1.0), 1.0);
    }

    /// `axis_max()` 方法接入新规整：无 max-value 覆盖时走 nice_axis_max；有 max-value 时直接返回。
    #[test]
    fn axis_max_uses_step_ceil_when_no_override() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        chart.values = vec![6000.0, 6552.0, 5200.0];
        assert_eq!(chart.axis_max(&chart.values.clone()), 7000.0);
        // max-value 显式覆盖时不受 nice_axis_max 影响
        chart.max_value = Some(12345.0);
        assert_eq!(chart.axis_max(&chart.values.clone()), 12345.0);
    }

    /// 折线图多系列采集器：values/values2/values3 非空项按声明顺序入选，空项跳过。
    /// 中途缺位不影响后面系列进入（如 values + values3 而无 values2）。
    #[test]
    fn line_series_collects_non_empty_in_order() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        assert!(chart.line_series().is_empty());
        chart.values = vec![1.0, 2.0];
        assert_eq!(chart.line_series(), vec![[1.0, 2.0].as_slice()]);
        chart.values2 = vec![3.0, 4.0];
        chart.values3 = vec![5.0, 6.0];
        assert_eq!(
            chart.line_series(),
            vec![[1.0, 2.0].as_slice(), [3.0, 4.0].as_slice(), [5.0, 6.0].as_slice()]
        );
        // 中途缺位（values2 空）仍可取到 values3
        let mut c2 = Chart::new(0.0, 0.0, 300.0, 200.0);
        c2.values = vec![1.0];
        c2.values3 = vec![3.0];
        assert_eq!(c2.line_series(), vec![[1.0].as_slice(), [3.0].as_slice()]);
    }

    /// 多系列命名器：与 [line_series] 同下标取 series-name / -2 / -3，缺省回退 `"系列N"`。
    #[test]
    fn line_series_names_defaults_when_unset() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        chart.values = vec![1.0];
        chart.values2 = vec![2.0];
        chart.values3 = vec![3.0];
        assert_eq!(chart.line_series_names(), vec!["系列1", "系列2", "系列3"]);
        chart.series_name = Some("12ECG".to_string());
        chart.series_name3 = Some("15ECG".to_string());
        assert_eq!(chart.line_series_names(), vec!["12ECG", "系列2", "15ECG"]);
    }

    /// 分组柱 / 堆叠柱的槽位别名：`b1`..`b4`、`s1`..`s4` 与 `values`..`values4` 同槽位，
    /// `bar-names` / `names` 进 `legend_names`、`bar-colors` 进 `colors`、`label-width` 进列宽。
    #[test]
    fn chart_series_aliases_map_to_slots() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        chart.set_attr("b1", "1,2");
        chart.set_attr("b2", "3,4");
        chart.set_attr("b3", "5,6");
        chart.set_attr("b4", "7,8");
        assert_eq!(
            (chart.values.clone(), chart.values2.clone(), chart.values3.clone(), chart.values4.clone()),
            (vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0], vec![7.0, 8.0])
        );
        // 堆叠段别名写同一组槽位
        chart.set_attr("s1", "9");
        assert_eq!(chart.values, vec![9.0]);

        chart.set_attr("bar-names", "甲,乙,丙,丁");
        assert_eq!(chart.legend_names, vec!["甲", "乙", "丙", "丁"]);
        // `names` 是 `bar-names` 的别名（堆叠柱用）
        chart.set_attr("names", "本院,会诊");
        assert_eq!(chart.legend_names, vec!["本院", "会诊"]);

        chart.set_attr("bar-colors", "#409EFF,#E6A23C");
        assert_eq!(chart.colors.len(), 2);

        chart.set_attr("line-values", "10,20");
        chart.set_attr("line-name", "平均时长");
        chart.set_attr("line-color", "#E6A23C");
        assert_eq!(chart.line_values, vec![10.0, 20.0]);
        assert_eq!(chart.line_stroke_name(), "平均时长");
        assert_eq!(chart.line_stroke_color(), Color::rgb(230, 162, 60));

        chart.set_attr("label-width", "240");
        assert_eq!(chart.label_width, 240.0);

        // 空 line-name 视为未声明，图例回退「折线」
        chart.set_attr("line-name", "");
        assert_eq!(chart.line_stroke_name(), "折线");
    }

    /// 系列命名优先级：`legend_names` > `series-name*` > 「系列N」，且按**原始槽位**取，
    /// 中间槽位缺省不会让后面的系列串名。
    #[test]
    fn series_label_prefers_legend_names_then_series_name() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        assert_eq!(chart.series_label(0), "系列1");
        chart.series_name = Some("首系列".to_string());
        assert_eq!(chart.series_label(0), "首系列");
        chart.legend_names = vec!["甲".to_string(), "乙".to_string()];
        assert_eq!(chart.series_label(0), "甲");
        assert_eq!(chart.series_label(1), "乙");
        assert_eq!(chart.series_label(2), "系列3");

        // 中间槽位空（values2 空、values3 有值）时，采集器保留下标，配色/命名不串位
        chart.values = vec![1.0];
        chart.values3 = vec![3.0];
        let idx: Vec<usize> = chart.bar_series().iter().map(|(i, _)| *i).collect();
        assert_eq!(idx, vec![0, 2]);
    }

    /// 量级轴上限：`⌈max/10^⌊lg max⌋⌉ · 10^⌊lg max⌋`；`max-value` 覆盖优先，空数据回退 100。
    #[test]
    fn magnitude_axis_rounds_to_magnitude() {
        let mut chart = Chart::new(0.0, 0.0, 300.0, 200.0);
        assert_eq!(chart.magnitude_axis_max(std::iter::empty::<f32>()), 100.0);
        assert_eq!(chart.magnitude_axis_max([980.0, 1200.0].into_iter()), 2000.0);
        assert_eq!(chart.magnitude_axis_max([37.0].into_iter()), 40.0);
        chart.max_value = Some(500.0);
        assert_eq!(chart.magnitude_axis_max([980.0].into_iter()), 500.0);
    }

    #[test]
    fn split_helpers() {
        assert_eq!(split_list("a, b ,,c"), vec!["a", "b", "c"]);
        assert_eq!(split_numbers("1, 2.5, x, 3"), vec![1.0, 2.5, 3.0]);
        assert_eq!(split_points("1,2; 3,4"), vec![(1.0, 2.0), (3.0, 4.0)]);
        assert_eq!(split_matrix("1,2,3;4,x,5; ;6,7"), vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0], vec![6.0, 7.0]]);
    }

    #[test]
    fn kline_rows_filters_short_rows() {
        let m = split_matrix("10,12,9,13;3,4;20,21,19,22,extra");
        assert_eq!(kline_rows(&m), vec![[10.0, 12.0, 9.0, 13.0], [20.0, 21.0, 19.0, 22.0]]);
        assert!(kline_rows(&[]).is_empty());
    }

    #[test]
    fn value_position_from_str_aliases() {
        assert_eq!(ValuePosition::from_dsl("inside"), ValuePosition::Inside);
        assert_eq!(ValuePosition::from_dsl("inner"), ValuePosition::Inside);
        assert_eq!(ValuePosition::from_dsl("IN"), ValuePosition::Inside);
        assert_eq!(ValuePosition::from_dsl("outside"), ValuePosition::Outside);
        assert_eq!(ValuePosition::from_dsl("anything"), ValuePosition::Outside);
    }

    #[test]
    fn fmt_num_drops_trailing_zero() {
        assert_eq!(fmt_num(120.0), "120");
        assert_eq!(fmt_num(2.5), "2.5");
    }
}
