//! 路径几何公共基座模块（M10·档0）
//! 提供 SVG path 解析、贝塞尔曲线采样、弧长参数化与预设形状离散化，
//! 供 PathAnimation / PathLayout 共用。纯函数无状态，不依赖 Widget/Render。

use huiyu_gui_ui::tree::tokenizer::AttrValue;

// ======================== 核心数据结构 ========================

/// 采样折线 + 弧长参数化表
#[derive(Clone, Debug)]
pub struct PathPolyline {
    /// 采样折线顶点序列 (x, y)
    pub points: Vec<(f32, f32)>,
    /// 累计弧长表（长度 = points.len()，首元素 = 0）
    pub cum_lengths: Vec<f32>,
    /// 总弧长
    pub total_length: f32,
    /// 是否为封闭路径（以 Z 结尾）
    pub closed: bool,
}

/// 预设形状描述（DSL 简写时替代 SVG path 字符串）
#[derive(Clone, Debug)]
pub enum PresetShape {
    /// 直线：(x1, y1, x2, y2)
    Line(f32, f32, f32, f32),
    /// 圆弧：(cx, cy, radius, start_angle_deg, sweep_angle_deg)
    Arc(f32, f32, f32, f32, f32),
    /// 椭圆弧：(cx, cy, rx, ry, start_deg, sweep_deg)
    EllipseArc(f32, f32, f32, f32, f32, f32),
}

/// 路径来源（DSL 二选一）
#[derive(Clone, Debug)]
pub enum PathSource {
    SvgPath(String),
    Preset(PresetShape),
}

/// SVG path 命令段
#[derive(Clone, Debug)]
pub enum PathSeg {
    /// MoveTo (abs)
    MoveTo(f32, f32),
    /// LineTo (abs)
    LineTo(f32, f32),
    /// HorizontalLineTo (abs)
    HorizLineTo(f32),
    /// VerticalLineTo (abs)
    VertLineTo(f32),
    /// Cubic Bezier (abs): (cx1, cy1, cx2, cy2, x, y)
    CubicTo(f32, f32, f32, f32, f32, f32),
    /// Smooth Cubic (abs): (cx2, cy2, x, y)
    SmoothCubicTo(f32, f32, f32, f32),
    /// Quadratic Bezier (abs): (cx, cy, x, y)
    QuadTo(f32, f32, f32, f32),
    /// Smooth Quadratic (abs): (x, y)
    SmoothQuadTo(f32, f32),
    /// Arc (abs): (rx, ry, rotation_deg, large_arc, sweep, x, y)
    ArcTo(f32, f32, f32, bool, bool, f32, f32),
    /// ClosePath
    ClosePath,
}

/// 路径解析错误
#[derive(Debug)]
pub enum PathParseError {
    InvalidCommand(String),
    InvalidNumber(String),
    UnknownFormat(String),
}

// ======================== SVG path 解析 ========================

/// 解析 SVG path d 字符串为命令段列表（全部转为绝对坐标）
pub fn parse_svg_path(d: &str) -> Result<Vec<PathSeg>, PathParseError> {
    let mut segs = Vec::new();
    let chars: Vec<char> = d.chars().collect();
    let mut i = 0;
    let len = chars.len();

    // 当前点与子路径起点
    let mut cur_x: f32 = 0.0;
    let mut cur_y: f32 = 0.0;
    let mut start_x: f32 = 0.0;
    let mut start_y: f32 = 0.0;
    // 上一个控制点（用于 S/T 命令）
    let mut last_cubic_ctrl: Option<(f32, f32)> = None;
    let mut last_quad_ctrl: Option<(f32, f32)> = None;

    fn skip_whitespace(coms: &[char], i: &mut usize) {
        while *i < coms.len() && (coms[*i] == ' ' || coms[*i] == '\t' || coms[*i] == '\n' || coms[*i] == '\r' || coms[*i] == ',') {
            *i += 1;
        }
    }

    fn read_number(coms: &[char], i: &mut usize) -> Result<f32, PathParseError> {
        skip_whitespace(coms, i);
        let start = *i;
        if *i < coms.len() && (coms[*i] == '-' || coms[*i] == '+') {
            *i += 1;
        }
        while *i < coms.len() && coms[*i].is_ascii_digit() {
            *i += 1;
        }
        if *i < coms.len() && coms[*i] == '.' {
            *i += 1;
            while *i < coms.len() && coms[*i].is_ascii_digit() {
                *i += 1;
            }
        }
        // 科学计数法
        if *i < coms.len() && (coms[*i] == 'e' || coms[*i] == 'E') {
            *i += 1;
            if *i < coms.len() && (coms[*i] == '-' || coms[*i] == '+') {
                *i += 1;
            }
            while *i < coms.len() && coms[*i].is_ascii_digit() {
                *i += 1;
            }
        }
        if *i == start {
            return Err(PathParseError::InvalidNumber(
                format!("Expected number at pos {}", start),
            ));
        }
        let s: String = coms[start..*i].iter().collect();
        s.parse::<f32>().map_err(|_| PathParseError::InvalidNumber(s))
    }

    fn read_flag(coms: &[char], i: &mut usize) -> Result<bool, PathParseError> {
        skip_whitespace(coms, i);
        if *i < coms.len() {
            match coms[*i] {
                '0' => { *i += 1; Ok(false) }
                '1' => { *i += 1; Ok(true) }
                c => Err(PathParseError::InvalidNumber(format!("Expected flag, got '{}'", c))),
            }
        } else {
            Err(PathParseError::InvalidNumber("Expected flag, got EOF".into()))
        }
    }

    while i < len {
        skip_whitespace(&chars, &mut i);
        if i >= len { break; }
        let cmd = chars[i];
        i += 1;
        let relative = cmd.is_lowercase();
        let cmd_upper = cmd.to_ascii_uppercase();

        match cmd_upper {
            'M' => {
                let x = read_number(&chars, &mut i)?;
                let y = read_number(&chars, &mut i)?;
                let (ax, ay) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                segs.push(PathSeg::MoveTo(ax, ay));
                cur_x = ax; cur_y = ay;
                start_x = ax; start_y = ay;
                last_cubic_ctrl = None; last_quad_ctrl = None;
                // 后续无命令的坐标对视为 LineTo
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i] == ' ' || chars[i] == ',' || chars[i] == '\n' || chars[i] == '\r' || chars[i] == '\t' {
                        i += 1; continue;
                    }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let x2 = read_number(&chars, &mut i)?;
                        let y2 = read_number(&chars, &mut i)?;
                        let (ax2, ay2) = if relative { (cur_x + x2, cur_y + y2) } else { (x2, y2) };
                        segs.push(PathSeg::LineTo(ax2, ay2));
                        cur_x = ax2; cur_y = ay2;
                    } else { break; }
                }
            }
            'L' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (ax, ay) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                        segs.push(PathSeg::LineTo(ax, ay));
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
                last_cubic_ctrl = None; last_quad_ctrl = None;
            }
            'H' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let x = read_number(&chars, &mut i)?;
                        let ax = if relative { cur_x + x } else { x };
                        segs.push(PathSeg::LineTo(ax, cur_y));
                        cur_x = ax;
                    } else { break; }
                }
                last_cubic_ctrl = None; last_quad_ctrl = None;
            }
            'V' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let y = read_number(&chars, &mut i)?;
                        let ay = if relative { cur_y + y } else { y };
                        segs.push(PathSeg::LineTo(cur_x, ay));
                        cur_y = ay;
                    } else { break; }
                }
                last_cubic_ctrl = None; last_quad_ctrl = None;
            }
            'C' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let cx1 = read_number(&chars, &mut i)?;
                        let cy1 = read_number(&chars, &mut i)?;
                        let cx2 = read_number(&chars, &mut i)?;
                        let cy2 = read_number(&chars, &mut i)?;
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (ax1, ay1, ax2, ay2, ax, ay) = if relative {
                            (cur_x + cx1, cur_y + cy1, cur_x + cx2, cur_y + cy2, cur_x + x, cur_y + y)
                        } else {
                            (cx1, cy1, cx2, cy2, x, y)
                        };
                        segs.push(PathSeg::CubicTo(ax1, ay1, ax2, ay2, ax, ay));
                        last_cubic_ctrl = Some((ax2, ay2));
                        last_quad_ctrl = None;
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
            }
            'S' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let cx2 = read_number(&chars, &mut i)?;
                        let cy2 = read_number(&chars, &mut i)?;
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (ax2, ay2, ax, ay) = if relative {
                            (cur_x + cx2, cur_y + cy2, cur_x + x, cur_y + y)
                        } else {
                            (cx2, cy2, x, y)
                        };
                        let (cx1, cy1) = if let Some((lx, ly)) = last_cubic_ctrl {
                            (2.0 * cur_x - lx, 2.0 * cur_y - ly)
                        } else {
                            (cur_x, cur_y)
                        };
                        segs.push(PathSeg::CubicTo(cx1, cy1, ax2, ay2, ax, ay));
                        last_cubic_ctrl = Some((ax2, ay2));
                        last_quad_ctrl = None;
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
            }
            'Q' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let cx = read_number(&chars, &mut i)?;
                        let cy = read_number(&chars, &mut i)?;
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (acx, acy, ax, ay) = if relative {
                            (cur_x + cx, cur_y + cy, cur_x + x, cur_y + y)
                        } else {
                            (cx, cy, x, y)
                        };
                        segs.push(PathSeg::QuadTo(acx, acy, ax, ay));
                        last_quad_ctrl = Some((acx, acy));
                        last_cubic_ctrl = None;
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
            }
            'T' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (ax, ay) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                        let (cx, cy) = if let Some((lx, ly)) = last_quad_ctrl {
                            (2.0 * cur_x - lx, 2.0 * cur_y - ly)
                        } else {
                            (cur_x, cur_y)
                        };
                        segs.push(PathSeg::QuadTo(cx, cy, ax, ay));
                        last_quad_ctrl = Some((cx, cy));
                        last_cubic_ctrl = None;
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
            }
            'A' => {
                loop {
                    skip_whitespace(&chars, &mut i);
                    if i >= len { break; }
                    if chars[i].is_ascii_digit() || chars[i] == '-' || chars[i] == '+' || chars[i] == '.' {
                        let rx = read_number(&chars, &mut i)?;
                        let ry = read_number(&chars, &mut i)?;
                        let rot = read_number(&chars, &mut i)?;
                        let large = read_flag(&chars, &mut i)?;
                        let sweep = read_flag(&chars, &mut i)?;
                        let x = read_number(&chars, &mut i)?;
                        let y = read_number(&chars, &mut i)?;
                        let (ax, ay) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                        segs.push(PathSeg::ArcTo(rx, ry, rot, large, sweep, ax, ay));
                        last_cubic_ctrl = None; last_quad_ctrl = None;
                        cur_x = ax; cur_y = ay;
                    } else { break; }
                }
            }
            'Z' => {
                segs.push(PathSeg::ClosePath);
                cur_x = start_x; cur_y = start_y;
                last_cubic_ctrl = None; last_quad_ctrl = None;
            }
            _ => {
                return Err(PathParseError::InvalidCommand(format!("Unknown command '{}'", cmd)));
            }
        }
    }
    Ok(segs)
}

// ======================== 曲线段展开为折线 ========================

/// 默认细分步数（贝塞尔曲线等参离散化）
const DEFAULT_SUBDIVISIONS: usize = 64;

/// 将 SVG path 命令段列表展开为采样折线 + 弧长表
pub fn segments_to_polyline(segs: &[PathSeg], tolerance: f32) -> PathPolyline {
    let mut points: Vec<(f32, f32)> = Vec::new();
    let mut closed = false;
    let mut cur = (0.0f32, 0.0f32);
    let mut subpath_start = (0.0f32, 0.0f32);

    for seg in segs {
        match seg {
            PathSeg::MoveTo(x, y) => {
                cur = (*x, *y);
                subpath_start = cur;
                points.push(cur);
            }
            PathSeg::LineTo(x, y) => {
                cur = (*x, *y);
                points.push(cur);
            }
            PathSeg::CubicTo(cx1, cy1, cx2, cy2, x, y) => {
                let steps = cubic_subdivisions(cur, (*cx1, *cy1), (*cx2, *cy2), (*x, *y), tolerance);
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    points.push(eval_cubic(cur, (*cx1, *cy1), (*cx2, *cy2), (*x, *y), t));
                }
                cur = (*x, *y);
            }
            PathSeg::QuadTo(cx, cy, x, y) => {
                let steps = quad_subdivisions(cur, (*cx, *cy), (*x, *y), tolerance);
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    points.push(eval_quad(cur, (*cx, *cy), (*x, *y), t));
                }
                cur = (*x, *y);
            }
            PathSeg::ArcTo(rx, ry, rotation, large_arc, sweep, x, y) => {
                let arc_pts = arc_to_polyline(cur, (*rx, *ry), *rotation, *large_arc, *sweep, (*x, *y), tolerance);
                points.extend(arc_pts);
                cur = (*x, *y);
            }
            PathSeg::SmoothCubicTo(..) | PathSeg::SmoothQuadTo(..) => {
                // These are resolved in parse_svg_path into CubicTo/QuadTo, so shouldn't appear here
            }
            PathSeg::HorizLineTo(_) | PathSeg::VertLineTo(_) => {
                // Already resolved in parser
            }
            PathSeg::ClosePath => {
                closed = true;
                if points.len() > 1 {
                    points.push(subpath_start);
                }
                cur = subpath_start;
            }
        }
    }

    let cum_lengths = compute_cum_lengths(&points);
    let total_length = cum_lengths.last().copied().unwrap_or(0.0);

    PathPolyline { points, cum_lengths, total_length, closed }
}

/// 将预设形状离散化为折线
pub fn preset_to_polyline(shape: &PresetShape, segments: usize) -> PathPolyline {
    let segments = segments.max(2);
    let mut points = Vec::new();
    let mut closed = false;

    match shape {
        PresetShape::Line(x1, y1, x2, y2) => {
            points.push((*x1, *y1));
            points.push((*x2, *y2));
        }
        PresetShape::Arc(cx, cy, radius, start_deg, sweep_deg) => {
            let start_rad = start_deg.to_radians();
            let sweep_rad = sweep_deg.to_radians();
            for i in 0..=segments {
                let t = i as f32 / segments as f32;
                let angle = start_rad + t * sweep_rad;
                points.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
            }
            if sweep_deg.abs() >= 359.99 { closed = true; }
        }
        PresetShape::EllipseArc(cx, cy, rx, ry, start_deg, sweep_deg) => {
            let start_rad = start_deg.to_radians();
            let sweep_rad = sweep_deg.to_radians();
            for i in 0..=segments {
                let t = i as f32 / segments as f32;
                let angle = start_rad + t * sweep_rad;
                points.push((cx + rx * angle.cos(), cy + ry * angle.sin()));
            }
            if sweep_deg.abs() >= 359.99 { closed = true; }
        }
    }

    let cum_lengths = compute_cum_lengths(&points);
    let total_length = cum_lengths.last().copied().unwrap_or(0.0);
    PathPolyline { points, cum_lengths, total_length, closed }
}

// ======================== 弧长参数化查询 ========================

/// 给定沿路径距离 s，返回 (x, y, angle_rad)。
/// s 被钳制到 [0, total_length]。angle 为切线方向角（弧度）。
pub fn point_at_length(poly: &PathPolyline, s: f32) -> (f32, f32, f32) {
    if poly.points.len() < 2 {
        let p = poly.points.first().copied().unwrap_or((0.0, 0.0));
        return (p.0, p.1, 0.0);
    }
    let s = s.clamp(0.0, poly.total_length);

    // 二分查找第一个 cum_lengths[i] >= s 的位置
    let idx = match poly.cum_lengths.binary_search_by(|&cl| cl.partial_cmp(&s).unwrap_or(std::cmp::Ordering::Less)) {
        Ok(i) => i,
        Err(i) => i.min(poly.points.len() - 1),
    };

    if idx == 0 {
        let p0 = poly.points[0];
        let p1 = poly.points[1];
        let angle = (p1.1 - p0.1).atan2(p1.0 - p0.0);
        return (p0.0, p0.1, angle);
    }

    let prev_len = poly.cum_lengths[idx - 1];
    let seg_len = poly.cum_lengths[idx] - prev_len;
    let t = if seg_len > 1e-7 { (s - prev_len) / seg_len } else { 0.0 };

    let p0 = poly.points[idx - 1];
    let p1 = poly.points[idx];
    let x = p0.0 + t * (p1.0 - p0.0);
    let y = p0.1 + t * (p1.1 - p0.1);
    let angle = (p1.1 - p0.1).atan2(p1.0 - p0.0);
    (x, y, angle)
}

// ======================== DSL 属性解析 ========================

/// 从 DSL AttrValue 解析路径来源
pub fn parse_path_attr(
    path_value: Option<&AttrValue>,
    preset_value: Option<&AttrValue>,
) -> Result<PathSource, PathParseError> {
    if let Some(AttrValue::String(s)) = preset_value {
        let shape = parse_preset_shape(s)?;
        return Ok(PathSource::Preset(shape));
    }
    if let Some(val) = path_value {
        let s = match val {
            AttrValue::String(s) => s.as_str(),
            _ => return Err(PathParseError::UnknownFormat("path attribute must be string".into())),
        };
        return Ok(PathSource::SvgPath(s.to_string()));
    }
    Err(PathParseError::UnknownFormat("No path or path-preset attribute found".into()))
}

/// 解析预设形状字符串，格式如 "arc(100,100,80,0,180)" 或 "line(0,0,200,0)"
fn parse_preset_shape(s: &str) -> Result<PresetShape, PathParseError> {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix("line(").and_then(|t| t.strip_suffix(')')) {
        let nums: Vec<f32> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if nums.len() == 4 {
            return Ok(PresetShape::Line(nums[0], nums[1], nums[2], nums[3]));
        }
        return Err(PathParseError::UnknownFormat(format!("line() needs 4 numbers, got {}", nums.len())));
    }
    if let Some(inner) = s.strip_prefix("arc(").and_then(|t| t.strip_suffix(')')) {
        let nums: Vec<f32> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if nums.len() == 5 {
            return Ok(PresetShape::Arc(nums[0], nums[1], nums[2], nums[3], nums[4]));
        }
        return Err(PathParseError::UnknownFormat(format!("arc() needs 5 numbers, got {}", nums.len())));
    }
    if let Some(inner) = s.strip_prefix("ellipse(").and_then(|t| t.strip_suffix(')')) {
        let nums: Vec<f32> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if nums.len() == 6 {
            return Ok(PresetShape::EllipseArc(nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]));
        }
        return Err(PathParseError::UnknownFormat(format!("ellipse() needs 6 numbers, got {}", nums.len())));
    }
    Err(PathParseError::UnknownFormat(format!("Unknown preset shape: {}", s)))
}

// ======================== 路径构建入口 ========================

/// 从 PathSource 构建最终的 PathPolyline
pub fn build_polyline(source: &PathSource) -> PathPolyline {
    match source {
        PathSource::SvgPath(d) => {
            match parse_svg_path(d) {
                Ok(segs) => segments_to_polyline(&segs, 0.5),
                Err(_) => PathPolyline {
                    points: vec![(0.0, 0.0)],
                    cum_lengths: vec![0.0],
                    total_length: 0.0,
                    closed: false,
                },
            }
        }
        PathSource::Preset(shape) => preset_to_polyline(shape, 128),
    }
}

// ======================== 路径分布计算（M10·PathLayout） ========================

/// 子件分布模式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DistributeMode {
    /// 沿路径均匀分布
    Uniform,
    /// 按固定间距放置
    Spacing,
}

/// 计算 n 个子件在路径上的位置与朝向。
/// 返回 Vec<(x, y, angle_deg)>，每个元素对应一个子件的放置信息。
/// - `uniform`：把 [0, total_length] 等分 n 份，第 i 份 s_i = (i/n + offset) mod 1.0 * total_length
/// - `spacing`：从 offset 起每 spacing 像素放一个，超出 total_length 停止
/// - 封闭路径首尾不重叠：当 closed 时使用 (i+0.5)/n 的偏移避免子件在起点重叠
pub fn compute_path_positions(
    poly: &PathPolyline,
    n: usize,
    offset: f32,
    mode: DistributeMode,
    spacing: f32,
) -> Vec<(f32, f32, f32)> {
    if n == 0 || poly.total_length < 1e-7 {
        return Vec::new();
    }
    let mut results = Vec::with_capacity(n);
    match mode {
        DistributeMode::Uniform => {
            for i in 0..n {
                let frac = if poly.closed {
                    // 封闭路径：子件均匀分布在整个环上，首尾自然不重叠
                    (i as f32 + offset) / n as f32
                } else {
                    // 开放路径：第 0 个在起点，最后一个在终点
                    if n == 1 { offset } else { offset + i as f32 / (n as f32 - 1.0) }
                };
                let s = (frac.fract() * poly.total_length).max(0.0);
                let (x, y, angle_rad) = point_at_length(poly, s);
                results.push((x, y, angle_rad.to_degrees()));
            }
        }
        DistributeMode::Spacing => {
            let sp = if spacing > 1e-7 { spacing } else { poly.total_length / n as f32 };
            let mut s = offset * poly.total_length;
            for _ in 0..n {
                if s > poly.total_length && !poly.closed { break; }
                let s_clamped = if poly.closed { s % poly.total_length } else { s.min(poly.total_length) };
                let (x, y, angle_rad) = point_at_length(poly, s_clamped);
                results.push((x, y, angle_rad.to_degrees()));
                s += sp;
            }
        }
    }
    results
}

// ======================== 内部辅助函数 ========================

fn compute_cum_lengths(points: &[(f32, f32)]) -> Vec<f32> {
    let mut cum = Vec::with_capacity(points.len());
    cum.push(0.0);
    for i in 1..points.len() {
        let dx = points[i].0 - points[i - 1].0;
        let dy = points[i].1 - points[i - 1].1;
        let seg = (dx * dx + dy * dy).sqrt();
        cum.push(cum[i - 1] + seg);
    }
    cum
}

/// 三次贝塞尔求值
fn eval_cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let x = uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0;
    let y = uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1;
    (x, y)
}

/// 二次贝塞尔求值
fn eval_quad(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let x = u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0;
    let y = u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1;
    (x, y)
}

/// 根据控制点多边形长度估算三次贝塞尔所需细分步数
fn cubic_subdivisions(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), tolerance: f32) -> usize {
    let d1 = dist(p0, p1);
    let d2 = dist(p1, p2);
    let d3 = dist(p2, p3);
    let polygon_len = d1 + d2 + d3;
    if polygon_len < 1e-7 { return 2; }
    let steps = (polygon_len / tolerance).ceil() as usize;
    steps.clamp(4, DEFAULT_SUBDIVISIONS * 4)
}

/// 根据控制点多边形长度估算二次贝塞尔所需细分步数
fn quad_subdivisions(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), tolerance: f32) -> usize {
    let d1 = dist(p0, p1);
    let d2 = dist(p1, p2);
    let polygon_len = d1 + d2;
    if polygon_len < 1e-7 { return 2; }
    let steps = (polygon_len / tolerance).ceil() as usize;
    steps.clamp(4, DEFAULT_SUBDIVISIONS * 4)
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    (dx * dx + dy * dy).sqrt()
}

/// SVG Arc 命令展开为折线点（不含起始点）
fn arc_to_polyline(
    start: (f32, f32),
    radii: (f32, f32),
    x_rotation_deg: f32,
    large_arc: bool,
    sweep: bool,
    end: (f32, f32),
    _tolerance: f32,
) -> Vec<(f32, f32)> {
    let (rx, ry) = radii;
    if rx.abs() < 1e-7 || ry.abs() < 1e-7 {
        return vec![end];
    }

    let phi = x_rotation_deg.to_radians();
    let cos_phi = phi.cos();
    let sin_phi = phi.sin();

    // 变换到单位圆坐标系
    let dx = (start.0 - end.0) / 2.0;
    let dy = (start.1 - end.1) / 2.0;
    let x1p = cos_phi * dx + sin_phi * dy;
    let y1p = -sin_phi * dx + cos_phi * dy;

    let mut rx_abs = rx.abs();
    let mut ry_abs = ry.abs();

    // 检查半径是否足够大
    let lambda = (x1p * x1p) / (rx_abs * rx_abs) + (y1p * y1p) / (ry_abs * ry_abs);
    if lambda > 1.0 {
        let sqrt_lambda = lambda.sqrt();
        rx_abs *= sqrt_lambda;
        ry_abs *= sqrt_lambda;
    }

    // 圆心计算
    let num = (rx_abs * rx_abs * ry_abs * ry_abs - rx_abs * rx_abs * y1p * y1p - ry_abs * ry_abs * x1p * x1p)
        .max(0.0);
    let den = rx_abs * rx_abs * y1p * y1p + ry_abs * ry_abs * x1p * x1p;
    let sign = if large_arc != sweep { 1.0 } else { -1.0 };
    let factor = if den > 1e-12 { sign * (num / den).sqrt() } else { 0.0 };

    let cxp = factor * rx_abs * y1p / ry_abs;
    let cyp = -factor * ry_abs * x1p / rx_abs;

    let cx = cos_phi * cxp - sin_phi * cyp + (start.0 + end.0) / 2.0;
    let cy = sin_phi * cxp + cos_phi * cyp + (start.1 + end.1) / 2.0;

    // 角度计算
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
        let dot = ux * vx + uy * vy;
        let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
        let cos_a = if len > 1e-12 { (dot / len).clamp(-1.0, 1.0) } else { 1.0 };
        let a = cos_a.acos();
        if ux * vy - uy * vx < 0.0 { -a } else { a }
    };

    let theta1 = angle(
        (x1p - cxp) / rx_abs,
        (y1p - cyp) / ry_abs,
        (-x1p - cxp) / rx_abs,
        (-y1p - cyp) / ry_abs,
    );

    let mut delta_theta = angle(
        (x1p - cxp) / rx_abs,
        (y1p - cyp) / ry_abs,
        (-x1p - cxp) / rx_abs,
        (-y1p - cyp) / ry_abs,
    );

    if !sweep && delta_theta > 0.0 {
        delta_theta -= std::f32::consts::PI * 2.0;
    } else if sweep && delta_theta < 0.0 {
        delta_theta += std::f32::consts::PI * 2.0;
    }

    // 等角步离散化
    let steps = ((delta_theta.abs() / (std::f32::consts::PI * 2.0)) * 128.0).ceil() as usize;
    let steps = steps.max(4).min(256);
    let mut points = Vec::with_capacity(steps);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let theta = theta1 + t * delta_theta;
        let xp = rx_abs * theta.cos();
        let yp = ry_abs * theta.sin();
        let px = cos_phi * xp - sin_phi * yp + cx;
        let py = sin_phi * xp + cos_phi * yp + cy;
        points.push((px, py));
    }
    points
}

// ======================== 单元测试 ========================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_svg_path_basic_moveto_lineto() {
        let segs = parse_svg_path("M 0,0 L 100,50").unwrap();
        assert_eq!(segs.len(), 2);
        assert!(matches!(segs[0], PathSeg::MoveTo(0.0, 0.0)));
        assert!(matches!(segs[1], PathSeg::LineTo(100.0, 50.0)));
    }

    #[test]
    fn parse_svg_path_relative_lineto() {
        let segs = parse_svg_path("M 10,10 l 5,5").unwrap();
        assert!(matches!(segs[1], PathSeg::LineTo(x, y) if (x - 15.0).abs() < 1e-3 && (y - 15.0).abs() < 1e-3));
    }

    #[test]
    fn parse_svg_path_cubic() {
        let segs = parse_svg_path("M 0,0 C 50,-80 150,-80 200,0").unwrap();
        assert_eq!(segs.len(), 2);
        assert!(matches!(segs[1], PathSeg::CubicTo(..)));
    }

    #[test]
    fn parse_svg_path_closepath() {
        let segs = parse_svg_path("M 0,0 L 100,0 L 100,100 Z").unwrap();
        assert!(matches!(segs.last(), Some(PathSeg::ClosePath)));
    }

    #[test]
    fn segments_to_polyline_straight_line() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        assert_eq!(poly.points.len(), 2);
        assert!((poly.total_length - 100.0).abs() < 0.1);
    }

    #[test]
    fn segments_to_polyline_cubic_approx() {
        let segs = parse_svg_path("M 0,0 C 50,-80 150,-80 200,0").unwrap();
        let poly = segments_to_polyline(&segs, 0.5);
        // 弧长应大于直线距离 200
        assert!(poly.total_length > 200.0);
        // 首尾点正确
        assert!((poly.points[0].0 - 0.0).abs() < 1e-3);
        assert!((poly.points.last().unwrap().0 - 200.0).abs() < 1.0);
    }

    #[test]
    fn point_at_length_start() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, y, angle) = point_at_length(&poly, 0.0);
        assert!((x - 0.0).abs() < 0.1);
        assert!((y - 0.0).abs() < 0.1);
        assert!(angle.abs() < 0.01); // 水平向右
    }

    #[test]
    fn point_at_length_mid() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, _y, _angle) = point_at_length(&poly, 50.0);
        assert!((x - 50.0).abs() < 0.5);
    }

    #[test]
    fn point_at_length_clamped() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, _y, _a) = point_at_length(&poly, 200.0); // 超出
        assert!((x - 100.0).abs() < 0.1);
    }

    #[test]
    fn point_at_length_uniform_speed() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        // 等距采样，x 坐标应等差
        let mut xs = Vec::new();
        for i in 0..=10 {
            let s = i as f32 / 10.0 * poly.total_length;
            let (x, _, _) = point_at_length(&poly, s);
            xs.push(x);
        }
        for i in 1..xs.len() {
            let d = xs[i] - xs[i - 1];
            assert!((d - 10.0).abs() < 0.5, "Expected ~10.0, got {}", d);
        }
    }

    #[test]
    fn preset_arc_half_circle() {
        let shape = PresetShape::Arc(100.0, 100.0, 50.0, 0.0, 180.0);
        let poly = preset_to_polyline(&shape, 64);
        // 起点 (150, 100), 终点 (50, 100)
        assert!((poly.points[0].0 - 150.0).abs() < 1.0);
        assert!((poly.points[0].1 - 100.0).abs() < 1.0);
        let last = poly.points.last().unwrap();
        assert!((last.0 - 50.0).abs() < 1.0);
        assert!((last.1 - 100.0).abs() < 1.0);
        // 半圆弧长 ≈ pi * r ≈ 157
        assert!((poly.total_length - std::f32::consts::PI * 50.0).abs() < 2.0);
    }

    #[test]
    fn preset_line_exact() {
        let shape = PresetShape::Line(0.0, 0.0, 300.0, 400.0);
        let poly = preset_to_polyline(&shape, 2);
        assert!((poly.total_length - 500.0).abs() < 0.1);
    }

    #[test]
    fn parse_preset_shape_arc() {
        let shape = parse_preset_shape("arc(100,100,80,0,180)").unwrap();
        match shape {
            PresetShape::Arc(cx, _cy, r, _start, sweep) => {
                assert!((cx - 100.0).abs() < 1e-3);
                assert!((r - 80.0).abs() < 1e-3);
                assert!((sweep - 180.0).abs() < 1e-3);
            }
            _ => panic!("Expected Arc"),
        }
    }

    #[test]
    fn parse_preset_shape_line() {
        let shape = parse_preset_shape("line(0,0,200,100)").unwrap();
        match shape {
            PresetShape::Line(x1, _y1, x2, _y2) => {
                assert!((x1 - 0.0).abs() < 1e-3);
                assert!((x2 - 200.0).abs() < 1e-3);
            }
            _ => panic!("Expected Line"),
        }
    }

    #[test]
    fn closed_path_arc_length_no_overlap() {
        // 正方形 M0,0 L100,0 L100,100 L0,100 Z
        let segs = parse_svg_path("M 0,0 L 100,0 L 100,100 L 0,100 Z").unwrap();
        let poly = segments_to_polyline(&segs, 1.0);
        assert!(poly.closed);
        // 4 条边 = 400
        assert!((poly.total_length - 400.0).abs() < 1.0);
    }
}
