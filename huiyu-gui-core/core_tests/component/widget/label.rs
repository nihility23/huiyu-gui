#[cfg(test)]
mod tests {
    use super::*;

    /// `line-height` 缺省（0.0）回退 `font_size + 4.0`；显式值优先；复位/负值仍回退自动。
    /// 渲染侧（render_multiline）与布局估算侧（locate 按此同源取值）共用本判据，
    /// 故此断言同时钉住「盒高与渲染行数不分叉」的口径一致性。
    #[test]
    fn effective_line_height_falls_back_to_font_size() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_font_size(14.0);
        assert_eq!(label.effective_line_height(), 18.0, "缺省应为 font_size + 4.0");

        label.set_line_height(24.0);
        assert_eq!(label.effective_line_height(), 24.0, "显式 line-height 应生效");

        // 复位为自动
        label.set_line_height(0.0);
        assert_eq!(label.effective_line_height(), 18.0, "0 应复位为自动");

        // 负值当作未设置（防御异常输入不把行高压成负数）
        label.set_line_height(-5.0);
        assert_eq!(label.effective_line_height(), 18.0, "负值应回落自动");
    }

    /// 运行期 `{{}}` 绑定经 set_attr → BindableWidget 的 f32 分支写入 line_height，
    /// 验证 `line-height` 与 `line_height` 两种写法都能命中字段（与 DSL 静态属性名一致）。
    #[test]
    fn set_attr_binds_line_height_both_spellings() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_font_size(12.0);
        label.set_attr("line-height", "20px");
        assert_eq!(label.line_height, 20.0);
        assert_eq!(label.effective_line_height(), 20.0);

        label.set_attr("line_height", "26");
        assert_eq!(label.effective_line_height(), 26.0, "下划线写法同样命中");
    }

    /// 方位词解析：命中词表、大小写/首尾空白不敏感；**不可识别绝不猜一个方位**（返 None），
    /// 否则同一拼错在文本轴与布局轴会各猜一个方向，导致盒与字错位。
    #[test]
    fn align_keyword_parser_covers_vocab_and_rejects_guessing() {
        assert_eq!(HAlign::from_keyword("left"), Some(HAlign::Left));
        assert_eq!(HAlign::from_keyword(" CENTER "), Some(HAlign::Center));
        assert_eq!(HAlign::from_keyword("Right"), Some(HAlign::Right));
        // 垂直轴末侧关键字是 bottom，不是 right；两轴词表不互通
        assert_eq!(VAlign::from_keyword("bottom"), Some(VAlign::Bottom));
        assert_eq!(VAlign::from_keyword("Top"), Some(VAlign::Top));
        assert_eq!(VAlign::from_keyword("right"), None, "水平词不应被垂直轴吃下");
        // 拼错/缺词一律 None，交调用方按自有缺省兜底
        assert_eq!(HAlign::from_keyword("middle"), None);
        assert_eq!(HAlign::from_keyword(""), None);
    }

    /// 控件内文本的缺省：水平左、垂直居中（构造函数与 DSL 工厂臂同源读这对常量）。
    /// 这是本控件改造前的既有口径——存量 `.ui` 里数百处定宽 / `match_parent` 且未写对齐的
    /// Label 靠它维持原排版；要改缺省只需改 `DEFAULT_H_ALIGN`，工厂与构造函数一并跟。
    /// 布局轴（子件在容器里的落位）缺省同样是 left/top，但与文本轴**各判各的**、不相互继承。
    #[test]
    fn text_align_defaults_to_left_horizontally() {
        let label = Label::new(0.0, 0.0, "hi");
        assert_eq!(label.h_align, HAlign::Left, "水平文本缺省左对齐");
        assert_eq!(label.v_align, VAlign::Center, "垂直文本缺省居中");

        let sized = Label::with_size(0.0, 0.0, 100.0, 40.0, "hi");
        assert_eq!((sized.h_align, sized.v_align), (HAlign::Left, VAlign::Center));

        // 未声明 / 不可识别 ⇒ 回落本控件缺省；显式声明 ⇒ 覆盖缺省
        assert_eq!(
            Label::resolve_align("", ""),
            (HAlign::Left, VAlign::Center),
            "空值（工厂臂的未声明出口）应回落本控件缺省"
        );
        assert_eq!(
            Label::resolve_align("center", "top"),
            (HAlign::Center, VAlign::Top),
            "显式 center/top 应压过缺省"
        );
        assert_eq!(
            Label::resolve_align("middle", "bottom"),
            (HAlign::Left, VAlign::Bottom),
            "水平拼错只回落水平轴，不应连带拽走垂直轴"
        );
    }

    /// 运行期 `{{}}` 绑定腿：`h-align`/`v-align` 不在派生宏的类型白名单内，
    /// 靠 `set_attr` 手工分支命中，故两种写法（连字符/下划线）都必须生效。
    #[test]
    fn set_attr_binds_align_both_spellings() {
        let mut label = Label::new(0.0, 0.0, "x");
        assert_eq!(label.h_align, HAlign::Left, "缺省左对齐");

        label.set_attr("h-align", "center");
        assert_eq!(label.h_align, HAlign::Center, "绑定值 center 应生效");
        label.set_attr("h_align", "right");
        assert_eq!(label.h_align, HAlign::Right, "下划线写法同样命中");
        label.set_attr("v-align", "top");
        assert_eq!(label.v_align, VAlign::Top);
        label.set_attr("v_align", "bottom");
        assert_eq!(label.v_align, VAlign::Bottom);

        // 不可识别取值保持原值，不静默改成某个方位
        label.set_attr("h-align", "middle");
        assert_eq!(label.h_align, HAlign::Right, "拼错的绑定值不应改动已生效的对齐");
    }

    /// `gravity`/`align` 双轴简写只改写被声明到的那一轴——单轴词不得把另一轴拽回缺省。
    #[test]
    fn set_attr_gravity_shorthand_touches_only_declared_axis() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_attr("h-align", "center");
        label.set_attr("gravity", "bottom");
        assert_eq!(label.v_align, VAlign::Bottom, "声明到的垂直轴应生效");
        assert_eq!(label.h_align, HAlign::Center, "未声明的水平轴保持原值，不被拽回缺省 left");

        label.set_attr("align", "left");
        assert_eq!(label.h_align, HAlign::Left);
        assert_eq!(label.v_align, VAlign::Bottom, "简写不得回冲另一轴");

        // 双轴词同时落两轴
        label.set_attr("gravity", "right|top");
        assert_eq!((label.h_align, label.v_align), (HAlign::Right, VAlign::Top));
    }

    /// DSL **静态腿**（经 `create_widget` 工厂臂）的缺省实证：未写任何对齐属性的 `Label {}`
    /// 建出来须落到 `Label::DEFAULT_*`（水平 left / 垂直 center）；显式声明与 `gravity`
    /// 简写仍能压过缺省。
    ///
    /// 这条存在的意义是钉住「缺省方位只在 `Label::DEFAULT_*` 定义一次、工厂只传空串回落」：
    /// 工厂臂若哪天又自己写一份缺省档，或 `effective_*_align` 的回落被改动，此处立刻断，
    /// 而不是等截图发现。
    #[test]
    fn factory_applies_widget_default_and_honors_explicit() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (HAlign, VAlign) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            (l.h_align, l.v_align)
        };

        assert_eq!(
            build(r#"Label { text: "标题" width: 200px height: 40px }"#),
            (HAlign::Left, VAlign::Center),
            "未声明对齐应落到本控件缺省"
        );
        assert_eq!(build(r#"Label { text: "标题" h-align: center }"#).0, HAlign::Center, "显式 center 生效");
        assert_eq!(build(r#"Label { text: "标题" v-align: bottom }"#).1, VAlign::Bottom);
        // `gravity` 简写走主引擎同一出口：只覆盖声明到的那一轴
        assert_eq!(build(r#"Label { text: "标题" gravity: right }"#), (HAlign::Right, VAlign::Center));
    }

    // ========== M35 · RTL/bidi 文本层单测 ==========

    /// `TextDirection::from_keyword` 覆盖四档取值 + 大小写/空白不敏感 + 不可识别回落 Ltr。
    #[test]
    fn text_direction_from_keyword() {
        assert_eq!(TextDirection::from_keyword("rtl"), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("  RTL "), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("right-to-left"), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("ltr"), TextDirection::Ltr);
        assert_eq!(TextDirection::from_keyword("left-to-right"), TextDirection::Ltr);
        assert_eq!(TextDirection::from_keyword(""), TextDirection::Ltr, "缺省不猜方向");
        assert_eq!(TextDirection::from_keyword("whatever"), TextDirection::Ltr, "不识别回落 Ltr");
        assert!(TextDirection::Rtl.is_rtl());
        assert!(!TextDirection::Ltr.is_rtl());
    }

    /// 对齐镜像：LTR 恒等；RTL 下 Left↔Right、Center 不变；来回切幂等、不改写 `h_align`。
    #[test]
    fn effective_h_align_mirrors_only_start_end() {
        let mut l = Label::new(0.0, 0.0, "x");
        // LTR 恒等
        assert_eq!(l.effective_h_align(), HAlign::Left);
        l.set_h_align(HAlign::Center);
        assert_eq!(l.effective_h_align(), HAlign::Center);
        l.set_h_align(HAlign::Right);
        assert_eq!(l.effective_h_align(), HAlign::Right);

        // RTL 镜像：Left→Right、Right→Left、Center 保持
        l.set_text_direction(TextDirection::Rtl);
        assert_eq!(l.effective_h_align(), HAlign::Left, "RTL 下声明 Right 应镜像为起点在左");
        l.set_h_align(HAlign::Left);
        assert_eq!(l.effective_h_align(), HAlign::Right, "RTL 下声明 Left 应镜像为起点在右");
        assert_eq!(l.h_align, HAlign::Left, "镜像只改绘制结果，不改写 DSL 声明");
        l.set_h_align(HAlign::Center);
        assert_eq!(l.effective_h_align(), HAlign::Center, "Center 不随方向翻转");

        // 幂等：切回 LTR 后声明值原样生效
        l.set_text_direction(TextDirection::Ltr);
        assert_eq!(l.effective_h_align(), HAlign::Center);
    }

    /// 运期 `{{}}` 绑定腿：`text-direction` 是 `#[bind(skip)]`，靠 `set_attr` 手工分支命中。
    #[test]
    fn set_attr_binds_text_direction_both_spellings() {
        let mut l = Label::new(0.0, 0.0, "x");
        assert_eq!(l.text_direction, TextDirection::Ltr, "缺省 Ltr");
        l.set_attr("text-direction", "rtl");
        assert_eq!(l.text_direction, TextDirection::Rtl);
        l.set_attr("text_direction", "ltr");
        assert_eq!(l.text_direction, TextDirection::Ltr, "下划线写法同样命中");
        l.set_attr("text-direction", "not-a-direction");
        assert_eq!(l.text_direction, TextDirection::Ltr, "不可识别回落 Ltr");
    }

    /// DSL 静态腿：`text-direction` 经 `create_widget` 工厂臂落库；缺省 Ltr 零回归。
    #[test]
    fn factory_reads_text_direction() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> TextDirection {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            l.text_direction
        };
        assert_eq!(
            build(r#"Label { text: "مرحبا" width: 200px height: 40px }"#),
            TextDirection::Ltr,
            "未声明方向应零回归落 Ltr"
        );
        assert_eq!(
            build(r#"Label { text: "مرحبا" text-direction: rtl }"#),
            TextDirection::Rtl,
            "DSL rtl 应落库"
        );
        assert_eq!(
            build(r#"Label { text: "abc" text-direction: right-to-left }"#),
            TextDirection::Rtl,
            "长写法同样接受"
        );
    }

    /// 保守上界的口径：ASCII 也按 1.0em 计（宁可高估不可低估）、正字距加宽、**负字距不得收窄**。
    /// 钉住它是为了防一种很自然的「优化」：哪天有人把这里的 1.0em 换成 `locate::estimate_text_width`
    /// 的 0.75em，判据就从「界」退化成「估算」，低估的那部分文本会变成盒外残影。
    #[test]
    fn pessimistic_width_upper_is_a_bound_not_an_estimate() {
        assert_eq!(Label::pessimistic_line_width_upper("", 14.0, 0.0), 0.0);
        assert_eq!(
            Label::pessimistic_line_width_upper("abcd", 14.0, 0.0),
            56.0,
            "ASCII 按 1.0em 计（0.75em 是估算系数，不得用在这里）"
        );
        assert_eq!(Label::pessimistic_line_width_upper("abcd", 14.0, 2.0), 62.0, "正字距逐间隙累加");
        assert_eq!(
            Label::pessimistic_line_width_upper("abcd", 14.0, -3.0),
            56.0,
            "负字距不得把这块界收窄（收窄 = 可能低估 = 残影）"
        );
        assert_eq!(Label::pessimistic_line_width_upper("中文", 14.0, 0.0), 28.0);
    }

    /// 运行期改文本必须让**声明了 `wrap_content`** 的那一轴跟上内容（与布局同源口径）；
    /// 定宽轴不得被控件改写（那会让同一份声明出现两套几何）。
    ///
    /// 旧实现：`set_text` 只在 `auto_size`（仅 `Label::new`）时按 `text.len() × 8` 估算——
    /// 那是**字节数**×8（一个汉字算 24px，高估 3 倍）；而 DSL 建出来的件（`with_size`，
    /// `auto_size = false`）根本不更新盒宽。
    #[test]
    fn set_text_remeasures_declared_wrap_width() {
        use huiyu_gui_ui::tree::locate::estimate_text_width_sp;

        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "占位");
        // 定宽（DSL 未声明 `width: wrap_content`）⇒ 文本变化不得改写盒宽
        label.set_text("一段更长得多的文本");
        assert_eq!(label.width, 100.0, "定宽 Label 的盒宽归布局所有");

        label.auto_width = true;
        label.set_text("中文");
        assert_eq!(
            label.width,
            estimate_text_width_sp("中文", 14.0, 0.0),
            "wrap_content 宽必须跟上新文本（CJK 按 1em，不是字节数×8）"
        );
        assert_eq!(label.width, 28.0);

        // 字距参与重算（否则末字落在盒外，被自身盒裁剪切掉）
        label.set_letter_spacing(2.0);
        assert_eq!(label.width, 30.0, "基础 28 + 字距 (2 字 − 1) × 2px");
    }

    /// 多行 `height: wrap_content`：文本/盒宽/行高/max-lines 任一变化都要按
    /// 「折行行数 × 行高」重算盒高，且与布局臂同源（同一函数）。
    #[test]
    fn set_text_remeasures_declared_wrap_height_for_multiline() {
        use huiyu_gui_ui::tree::locate::{estimate_multiline_line_count, estimate_text_height};

        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "");
        label.multiline = true;
        label.auto_height = true;

        let text: String = "中".repeat(30); // 100 / 14 = 7 字/行 ⇒ 5 行
        label.set_text(&text);
        let lines = estimate_multiline_line_count(&text, 14.0, 100.0);
        assert!(lines > 1.0, "夹具应真的折成多行（实得 {lines} 行）");
        assert_eq!(
            label.height,
            estimate_text_height(&text, 14.0, 18.0, 100.0, 0, true),
            "多行 wrap_content 高度必须与布局臂同源"
        );
        assert_eq!(label.height, lines * 18.0, "行数 × 行高（字体 14 ⇒ 行高 18）");

        // `max-lines` 截断同源生效：盒高不得高于渲染出的行数
        label.max_lines = 2;
        label.set_text(&text);
        assert_eq!(label.height, 36.0, "max-lines: 2 ⇒ 两行高");

        // 未声明内容驱动的轴不受影响
        label.auto_height = false;
        label.set_text("短");
        assert_eq!(label.height, 36.0, "定高 Label 的多行盒高归布局所有");
    }

    /// 绑定腿（`set_attr("text", …)`）必须与 `set_text` 同一出口：派生宏对 `String` 字段是
    /// **字段直写**，不经过 setter——不在这里拦一手，DSL `text: {{字段}}` 就还是
    /// 「只改文本不改宽度」。字形度量属性同理（宏也不会调 `set_font_size`）。
    #[test]
    fn set_attr_text_routes_through_remeasure() {
        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "");
        label.auto_width = true;
        label.set_attr("text", "中文");
        assert_eq!(label.text, "中文");
        assert_eq!(label.width, 28.0, "绑定腿与 set_text 同一出口（布局同源口径）");

        label.set_attr("font-size", "20");
        assert_eq!(label.width, 40.0, "字号变了，wrap_content 盒宽要跟着变");
    }

    /// DSL 静态腿：`width`/`height: wrap_content` 必须落到 `auto_width` / `auto_height` 上，
    /// 否则控件不知道自己能不能改写盒尺寸（工厂一律走 `with_size`，`auto_size` 恒 false）。
    /// 同时钉住**标志的落位在字形度量属性之后**：建件期的盒尺寸必须逐位等于布局层算的。
    #[test]
    fn factory_marks_declared_wrap_axes() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (f32, f32, bool, bool) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let lay = (layouts[0].width, layouts[0].height);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            assert_eq!(
                (l.width, l.height),
                lay,
                "建件期的盒尺寸必须原样取布局结果（标志不得先于度量属性到位而触发重算）"
            );
            (l.width, l.height, l.auto_width, l.auto_height)
        };

        assert_eq!(
            build(r#"Label { text: "标题" width: wrap_content height: 20px }"#),
            (14.0 * 2.0, 20.0, true, false),
            "宽度声明 wrap_content ⇒ 只有 auto_width"
        );
        let (_, _, w, h) = build(r#"Label { text: "标题" width: 200px height: wrap_content }"#);
        assert_eq!((w, h), (false, true), "高度声明 wrap_content ⇒ 只有 auto_height");
        let (_, _, w, h) = build(r#"Label { text: "标题" width: 200px height: 40px }"#);
        assert_eq!((w, h), (false, false), "两轴都定长 ⇒ 都归布局所有");
    }

    /// 造一个「已渲染过一帧、不透明底色铺满整块裁剪足迹」的底座（三项记账按 [`Label::render`]
    /// 的真实形态置入：定宽件横向=盒宽，单行纵向放宽到 `max(height, font_size + 2)`）。
    fn painted_label(width: f32, height: f32, font_size: f32, multiline: bool) -> Label {
        let mut label = Label::with_size(0.0, 0.0, width, height, "初始");
        label.multiline = multiline;
        label.set_font_size(font_size);
        let foot_h = if multiline { height } else { height.max(font_size + 2.0) };
        label.prev_bg_w.set(width);
        label.prev_bg_h.set(foot_h);
        label.prev_bg_x.set(0.0);
        label.prev_bg_y.set(0.0);
        label.prev_bg_alpha.set(255);
        label.prev_paint_h.set(font_size + 1.0);
        label
    }

    /// **C8 判据真值表**：旧足迹 ⊆ 新足迹 + 单行未截断换行保守 + 半透明/未渲染/未布局 +
    /// `wrap_content` 伸缩方向 + 旋钮 `=0` 退回旧语义。
    ///
    /// 刻意写成**一个** `#[test]`：判据读的是进程级旋钮 `HYGUI_LABEL_TEXT_INCR`，拆成多个测试
    /// 并行跑会互相切档 ⇒ 随机红；同一函数内顺序切档没有竞争。
    #[test]
    fn text_change_needs_full_render_truth_table() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);

        // 全绿基线：520×44 / 15px 多行定宽、上帧足迹整块在盒内——G0 夹具 `gp_dyn` 那条 `dyn_text` 的形状。
        let ok = painted_label(520.0, 44.0, 15.0, true);
        assert!(!ok.text_change_needs_full_render("10:20:31 心率 72"), "基线：盒内变化应放行增量");

        // ① 未渲染过（alpha 记账仍为 0）与底色半透明都盖不住旧像素。
        let never = painted_label(520.0, 44.0, 15.0, true);
        never.prev_bg_alpha.set(0);
        assert!(never.text_change_needs_full_render("短"), "① 未渲染过 ⇒ 全量");
        let translucent = painted_label(520.0, 44.0, 15.0, true);
        translucent.prev_bg_alpha.set(200);
        assert!(translucent.text_change_needs_full_render("短"), "① 半透明底 ⇒ 全量");
        // ① 的另一面：空文本帧只铺底、没墨迹（记 0），不得被当成「没渲染过」。
        let empty_last = painted_label(520.0, 44.0, 15.0, true);
        empty_last.prev_paint_h.set(0.0);
        assert!(!empty_last.text_change_needs_full_render("回来"), "① 空文本→有文本仍应走增量");

        // ② 未布局。
        let mut unlayout = painted_label(520.0, 44.0, 15.0, true);
        unlayout.width = 0.0;
        assert!(unlayout.text_change_needs_full_render("短"), "② 零宽高 ⇒ 保守全量");

        // ③ 上帧足迹大于本帧裁剪足迹（旧像素落在新裁剪区之外，只有整帧 clear 能擦掉）。
        let over_w = painted_label(520.0, 44.0, 15.0, true);
        over_w.prev_bg_w.set(600.0);
        assert!(over_w.text_change_needs_full_render("短"), "③ 上帧横向足迹更大 ⇒ 全量");
        let over_h = painted_label(520.0, 44.0, 15.0, true);
        over_h.prev_bg_h.set(60.0);
        assert!(over_h.text_change_needs_full_render("短"), "③ 上帧纵向足迹更大 ⇒ 全量");
        let shifted = painted_label(520.0, 44.0, 15.0, true);
        shifted.prev_bg_x.set(30.0);
        assert!(shifted.text_change_needs_full_render("短"), "③ 上帧足迹偏出左界 ⇒ 全量");

        // ④ 定宽单行：裁剪锁在自身盒内 ⇒ 文本再长也不因「可能溢出」退回全量。
        let single = painted_label(200.0, 40.0, 14.0, false);
        assert!(
            !single.text_change_needs_full_render("36 个字符aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            "④ 定宽单行裁在自身盒内 ⇒ 放行"
        );
        // 但单行未截断且含换行仍保守全量（渲染器原样折行，纵向足迹按段数扩张）。
        let newline = painted_label(200.0, 40.0, 14.0, false);
        assert!(newline.text_change_needs_full_render("两\n行"), "④ 单行含换行 ⇒ 全量");
        // 声明了截断（`elide` / `max-lines`）⇒ 渲染侧保证画不进盒外，换行也可放行。
        let mut elided = painted_label(200.0, 40.0, 14.0, false);
        elided.elide = "end".to_string();
        assert!(
            !elided.text_change_needs_full_render("36 个字符aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            "④ elide: end 约束在盒内 ⇒ 放行"
        );
        let mut capped = painted_label(200.0, 40.0, 14.0, false);
        capped.max_lines = 1;
        assert!(!capped.text_change_needs_full_render("两\n行"), "④ max-lines 约束在盒内 ⇒ 放行");

        // ⑤ 多行：定高件文本再多也被裁在盒内 ⇒ 放行；`height: wrap_content` 只允许「不变矮」。
        let many: String = "中".repeat(80);
        let tall = painted_label(300.0, 40.0, 14.0, true);
        assert!(!tall.text_change_needs_full_render(&many), "⑤ 定高多行裁在盒内 ⇒ 放行");
        let mut growable = painted_label(300.0, 72.0, 14.0, true);
        growable.auto_height = true;
        assert!(!growable.text_change_needs_full_render(&many), "⑤ wrap_content 多行等高（4 行）⇒ 放行");
        let few: String = many.chars().take(4).collect();
        assert!(growable.text_change_needs_full_render(&few), "⑤ wrap_content 多行变矮（4→1 行）⇒ 全量");

        // ⑥ 单行 `wrap_content`：本帧足迹下界 = 盒宽 + 2；变长/等长放行、变短全量。
        let cjk_wrap = |prev_text: &str| {
            let mut l = Label::with_size(0.0, 0.0, 20.0, 14.0, prev_text);
            l.set_font_size(14.0);
            l.auto_width = true;
            l.set_text(prev_text);
            let w = l.width;
            l.prev_bg_w.set(w + 2.0);
            l.prev_bg_h.set(16.0);
            l.prev_bg_alpha.set(255);
            l.prev_paint_h.set(15.0);
            l
        };
        let cjk_short = cjk_wrap("中文");
        assert!(
            !cjk_short.text_change_needs_full_render("中文中文"),
            "⑥ 单行 wrap_content 变长 ⇒ 放行增量"
        );
        let cjk_same = cjk_wrap("中文");
        assert!(
            !cjk_same.text_change_needs_full_render("汉字"),
            "⑥ 单行 wrap_content 等长换字 ⇒ 放行增量（足迹下界确定性）"
        );
        let cjk_long = cjk_wrap("中文中文");
        assert!(
            cjk_long.text_change_needs_full_render("中文"),
            "⑥ 单行 wrap_content 变短 ⇒ 全量"
        );
        // 单行 h=font_size（布局臂给 wrap_content 单行的盒高就是一个字身）：字形下伸到 fs+2，
        // 渲染侧底色已铺满 fs+2 足迹 ⇒ 同高足迹放行增量，不会留底缘残影。
        let mut squat = Label::with_size(0.0, 0.0, 20.0, 14.0, "短");
        squat.set_font_size(14.0);
        squat.auto_width = true;
        squat.auto_height = true;
        squat.set_text("短");
        squat.prev_bg_w.set(squat.width + 2.0);
        squat.prev_bg_h.set(16.0);
        squat.prev_bg_alpha.set(255);
        assert!(
            !squat.text_change_needs_full_render("短文本 gyopq"),
            "⑥ 单行 h=fs 变长 ⇒ 放行增量（底色覆盖 fs+2 足迹）"
        );

        // ⑦ `advice 10.11`：实测宽记忆 `text_ink_memo` —— 整段真值、单字符组合、CJK 预热、
        //    未知/控制字符保守拒绝；它驱动 `text_change_footprint`（兄弟重叠守卫的上界足迹）。
        text_ink_memo::clear();
        let fam = crate::theme::get_theme().font_family.clone();
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "abc"), None, "未预热 ⇒ None");
        text_ink_memo::put(
            &fam, 14.0, 0.0, false, "10:20:31", 61.6,
            &[('1', 7.7), ('0', 7.7), ('2', 7.7), ('3', 7.7), (':', 3.8)],
        );
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:31"), Some(61.6), "整段真值优先");
        let combo = text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:32").unwrap();
        assert!((combo - (6.0 * 7.7 + 2.0 * 3.8 + 0.5)).abs() < 1e-3, "单字符组合求和 + 0.5 余量");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:3中"), None, "未预热字符 ⇒ None");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:3\n1"), None, "控制字符 ⇒ None");
        // CJK 已预热单字符同样可组合（`心跳 #1 → 心跳 #2` 这类中文动态文本）。
        text_ink_memo::put(&fam, 14.0, 0.0, false, "中文", 28.0, &[('中', 14.0), ('文', 14.0)]);
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "中文"), Some(28.0));
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "文文"), Some(28.5), "CJK 单字符预热可组合");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "汉字"), None, "未预热 CJK 字符 ⇒ None");
        // 部分预热上界：已预热字符取实测宽、仅未预热字符按 1.0em；结果仍是真上界，但不会把
        // 长串里已知的窄 ASCII 整串放大成悲观界（避免兄弟重叠误判成全量帧）。
        // 此时 `put("中文", …)` 已把整段槽位覆盖为 "中文"，故 "10:20:31" 走单字符组合求和。
        assert_eq!(
            text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:31"),
            text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:31"),
            "全部字符已预热 ⇒ 与 get 同口径（单字符求和 + 0.5）"
        );
        let part_hit = text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3中")
            .expect("全部字符已预热应给出上界");
        assert!((part_hit - (5.0 * 7.7 + 2.0 * 3.8 + 14.0 + 0.5)).abs() < 1e-3, "已预热字符走实测宽");
        let part_unknown = text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3A")
            .expect("含未预热字符仍给上界");
        assert!(
            (part_unknown - (5.0 * 7.7 + 2.0 * 3.8 + 14.0 + 0.5)).abs() < 1e-3,
            "未预热字符按 1.0em 保守"
        );
        assert!(
            part_unknown < Label::pessimistic_line_width_upper("10:20:3A", 14.0, 0.0),
            "已预热部分不得被整串悲观上界放大"
        );
        assert_eq!(
            text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3\n1"),
            None,
            "控制字符 ⇒ 拒绝"
        );
        assert_eq!(
            text_ink_memo::upper_bound_with_partial("no_such_family", 14.0, 0.0, false, "ab"),
            None,
            "无该字体条目 ⇒ None（由调用方退回整串悲观上界）"
        );
        // 上界足迹：实测可用则用实测（更宽时扩上界），否则退回悲观上界（n×fs），宁可估大。
        text_ink_memo::clear();
        let mut wrap_l = Label::with_size(0.0, 0.0, 20.0, 24.0, "10:20:31");
        wrap_l.set_font_size(14.0);
        wrap_l.auto_width = true;
        wrap_l.set_text("10:20:31");
        let est_w = wrap_l.width; // 8 × 0.75em = 84
        let ub_pess = wrap_l.text_change_footprint("10:20:32").unwrap();
        assert_eq!(ub_pess.2, 112.0 + 2.0, "无实测 ⇒ 悲观上界 n×fs + 2");
        text_ink_memo::put(&fam, 14.0, 0.0, false, "10:20:32", 61.6, &[]);
        let ub_measured = wrap_l.text_change_footprint("10:20:32").unwrap();
        assert_eq!(ub_measured.2, est_w.max(61.6) + 2.0, "实测可用 ⇒ 盒宽与实测取大 + 2");
        text_ink_memo::clear();

        // 旋钮回退档：`=0` 时上面所有「放行」都退回全量，与改造前逐位同语义。
        knob.set(false);
        assert!(ok.text_change_needs_full_render("10:20:31 心率 72"), "HYGUI_LABEL_TEXT_INCR=0 必须退回旧语义");
        assert!(elided.text_change_needs_full_render("x"), "=0 时截断态也退回全量");
        knob.set(true);
        assert!(!ok.text_change_needs_full_render("10:20:31 心率 72"), "切回应立即恢复（TriKnob 同进程可来回）");
    }
}
