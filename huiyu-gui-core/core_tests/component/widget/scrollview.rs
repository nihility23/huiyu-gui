/// 单测用的铺底消除开关覆写：0=按环境变量，1=强制启用，2=强制禁用。
///
/// 正确性测试必须能在同一进程里只切换这一项做逐像素对照，不能依赖进程级 OnceLock
/// 的环境变量（先到先得、无法回退，用例之间还会互相污染）。
#[cfg(test)]
static CHILD_COAT_TEST_OVERRIDE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
#[cfg(test)]
thread_local! {
    static CHILD_COAT_STATS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
/// 单测：读取并清零 [`CHILD_COAT_STATS`]，返回（省掉铺底次数, 照常铺底次数）。
#[cfg(test)]
pub(crate) fn child_coat_take_stats() -> (u64, u64) {
    let v = CHILD_COAT_STATS.with(|c| c.replace(0));
    (v & 0xFFFF_FFFF, v >> 32)
}
#[cfg(test)]
mod scrollbar_attach_tests {
    use super::*;

    fn sv(x: f32, y: f32, w: f32, h: f32, viewport: f32) -> ScrollView {
        let mut s = ScrollView::new(x, y, w, h);
        s.viewport_width = viewport;
        s
    }

    /// 只有真正贴到窗口右缘的容器才允许把滚动条独占列“外挂”到窗口右缘。
    /// 回归场景：设计器工作台的预览插槽（非最右列 / 被收起成 0px）也被 registry 告知
    /// viewport_width，无条件外挂会在窗口右缘铺出一条不属于本容器的浅色竖带并闪烁。
    #[test]
    fn only_edge_touching_scrollview_attaches_to_window_right() {
        // 整页最外层：match_parent 且右缘对齐窗口 → 外挂窗口右缘（原行为不变）
        let page = sv(48.0, 0.0, 1232.0, 800.0, 1280.0);
        assert_eq!(page.scrollbar_base_x(), 1280.0);

        // 非最右列（右侧还有 300px 面板）→ 回退自身右缘，不得侵占窗口右缘像素
        let inner = sv(240.0, 0.0, 500.0, 800.0, 1280.0);
        assert_eq!(inner.scrollbar_base_x(), 740.0);

        // 被收起成 0px 宽的面板 → 同样回退自身右缘（而不是跳到窗口右缘）
        let collapsed = sv(1280.0, 0.0, 0.0, 800.0, 1280.0);
        assert_eq!(collapsed.scrollbar_base_x(), 1280.0);
        let collapsed_left = sv(960.0, 0.0, 0.0, 800.0, 1280.0);
        assert_eq!(collapsed_left.scrollbar_base_x(), 960.0);

        // 未告知视口宽（嵌套内层模板件）→ 始终用自身右缘
        let nested = sv(100.0, 50.0, 200.0, 300.0, 0.0);
        assert_eq!(nested.scrollbar_base_x(), 300.0);
    }

    /// 退化几何的容器不得绘制滚动条独占列（宽或高为 0 时整列跳过）。
    /// 本用例以签名一致性作代理断言：独占列基线落在容器外时，铺色矩形会越出自身矩形。
    #[test]
    fn degenerate_geometry_column_stays_inside_self_rect() {
        let collapsed = sv(960.0, 0.0, 0.0, 800.0, 1280.0);
        let col_x = collapsed.scrollbar_base_x() - SCROLLBAR_W;
        // 修复前：col_x = 1270 落在容器 [960, 960] 之外，画出无主竖带
        assert!(col_x >= collapsed.x - SCROLLBAR_W);
        assert!(col_x <= collapsed.x + collapsed.width);
    }

    /// 网格点阵铺法：起点 (0,0) 也落点（同 CSS `background-size` 平铺），且点不越内容区。
    #[test]
    fn grid_dots_tile_from_origin_and_stay_inside() {
        // 100×50 区域、24 间距：x = 0,24,48,72,96（共 5）× y = 0,24,48（共 3，48+2 恰贴下边界）
        let dots = grid_dots(100.0, 50.0, 24.0);
        assert_eq!(dots.len(), 5 * 3, "{dots:?}");
        assert!(dots.contains(&(0.0, 0.0)), "起点必须落点");
        for (x, y) in &dots {
            assert!(*x + GRID_DOT_PX <= 100.0 && *y + GRID_DOT_PX <= 50.0, "点越出内容区: {x},{y}");
        }
    }

    /// 关闭态与异常参数不得产生图元（`grid-size <= 0` 即未启用网格）。
    #[test]
    fn grid_dots_empty_when_disabled_or_degenerate() {
        assert!(grid_dots(500.0, 500.0, 0.0).is_empty());
        assert!(grid_dots(500.0, 500.0, -8.0).is_empty());
        assert!(grid_dots(0.0, 500.0, 24.0).is_empty());
        assert!(grid_dots(500.0, 1.0, 24.0).is_empty(), "高度装不下一个点则整层不画");
    }

    /// 亚像素间距保护：点数趋近无穷时直接舍弃（宁可不画网格，不可把渲染器打满）。
    #[test]
    fn grid_dots_guard_subpixel_step() {
        assert!(grid_dots(1000.0, 1000.0, 0.01).is_empty());
        // 合理间距下照常出点
        assert!(!grid_dots(1000.0, 1000.0, 24.0).is_empty());
    }
}
#[cfg(test)]
mod scroll_animator_tests {
    use super::*;

    /// 程序化跳转：渐进开时转入 Follow 追及且**不携带惯性初速**（不会滑过目标）。
    #[test]
    fn jump_to_enters_follow_without_fling_velocity() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow), "渐进开 → 交由逐帧 step");
        assert!(a.is_active());
        assert_eq!(a.target, 60.0);
        // 目标不会因残留速度被推过上限
        for _ in 0..400 {
            a.step(0.0, 100.0, true, true);
        }
        assert_eq!(a.target, 60.0, "清速后惯性不得推靶");
    }

    /// 连发同一位置：追及未完成时为空操作，**不得把未落位的 offset 硬贴到目标上**。
    #[test]
    fn jump_to_repeated_target_is_noop_while_following() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow));
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0 + SCROLL_SETTLE_EPS - 0.1, true), ScrollJump::Noop), "重复定位到同一目标");
        assert!(a.is_active(), "追及未完成，动画应保持");
        assert_eq!(a.target, 60.0, "空操作不得改写已在跑的动画目标");
    }

    /// 跳回当前 offset：即使旧追及仍在跑也应就地收敛（语义为「停在这里」而非继续追旧目标）。
    #[test]
    fn jump_to_current_offset_settles_running_follow() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow));
        assert!(matches!(a.jump_to(10.0, 100.0, 10.0, true), ScrollJump::Settle));
        assert!(!a.is_active());
        assert_eq!(a.target, 10.0);
    }

    /// 渐进关→立即落位；目标越界钳进 [0,max]；已在目标上也不启动动画。
    #[test]
    fn jump_to_snaps_when_easing_off_and_clamps_target() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, false), ScrollJump::Settle));
        assert_eq!(a.target, 60.0);
        assert!(!a.is_active());
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, false), ScrollJump::Settle), "已在目标上仍走贴位分支");
        assert!(matches!(a.jump_to(60.0, 100.0, 99999.0, true), ScrollJump::Follow), "越界钳到 max 后因差值够大而转入 Follow");
        assert_eq!(a.target, 100.0);
        assert!(a.is_active());
    }

    /// 内容刚过一屏时滑块不得撑满轨道：标准比例 `视口/内容 × 轨道` 此时逼近 1，
    /// usable（轨道-滑块）缩到几十像素，1:1 拖拽挪一点就冲顶/到底——即"拖不动"。
    /// 钉住封顶到 1/4，且绘制几何、拖拽映射、点击跳页共用同一 `scrollbar_geometry`。
    #[test]
    fn thumb_capped_when_content_barely_overflows() {
        let mut s = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        s.viewport_width = 300.0;
        let content_h = s.height; // 200
        let track_h = content_h - 4.0; // 196
        // 内容只比视口多 20px：原比例 200/220×196≈178（占轨道 91%），封顶后 49
        s.content_total_height.set(content_h + 20.0);
        let (_x, _thumb_y, thumb_h, th) = s.scrollbar_geometry().expect("溢出应画条");
        assert_eq!(th, track_h);
        assert!((thumb_h - track_h * SCROLLBAR_THUMB_MAX_RATIO).abs() < 0.01,
            "刚过一屏封顶到轨道 1/4，实际 {thumb_h}");
        assert!(track_h - thumb_h >= track_h * 0.7, "可拖行程须充足");

        // 内容远超一屏：原比例低于上限，不被封顶截断
        s.content_total_height.set(content_h * 20.0);
        let (_, _, long_thumb, _) = s.scrollbar_geometry().unwrap();
        let proportional = (content_h / (content_h * 20.0) * track_h).max(20.0);
        assert!((long_thumb - proportional).abs() < 0.01, "长内容保留原比例，实际 {long_thumb}");

        // 拖拽映射用同一几何：滑块行程末端正好落在 max_scroll
        s.content_total_height.set(content_h + 20.0);
        let (_, thumb_y, th_h, _) = s.scrollbar_geometry().unwrap();
        let track_y = s.y + 2.0;
        let usable = track_h - th_h;
        s.is_thumb_dragging = true;
        s.thumb_drag_grab_offset = 0.0;
        s.handle_thumb_drag(track_y + usable); // 拖到行程底
        assert!((s.scroll_offset - 20.0).abs() < 0.01, "拖到底=max_scroll(20)，实际 {}", s.scroll_offset);
        // 封顶后 thumb 仍在轨道内、起点与几何一致
        assert!(thumb_y >= track_y && thumb_y + th_h <= track_y + track_h + 0.01);
    }
}
/// **滚动容器内 VLayout 的 padding-* / space / hidden 口径**：与主布局引擎、行模板同一套规则
/// （`layout_util` 单一实现）。
///
/// 回归点：`collect_all_widgets` 的 VLayout 分支曾手写一份累加逻辑——`padding-left/top/...`
/// 被整体忽略、gap 按含 hidden 的子件数算。表现为同一份 .ui 声明在顶层容器里生效、在滚动
/// 容器内静默失效，且隐藏项会在兄弟之间留出一个空 gap。
#[cfg(test)]
mod vlayout_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn label(id: u64, height: f32) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("height".to_string(), px(height));
        c
    }

    #[test]
    fn padding_space_and_hidden_use_the_shared_rules() {
        // 300x200 内容区：VLayout padding 8/12/4/6 + space 10，中间夹一个 hidden 子件。
        let mut hidden = label(8102, 50.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut root = Component::new("VLayout".to_string());
        root.id = 8100;
        root.attributes.insert("space".to_string(), px(10.0));
        root.attributes.insert("padding-left".to_string(), px(8.0));
        root.attributes.insert("padding-top".to_string(), px(12.0));
        root.attributes.insert("padding-right".to_string(), px(4.0));
        root.attributes.insert("padding-bottom".to_string(), px(6.0));
        root.children.push(label(8101, 40.0));
        root.children.push(hidden);
        root.children.push(label(8103, 30.0));

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));

        let first = sv.find_widget_by_id(8101).expect("首个可见 Label 应已建件");
        let (fx, fy) = first.lock().unwrap().get_position();
        let (fw, _fh) = first.lock().unwrap().get_size();
        assert_eq!((fx, fy), (8.0, 12.0), "内容盒起点 = padding-left / padding-top");
        // 本例内容未溢出、无垂直滚动条：内容区铺满 300px，不预留滚动条列：300 - 8 - 4 = 288
        assert_eq!(fw, 300.0 - 8.0 - 4.0, "无滚动条时内容盒宽 = 全宽 - padding-left - padding-right");

        let third = sv.find_widget_by_id(8103).expect("第三个 Label 应已建件");
        let (_, ty) = third.lock().unwrap().get_position();
        assert_eq!(ty, 62.0, "12 + 40 + space(10)：hidden 兄弟既不占位也不占 gap");
        assert!(sv.find_widget_by_id(8102).is_none(), "hidden 子件不应建件");
    }

    /// 仅当垂直滚动条实际可见时才让出右侧 SCROLLBAR_W 独占列；
    /// 无滚动条时内容顶格铺满整个视口宽度，且内容增减切换时两态可来回翻转。
    #[test]
    fn scrollbar_column_reserved_only_when_vertical_scrollbar_visible() {
        fn make_template(rows: usize) -> Component {
            let mut root = Component::new("VLayout".to_string());
            root.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
            root.attributes.insert("height".to_string(), AttrValue::String("wrap_content".to_string()));
            root.attributes.insert("space".to_string(), px(0.0));
            for i in 0..rows {
                let mut c = Component::new("Label".to_string());
                c.attributes.insert("height".to_string(), px(30.0));
                c.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
                c.attributes.insert("text".to_string(), AttrValue::String(format!("row{}", i)));
                root.children.push(c);
            }
            root
        }
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 100.0);
        // 2 行 × 30px = 60px < 100px：无滚动条，铺满 300px
        sv.set_content_template(Some(make_template(2)));
        sv.prepare_layout();
        assert!(!sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0);
        assert_eq!(sv.content_total_height.get(), 60.0);

        // 10 行 × 30px = 300px > 100px：出现垂直滚动条，让出 10px 独占列
        sv.set_content_template(Some(make_template(10)));
        sv.prepare_layout();
        assert!(sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0 - SCROLLBAR_W);
        assert_eq!(sv.content_total_height.get(), 300.0);

        // 缩回 2 行：滚动条消失，恢复顶格铺满
        sv.set_content_template(Some(make_template(2)));
        sv.prepare_layout();
        assert!(!sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0);
    }

    ///  金标·ScrollView：内容模板里的容器级 `gravity` 简写必须生效——竖排里窄子件
    /// 按水平居中落位、横排里矮子件按垂直居中落位。同一份声明写在顶层 VLayout 上由主引擎
    /// `locate.rs` 一直生效，写进滚动容器内却静默无效（子件恒贴内容框左上角）。
    /// 末条为零回归断言：两处都不声明 ⇒ 贴左/贴顶，逐像素等于改造前。
    #[test]
    fn content_template_gravity_shifts_child_cross_axis() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let mut narrow = Component::new("Label".to_string());
        narrow.attributes.insert("width".to_string(), px(100.0));
        narrow.attributes.insert("height".to_string(), px(30.0));

        let mut column = Component::new("VLayout".to_string());
        column.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        column.children.push(narrow.clone());
        let pos = sv.calc_vlayout_child_positions(&column, 0.0, 0.0, 300.0, 200.0);
        assert_eq!(pos[0].0, 100.0, "VLayout gravity: center ⇒ x = (300-100)/2");

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(narrow.clone());
        let pos = sv.calc_hlayout_child_positions(&row, 0.0, 0.0, 300.0, 40.0);
        assert_eq!(pos[0].1, 5.0, "HLayout gravity: center ⇒ y = (40-30)/2");

        let mut bare = Component::new("VLayout".to_string());
        bare.children.push(narrow);
        assert_eq!(sv.calc_vlayout_child_positions(&bare, 0.0, 0.0, 300.0, 200.0)[0].0, 0.0);
    }
}
/// **`padding` 的写法在滚动容器内必须与顶层容器得出同一份 `(l,t,r,b)`**。
///
/// 回归点（业务侧实机取证，`settings.ui` 连改三版零变化）：本容器曾保留第二份私有 padding 读法，
/// 只认单个数字 ⇒ `padding: 24px 12px 12px 12px`（四值简写）与四边 `padding-*` 声明在 ScrollView 内
/// 被**静默丢成 0**（无报错、无告警），而同样的声明放在顶层容器由 `locate::get_padding` 解析却生效。
/// 同一属性两套答案，是本页最难查的一类问题：改数值看不出任何差别。
///
/// 本组用例把「两套答案合一」钉死在两个层面：① 读值层面（九种写法逐档对拍主引擎出口）；
/// ② 落位层面（HLayout / GridLayout 真的按四值内缩）。其中「未声明 ⇒ 恒 (0,0,0,0)」与
/// 「单值数字档 ⇒ 四边等值」两档是**改造前就正确**的部分，保留断言即零回归护栏。
#[cfg(test)]
mod container_padding_parity_tests {
    use super::*;
    use huiyu_gui_ui::tree::locate::get_padding;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 多值简写（tokenizer 把连续值折成 `AttrValue::Values`，见 `tokenizer::multi_value_two_terms`）。
    fn vs(vals: &[f32]) -> AttrValue {
        AttrValue::Values(vals.iter().copied().map(px).collect())
    }

    fn box_with(tag: &str, attrs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new(tag.to_string());
        for (k, v) in attrs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    /// ① 读值对拍：九种写法下，容器私有出口与主引擎 `locate::get_padding` 必须逐档相等。
    #[test]
    fn every_padding_spelling_resolves_identically_to_main_engine() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        type PaddingCase<'a> = (&'a str, Component, (f32, f32, f32, f32));
        let cases: Vec<PaddingCase<'_>> = vec![
            // 未声明：恒零（改造前后一致，零回归锚点）
            ("bare", box_with("HLayout", &[]), (0.0, 0.0, 0.0, 0.0)),
            // 单值数字：四边等值（改造前后唯一读得通的写法）
            ("single", box_with("HLayout", &[("padding", px(12.0))]), (12.0, 12.0, 12.0, 12.0)),
            // 二值：[垂直, 水平]
            ("two", box_with("HLayout", &[("padding", vs(&[10.0, 20.0]))]), (20.0, 10.0, 20.0, 10.0)),
            // 三值：[上, 左右, 下]
            ("three", box_with("HLayout", &[("padding", vs(&[10.0, 20.0, 30.0]))]), (20.0, 10.0, 20.0, 30.0)),
            // 四值：[上, 右, 下, 左]——业务原话里「静默失效」的那一档
            ("four", box_with("HLayout", &[("padding", vs(&[24.0, 12.0, 12.0, 12.0]))]), (12.0, 24.0, 12.0, 12.0)),
            // 单边：只有左
            ("side-left", box_with("HLayout", &[("padding-left", px(30.0))]), (30.0, 0.0, 0.0, 0.0)),
            // 四边各写一遍——业务原话里同样「静默失效」的第二档
            (
                "sides",
                box_with("HLayout", &[
                    ("padding-left", px(8.0)), ("padding-top", px(12.0)),
                    ("padding-right", px(4.0)), ("padding-bottom", px(6.0)),
                ]),
                (8.0, 12.0, 4.0, 6.0),
            ),
            // 下划线变体：`widget_factory` 的属性传播名单明确带着它们
            ("underscore", box_with("HLayout", &[("padding_left", px(9.0))]), (9.0, 0.0, 0.0, 0.0)),
            // 双边同写 ⇒ 单边优先于简写（主引擎既有口径）
            (
                "sides-beat-shorthand",
                box_with("HLayout", &[("padding", vs(&[40.0, 5.0])), ("padding-left", px(1.0))]),
                (1.0, 0.0, 0.0, 0.0),
            ),
        ];
        for (name, c, want) in cases {
            let got = sv.get_container_padding(&c);
            assert_eq!(got, want, "写法「{name}」容器读值应为 {want:?}，实得 {got:?}");
            assert_eq!(
                got,
                get_padding(&c),
                "写法「{name}」在滚动容器内与顶层主引擎必须得出同一份四值（顶层={:?}）",
                get_padding(&c)
            );
        }
    }

    /// ② HLayout 落位：四值简写的左右档真的把子件推进内容盒，上下档按设计不参与横排落位
    /// （横向流只消费 `padding-left/right`，纵向留白由交叉轴对齐/容器高度决定——
    /// 现象 3 的「上下 padding 不生效」属此**既有设计语义**，不是本批修的缺陷）。
    #[test]
    fn hlayout_in_scrollview_consumes_multi_value_padding() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let child = box_with("Label", &[("width", px(60.0)), ("height", px(20.0))]);

        // padding: 40px 10px 20px 30px ⇒ top 40 / right 10 / bottom 20 / left 30
        let row = box_with("HLayout", &[("padding", vs(&[40.0, 10.0, 20.0, 30.0]))]);
        let mut with_pad = row.clone();
        with_pad.children.push(child.clone());
        let pos = sv.calc_hlayout_child_positions(&with_pad, 0.0, 0.0, 300.0, 120.0);
        assert_eq!(pos[0].0, 30.0, "子件 x = 容器 x + padding 的左档");
        assert_eq!(pos[0].1, 0.0, "横向流按设计不吃上下档 ⇒ y 仍贴行顶");

        // 非对称声明不得再被拉成左右等宽：可用宽 = 300 - 30 - 10 = 260
        let mut mp = row.clone();
        let mut fill = box_with("Label", &[("width", AttrValue::MatchParent), ("height", px(20.0))]);
        fill.id = 1;
        mp.children.push(fill);
        let pos = sv.calc_hlayout_child_positions(&mp, 0.0, 0.0, 300.0, 120.0);
        assert_eq!(pos[0].0, 30.0);
        assert_eq!(pos[0].2, 260.0, "match_parent 子件宽 = 内容盒宽（已扣非对称左右内边距）");

        // 零回归锚点：单值 12 与四边等值声明同解
        let single = box_with("HLayout", &[("padding", px(12.0))]);
        let mut one = single.clone();
        one.children.push(child);
        assert_eq!(sv.calc_hlayout_child_positions(&one, 0.0, 0.0, 300.0, 120.0)[0].0, 12.0);
    }

    /// ③ GridLayout 落位：单值时代「两侧对称 + 上下同值」的硬假设一并取消，
    /// 二值简写即可分别控制横向与纵向留白。
    #[test]
    fn grid_in_scrollview_consumes_multi_value_padding() {
        let sv = ScrollView::new(0.0, 0.0, 240.0, 100.0);
        let cell = || box_with("Label", &[("width", px(40.0)), ("height", px(20.0))]);

        // padding: 10px 20px ⇒ 上下 10 / 左右 20；两格同处首行（columns=2 ⇒ rows=1）
        // 可用宽 = 240-40=200 ⇒ 单元宽 100；可用高 = 100-20=80 ⇒ 单元高 80（上下档都参与）
        let mut grid = box_with("GridLayout", &[("columns", px(2.0)), ("padding", vs(&[10.0, 20.0]))]);
        grid.children.push(cell());
        grid.children.push(cell());
        let pos = sv.calc_grid_child_positions(&grid, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1, pos[0].2, pos[0].3), (20.0, 10.0, 100.0, 80.0));
        assert_eq!((pos[1].0, pos[1].1), (120.0, 10.0), "第二格横向顺延一格，纵向仍压在首行");

        // 四值非对称：[上 24, 右 12, 下 12, 左 30] ⇒ 起点 (30, 24)，可用宽 240-42=198
        let mut asym = box_with("GridLayout", &[
            ("columns", px(2.0)),
            ("padding", vs(&[24.0, 12.0, 12.0, 30.0])),
        ]);
        asym.children.push(cell());
        let pos = sv.calc_grid_child_positions(&asym, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1), (30.0, 24.0));
        assert_eq!(pos[0].2, (240.0 - 30.0 - 12.0) / 2.0);

        // 零回归锚点：单值 10 与改造前 (width-2*10, height-2*10) 逐位同解
        let mut single = box_with("GridLayout", &[("columns", px(2.0)), ("padding", px(10.0))]);
        single.children.push(cell());
        let pos = sv.calc_grid_child_positions(&single, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1, pos[0].2, pos[0].3), (10.0, 10.0, 110.0, 80.0));
    }

    /// 主布局 `locate::calculate_grid_layout` 支持负 margin 微位移（启动中心卡片悬浮上浮 2px），
    /// ScrollView 自绘网格必须与它同源，否则 `margin-top: -2` 在滚动内容里被静默吃掉。
    #[test]
    fn grid_in_scrollview_applies_negative_margin_shift() {
        let sv = ScrollView::new(0.0, 0.0, 240.0, 100.0);
        let mut grid = box_with("GridLayout", &[("columns", px(2.0))]);
        let hovered = box_with("FrameLayout", &[
            ("margin-top", px(-2.0)),
            ("margin-left", px(-3.0)),
        ]);
        let normal = box_with("FrameLayout", &[]);
        grid.children.push(hovered);
        grid.children.push(normal);
        let pos = sv.calc_grid_child_positions(&grid, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1), (-3.0, -2.0), "负 margin 直接平移整棵子树");
        assert_eq!((pos[1].0, pos[1].1), (120.0, 0.0), "相邻格落位不受影响");
    }
}
/// **容器内的 `wrap_content` 必须与主布局引擎同源**：自绘容器不复用 `locate()`，历史上
/// 把 `width: wrap_content` 当成「没写宽度」落到魔法缺省 80×40。
///
/// 回归点（实机取证）：All Components 页右栏就是 ScrollView，内联文字 Switch 的胶囊因此
/// 被压成 80×40 —— 「完整展示多个内容」被误当溢出截断、下一个兄弟件叠在胶囊上。
#[cfg(test)]
mod wrap_content_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    #[test]
    fn inline_switch_wrap_content_fits_text_and_siblings_dodge_it() {
        let mut sw = Component::new("Switch".to_string());
        sw.id = 8301;
        sw.attributes.insert("inline-text".to_string(), AttrValue::Bool(true));
        sw.attributes.insert("active-text".to_string(), AttrValue::String("完整展示多个内容".to_string()));
        sw.attributes.insert("inactive-text".to_string(), AttrValue::String("否".to_string()));
        sw.attributes.insert("width".to_string(), AttrValue::WrapContent);
        sw.attributes.insert("height".to_string(), AttrValue::WrapContent);

        let mut sib = Component::new("Label".to_string());
        sib.id = 8302;
        sib.attributes.insert("text".to_string(), AttrValue::String("后".to_string()));
        sib.attributes.insert("width".to_string(), px(40.0));
        sib.attributes.insert("height".to_string(), px(20.0));

        let mut row = Component::new("HLayout".to_string());
        row.id = 8300;
        row.attributes.insert("space".to_string(), px(24.0));
        row.children.push(sw);
        row.children.push(sib);

        let mut sv = ScrollView::new(0.0, 0.0, 600.0, 200.0);
        sv.set_content_template(Some(row));

        let switch = sv.find_widget_by_id(8301).expect("行内 Switch 应已建件");
        let (sx, _sy) = switch.lock().unwrap().get_position();
        let (sw_w, sw_h) = switch.lock().unwrap().get_size();
        assert!(sw_w > 150.0, "wrap_content 胶囊应按文字撑开，实得 {sw_w}");
        assert!((sw_h - 22.0).abs() < 0.5, "盒高应取胶囊高 14+8，实得 {sw_h}");

        let label = sv.find_widget_by_id(8302).expect("兄弟 Label 应已建件");
        let (lx, _ly) = label.lock().unwrap().get_position();
        assert!(lx >= sx + sw_w - 0.5, "兄弟件必须排在胶囊右缘之后，否则两个胶囊叠在一起: lx={lx} right={}", sx + sw_w);
    }
}
/// **叠放族（FrameLayout / StackLayout）在滚动容器内必须展开子件**。
///
/// 回归点（桌面腿实测）：本容器的 `collect_all_widgets` 与 `collect_layout_positions`
/// 各持一份容器 tag 白名单，只认 V/H/Box/Grid/Badge/Form/PathLayout——叠放族一路掉到末尾的叶子
/// 分支，于是**只建容器自身**（背景/虚线边框照画）、页子件一个都不建，`stack_layout` 页表现为
/// 「两个空框、里面全黑」。主注册表路径（`widget_factory::build_widgets_recursive`）有泛型递归臂、
/// 一直是对的，所以无头单测全绿而真机整页不渲染：缺陷只在自绘宿主里复现。
/// 折叠语义（`fold_stack_layouts` 把 `current` 折成非当前页 `hidden`）本身没问题，本用例直接
/// 以折叠后的声明树取证。
#[cfg(test)]
mod stack_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 一页：200×56，可按 `hidden` 标记为「非当前页」（等价于构建期 fold 的产物）。
    fn page(id: u64, hidden: bool) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("width".to_string(), px(200.0));
        c.attributes.insert("height".to_string(), px(56.0));
        if hidden {
            c.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        }
        c
    }

    /// 容器 320×120 内的当前页按自身 `h-align/v-align` 居中落位、非当前页不建件、容器自身照建。
    ///
    /// 对齐刻意写在**页**上而不是容器上：容器自身的 `h-align` 会同时参与父层交叉轴回落
    /// （子件显式 > 容器显式 > 缺省），让容器在自己父级 VLayout 里也居中，绝对坐标要再叠一层
    /// 位移——容器级声明的落位由 `layout_util::tests::stack_child_positions_…` 单独面测。
    #[test]
    fn stack_layout_builds_only_visible_page_centered_in_content_box() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8500;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        // 叠放容器须有可见外观才会建 widget：与 V/H 容器同一 `container_has_visual` 闸口。
        // 无背景无边框时不建件也不丢像素（改造前建出的那个空 Layout 本就什么都不画）。
        stack.attributes.insert("background-color".to_string(), AttrValue::String("#EEEEEE".to_string()));
        stack.children.push(page(8501, true));
        let mut current = page(8502, false);
        current.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        current.attributes.insert("v-align".to_string(), AttrValue::String("center".to_string()));
        stack.children.push(current);
        stack.children.push(page(8503, true));

        let mut column = Component::new("VLayout".to_string());
        column.id = 8510;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(column));

        assert!(sv.find_widget_by_id(8500).is_some(), "有外观的叠放容器自身应建件（背景/边框不倒退）");
        let current = sv.find_widget_by_id(8502).expect("当前页必须建件");
        let (cx, cy) = current.lock().unwrap().get_position();
        let (cw, ch) = current.lock().unwrap().get_size();
        assert_eq!((cw, ch), (200.0, 56.0), "页尺寸取自身声明值");
        assert_eq!((cx, cy), (60.0, 32.0), "200×56 置于 320×120 内容盒居中 ⇒ x=(320-200)/2, y=(120-56)/2");
        assert!(sv.find_widget_by_id(8501).is_none(), "非当前页不得建件（懒渲染）");
        assert!(sv.find_widget_by_id(8503).is_none(), "非当前页不得建件（懒渲染）");
    }

    /// 绘制与命中必须同源：`collect_layout_positions` 采集到的页矩形要与实际建出的 widget 逐位一致。
    /// 改造前这里只有容器那一条 ⇒ 页既看不见也点不动（叠放页里按钮「消失且无热区」）。
    /// 同时钉住缺省档零回归：容器与页都不写 `v-align` ⇒ 页贴内容盒顶。
    #[test]
    fn stack_page_hit_rect_matches_painted_widget_rect() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8520;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        let mut current = page(8521, false);
        current.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        stack.children.push(current);

        // 叠放容器刻意不放在根模板位：ScrollView 把根模板按内容区宽度落位、不看自身声明宽，
        // 直接拿容器当模板会让断言量到 390 而非声明的 320（那是与本缺陷无关的既有口径）。
        let mut column = Component::new("VLayout".to_string());
        column.id = 8529;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        let root = column.clone();
        sv.set_content_template(Some(column));

        let painted = sv
            .calc_layout_positions(&root)
            .into_iter()
            .find(|(_, _, _, _, id)| *id == 8521)
            .expect("当前页必须进入绘制/命中采集");
        let widget = sv.find_widget_by_id(8521).expect("当前页应已建件");
        let (wx, wy) = widget.lock().unwrap().get_position();
        let (ww, wh) = widget.lock().unwrap().get_size();
        assert_eq!((painted.0, painted.1, painted.2, painted.3), (wx, wy, ww, wh), "绘制矩形与命中矩形必须同源");
        // 未写 v-align ⇒ 贴内容盒顶（缺省档零回归）；水平按页自身 center 居中。
        assert_eq!((wx, wy), (60.0, 0.0), "只声明 h-align 时垂直仍贴顶");
    }

    /// `match_parent` 的页必须铺满内容盒（而非落到某个魔法缺省），子件自身 `padding` 要收缩内容盒。
    #[test]
    fn stack_child_match_parent_fills_padded_content_box() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8530;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        stack.attributes.insert("padding".to_string(), px(10.0));
        let mut fill = Component::new("Label".to_string());
        fill.id = 8531;
        fill.attributes.insert("width".to_string(), AttrValue::MatchParent);
        fill.attributes.insert("height".to_string(), AttrValue::MatchParent);
        stack.children.push(fill);

        let mut column = Component::new("VLayout".to_string());
        column.id = 8539;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(column));
        let w = sv.find_widget_by_id(8531).expect("match_parent 页应已建件");
        let (x, y) = w.lock().unwrap().get_position();
        let (cw, ch) = w.lock().unwrap().get_size();
        assert_eq!((x, y), (10.0, 10.0), "起点由 padding 收缩");
        assert_eq!((cw, ch), (300.0, 100.0), "match_parent 铺满 padding 后的内容盒");
    }
}
/// **M106·X1 · 宿主内层增量的落地入口**（[`ScrollView::sync_content_children_incremental`]）。
///
/// 钉的是宿主自己那一半：行件不进主注册表，所以上层（`build_widgets_incremental_for_view_sync`）
/// 只能把「新内容子树 + 旧实例复用表」递进来；本模块证明这份递接三件事都成立——
/// **survivor 实例不换人**（否则交互态归零）、**烘值能落到旧件上**（否则画面停在旧文案，
/// Roadmap 判据 3 当场红）、**安不安全落地有明确信号**（锁不上必须整次作废、交调用方回落）。
/// 与闸门/接线那一半的端到端等价由 `widget_factory.rs` 的 `repeater_incremental_tests` 钉。
#[cfg(test)]
mod inner_incremental_tests {
    use super::*;
    use crate::component::widget::widget_trait::baked_attrs_of;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const COL: u64 = 9100;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 一行：`Label { id text width height }`。
    fn row(id: u64, text: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c.attributes.insert("width".to_string(), px(300.0));
        c.attributes.insert("height".to_string(), px(40.0));
        c
    }

    /// 内容列（根 VLayout）：`(id, 文案)` 逐行展开。
    fn column(rows: &[(u64, &str)]) -> Component {
        let mut col = Component::new("VLayout".to_string());
        col.id = COL;
        col.attributes.insert("width".to_string(), px(300.0));
        col.attributes.insert("space".to_string(), px(6.0));
        // 容器有可见外观才会建件（`container_has_visual` 闸口），与主递归同口径。
        col.attributes.insert("background-color".to_string(), AttrValue::String("#ffffff".to_string()));
        for (id, text) in rows {
            col.children.push(row(*id, text));
        }
        col
    }

    /// 把当前内层账拉成复用表：旧实例 + **从上一轮那棵树现算的烘值指纹**（调用侧的口径即如此）。
    fn reuse_table(sv: &ScrollView, old: &Component) -> InnerReuseTable {
        let mut out = InnerReuseTable::new();
        for (id, ptr) in sv.inner_widget_entries() {
            let mut stack = vec![old];
            let mut node = None;
            while let Some(cur) = stack.pop() {
                if cur.id == id {
                    node = Some(cur);
                    break;
                }
                stack.extend(cur.children.iter());
            }
            // 旧树上查无此件 ⇒ 空指纹 ⇒ 按「可能变过」重推一轮，宁多推不漏推。
            let fp = node.map(baked_attrs_of).unwrap_or_default();
            out.insert(id, (ptr, fp));
        }
        out
    }

    fn text_of(sv: &ScrollView, id: u64) -> String {
        use crate::component::widget::label::Label;
        let w = sv.find_widget_by_id(id).expect("该行应已建件");
        let g = w.lock().unwrap();
        g.as_any().downcast_ref::<Label>().expect("行件应为 Label").get_text().to_string()
    }

    /// 主靶：尾增一行 ⇒ 前两行实例**不换人**且改了文案的那行真的推到了活件上。
    ///
    /// 这两件事在全量档里是分不开的（重造顺带把新值烘进去），拆成增量后一旦复用臂不推烘值，
    /// 画面就停在旧文案——正是 Roadmap 判据 4 要防的那类静默错画。
    #[test]
    fn sync_reuses_survivor_instances_and_still_pushes_the_new_text() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        let before: InnerReuseTable = sv
            .inner_widget_entries()
            .into_iter()
            .map(|(id, w)| (id, (w, Default::default())))
            .collect();
        assert_eq!(before.len(), 3, "夹具应有容器 + 两行（容器有底色 ⇒ 自身也建件）");

        let reuse = reuse_table(&sv, &old);
        let new = column(&[(COL + 1, "A2"), (COL + 2, "B"), (COL + 3, "C")]);
        assert!(sv.sync_content_children_incremental(new, reuse), "三个件都锁得上 ⇒ 本轮应安全落地");

        let live: std::collections::HashSet<u64> = sv.inner_widget_entries().into_iter().map(|(id, _)| id).collect();
        assert!(live.contains(&(COL + 3)), "新行没建出来 ⇒ 第 3 行不会上屏");
        for id in [COL, COL + 1, COL + 2] {
            let kept = sv.find_widget_by_id(id).expect("survivor 应在内层账里");
            assert!(
                Arc::ptr_eq(&kept, &before[&id].0),
                "survivor {id} 的实例被换掉了 ⇒ 交互态/图缓存归零，增量白做"
            );
        }
        assert_eq!(text_of(&sv, COL + 1), "A2", "复用臂没把新烘值推到旧件上 ⇒ 画面停在旧文案");
        assert_eq!(text_of(&sv, COL + 2), "B", "未改动的行须原样保留");
        // 行插入后旧行要跟着位移：复用臂只刷矩形、不重算布局，落位靠宿主自己的内层布局腿重解。
        let (_, y1) = sv.find_widget_by_id(COL + 1).unwrap().lock().unwrap().get_position();
        let (_, y2) = sv.find_widget_by_id(COL + 2).unwrap().lock().unwrap().get_position();
        assert!(y2 > y1 + 40.0, "两行必须纵向错开，实得 y1={y1} y2={y2}");
    }

    /// 尾删一行 ⇒ 该 id 从内层三张账上一起消失（只从 map 里摘不算数，命中检测走的是交互子集）。
    #[test]
    fn sync_drops_removed_rows_from_every_inner_ledger() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B"), (COL + 3, "C")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        assert_eq!(sv.inner_widget_entries().len(), 4, "夹具应有容器 + 三行");

        let reuse = reuse_table(&sv, &old);
        let new = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        assert!(sv.sync_content_children_incremental(new, reuse));

        let live: std::collections::HashSet<u64> = sv.inner_widget_entries().into_iter().map(|(id, _)| id).collect();
        assert!(!live.contains(&(COL + 3)), "被摘除的行还留在 id 索引表里");
        assert!(!sv.cached_widgets.borrow().iter().any(|c| c.template_id == COL + 3), "绘制集合里还有那一行");
        assert!(
            !sv.interactive_widgets.borrow().iter().any(|c| c.template_id == COL + 3),
            "命中集合里还有那一行 ⇒ 点得到已经不存在的位置"
        );
    }

    /// 护栏：任一复用件被**别的线程**占着 ⇒ 整次作废返 `false`（调用方据此回落整树重建），
    /// 且不能把新烘值已经推到旧件上（否则回落那一帧之前是个半增量态）。
    /// ⚠ 占锁必须放在线程上：宿主下游几条腿用的是阻塞 `lock()`，同线程自持 guard 再进 `sync`
    /// 会当场把自己 park 住——而那正是入口那道试锁预检要挡掉的场景（预检存在的意义就在本例）。
    #[test]
    fn sync_abandons_the_round_when_a_reused_widget_is_locked() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        let reuse = reuse_table(&sv, &old);

        let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
        let (free_tx, free_rx) = std::sync::mpsc::channel::<()>();
        let blocked = sv.find_widget_by_id(COL + 1).expect("行件应在");
        let holder = std::thread::spawn(move || {
            let guard = blocked.lock().unwrap();
            let _ = held_tx.send(());
            let _ = free_rx.recv();
            drop(guard);
        });
        held_rx.recv().expect("背景线程应已占住行件");

        let outcome = sv.sync_content_children_incremental(column(&[(COL + 1, "A2"), (COL + 2, "B")]), reuse);
        assert!(!outcome, "有复用件锁不上时必须返 false，而不是画出一幅半增量的画面");
        assert!(sv.inner_reuse.borrow().is_none(), "复用表没收回 ⇒ 下一轮常规渲染会拿旧账去认件");

        let _ = free_tx.send(());
        holder.join().expect("背景线程应能正常收尾");
        assert_eq!(text_of(&sv, COL + 1), "A", "作废那一趟不能已经把新文案推到旧件上");
        // 回落那条路会连宿主一起重造，故此处只需证明失败不残留：再走一次全量模板 setter 即恢复。
        sv.set_content_template(Some(column(&[(COL + 1, "A2"), (COL + 2, "B")])));
        assert_eq!(text_of(&sv, COL + 1), "A2", "回落（整树重建）那条路必须照常对");
    }
}
/// **内层 Table 无溢出时滚轮必须透传给外层 ScrollView**：统计页根 ScrollView 内嵌大量
/// 小 Table（列多但行少、数据区高度被 weight 限死），光标落在这些 Table 上时滚轮被
/// `forward_wheel_to_inner` 无条件吞掉（旧实现 `inner_scrolled = true` 恒置），外层
/// 整页滚动条纹丝不动——表现为「统计页鼠标滚轮不好使」，而病例管理页 Table 直接挂
/// 在顶层、滚轮由 registry 直接推表，故正常。钉住：命中无溢出内层 Table 时外层
/// `handle_content_wheel` 必须真的推进自身 scroll_offset；Table 真有溢出时仍独占滚轮。
#[cfg(test)]
mod inner_wheel_bubble_tests {
    use super::*;
    use crate::component::widget::table::{FixedColumn, Table};
    use std::sync::Arc;

    fn outer_with_table(table: Table, tw: f32, th: f32) -> (ScrollView, WidgetPtr) {
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 200.0);
        // 关掉渐进/惯性：本测试只验事件透传与偏移落位，不验动画曲线
        sv.smooth_enabled = false;
        sv.inertia_enabled = false;
        // 无内容模板 → prepare_layout 早退，手注命中缓存不会被重建
        sv.content_total_height.set(1000.0); // 外层真有溢出可滚
        let ptr: WidgetPtr = Arc::new(std::sync::Mutex::new(Box::new(table)));
        let cw = CachedWidget {
            template_id: 1,
            tag: "Table".to_string(),
            widget: ptr.clone(),
            click_handler: None,
            binding_name: None,
            x: 0.0,
            y: 0.0,
            width: tw,
            height: th,
        };
        *sv.interactive_widgets.borrow_mut() = vec![cw];
        (sv, ptr)
    }

    fn small_table() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 100.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("v", "V", 120.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["a".to_string(), "b".to_string()]); // 2 行 < 可视 80px ⇒ 无溢出
        t
    }

    #[test]
    fn wheel_over_non_overflowing_inner_table_scrolls_outer() {
        let (mut sv, _ptr) = outer_with_table(small_table(), 400.0, 100.0);
        let before = sv.scroll_offset;
        // 光标落在 Table 矩形内，delta 正值=向下滚（handle_content_wheel 约定）
        sv.handle_content_wheel(200.0, 50.0, 120.0);
        assert!(
            sv.scroll_offset > before + 0.5,
            "内层 Table 无溢出时滚轮应透传外层：before={before} after={}",
            sv.scroll_offset
        );
    }

    /// 反向用例：内层 Table 真有溢出时滚轮仍须被它独占，外层整页不能跟着动。
    #[test]
    fn wheel_over_overflowing_inner_table_stays_inner() {
        let mut t = Table::new(0.0, 0.0, 400.0, 100.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("v", "V", 120.0, false, FixedColumn::None, vec![]);
        t.set_data((0..20).map(|i| format!("r{i}")).collect::<Vec<_>>()); // 20 行 ≫ 可视高
        let (mut sv, ptr) = outer_with_table(t, 400.0, 100.0);
        let outer_before = sv.scroll_offset;
        sv.handle_content_wheel(200.0, 50.0, 120.0);
        assert!(
            (sv.scroll_offset - outer_before).abs() < 0.5,
            "内层 Table 真溢出时应独占滚轮，外层不得滚动：after={}",
            sv.scroll_offset
        );
        let offset = ptr.lock().unwrap().as_any().downcast_ref::<Table>().unwrap().scroll_offset_y;
        assert!(offset > 0.5, "内层 Table 自身应滚动：offset={offset}");
    }

    /// 内容区 `hover-enabled` MouseArea 需与顶层 widget_trait 同口径派发
    /// @mouseenter / @mouseleave，供启动中心卡片整卡悬浮反馈使用。
    #[test]
    fn inner_mouse_area_dispatches_mouse_enter_and_leave() {
        let mut area = Component::new("MouseArea".to_string());
        area.id = 8401;
        area.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        area.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        area.attributes.insert("hover-enabled".to_string(), AttrValue::Bool(true));
        let mut root = Component::new("VLayout".to_string());
        root.id = 8400;
        root.children.push(area);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root.clone()));
        assert!(sv.is_interactive_tag("MouseArea"));
        // 生产路径在首帧 render 时已建好内容缓存；单测直接触发一次确保几何就位。
        sv.ensure_content_widgets();

        sv.handle_content_mouse_move(40.0, 20.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseEnter && e.widget_id == 8401),
            "进入 MouseArea 应派发 MouseEnter: {events:?}");

        sv.handle_content_mouse_move(40.0, 20.0);
        assert!(!sv.take_pending_events().iter().any(|e| e.event_type == crate::event::event::EventType::MouseEnter),
            "同一区域内移动不得重复派发 MouseEnter");

        sv.handle_content_mouse_move(250.0, 150.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "离开 MouseArea 应派发 MouseLeave: {events:?}");

        // 再进入 MouseArea 后直接移出 ScrollView 容器：早退分支也必须补发 MouseLeave，
        // 否则悬浮态（启动页卡片上浮/变色）会卡在最后悬停的卡片上。
        sv.handle_content_mouse_move(40.0, 20.0);
        let _ = sv.take_pending_events();
        sv.handle_content_mouse_move(-10.0, 20.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "移出 ScrollView 容器应补发 MouseLeave: {events:?}");

        // 内容件缓存重建（回调尾部 sync_view_data 增量重注会走同一条 ensure_content_widgets）
        // 清零 hover 追踪时，也必须给旧 MouseArea 补发 @mouseleave，否则 hovered_index 卡死。
        sv.set_content_template(Some(root.clone()));
        sv.ensure_content_widgets();
        assert!(sv.take_pending_events().is_empty(), "重建前无悬停不应凭空产生事件");
        sv.handle_content_mouse_move(40.0, 20.0);
        let _ = sv.take_pending_events();
        sv.set_content_template(Some(root.clone()));
        sv.ensure_content_widgets();
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "重建内容缓存应补发 MouseLeave: {events:?}");
    }

    /// 仅用于点击命中单测的空渲染器。
    struct NoopRender;
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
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

    /// 整卡覆盖的透明 MouseArea 声明在「进入 →」Button 之后（z 序更高）：
    /// 落在两者重叠区的按下必须命中 MouseArea，不得被 Button 截走。
    #[test]
    fn inner_mouse_area_takes_press_over_declared_earlier_button() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 8501;
        btn.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        btn.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        btn.attributes.insert("@click".to_string(), AttrValue::String("on_button".into()));
        let mut area = Component::new("MouseArea".to_string());
        area.id = 8502;
        area.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        area.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        area.attributes.insert("@click".to_string(), AttrValue::String("on_card".into()));
        let mut root = Component::new("FrameLayout".to_string());
        root.id = 8500;
        root.children.push(btn);
        root.children.push(area);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));
        sv.ensure_content_widgets();
        let dnd = std::collections::HashSet::new();
        sv.handle_content_click(40.0, 20.0, &dnd, &mut NoopRender);
        let drag = sv.dragging_canvas.borrow().clone().expect("应命中 MouseArea 并登记为抬起目标");
        assert_eq!(drag.0, 8502, "MouseArea 应优先于同矩形的 Button 命中");
    }
}
#[cfg(test)]
mod scrollbar_theme_tests {
    use super::*;

    /// 滚动条滑块/轨道随 `var(--scrollbar)` token 变色，签名也随 token 版本变化以触发重绘。
    #[test]
    fn scrollbar_colors_follow_style_tokens() {
        let _serial = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::set_style_tokens(
            [("scrollbar".into(), "#a9c4f2".into())].into_iter().collect(),
        );
        let (thumb, track) = ScrollView::scrollbar_colors();
        assert_eq!((thumb.red, thumb.green, thumb.blue), (0xa9, 0xc4, 0xf2));
        assert_eq!((track.red, track.green, track.blue), (0xa9, 0xc4, 0xf2));
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let sig_blue = sv.scrollbar_signature();

        crate::ui::style_sheet::set_style_tokens(
            [("scrollbar".into(), "#bba9ee".into())].into_iter().collect(),
        );
        let (thumb2, _) = ScrollView::scrollbar_colors();
        assert_eq!((thumb2.red, thumb2.green, thumb2.blue), (0xbb, 0xa9, 0xee));
        assert_ne!(sv.scrollbar_signature(), sig_blue, "换肤后须重绘滚动条装饰");
        crate::ui::style_sheet::set_style_tokens(saved);
    }

    /// advice #64：贴视口左侧的脏子件在增量重绘时不得截掉外描边的左半圈，
    /// 同时仍须夹在视口内，避免属性动画越界污染相邻组件。
    #[test]
    fn dirty_child_clip_rect_keeps_stroke_room_and_clamps_to_viewport() {
        let viewport = (100.0, 50.0, 300.0, 200.0);
        // 子件左缘紧贴内容视口左边（如 Params 页「+ 添加参数」）：
        // 左半圈被视口裁掉不可避免，但上下与右侧须各有 4px 描边余量。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (100.0, 120.0, 163.0, 146.0),
            viewport,
        ).expect("可见子件须有裁剪框");
        assert_eq!((x, y, w, h), (100.0, 116.0, 67.0, 34.0));

        // 居中子件四周均留 4px 余量，左右/上下对称。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (150.0, 100.0, 210.0, 130.0),
            viewport,
        ).expect("可见子件须有裁剪框");
        assert_eq!((x, y, w, h), (146.0, 96.0, 68.0, 38.0));

        // 属性动画把子件移出视口左侧：裁剪框仍夹在视口内，不越界。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (20.0, 100.0, 120.0, 130.0),
            viewport,
        ).expect("部分相交须有裁剪框");
        assert_eq!((x, y, w, h), (100.0, 96.0, 24.0, 38.0));

        // 完全在视口外：无裁剪框。
        assert!(ScrollView::dirty_child_clip_rect((10.0, 10.0, 50.0, 40.0), viewport).is_none());
    }
}
