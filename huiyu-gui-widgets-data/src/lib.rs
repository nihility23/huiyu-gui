#![allow(unused_variables)] // 统一构造签名 fn(&Component,&LayoutResult,f32) 的必然结果
//! `huiyu-gui-widgets-data`：`data` 域控件构造工厂集合。
//!
//! 由 core `create_widget_inner` 按控件域外迁而来，通过阶段 1 的
//! [`register_widget_factory`] 注册到统一构造表；`huiyu-gui-widgets` 装配层按序调用各域 `register()`。

use huiyu_gui_core::component::widget::widget_trait::{
    Widget, WidgetPtr, register_widget_factory,
    get_attr_bool,
    get_attr_color_style,
    get_attr_float,
    get_attr_string,
    get_attr_url,
    pseudo_color
};
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use std::sync::{Arc, Mutex};

/// 本域负责的内置 tag 清单（供装配层与 catalog 门禁核验）。
pub const DOMAIN_TAGS: &[&str] = &[
    "Calendar",
    "DatePicker",
    "ColorPicker",
    "Cascader",
    "TreeSelect",
    "Select",
    "List",
    "GridView",
    "Tree",
    "Table",
    "Pagination",
];

/// 将本域所有内置 tag 的构造函数登记进 core 全局工厂表（幂等）。
pub fn register() {
    register_widget_factory("Calendar", construct_calendar);
    register_widget_factory("DatePicker", construct_date_picker);
    register_widget_factory("ColorPicker", construct_color_picker);
    register_widget_factory("Cascader", construct_cascader);
    register_widget_factory("TreeSelect", construct_tree_select);
    register_widget_factory("Select", construct_select);
    register_widget_factory("List", construct_list);
    register_widget_factory("GridView", construct_grid_view);
    register_widget_factory("Tree", construct_tree);
    register_widget_factory("Table", construct_table);
    register_widget_factory("Pagination", construct_pagination);
}

/// `"Calendar"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_calendar(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut calendar = huiyu_gui_core::component::widget::calendar::Calendar::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(year) = get_attr_float(component, "year") {
                calendar.year = year as i32;
            }
            if let Some(month) = get_attr_float(component, "month") {
                calendar.month = month as u32;
            }
            if let Some(day) = get_attr_float(component, "selected-day") {
                calendar.selected_day = Some(day as u32);
            }
            if let Some(first_day) = get_attr_float(component, "first-day-of-week") {
                calendar.first_day_of_week = first_day as u32;
            }
            // 清除能力（DSL `clearable: true`，opt-in）：与 DatePicker 的 range 同款双读法，
            // 同时兼容词法 Bool 与字符串写法，不写则保持默认关闭
            if let Some(c) = get_attr_string(component, "clearable") {
                calendar.clearable = c == "true" || c == "1";
            } else if matches!(component.attributes.get("clearable"), Some(AttrValue::Bool(true))) {
                calendar.clearable = true;
            }

            tracing::debug!("Created Calendar at ({}, {}) size ({}, {}), year={}, month={}",
                layout.x, layout.y, layout.width, layout.height, calendar.year, calendar.month);
            Some(Arc::new(Mutex::new(Box::new(calendar) as Box<dyn Widget>)))
}

/// `"DatePicker"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_date_picker(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut datepicker = huiyu_gui_core::component::widget::date_picker::DatePicker::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(year) = get_attr_float(component, "year") {
                datepicker.year = year as i32;
            }
            if let Some(month) = get_attr_float(component, "month") {
                datepicker.month = month as u32;
            }
            if let Some(day) = get_attr_float(component, "day") {
                datepicker.selected_day = Some(day as u32);
                datepicker.display_text = format!("{}-{:02}-{:02}", datepicker.year, datepicker.month, day as u32);
            }
            // 日历面板初始浏览月份与选中/声明日期对齐
            datepicker.view_year = datepicker.year;
            datepicker.view_month = datepicker.month;
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                datepicker.placeholder = placeholder;
            }
            // 范围（开始/结束）选择模式
            if let Some(r) = get_attr_string(component, "range") {
                datepicker.range = r == "true" || r == "1";
            } else if matches!(component.attributes.get("range"), Some(AttrValue::Bool(true))) {
                datepicker.range = true;
            }
            // 清除能力（DSL `clearable: true`，opt-in，与 Input/Select 同语义）
            if let Some(c) = get_attr_string(component, "clearable") {
                datepicker.clearable = c == "true" || c == "1";
            } else if matches!(component.attributes.get("clearable"), Some(AttrValue::Bool(true))) {
                datepicker.clearable = true;
            }
            // 右侧图标槽（顺手核销）：`icon`（图片路径）与 `icon-size`（边长）早有字段、
            // 渲染与 catalog 登记，工厂臂却没读 ⇒ `.ui` 里写死静态值一律不生效（运行期通道经
            // 绑定宏是通的，缺的正是静态写法这条路，门禁③ 也据此把 `DatePicker.icon-size` 判红）。
            if let Some(v) = get_attr_url(component, "icon") {
                datepicker.icon = v;
            }
            if let Some(v) = get_attr_float(component, "icon-size") {
                datepicker.icon_size = v;
            }

            tracing::debug!("Created DatePicker at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(datepicker) as Box<dyn Widget>)))
}

/// `"ColorPicker"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_color_picker(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut cp = huiyu_gui_core::component::widget::color_picker::ColorPicker::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 初始颜色：value/color 属性（#RGB / #RRGGBB / #RRGGBBAA）
            if let Some(hex) = get_attr_string(component, "value")
                .or_else(|| get_attr_string(component, "color")) {
                cp.set_hex(&hex);
            }
            if let Some(sa) = get_attr_string(component, "show-alpha")
                .or_else(|| get_attr_string(component, "showAlpha")) {
                cp.show_alpha = !(sa == "false" || sa == "0");
            }
            if let Some(fmt) = get_attr_string(component, "format") {
                cp.format = match fmt.to_lowercase().as_str() {
                    "hsb" => huiyu_gui_core::component::widget::color_picker::CpFormat::Hsb,
                    "rgb" => huiyu_gui_core::component::widget::color_picker::CpFormat::Rgb,
                    _ => huiyu_gui_core::component::widget::color_picker::CpFormat::Hex,
                };
            }

            tracing::debug!("Created ColorPicker at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(cp) as Box<dyn Widget>)))
}

/// `"Cascader"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_cascader(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut cascader = huiyu_gui_core::component::widget::cascader::Cascader::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 占位文本与初始选中路径（"v1/v2/v3" 按 value 或 label 匹配；
            // 走 set_attr：数据绑定未到达时挂起 pending_path，set_nodes 后自动应用）
            if let Some(ph) = get_attr_string(component, "placeholder") {
                cascader.placeholder = ph;
            }
            if let Some(v) = get_attr_string(component, "value") {
                cascader.set_attr("value", &v);
            }

            tracing::debug!("Created Cascader at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(cascader) as Box<dyn Widget>)))
}

/// `"TreeSelect"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_tree_select(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut ts = huiyu_gui_core::component::widget::tree_select::TreeSelect::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(ph) = get_attr_string(component, "placeholder") {
                ts.placeholder = ph;
            }
            // 可搜索（搜索树下拉）：`searchable: true` / `filterable: true` 均可（口径同 Select）。
            // 展开时触发框变为搜索输入框、按 label 过滤树行。
            if let Some(v) = get_attr_bool(component, "searchable")
                .or_else(|| get_attr_bool(component, "filterable")) {
                ts.is_searchable = v;
            }
            // 初始选中集（"," 连接的叶子 value；数据绑定未到达时挂起 pending_value，set_nodes 后自动应用）
            if let Some(v) = get_attr_string(component, "value") {
                ts.set_attr("value", &v);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                ts.border_radius = r;
            }
            tracing::debug!("Created TreeSelect at ({}, {})", layout.x, layout.y);
            Some(Arc::new(Mutex::new(Box::new(ts) as Box<dyn Widget>)))
}

/// `"Select"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_select(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut select = huiyu_gui_core::component::widget::select::Select::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // 主体高度口径：DSL 显式声明了 `height`（定长 / 百分比 / match_parent）时采信
            // 布局给的盒高；写成 `wrap_content` 或干脆没写才按字号推导。缺了这一步，
            // `height: 24px` 会画成 `font-size + 20` 并把所在行顶穿。
            // 运行期 `{{height}}` 绑定重放走 `Select::set_attr`，那里另行置位。
            select.height_explicit = !matches!(
                component.attributes.get("height"),
                None | Some(AttrValue::WrapContent)
            );
            
            let mut options: Vec<huiyu_gui_core::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                if child.tag.to_lowercase() == "option" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    // 逐项可用性：`Option { label: "二线" disabled: true }` 即不可选（灰显、点不动）
                    let disabled = get_attr_bool(child, "disabled").unwrap_or(false);
                    
                    if !label.is_empty() {
                        options.push(huiyu_gui_core::component::widget::select::SelectOption::with_disabled(&label, &value, disabled));
                        tracing::debug!("Added option: label={}, value={}, disabled={}", label, value, disabled);
                    }
                }
            }
            select.set_options(options);

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                select.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                select.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                select.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                select.border_radius = border_radius;
            }
            // placeholder / font-size 是字面量属性，不经运行期绑定回填，必须在此显式读取：
            // 否则可搜索 Select 展开后搜索框只会显示内置默认「搜索...」，多选空态也只
            // 显示默认「请选择」，与 DSL 声明的文案不符。
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                select.placeholder = placeholder;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                select.font_size = font_size;
            }
            // 多选 chip 字号：缺省由组件按 `font-size - 2` 推导（比正文小一号），
            // 写了 `chip-font-size` 则以声明值为准。
            if let Some(chip_font_size) = get_attr_float(component, "chip-font-size") {
                select.chip_font_size = Some(chip_font_size);
            }
            if let Some(filterable) = get_attr_bool(component, "filterable")
                .or_else(|| get_attr_bool(component, "searchable")) {
                select.is_filterable = filterable;
            }
            if let Some(multiple) = get_attr_bool(component, "multiple") {
                select.is_multiple = multiple;
            }
            // clearable：多选已选项的整体清除按钮 + chip 上的单个 ×（默认关，需显式声明）
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                select.is_clearable = clearable;
            }
            // disabled：整个控件禁用（点了不开下拉、不聚焦），与 Input/CheckBox 同语义
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                select.is_disabled = disabled;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    select.hover_bg_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Select at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, select.options.len());
            Some(Arc::new(Mutex::new(Box::new(select) as Box<dyn Widget>)))
}

/// `"List"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_list(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut list = huiyu_gui_core::component::widget::list::List::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 字符串 id：供 WidgetFactory::with_list_by_id 命令式定位（如按索引高亮选中项）
            if let Some(id) = get_attr_string(component, "id") {
                list.id = id;
            }

            if let Some(item_count) = get_attr_float(component, "item-count") {
                list.set_item_count(item_count as usize);
            } else if let Some(item_count) = get_attr_float(component, "count") {
                list.set_item_count(item_count as usize);
            }

            if let Some(item_height) = get_attr_float(component, "item-height") {
                list.item_height = item_height;
            }
            // 行间距：行与行之间额外留出的垂直空白（行高本身不变，末行之后不留）。
            // 负值会让行互相压盖并破坏命中反算，直接忽略。
            if let Some(gap) = get_attr_float(component, "row-gap")
                && gap > 0.0 {
                    list.row_gap = gap;
                }

            // 排序 / 过滤代理：数据本身不重排，只建 view→source 映射表
            // （见 `List::rebuild_proxy`）。两个属性成对读出后一次性下发，避免「只换字段名、
            // 还没换方向」这种中间态各触发一次代理重建（连带清两次悬停态与滚动钳制）。
            // 只写 `sort-order` 不写 `sort-by` = 取消排序（没有比哪一列），与旧行为一致。
            let sort_by = get_attr_string(component, "sort-by");
            let sort_order = get_attr_string(component, "sort-order");
            if sort_by.is_some() || sort_order.is_some() {
                list.set_sort(
                    sort_by.as_deref().unwrap_or(""),
                    sort_order.as_deref().unwrap_or(""),
                );
            }
            let filter_by = get_attr_string(component, "filter-by");
            let filter_text = get_attr_string(component, "filter-text");
            if filter_by.is_some() || filter_text.is_some() {
                list.set_filter(
                    filter_by.as_deref().unwrap_or(""),
                    filter_text.as_deref().unwrap_or(""),
                );
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tracing::debug!("List background_color set to: {:?}", bg_color);
                list.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                list.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                list.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                list.border_radius = border_radius;
            }

            // 外框总开关 + `border: 1px solid #x` 简写（与 Tree/Table 同一解析）：
            // `border: false` 只关掉四周一圈（行分隔线不受影响）；简写仅在未显式写
            // border-width / border-color 时填充，二者共存时以显式单值为准。
            match component.attributes.get("border") {
                Some(AttrValue::Bool(b)) => list.show_border = Some(*b),
                Some(AttrValue::String(s)) => {
                    let v = s.trim().to_ascii_lowercase();
                    list.show_border = match v.as_str() {
                        "false" | "0" | "off" | "none" => Some(false),
                        "true" | "1" | "on" => Some(true),
                        _ => None,
                    };
                }
                Some(AttrValue::Border(w, _style, color)) => {
                    if list.border_width.is_none()
                        && let AttrValue::Number(n, _) = **w {
                            list.border_width = Some(n);
                        }
                    if list.border_color.is_none() {
                        match &**color {
                            AttrValue::Color(s) | AttrValue::String(s) => list.border_color = Some(s.clone()),
                            _ => {}
                        }
                    }
                    list.show_border = Some(true);
                }
                _ => {}
            }

            // 行分隔线：List 旧行为没有行线，故未写任何一项时保持不画（零回归）；
            // `row-line: true` 开启，只配 `row-line-color` / `row-line-width` 亦视为开启意图。
            match component.attributes.get("row-line") {
                Some(AttrValue::Bool(b)) => list.show_row_line = Some(*b),
                Some(AttrValue::String(s)) => list.show_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => list.show_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "row-line-color") {
                list.row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "row-line-width")
                && w > 0.0 {
                    list.row_line_width = Some(w);
                }

            // 空态：
            // - `empty-text: "暂无数据"` 让空数据有一行居中提示，业务不必再灌一行假数据；
            // - 旧的「无数据 + 有行模板 ⇒ 兜底画 5 行模板字面量」改为显式 `demo-when-empty: true`。
            //   那 5 行不做字段插值（`resolve_template` 在 data 为空时整段跳过），等于把 `$info`
            //   这类模板源码画给用户，故只作为文档预览开关保留，默认关。
            if let Some(v) = get_attr_string(component, "empty-text") {
                list.empty_text = v;
            }
            match component.attributes.get("demo-when-empty") {
                Some(AttrValue::Bool(b)) => list.demo_when_empty = *b,
                Some(AttrValue::String(s)) => {
                    list.demo_when_empty =
                        !matches!(s.trim().to_ascii_lowercase().as_str(), "" | "0" | "false" | "off" | "no" | "none")
                }
                Some(AttrValue::Number(n, _)) => list.demo_when_empty = *n != 0.0,
                _ => {}
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                list.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                list.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 行标签省略号/最大行数（交 List::render_label_at 的 elide_row_text 消费）。
            if let Some(v) = get_attr_string(component, "elide") {
                list.elide = v;
            }
            if let Some(n) = get_attr_float(component, "max-lines") {
                list.max_lines = n.max(0.0) as usize;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    list.hover_bg_color = Some(color.clone());
                }
            }

            if !component.clicked_attributes.is_empty()
                && let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    list.clicked_bg_color = Some(color);
                }

            for child in &component.children {
                tracing::debug!("List child tag: {}", child.tag);
                if child.tag == "ListItemLayout" {
                    tracing::debug!("Found ListItemLayout with {} children", child.children.len());
                    if let Some(inner) = child.children.first() {
                        tracing::debug!("Setting inner template: {}", inner.tag);
                        list.set_item_layout_template(inner.clone());
                    } else {
                        list.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created List at ({}, {}) size ({}, {}) with {} items, item_height={}",
                layout.x, layout.y, layout.width, layout.height, list.item_count, list.item_height);
            Some(Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)))
}

/// `"GridView"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_grid_view(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut grid = huiyu_gui_core::component::widget::grid_view::GridView::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(id) = get_attr_string(component, "id") {
                grid.id = id;
            }
            if let Some(count) = get_attr_float(component, "item-count")
                .or_else(|| get_attr_float(component, "count"))
            {
                grid.set_item_count(count.max(0.0) as usize);
            }

            // 列数两档语义（读法在 `GridView::column_count`，工厂只负责落到字段）：
            // 写了 `columns` 就说了算；只写 `min-cell-width` 则按「放得下几列」反推。
            // 非正值一律忽略——0 列会让基座直接返回空区间（整块不画），比退化成单列难查。
            if let Some(cols) = get_attr_float(component, "columns")
                && cols >= 1.0 {
                    grid.columns = cols as usize;
                }
            if let Some(w) = get_attr_float(component, "min-cell-width")
                && w > 0.0 {
                    grid.min_cell_width = w;
                }
            if let Some(w) = get_attr_float(component, "cell-width")
                && w > 0.0 {
                    grid.cell_width = w;
                }
            if let Some(h) = get_attr_float(component, "cell-height")
                && h > 0.0 {
                    grid.cell_height = h;
                }
            // 单元间距（横纵同值）：负值会让单元互相压盖并破坏命中反算，直接忽略。
            if let Some(gap) = get_attr_float(component, "cell-gap")
                && gap > 0.0 {
                    grid.cell_gap = gap;
                }

            if let Some(v) = get_attr_string(component, "scroll-easing") {
                grid.smooth_enabled = !matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "none" | "false" | "no" | "0");
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                grid.inertia_enabled = !matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "none" | "false" | "no" | "0");
            }
            // 渲染档位（`delegate-mode`）：只有显式写 `widgets` 才进真实件档，缺省与非法取值一律
            // 留在自绘档——反向默认（写了别的东西就当 widgets）会让存量页面在无人改 DSL 的情况下
            // 换一条渲染路径，那是不可接受的回归面。判据落在字段上而非各处重读属性字符串。
            if get_attr_string(component, "delegate-mode")
                .map(|s| s.trim().to_ascii_lowercase())
                .as_deref()
                == Some("widgets")
            {
                grid.set_delegate_mode(huiyu_gui_core::component::widget::grid_view::DelegateMode::Widgets);
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                grid.background_color = Some(bg_color);
            }
            if let Some(bg) = get_attr_string(component, "cell-background-color") {
                grid.cell_bg_color = Some(bg);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                grid.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                grid.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                grid.border_radius = border_radius;
            }

            // `border: false` / `border: 1px solid #x` 简写（与 List/Tree/Table 同一解析）。
            match component.attributes.get("border") {
                Some(AttrValue::Bool(b)) => grid.show_border = Some(*b),
                Some(AttrValue::String(s)) => {
                    let v = s.trim().to_ascii_lowercase();
                    grid.show_border = match v.as_str() {
                        "false" | "0" | "off" | "none" => Some(false),
                        "true" | "1" | "on" => Some(true),
                        _ => None,
                    };
                }
                Some(AttrValue::Border(w, _style, color)) => {
                    if grid.border_width.is_none()
                        && let AttrValue::Number(n, _) = **w {
                            grid.border_width = Some(n);
                        }
                    if grid.border_color.is_none() {
                        match &**color {
                            AttrValue::Color(s) | AttrValue::String(s) => grid.border_color = Some(s.clone()),
                            _ => {}
                        }
                    }
                    grid.show_border = Some(true);
                }
                _ => {}
            }

            // 单元委托模板：与 List 的 `ListItemLayout` 同规矩——有内层子节点就取内层，
            // 只有 `GridItemLayout` 自身时把它当模板（`GridItemLayout { Label; }` 与
            // `GridItemLayout { VLayout { Label; Image; } }` 两种写法都成立）。
            for child in &component.children {
                if child.tag == "GridItemLayout" {
                    if let Some(inner) = child.children.first() {
                        grid.set_delegate_template(inner.clone());
                    } else {
                        grid.set_delegate_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created GridView at ({}, {}) size ({}, {}) with {} cells, columns={}",
                layout.x, layout.y, layout.width, layout.height, grid.item_count, grid.columns);
            Some(Arc::new(Mutex::new(Box::new(grid) as Box<dyn Widget>)))
}

/// `"Tree"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_tree(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut tree = huiyu_gui_core::component::widget::tree::Tree::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 字符串 id：供 WidgetFactory::with_tree_by_id 命令式定位（初始化展开/勾选等）
            if let Some(id) = get_attr_string(component, "id") {
                tree.id = id;
            }

            if let Some(row_height) = get_attr_float(component, "row-height") {
                tree.row_height = row_height;
            }
            if let Some(indent) = get_attr_float(component, "indent-width") {
                tree.indent_width = indent;
            }

            // 断言类开关属性：`checkable: true`、`checkable: "false"`、`checkable: 0` 三种写法都认
            let flag = |name: &str| -> Option<bool> {
                match component.attributes.get(name) {
                    Some(AttrValue::Bool(b)) => Some(*b),
                    Some(AttrValue::String(s)) => Some(!matches!(
                        s.trim().to_ascii_lowercase().as_str(),
                        "0" | "false" | "off" | "no" | "none"
                    )),
                    Some(AttrValue::Number(n, _)) => Some(*n != 0.0),
                    _ => None,
                }
            };
            // 取值类属性折文本：`default-selected: 3` 这种裸数字写法也要能按 key 命中
            let text = |name: &str| -> Option<String> {
                match component.attributes.get(name) {
                    Some(AttrValue::String(s)) | Some(AttrValue::Color(s)) => Some(s.clone()),
                    Some(AttrValue::Number(n, _)) => Some(format!("{}", n)),
                    Some(AttrValue::Bool(b)) => Some(b.to_string()),
                    _ => None,
                }
            };

            // 复选框显隐：`checkable`（历史名）与 `show-checkbox`（Element Plus 口径）等价
            if let Some(v) = flag("checkable").or_else(|| flag("show-checkbox")) {
                tree.checkable = v;
            }
            // advice #45：DSL `auto-icon: false` 此前建件臂未解析，Tree 仍按数据 `icon`
            // 字段隐式绘制一份图标，与 TreeItemLayout 模板里自绘的 `Image { src: "{{icon}}" }`
            // 重叠成双图标。此处补齐建件期解析（与 `Tree::set_attr("auto-icon", ..)` 同口径）。
            if let Some(v) = flag("auto-icon") {
                tree.auto_icon = v;
            }

            // 增强：`drop-into: true` 让根层源也可放入节点内部（改父子）；
            // 不写即保持旧的「根层只做同级换序 + 回写绑定模型」手感。
            if let Some(v) = flag("drop-into") {
                tree.drop_into = v;
            }

            // 初始展开/选中/勾选（数据首次到达时应用一次，见 Tree::apply_defaults）
            if let Some(v) = flag("default-expand-all") {
                tree.default_expand_all = v;
            }
            if let Some(level) = get_attr_float(component, "default-expand-level") {
                tree.default_expand_level = level.max(0.0) as usize;
            }
            if let Some(spec) = text("default-expanded") {
                tree.default_expanded_paths = huiyu_gui_core::component::widget::tree::Tree::parse_path_list(&spec);
            }
            if let Some(v) = text("default-selected") {
                let v = v.trim();
                tree.default_selected = if v.is_empty() { None } else { Some(v.to_string()) };
            }
            if let Some(v) = text("default-checked") {
                tree.default_checked_keys = huiyu_gui_core::component::widget::tree::Tree::parse_key_list(&v);
            }

            // searchable: 是否可搜索过滤（实际关键词经 set_search_keyword 命令式接入）
            if let Some(AttrValue::Bool(v)) = component.attributes.get("searchable") {
                tree.searchable = *v;
            } else if let Some(AttrValue::String(v)) = component.attributes.get("searchable") {
                tree.searchable = v == "true" || v == "1";
            } else if let Some(AttrValue::Number(v, _)) = component.attributes.get("searchable") {
                tree.searchable = *v != 0.0;
            }

            // 搜索额外字段清单 `search-fields: "name,org_code"`（逗号切分、trim、跳空）。
            // 空 ⇒ rebuild_filter 只看 display_value + key（逐字等于改造前）；非空 ⇒ 追加 get_value 命中。
            if let Some(spec) = text("search-fields") {
                tree.search_fields = huiyu_gui_core::component::widget::tree::Tree::parse_key_list(&spec);
            }

            // 可绑定搜索关键词——与 List 的 `filter-text` 同名（`search-keyword` 为别名），
            // 写进 DSL 就能直接过滤，不必再挂一个 `@input` 回调 + 全局寻址；关键词非空且未写
            // `searchable` 时由 `set_search_keyword` 自动打开开关（不再出现「框能打字、树一动不动」）。
            if let Some(kw) = text("filter-text").or_else(|| text("search-keyword")) {
                tree.set_search_keyword(&kw);
            }
            // key() 是否参与匹配（默认 true=存量口径；数字内部 id 的树建议写 false）。
            if let Some(v) = flag("search-match-key") {
                tree.set_search_match_key(v);
            }

            // 默认值重放开关。默认 false ⇒ 保持既有「应用一次即冻结」语义；
            // true ⇒ set_data 每次重放 default-expand-* / default-selected / default-checked。
            if let Some(v) = flag("reapply-defaults") {
                tree.reapply_defaults = v;
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tree.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tree.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tree.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tree.border_radius = border_radius;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                tree.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                tree.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 支持 `border: 1px solid #x` 简写：与 Layout 一致解析，避免简写在 Tree 上被忽略。
            // 仅当未显式写 border-width/border-color 时才用简写填充，二者共存时以显式单值为准。
            if tree.border_width.is_none() && tree.border_color.is_none()
                && let Some(AttrValue::Border(w, _style, color)) = component.attributes.get("border") {
                    if let AttrValue::Number(n, _) = **w {
                        tree.border_width = Some(n);
                    }
                    match &**color {
                        AttrValue::Color(s) | AttrValue::String(s) => tree.border_color = Some(s.clone()),
                        _ => {}
                    }
                }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    tree.hover_bg_color = Some(color.clone());
                }
            }

            if !component.clicked_attributes.is_empty()
                && let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    tree.clicked_bg_color = Some(color);
                }

            // 从 TreeItemLayout 子节点提取模板
            for child in &component.children {
                if child.tag == "TreeItemLayout" {
                    if let Some(inner) = child.children.first() {
                        tree.set_item_layout_template(inner.clone());
                    } else {
                        tree.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created Tree at ({}, {}) size ({}, {}), row_height={}, indent={}",
                layout.x, layout.y, layout.width, layout.height, tree.row_height, tree.indent_width);
            Some(Arc::new(Mutex::new(Box::new(tree) as Box<dyn Widget>)))
}

/// `"Table"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_table(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut table = huiyu_gui_core::component::widget::table::Table::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 设置行高
            if let Some(row_height) = get_attr_float(component, "row-height") {
                table.row_height = row_height;
            }
            // 行间距：行与行之间额外留出的垂直空白（行高本身不变，末行之后不留）。
            // 负值会让行互相压盖并破坏命中反算，直接忽略。
            if let Some(gap) = get_attr_float(component, "row-gap")
                && gap > 0.0 {
                    table.row_gap = gap;
                }
            if let Some(header_height) = get_attr_float(component, "header-height") {
                table.header_height = header_height;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开，双轴共用）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                table.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                table.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 行拖开关：`row-draggable: false` 仅保留表头列拖换序 / 列宽拖拽，
            // 不让数据行拖出「整行宽度的快照幽灵」盖住其他面板（默认 true，零回归）。
            // 与 `selectable` 同口径覆盖 Bool / Number / String 三种 DSL 字面量。
            match component.attributes.get("row-draggable") {
                Some(AttrValue::Bool(b)) => table.row_draggable = *b,
                Some(AttrValue::Number(n, _)) => table.row_draggable = *n != 0.0,
                Some(AttrValue::String(s)) => {
                    let t = s.trim().to_ascii_lowercase();
                    table.row_draggable = !matches!(t.as_str(), "false" | "0" | "off" | "no");
                }
                _ => {}
            }

            // 单元格合并：`span-method: "注册名"`，名字对应 register_table_span_method 登记的纯函数
            if let Some(name) = get_attr_string(component, "span-method") {
                table.span_method = Some(name);
            }

            // 首列复选框选择列：`selectable: true` 启用行勾选 + 表头全选；`checkbox-width` 自定义选择列宽。
            // 必须在 balance_column_widths 之前设置，列宽自适应才能扣除 gutter。
            match component.attributes.get("selectable") {
                Some(AttrValue::Bool(b)) => table.selectable = *b,
                Some(AttrValue::String(s)) => table.selectable = s != "false" && s != "0",
                _ => {}
            }
            if let Some(cw) = get_attr_float(component, "checkbox-width")
                && cw > 0.0 {
                    table.checkbox_width = cw;
                }

            // 设置样式属性（与 Tree 一致的模式）
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                table.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                table.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                table.border_width = Some(border_width);
            }
            if let Some(hover_bg) = get_attr_string(component, "hover-bg-color") {
                table.hover_bg_color = Some(hover_bg);
            }

            // 行分隔线：未写时默认开启。`row-line: false` 关闭；`row-line-color` / `row-line-width` 自定义样式。
            // 显式写过本开关即视为「要画这族线」，不再强制要求同时配 `border-color`。
            match component.attributes.get("row-line") {
                Some(AttrValue::Bool(b)) => table.show_row_line = Some(*b),
                Some(AttrValue::String(s)) => table.show_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.show_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "row-line-color") {
                table.row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "row-line-width")
                && w > 0.0 {
                    table.row_line_width = Some(w);
                }

            // 列分隔线：未写时默认关闭。`column-line: true` 开启；`column-line-color` / `column-line-width` 自定义样式。
            match component.attributes.get("column-line") {
                Some(AttrValue::Bool(b)) => table.show_column_line = Some(*b),
                Some(AttrValue::String(s)) => table.show_column_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.show_column_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "column-line-color") {
                table.column_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "column-line-width")
                && w > 0.0 {
                    table.column_line_width = Some(w);
                }

            // 锁定带边界线：默认关闭。`fixed-column-line: true` 在左锁带右缘/右锁带左缘各画一条
            // 竖线，位置取固定几何不随横滚；颜色/宽度未写时继承 column-line* → border-color → 主题。
            match component.attributes.get("fixed-column-line") {
                Some(AttrValue::Bool(b)) => table.show_fixed_column_line = Some(*b),
                Some(AttrValue::String(s)) => table.show_fixed_column_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.show_fixed_column_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "fixed-column-line-color") {
                table.fixed_column_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "fixed-column-line-width")
                && w > 0.0 {
                    table.fixed_column_line_width = Some(w);
                }

            // 表头行线 / 列线：与表体同名的两族各自独立，不写则继承表体同族开关与样式。
            // 典型用法：表头要网格、表体只要横线 → `column-line: false` + `header-column-line: true`；
            // 只要内线不要外框 → `border: false` + `column-line-color: #e4e7ed`。
            match component.attributes.get("header-row-line") {
                Some(AttrValue::Bool(b)) => table.header_row_line = Some(*b),
                Some(AttrValue::String(s)) => table.header_row_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.header_row_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "header-row-line-color") {
                table.header_row_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "header-row-line-width")
                && w > 0.0 {
                    table.header_row_line_width = Some(w);
                }
            match component.attributes.get("header-column-line") {
                Some(AttrValue::Bool(b)) => table.header_column_line = Some(*b),
                Some(AttrValue::String(s)) => table.header_column_line = Some(s != "false" && s != "0"),
                Some(AttrValue::Number(n, _)) => table.header_column_line = Some(*n != 0.0),
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "header-column-line-color") {
                table.header_column_line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "header-column-line-width")
                && w > 0.0 {
                    table.header_column_line_width = Some(w);
                }

            // 外框开关：`border: false` 只关掉四周一圈（内线仍按各自配置画），
            // `border: true` 即便没写 `border-color`/`border-width` 也按主题色画一圈；
            // `border: 1px solid #ccc` 简写同 Tree：仅在未显式写单值时填充。
            match component.attributes.get("border") {
                Some(AttrValue::Bool(b)) => table.show_border = Some(*b),
                Some(AttrValue::String(s)) => {
                    let v = s.trim().to_ascii_lowercase();
                    table.show_border = match v.as_str() {
                        "false" | "0" | "off" | "none" => Some(false),
                        "true" | "1" | "on" => Some(true),
                        _ => None,
                    };
                }
                Some(AttrValue::Border(w, _style, color)) => {
                    if table.border_width.is_none()
                        && let AttrValue::Number(n, _) = **w {
                            table.border_width = Some(n);
                        }
                    if table.border_color.is_none() {
                        match &**color {
                            AttrValue::Color(s) | AttrValue::String(s) => table.border_color = Some(s.clone()),
                            _ => {}
                        }
                    }
                    table.show_border = Some(true);
                }
                _ => {}
            }

            // 单行颜色直写（免注册回调）：`row-bg-color: "2=#FFF7E6, u1004=#F0F9EB"`，
            // 选择子可为可见行下标或行 `key()`；与 `row-style` 回调并存（回调字段优先，缺的由此补齐）。
            if let Some(spec) = get_attr_string(component, "row-bg-color") {
                for (sel, color) in huiyu_gui_core::component::widget::table::Table::parse_row_color_spec(&spec) {
                    table.set_row_bg_color(&sel, Some(&color));
                }
            }
            if let Some(spec) = get_attr_string(component, "row-text-color") {
                for (sel, color) in huiyu_gui_core::component::widget::table::Table::parse_row_color_spec(&spec) {
                    table.set_row_text_color(&sel, Some(&color));
                }
            }

            // Table 的选中（锁定）行背景：来自 `:clicked { background-color }` 伪类。
            if !component.clicked_attributes.is_empty()
                && let Some(color) = pseudo_color(&component.clicked_attributes, "background-color") {
                    table.clicked_bg_color = Some(color);
                }

            // 首屏选中行：`selected-row: 2` / `selected-row: none`，
            // 亦可绑 `selected-row: {{rel_child_index}}`（运行期走 `Table::set_attr`）。
            // 构建期行数据多半还没推下（`data` 经 RE-SYNC/绑定重放），故走 `apply_selected_row`
            // 照写下标、不做越界过滤——渲染按 `selected_row == Some(row_idx)` 比对，越界自然不画，
            // 行集到位即自动亮起，业务不必再自己铺一条选中条。
            match component.attributes.get("selected-row") {
                Some(AttrValue::String(s)) => {
                    table.apply_selected_row(s);
                }
                Some(AttrValue::Number(n, _)) => {
                    table.apply_selected_row(&n.to_string());
                }
                _ => {}
            }

            // 表级 editable：为 true 时，让所有列都变为可编辑（与列级 editable 取或）
            let table_editable = match component.attributes.get("editable") {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => *n != 0.0,
                _ => false,
            };

            // 表头配色：可选，未指定时渲染回退主题色（与本次改动前行为一致）
            if let Some(AttrValue::String(s)) = component.attributes.get("header-bg-color") {
                table.header_bg_color = Some(s.clone());
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("header-text-color") {
                table.header_text_color = Some(s.clone());
            }

            // 斑马纹（隔行底纹）：`stripe: true` 开启；`stripe-bg-color` 自定义条纹色（缺省按主题自动取档）。
            match component.attributes.get("stripe") {
                Some(AttrValue::Bool(b)) => table.stripe = *b,
                Some(AttrValue::String(s)) => table.stripe = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.stripe = *n != 0.0,
                _ => {}
            }
            if let Some(c) = get_attr_string(component, "stripe-bg-color") {
                table.stripe_bg_color = Some(c);
            }

            // 单行自定义样式：`row-style: "注册名"` 对应 register_table_row_style 登记的回调
            if let Some(name) = get_attr_string(component, "row-style") {
                table.set_row_style(Some(name));
            }

            // 单元格省略号/最大行数（交 Table::fit_text 消费）。
            if let Some(v) = get_attr_string(component, "elide") {
                table.elide = v;
            }
            if let Some(n) = get_attr_float(component, "max-lines") {
                // 走 setter 而非直接赋值——它会把 `row_height` 抬到容得下的高度，
                // 否则从第 2 行起会被行带裁掉（开关看起来没生效）。
                table.set_max_lines(n.max(0.0) as usize);
            }

            // 列宽拖拽开关：`column-resizable: false` 关闭（默认开启）
            let table_resizable = match component.attributes.get("column-resizable") {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => *n != 0.0,
                _ => true,
            };
            table.columns_resizable = table_resizable;

            // 树形表格：`tree: true` 开启；`expand-all: true` 默认展开全部节点
            match component.attributes.get("tree") {
                Some(AttrValue::Bool(b)) => table.tree_enabled = *b,
                Some(AttrValue::String(s)) => table.tree_enabled = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.tree_enabled = *n != 0.0,
                _ => {}
            }
            match component.attributes.get("expand-all") {
                Some(AttrValue::Bool(b)) => table.tree_default_expand_all = *b,
                Some(AttrValue::String(s)) => table.tree_default_expand_all = s != "false" && s != "0",
                Some(AttrValue::Number(n, _)) => table.tree_default_expand_all = *n != 0.0,
                _ => {}
            }

            // 解析列定义和行模板
            //
            // 多级表头：`Column` 内再嵌 `Column`/`TableColumnLayout` 时，外层只贡献表头
            // 分组标题（写入叶子的 header_chain），不产出列；不含列子节点的 `Column`
            // 才是叶子列，其子节点（Label/Button/Image 等）作为该列的单元格模板。

            // 逐层解析列（递归展开嵌套表头分组，按声明顺序产出叶子列）。
            fn parse_table_columns(
                nodes: &[Component],
                prefix: &[String],
                table_editable: bool,
                table_resizable: bool,
                out: &mut Vec<huiyu_gui_core::component::widget::table::TableColumn>,
            ) {
                use huiyu_gui_core::component::widget::table::{FixedColumn, TableColumn};
                for child in nodes {
                    if child.tag != "TableColumnLayout" && child.tag != "Column" {
                        continue;
                    }
                    let field = child.attributes.get("field")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let title = child.attributes.get("title")
                        .or(child.attributes.get("header"))
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();

                    // 含列子节点 → 表头分组：压入标题链后递归，不产出列。
                    if child.children.iter().any(|c| c.tag == "Column" || c.tag == "TableColumnLayout") {
                        let mut next = prefix.to_vec();
                        if !title.is_empty() {
                            next.push(title.clone());
                        }
                        parse_table_columns(&child.children, &next, table_editable, table_resizable, out);
                        continue;
                    }

                    let width = child.attributes.get("width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        })
                        .unwrap_or(100.0);
                    let editable = child.attributes.get("editable")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<bool>().ok(),
                            AttrValue::Number(n, _) => Some(*n != 0.0),
                            AttrValue::Bool(b) => Some(*b),
                            _ => None,
                        })
                        .unwrap_or(false) || table_editable;
                    // 锁定列：`fixed: "left" | "right"`，`fixed: true` 等同 left（对齐 Element UI）
                    let fixed = match child.attributes.get("fixed") {
                        Some(AttrValue::String(s)) => match s.as_str() {
                            "right" => FixedColumn::Right,
                            "left" | "true" | "1" => FixedColumn::Left,
                            _ => FixedColumn::None,
                        },
                        Some(AttrValue::Bool(b)) => if *b { FixedColumn::Left } else { FixedColumn::None },
                        Some(AttrValue::Number(n, _)) => if *n != 0.0 { FixedColumn::Left } else { FixedColumn::None },
                        _ => FixedColumn::None,
                    };
                    // 列宽约束：`min-width` 拖拽下限（默认 40），`max-width` 拖拽上限（缺省不限）
                    let min_width = child.attributes.get("min-width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        })
                        .unwrap_or(40.0);
                    let max_width = child.attributes.get("max-width")
                        .and_then(|v| match v {
                            AttrValue::String(s) => s.parse::<f32>().ok(),
                            AttrValue::Number(n, _) => Some(*n),
                            _ => None,
                        });
                    // `resizable: false` 禁止拖拽本列宽度（缺省跟随表级 column-resizable）
                    let resizable = match child.attributes.get("resizable") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => s != "false" && s != "0",
                        Some(AttrValue::Number(n, _)) => *n != 0.0,
                        _ => table_resizable,
                    };

                    // 列级表头配色：`header-text-color` / `header-bg-color`（覆盖表级同名属性，未声明回退表级）
                    let col_header_text = child.attributes.get("header-text-color")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        });
                    let col_header_bg = child.attributes.get("header-bg-color")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        });

                    // 表头标题链：祖先分组标题 + 本列标题
                    let mut chain = prefix.to_vec();
                    chain.push(title.clone());

                    out.push(
                        TableColumn::new(&field, &title, width)
                            .with_editable(editable)
                            .with_template(child.children.clone())
                            .with_fixed(fixed)
                            .with_header_chain(chain)
                            .with_header_colors(col_header_text, col_header_bg)
                            .with_width_range(min_width, max_width)
                            .with_resizable(resizable),
                    );
                }
            }

            let base_header_h = table.header_height;
            let mut parsed_columns: Vec<huiyu_gui_core::component::widget::table::TableColumn> = Vec::new();
            parse_table_columns(
                &component.children,
                &[],
                table_editable,
                table_resizable,
                &mut parsed_columns,
            );
            for col in parsed_columns {
                table.push_column(col);
            }
            // 多级表头：`header-height` 视作**单层**高度，按层数放大为表头总高。
            let col_depth = table.header_depth();
            if col_depth > 1 {
                table.header_height = base_header_h * col_depth as f32;
            }

            // 行模板（类似 TreeItemLayout）
            for child in &component.children {
                if child.tag == "TableRowLayout"
                    && let Some(first_child) = child.children.first() {
                        table.set_row_layout_template(first_child.clone());
                    }
            }

            // 列宽自适应填充：若各列固定宽度之和小于表格实际宽度，按比例铺满容器，避免右侧空白。
            table.balance_column_widths(layout.width);

            tracing::debug!("Created Table at ({}, {}) size ({}, {}), row_height={}, header_height={}",
                layout.x, layout.y, layout.width, layout.height, table.row_height, table.header_height);
            Some(Arc::new(Mutex::new(Box::new(table) as Box<dyn Widget>)))
}

/// `"Pagination"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_pagination(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::pagination::Pagination;
            let mut pg = Pagination::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 36.0 });
            // 数字/布尔/字符串属性统一转为文本走 set_attr（与运行时数据绑定同一解析入口）
            let attr_text = |v: &AttrValue| -> Option<String> {
                match v {
                    AttrValue::Number(n, _) => Some(format!("{}", *n as i64)),
                    AttrValue::Bool(b) => Some(if *b { "true".to_string() } else { "false".to_string() }),
                    AttrValue::String(s) | AttrValue::Color(s) => Some(s.clone()),
                    _ => None,
                }
            };
            for key in ["total", "page-size", "current", "pager-count", "page-size-options",
                "show-total", "show-first", "show-last", "show-prev", "show-next",
                "show-jumper", "show-size-changer", "size-mode", "background-color", "h-align", "h_align"] {
                if let Some(v) = component.attributes.get(key).and_then(attr_text) {
                    pg.set_attr(key, &v);
                }
            }
            tracing::debug!("Created Pagination total={} page_size={} current={}", pg.total, pg.page_size, pg.current);
            Some(Arc::new(Mutex::new(Box::new(pg) as Box<dyn Widget>)))
}
