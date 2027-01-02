#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用树节点数据：实现 TreeItemData，按 label 标识、kids 递归携子树。
    #[derive(Clone)]
    struct TNode {
        label: &'static str,
        kids: Vec<TNode>,
    }

    impl TNode {
        fn leaf(label: &'static str) -> Self {
            Self { label, kids: Vec::new() }
        }
        fn with(label: &'static str, kids: Vec<TNode>) -> Self {
            Self { label, kids }
        }
    }

    impl TreeItemData for TNode {
        fn key(&self) -> String {
            self.label.to_string()
        }
        fn get_value(&self, _field: &str) -> Option<String> {
            None
        }
        fn display_value(&self) -> String {
            self.label.to_string()
        }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
            Box::new(self.clone())
        }
        fn clone_box(&self) -> Box<dyn TreeItemData> {
            Box::new(self.clone())
        }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> {
            self.kids.iter().map(|k| Box::new(k.clone()) as Box<dyn TreeItemData>).collect()
        }
    }

    /// 构建含嵌套的样例树（全部展开）：可见行序为
    /// `A[0] / A1[0,0] / A2[0,1] / A3[0,2] / B[1] / B1[1,0] / C[2]`（row_height=30）。
    fn sample_tree() -> Tree {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.set_data(vec![
            TNode::with("A", vec![TNode::leaf("A1"), TNode::leaf("A2"), TNode::leaf("A3")]),
            TNode::with("B", vec![TNode::leaf("B1")]),
            TNode::leaf("C"),
        ]);
        tree.expand_all();
        tree
    }

    /// 某路径节点的直接子节点 label 序列（根节点用空路径无法按 path 寻，故仅测非根）。
    fn child_labels(tree: &Tree, path: &[usize]) -> Vec<String> {
        tree.find_node_by_path(path)
            .map(|n| n.children.iter().map(|c| c.data.key()).collect())
            .unwrap_or_default()
    }

    #[test]
    fn c3_hover_clip_only_for_adjacent_rows() {
        let mut tree = sample_tree();
        tree.handle_mouse_move(10.0, 65.0);
        assert_eq!(tree.hovered_row_index, Some(2));
        tree.handle_mouse_move(10.0, 95.0);
        assert_eq!(tree.hovered_row_index, Some(3));
        let clip = tree.hover_damage.get().expect("相邻行 hover 应生成一次性裁剪");
        assert!((clip.3 - (tree.row_height * 2.0 + 2.0)).abs() < 0.01);

        tree.hovered_row_index = Some(0);
        tree.handle_mouse_move(10.0, 95.0);
        assert_eq!(tree.hovered_row_index, Some(3));
        assert!(tree.hover_damage.get().is_none(), "远距离跳行必须回退整控件");
    }

    /// C3 通用钩子：hint 与 `render()` 将消费的 hover 裁剪同源——增量帧 + 有裁剪才返回
    /// 同一矩形；非增量帧 / 无裁剪回退 None（整控件重画）。
    #[test]
    fn c3_dirty_region_hint_matches_hover_clip_consumption() {
        let mut tree = sample_tree();
        // 非增量帧：hint 必须为 None，整树帧不得被上一帧遗留区间裁掉。
        tree.hover_damage.set(Some((0.0, 0.0, 200.0, 62.0)));
        assert!(tree.dirty_region_hint().is_none());

        // 增量帧 + 有裁剪：返回与 hover_damage 相同的矩形。
        tree.set_render_incremental(true);
        let hint = tree.dirty_region_hint().expect("增量帧 + 已登记裁剪应有 hint");
        assert_eq!(hint, vec![(0.0, 0.0, 200.0, 62.0)]);

        // 增量帧但无裁剪：整控件重画。
        tree.hover_damage.set(None);
        assert!(tree.dirty_region_hint().is_none());
    }

    #[test]
    fn c3_full_render_discards_pending_hover_clip() {
        let mut tree = sample_tree();
        tree.hover_damage.set(Some((0.0, 0.0, 200.0, 62.0)));
        tree.set_render_incremental(false);
        assert!(tree.hover_damage.get().is_none());
    }

    #[test]
    fn resolve_drop_target_three_zones() {
        let tree = sample_tree();
        // 行 4 = B[path [1]]，行顶 y=120、行高 30：上/中/下三分区分别 Before/Into/After。
        assert_eq!(tree.resolve_drop_target(10.0, 125.0), Some((vec![1], TreeDropMode::Before)));
        assert_eq!(tree.resolve_drop_target(10.0, 135.0), Some((vec![1], TreeDropMode::Into)));
        assert_eq!(tree.resolve_drop_target(10.0, 145.0), Some((vec![1], TreeDropMode::After)));
        // 越过末行（第 7 行起为尾部空白）→ None。
        assert_eq!(tree.resolve_drop_target(10.0, 210.0), None);
    }

    /// force 重放 = 勾选集合以 spec 为准：先清空全部勾选（含手点的多余项）再按 spec 勾上。
    ///
    /// 业务背景（管理科室勾选树）：`default-checked` 是绑定属性，重新加载回读后 spec 重放
    /// 必须把用户未保存的多余勾选一并丢弃；而 set_attr 入口的**同值短路**保证绑定重放
    /// 每轮回推同一份 spec 时不会冲掉用户手点的勾选。
    #[test]
    fn default_checked_force_replay_resets_to_spec() {
        let mut tree = sample_tree();
        tree.checkable = true;
        // 容器 key（B）= 勾选其子树：get_checked_keys 含 B 与 B1
        tree.set_default_checked("A1,B");
        assert_eq!(tree.get_checked_keys(), vec!["A1".to_string(), "B".to_string(), "B1".to_string()]);
        // 用户手点多勾 A3（模拟点复选框）
        let p_a3 = tree.find_path_by_key("A3").unwrap();
        tree.set_checked_synced(&p_a3, true);
        assert_eq!(tree.get_checked_keys().len(), 4);

        // 同值 spec 经 set_attr 重放 → 短路，不冲掉手点项
        tree.set_attr("default-checked", "A1,B");
        assert_eq!(tree.get_checked_keys().len(), 4, "同值重放不得重置用户勾选");

        // 新 spec（重新加载回读）经 set_attr 重放 → 整体重置为 spec
        tree.set_attr("default-checked", "A1,A2");
        assert_eq!(
            tree.get_checked_keys(),
            vec!["A1".to_string(), "A2".to_string()],
            "spec 变更后必须整体重置：多余的 B/B1 / 手点的 A3 都要清掉"
        );
    }

    /// clear_checked 只动勾选态，随后 set_default_checked 能按 spec 重放。
    #[test]
    fn clear_checked_resets_checks_only() {
        let mut tree = sample_tree();
        tree.checkable = true;
        tree.set_default_checked("A1,B");
        assert_eq!(tree.get_checked_keys().len(), 3);
        tree.clear_checked();
        assert!(tree.get_checked_keys().is_empty(), "清空后不得残留勾选");
        // 重放 spec 勾选照常生效（View 侧「重新加载」的命令式重置路径）；
        // 勾叶子 B1 后父节点 B 随 propagate_up 自动变全勾——与手点复选框一致
        tree.set_default_checked("B1");
        assert_eq!(tree.get_checked_keys(), vec!["B".to_string(), "B1".to_string()]);
    }

    #[test]
    fn move_into_across_parents() {
        let mut tree = sample_tree();
        // A1[0,0] 放入 C[2] 作为其末子。
        assert!(tree.move_node(&[0, 0], &[2], TreeDropMode::Into));
        assert_eq!(child_labels(&tree, &[2]), vec!["A1".to_string()]);
        assert_eq!(child_labels(&tree, &[0]), vec!["A2".to_string(), "A3".to_string()]);
    }

    #[test]
    fn move_same_parent_after_adjusts_target_path() {
        let mut tree = sample_tree();
        // A1[0,0] 移到 A2[0,1] 之后：摘除 A1 后 A2 左移到索引 0，After 插到其后即索引 1。
        assert!(tree.move_node(&[0, 0], &[0, 1], TreeDropMode::After));
        assert_eq!(
            child_labels(&tree, &[0]),
            vec!["A2".to_string(), "A1".to_string(), "A3".to_string()]
        );
    }

    #[test]
    fn move_rejects_cycle_and_self() {
        let mut tree = sample_tree();
        // A[0] 放入其后代 A1[0,0] → 成环非法。
        assert!(!tree.move_node(&[0], &[0, 0], TreeDropMode::Into));
        // B[1] Before 其后代 B1[1,0] → 仍属自身子树，非法。
        assert!(!tree.move_node(&[1], &[1, 0], TreeDropMode::Before));
        // C[2] Before/After 自身 → 原地无意义。
        assert!(!tree.move_node(&[2], &[2], TreeDropMode::After));
        // 结构未被改动。
        assert_eq!(child_labels(&tree, &[0]), vec!["A1".to_string(), "A2".to_string(), "A3".to_string()]);
    }

    #[test]
    fn dnd_auto_drop_routes_root_vs_nested() {
        // 根层同级：源 B(row4) 拖到 A(row0) 顶部 Before → reorder_root → Reordered（可回写模型）。
        let mut tree = sample_tree();
        let out = Widget::dnd_auto_drop(&mut tree, Some(4), 10.0, 2.0);
        assert!(matches!(out, DndAuto::Reordered { from: 1, to: 0 }), "根层同级应回 Reordered: {out:?}");

        // 嵌套 Into：源 A1(row1) 拖到 C(row6 中心) → move_node → Restructured（仅重绘、不回写行模型）。
        let mut tree2 = sample_tree();
        let out2 = Widget::dnd_auto_drop(&mut tree2, Some(1), 10.0, 6.0 * 30.0 + 15.0);
        assert!(matches!(out2, DndAuto::Restructured), "跨父级 Into 应回 Restructured: {out2:?}");
        assert_eq!(child_labels(&tree2, &[2]), vec!["A1".to_string()]);
    }

    /// 默认（未开 `drop-into`）：根层源落在某行中间也只走同级换序，平铺绑定手感逐字不变。
    #[test]
    fn root_source_without_drop_into_stays_flat() {
        let mut tree = sample_tree();
        // 源 C(row6) 放到 A(row0) 行中间 y=15（Into 档）→ 未开开关 → 仍按行插入根重排。
        let out = Widget::dnd_auto_drop(&mut tree, Some(6), 10.0, 15.0);
        assert!(matches!(out, DndAuto::Reordered { from: 2, to: 0 }), "应回 Reordered: {out:?}");
        assert_eq!(tree.root_count(), 3, "C 仍应是根节点");
        assert_eq!(
            child_labels(&tree, &[1]),
            vec!["A1".to_string(), "A2".to_string(), "A3".to_string()],
            "换序后 A 的子节点不变（A 现居根索引 1）"
        );
    }

    /// 开启 `drop-into`：根层源落在某行中间 = 就地放入该节点内部（改父子）。
    #[test]
    fn root_source_with_drop_into_nests_into_node() {
        let mut tree = sample_tree();
        tree.drop_into = true;
        let out = Widget::dnd_auto_drop(&mut tree, Some(6), 10.0, 15.0);
        assert!(matches!(out, DndAuto::Restructured), "Into 档应回 Restructured: {out:?}");
        assert_eq!(tree.root_count(), 2, "C 已不再是根");
        assert_eq!(
            child_labels(&tree, &[0]),
            vec!["A1".to_string(), "A2".to_string(), "A3".to_string(), "C".to_string()],
            "C 应追加为 A 的末子"
        );
    }

    /// 用户场景闭环：子节点拖出提升为根 → 再拖回原父节点内部。开 `drop-into` 后两步都成立
    /// （旧实现第二步只会把根节点换个序，永远拖不回去）。
    #[test]
    fn drag_child_out_to_root_and_back_with_drop_into() {
        let mut tree = sample_tree();
        tree.drop_into = true;
        // 第一步：A1(row1) 拖到 B(row4) 行下沿（After）→ 提升为根（末子被摘后行序为
        // A/A2/A3/B/B1/A1/C，故 A1 现居 row5、根索引 2）。
        let out = Widget::dnd_auto_drop(&mut tree, Some(1), 10.0, 4.0 * 30.0 + 25.0);
        assert!(matches!(out, DndAuto::Restructured), "拖出到 B 之后应改结构: {out:?}");
        assert_eq!(tree.root_count(), 4, "A/B/C/A1 四个根");
        assert_eq!(child_labels(&tree, &[0]), vec!["A2".to_string(), "A3".to_string()]);

        // 第二步：把拖出来的 A1(row5) 拖回 A(row0) 行中间 → 重新成为 A 的子。
        let out2 = Widget::dnd_auto_drop(&mut tree, Some(5), 10.0, 15.0);
        assert!(matches!(out2, DndAuto::Restructured), "拖回 A 内部应改结构: {out2:?}");
        assert_eq!(tree.root_count(), 3, "A1 回到子层，根数复原为 A/B/C");
        assert_eq!(
            child_labels(&tree, &[0]),
            vec!["A2".to_string(), "A3".to_string(), "A1".to_string()],
            "A1 应追加回 A 的末子"
        );
    }

    /// 钉住旧边界：不开 `drop-into` 时，拖出来的子节点再拖向父节点行中间只得到根层换序。
    #[test]
    fn dragged_out_root_cannot_go_back_without_drop_into() {
        let mut tree = sample_tree();
        assert!(tree.move_node(&[0, 0], &[1], TreeDropMode::After), "A1 提升为根");
        let out = Widget::dnd_auto_drop(&mut tree, Some(5), 10.0, 15.0);
        assert!(matches!(out, DndAuto::Reordered { .. }), "未开开关应只换序: {out:?}");
        assert_eq!(tree.root_count(), 4, "A1 仍留在根层");
    }

    /// `drop-into` 的视觉反馈：Into 档亮整行并抑制插入线；Before/After 档不登记；
    /// 开关关闭时任何档位都不登记（保持旧观感）。
    #[test]
    fn drop_into_preview_bands_only_in_into_zone() {
        let mut tree = sample_tree();
        tree.drop_into = true;
        assert!(Widget::dnd_set_preview(&mut tree, 10.0, 15.0), "Into 档应标脏重绘");
        assert_eq!(tree.drop_into_preview, Some(0));
        assert_eq!(Widget::drag_insert_rect(&tree, 1), None, "Into 档不应再画插入线");
        assert!(Widget::dnd_clear_preview(&mut tree));
        assert_eq!(tree.drop_into_preview, None);
        assert!(Widget::drag_insert_rect(&tree, 1).is_some(), "清除后插入线回到旧行为");

        // Before 档（行顶）不该亮整行：登记值仍为 None，返回 false 不标脏。
        assert!(!Widget::dnd_set_preview(&mut tree, 10.0, 5.0));
        assert_eq!(tree.drop_into_preview, None);

        // 关闭时任何档位都不登记。
        let mut off = sample_tree();
        assert!(!Widget::dnd_set_preview(&mut off, 10.0, 15.0));
        assert_eq!(off.drop_into_preview, None);
    }

    /// DSL 静态字面量通道：`drop-into: true` 必须由工厂臂（`create_widget`）落到字段，
    /// 否则 `.ui` 里写了也白写（布尔属性不走运行期 `set_attr` 那条路）；不写则保持旧默认 false。
    #[test]
    fn dsl_drop_into_attr_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Tree { draggable: true drop-into: true width: 200px height: 170px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Tree 应创建成功");
        let guard = ptr.lock().unwrap();
        let tree = guard.as_any().downcast_ref::<Tree>().expect("应为 Tree");
        assert!(tree.drop_into, "DSL `drop-into: true` 应由工厂臂落到 drop_into");

        // 未声明即保持旧手感（根层一律同级换序）。
        let comps = parse_layout(r#"Tree { draggable: true width: 200px height: 170px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Tree 应创建成功");
        let guard = ptr.lock().unwrap();
        let tree = guard.as_any().downcast_ref::<Tree>().expect("应为 Tree");
        assert!(!tree.drop_into, "未声明 drop-into 时缺省为 false");
    }

    #[test]
    fn is_within_subtree_prefix_semantics() {
        assert!(Tree::is_within_subtree(&[0, 1, 2], &[0]));
        assert!(Tree::is_within_subtree(&[0], &[0]));
        assert!(!Tree::is_within_subtree(&[1, 0], &[0]));
        assert!(!Tree::is_within_subtree(&[0], &[0, 1]));
    }

    /// 行模板交叉轴对齐：40px 行内的 28px「查看」按钮按 v-align 居中后，
    /// 绘制与命中区同步落在行内 6..34（不再贴行顶）。
    #[test]
    fn row_template_v_align_centers_button_and_hit_area() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 300.0);
        tree.set_data(vec![TNode::leaf("A"), TNode::leaf("B")]);

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), AttrValue::String("查看".to_string()));
        button.attributes.insert("width".to_string(), AttrValue::Number(60.0, Some("px".to_string())));
        button.attributes.insert("height".to_string(), AttrValue::Number(28.0, Some("px".to_string())));
        button.attributes.insert("v-align".to_string(), AttrValue::String("center".to_string()));
        button.attributes.insert("@click".to_string(), AttrValue::String("click_node".to_string()));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".to_string())));
        row.children.push(button);
        tree.set_item_layout_template(row);
        assert_eq!(tree.row_height, 40.0, "行高取自模板 height");

        // 行首内容区 = x(0) + 箭头列(20)，按钮宽 60 → 命中区 x 为 20..80
        assert_eq!(tree.get_clicked_child(30.0, 20.0, 0).as_deref(), Some("click_node"), "按钮中部应命中");
        assert_eq!(tree.get_clicked_child(30.0, 8.0, 0).as_deref(), Some("click_node"), "按钮上沿（6 起）应命中");
        assert_eq!(tree.get_clicked_child(30.0, 2.0, 0), None, "按钮上方的行顶留白不应命中");
        assert_eq!(tree.get_clicked_child(30.0, 36.0, 0), None, "按钮下方留白不应命中");
        assert_eq!(tree.get_clicked_child(30.0, 60.0, 1).as_deref(), Some("click_node"), "第二行按钮中部（40+20）应命中");
    }

    ///  金标·Tree：行模板写双轴简写 `gravity: center` 必须与逐轴 `v-align: center`
    /// 等价。简写只有主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉——
    /// 「同一份声明在顶层生效、在行模板里静默无效」正是本项要消灭的缺陷类。
    #[test]
    fn row_gravity_shorthand_shifts_child_cross_axis() {
        let tree = Tree::new(0.0, 0.0, 200.0, 300.0);

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".to_string())));
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        let button = Component::new("Button".to_string());
        assert_eq!(tree.child_y_in_row(&row, &button, 0.0, 40.0, 28.0), 6.0,
            "行模板 gravity: center 应把 28px 子件在 40px 行内居中");

        // `gravity: bottom` 只定垂直轴（水平轴按「未声明」回落），故只下移不右移。
        let mut bottom_row = Component::new("HLayout".to_string());
        bottom_row.attributes.insert("gravity".to_string(), AttrValue::String("bottom".to_string()));
        assert_eq!(tree.child_y_in_row(&bottom_row, &button, 0.0, 40.0, 28.0), 12.0);

        // 两处都不声明 ⇒ 贴行顶，逐像素等于改造前。
        let bare = Component::new("HLayout".to_string());
        assert_eq!(tree.child_y_in_row(&bare, &button, 0.0, 40.0, 28.0), 0.0);
    }

    /// Tree 行模板同样遵守 `space` / `padding-left`（旧实现两者都被忽略）：
    /// `padding-left: 6` + `space: 8` 下「序号 42 / 名称 weight / id 80 / 按钮 60」
    /// 应铺满内容区，行末按钮贴右边界（400）。
    #[test]
    fn row_template_honors_space_and_padding() {
        let mut tree = Tree::new(0.0, 0.0, 400.0, 300.0);
        tree.set_data(vec![TNode::leaf("A")]);

        let mut idx = Component::new("Label".to_string());
        idx.attributes.insert("text".to_string(), AttrValue::String("#$index".to_string()));
        idx.attributes.insert("width".to_string(), AttrValue::Number(42.0, Some("px".to_string())));

        let mut name = Component::new("Label".to_string());
        name.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
        name.attributes.insert("width".to_string(), AttrValue::Number(0.0, Some("px".to_string())));
        name.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut node_id = Component::new("Label".to_string());
        node_id.attributes.insert("text".to_string(), AttrValue::String("id={{id}}".to_string()));
        node_id.attributes.insert("width".to_string(), AttrValue::Number(80.0, Some("px".to_string())));

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), AttrValue::String("查看".to_string()));
        button.attributes.insert("width".to_string(), AttrValue::Number(60.0, Some("px".to_string())));
        button.attributes.insert("height".to_string(), AttrValue::Number(26.0, Some("px".to_string())));
        button.attributes.insert("@click".to_string(), AttrValue::String("click_tree_item".to_string()));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".to_string())));
        row.attributes.insert("space".to_string(), AttrValue::Number(8.0, Some("px".to_string())));
        row.attributes.insert("padding-left".to_string(), AttrValue::Number(6.0, Some("px".to_string())));
        row.children.push(idx);
        row.children.push(name);
        row.children.push(node_id);
        row.children.push(button);
        tree.set_item_layout_template(row);

        let row = tree.item_layout_template.as_ref().expect("行模板应已装入");
        // 行内容区 = x(0) + 箭头列(20)，宽 400-20=380
        let pos = tree.calc_hlayout_child_positions(row, 20.0, 0.0, 380.0, 36.0, None);
        assert_eq!(pos.len(), 4);
        assert_eq!((pos[0].0, pos[0].2), (26.0, 42.0), "首个子件从 padding-left 起（20+6）");
        assert_eq!((pos[1].0, pos[1].2), (76.0, 168.0), "weight 子件宽 = 380-6-182(固定)-24(三个 gap)");
        assert_eq!((pos[2].0, pos[2].2), (252.0, 80.0));
        assert_eq!((pos[3].0, pos[3].2), (340.0, 60.0));
        assert_eq!(pos[3].0 + pos[3].2, 400.0, "行末按钮右端应与 Tree 右边界齐平");

        // 命中区与绘制同口径：按钮覆盖 340..400
        assert_eq!(tree.get_clicked_child(350.0, 10.0, 0).as_deref(), Some("click_tree_item"));
        assert_eq!(tree.get_clicked_child(330.0, 10.0, 0), None, "按钮左侧的 id 标签无 @click，不应返回处理器");
    }

    // ==================== ：行模板支持 `Image` ====================

    /// 只数「画了几笔位图/矩形/文本」的空渲染器：本组用例钉的是**分派是否到账**，不校验像素。
    /// 计数用普通字段即可——本用例直接持有渲染器，不跨线程（`Render: Send + Sync` 仍满足）。
    struct TreeShapeTally {
        images: usize,
        rects: usize,
        texts: usize,
    }

    impl TreeShapeTally {
        fn new() -> Self {
            Self { images: 0, rects: 0, texts: 0 }
        }
    }

    impl Render for TreeShapeTally {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(_) => self.rects += 1,
                Shape::Image(_) => self.images += 1,
                Shape::Text(_) => self.texts += 1,
                _ => {}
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

    const PILL: &str = "assets/test/m92_pill.png";

    /// 预置一枚 8×4 的位图进 `icon_cache`：单测据此绕开磁盘与 AssetProvider
    /// （注入手法同 `image.rs` 的 `with_decoded`——直接写字段，不走真实加载）。
    fn seed_pill(tree: &Tree) {
        tree.icon_cache
            .borrow_mut()
            .insert(PILL.to_string(), Some((Arc::new(vec![7u8; 8 * 4 * 4]), 8, 4)));
    }

    fn image_child(src: &str, w: f32, h: f32) -> Component {
        let mut c = Component::new("Image".to_string());
        c.attributes.insert("src".to_string(), AttrValue::String(src.to_string()));
        c.attributes.insert("width".to_string(), AttrValue::Number(w, Some("px".to_string())));
        c.attributes.insert("height".to_string(), AttrValue::Number(h, Some("px".to_string())));
        c
    }

    fn label_child(text: &str, w: f32) -> Component {
        let mut c = Component::new("Label".to_string());
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c.attributes.insert("width".to_string(), AttrValue::Number(w, Some("px".to_string())));
        c
    }

    /// 病例（ 现象 1）：`render_item_with_template` 的分派表里没有 `Image` 一档，
    /// 于是行模板里的胶囊切图落到 `_ => {}` **静默不画**——业务只能把类型列退化成文字。
    /// 本条钉「分派表里必须有这一档」：HLayout 行模板的 `Image` 子件要真落一笔位图。
    #[test]
    fn row_template_renders_image_child() {
        let tree = Tree::new(0.0, 0.0, 400.0, 40.0);
        seed_pill(&tree);

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".to_string())));
        row.children.push(image_child(PILL, 56.0, 20.0));
        row.children.push(label_child("$name", 80.0));

        let node = TNode::leaf("A");
        let mut tally = TreeShapeTally::new();
        tree.render_item_with_template(RenderItemWithTemplateArgs { render: &mut tally, template: &row, item_x: 0.0, item_y: 0.0, item_w: 400.0, item_h: 36.0, depth: 0, is_hovered: false, is_selected: false, index: 0, key: "A", display_value: "A", has_children: false, is_expanded: false, checked: false, indeterminate: false, node_data: &node });
        assert_eq!(tally.images, 1, "HLayout 行模板里的 Image 子件必须落笔（旧实现整枝静默不画）");
        assert!(tally.texts >= 1, "同一行里的 Label 仍照常绘制，新增分支不得吃掉兄弟件");
    }

    /// 单件模板（整行就是一枚 `Image`）同样生效；图源取不到时**静默不画**、不 panic、
    /// 也不留空矩形占位（与 Table 单元格 `Image` 同一取舍）。
    #[test]
    fn single_image_template_and_missing_source() {
        let tree = Tree::new(0.0, 0.0, 400.0, 40.0);
        seed_pill(&tree);
        let node = TNode::leaf("A");

        let mut tally = TreeShapeTally::new();
        tree.render_item_with_template(RenderItemWithTemplateArgs { render: &mut tally, template: &image_child(PILL, 56.0, 20.0), item_x: 0.0, item_y: 0.0, item_w: 400.0, item_h: 36.0, depth: 0, is_hovered: false, is_selected: false, index: 0, key: "A", display_value: "A", has_children: false, is_expanded: false, checked: false, indeterminate: false, node_data: &node });
        assert_eq!(tally.images, 1, "单件 Image 模板应落一笔位图");
        let hit_rects = tally.rects;

        let mut tally = TreeShapeTally::new();
        tree.render_item_with_template(RenderItemWithTemplateArgs { render: &mut tally, template: &image_child("assets/test/__m92_absent__.png", 56.0, 20.0), item_x: 0.0, item_y: 0.0, item_w: 400.0, item_h: 36.0, depth: 0, is_hovered: false, is_selected: false, index: 0, key: "A", display_value: "A", has_children: false, is_expanded: false, checked: false, indeterminate: false, node_data: &node });
        assert_eq!(tally.images, 0, "位图取不到时一笔不画（负缓存已生效，不 panic）");
        // `rects` 的基线是行背景那一笔：取不到图时既不该退化成占位矩形，也不该整个不画行。
        assert_eq!(tally.rects, hit_rects, "缺图只影响位图那一笔，行背景应与命中时同口径");
    }

    /// 带字段取值的树节点：`TNode::get_value` 恒回 `None`，测不出「每行取不同图」，
    /// 故另立一个能把 `bar` 字段吐回去的同形数据。
    #[derive(Clone)]
    struct PillNode {
        label: &'static str,
        bar: &'static str,
    }

    impl TreeItemData for PillNode {
        fn key(&self) -> String {
            self.label.to_string()
        }
        fn get_value(&self, field: &str) -> Option<String> {
            // 只认 `bar`：`icon` 会被 `node_icon_path` 另走节点图标通道，混进来就对不上账。
            (field == "bar").then(|| self.bar.to_string())
        }
        fn display_value(&self) -> String {
            self.label.to_string()
        }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
            Box::new(self.clone())
        }
        fn clone_box(&self) -> Box<dyn TreeItemData> {
            Box::new(self.clone())
        }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> {
            Vec::new()
        }
    }

    /// `src` 里的 `{{field}}` 按行数据解析：同一个模板，A 行画得出胶囊、B 行（该字段为空）
    /// 一笔不画。业务原先被迫把整列退化成正则里挑色名的文字（ 现象 1），
    /// 本条钉的就是「切图路径能随行走」这条绕行之所以不再必要。
    #[test]
    fn image_src_resolves_per_row_field_interpolation() {
        let tree = Tree::new(0.0, 0.0, 400.0, 40.0);
        seed_pill(&tree);
        let tpl = image_child("{{bar}}", 56.0, 20.0);

        let mut hit = TreeShapeTally::new();
        tree.render_item_with_template(RenderItemWithTemplateArgs { render: &mut hit, template: &tpl, item_x: 0.0, item_y: 0.0, item_w: 400.0, item_h: 36.0, depth: 0, is_hovered: false, is_selected: false, index: 0, key: "A", display_value: "A", has_children: false, is_expanded: false, checked: false, indeterminate: false, node_data: &PillNode { label: "A", bar: PILL } });
        assert_eq!(hit.images, 1, "`{{bar}}` 应被解析成该行自己的图源并落笔");

        let mut miss = TreeShapeTally::new();
        tree.render_item_with_template(RenderItemWithTemplateArgs { render: &mut miss, template: &tpl, item_x: 0.0, item_y: 0.0, item_w: 400.0, item_h: 36.0, depth: 0, is_hovered: false, is_selected: false, index: 1, key: "B", display_value: "B", has_children: false, is_expanded: false, checked: false, indeterminate: false, node_data: &PillNode { label: "B", bar: "" } });
        assert_eq!(miss.images, 0, "字段为空的行解析后是空路径 ⇒ 一笔不画（不得退化成上一行的图）");
    }

    /// 带 `icon` 字段的节点：该字段会被 `node_icon_path` 另走「自动节点图标」通道，
    /// 渲染侧据此把整条模板右移一个图标位（`16 + 6`）。
    #[derive(Clone)]
    struct IconNode {
        label: &'static str,
        icon: &'static str,
    }

    impl TreeItemData for IconNode {
        fn key(&self) -> String {
            self.label.to_string()
        }
        fn get_value(&self, field: &str) -> Option<String> {
            (field == "icon").then(|| self.icon.to_string())
        }
        fn display_value(&self) -> String {
            self.label.to_string()
        }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
            Box::new(self.clone())
        }
        fn clone_box(&self) -> Box<dyn TreeItemData> {
            Box::new(self.clone())
        }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> {
            Vec::new()
        }
    }

    ///  余项：模板内容的 `@click` 热区必须跟着「自动节点图标」一起右移。
    /// 旧写法只在渲染侧加了 `icon_offset`，命中侧漏了那一段 ⇒ 带 icon 的行里热区比画面
    /// **左移 22px**：点按钮右缘没反应，点按钮左侧的图标反倒触发。
    /// 同时钉住「`icon` 为空」这一档逐位等于改造前（零回归基线）。
    #[test]
    fn auto_node_icon_shifts_both_paint_and_hit_area() {
        fn row_tpl() -> Component {
            let mut button = Component::new("Button".to_string());
            button.attributes.insert("width".to_string(), AttrValue::Number(60.0, Some("px".to_string())));
            button.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".to_string())));
            button.attributes.insert("@click".to_string(), AttrValue::String("click_node".to_string()));
            let mut row = Component::new("HLayout".to_string());
            row.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".to_string())));
            row.children.push(button);
            row
        }

        // 有 icon：内容起点 = 箭头列(20) + 图标位(22) ⇒ 按钮覆盖 42..102
        let mut with_icon = Tree::new(0.0, 0.0, 400.0, 300.0);
        seed_pill(&with_icon);
        with_icon.set_data(vec![IconNode { label: "A", icon: PILL }]);
        with_icon.set_item_layout_template(row_tpl());
        assert_eq!(with_icon.get_clicked_child(60.0, 18.0, 0).as_deref(), Some("click_node"), "按钮画面中部应命中");
        assert_eq!(with_icon.get_clicked_child(96.0, 18.0, 0).as_deref(), Some("click_node"), "按钮右缘内侧应命中");
        assert_eq!(
            with_icon.get_clicked_child(30.0, 18.0, 0),
            None,
            "落在图标位上的那点不该算按钮（旧实现恰恰只在这里有热区）"
        );

        // 无 icon（空白串同样视为无）：起点仍 20 ⇒ 热区逐位等于改造前
        let mut bare = Tree::new(0.0, 0.0, 400.0, 300.0);
        seed_pill(&bare);
        bare.set_data(vec![IconNode { label: "A", icon: "   " }]);
        bare.set_item_layout_template(row_tpl());
        assert_eq!(bare.get_clicked_child(30.0, 18.0, 0).as_deref(), Some("click_node"), "无图标行的热区不得位移");
        assert_eq!(bare.get_clicked_child(96.0, 18.0, 0), None);
    }

    /// 第五处同步（演示页）：`huiyu-gui-example` 的 Tree 行模板里必须真带一枚 `Image` 子件——
    /// 「框架支持但示例页看不到」等于没交付（本仓口径：文档结论以能跑通的演示页为准）。
    #[test]
    fn example_row_template_showcases_the_image_child() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../huiyu-gui-example/assets/ui/ac/tree_item.ui");
        let Ok(src) = std::fs::read_to_string(&path) else { return };
        let body = src.replace(' ', "");
        assert!(
            body.contains("Image{src:\"{{badge}}\""),
            "演示页行模板应带 `Image {{badge}}` 子件"
        );
    }

    // ======================== 默认展开 / 默认选中 / 默认勾选 ========================

    /// 三层样本：A( A1( A1a ), A2 ), B —— 全展开时可见 5 行。
    fn nested_nodes() -> Vec<TNode> {
        vec![
            TNode::with(
                "A",
                vec![TNode::with("A1", vec![TNode::leaf("A1a")]), TNode::leaf("A2")],
            ),
            TNode::leaf("B"),
        ]
    }

    /// `default-expand-level: 2` 只展开根层：第 2 层可见、第 3 层叶子仍隐藏。
    #[test]
    fn default_expand_level_opens_exact_levels() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expand_level = 2;
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 4, "A / A1 / A2 / B：A1a 藏在未展开的 A1 里");
        assert_eq!(tree.collect_expanded_paths(), vec![vec![0usize]], "只有根 A 被展开");
    }

    /// `default-expand-all` 优先：整棵树铺开（与 `default-expand-level` 同时写也不打折）。
    #[test]
    fn default_expand_all_wins_over_level() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expand_all = true;
        tree.default_expand_level = 2;
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 5);
        // expand_all 会把叶子也置成 expanded，故只看关键分支是否已铺开
        let expanded = tree.collect_expanded_paths();
        assert!(expanded.contains(&vec![0usize]) && expanded.contains(&vec![0, 0]), "A 与 A1 都展开");
    }

    /// `default-expanded` 按索引路径指定要展开的节点（不改动其它分支）。
    #[test]
    fn default_expanded_paths_open_listed_nodes() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expanded_paths = Tree::parse_path_list("0/0, 9");
        tree.set_data(nested_nodes());
        assert_eq!(tree.collect_expanded_paths(), vec![vec![0usize, 0]], "A1 展开（A 不展开时子行仍不可见）");
        assert_eq!(tree.visible_count(), 2, "A 未展开，故只看到 A 与 B");
    }

    /// 默认选中按 `#[key]` 命中，并自动展开祖先链——否则会出现「选中了却看不见」。
    #[test]
    fn default_selected_by_key_expands_ancestors() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_selected = Some("A1a".to_string());
        tree.set_data(nested_nodes());
        assert_eq!(tree.get_selected_path(), Some(&[0usize, 0, 0][..]));
        assert_eq!(tree.get_selected_key().as_deref(), Some("A1a"));
        assert_eq!(tree.visible_count(), 5, "选中项所在分支被展开，应能看到它");
    }

    /// key 未命中时 `default-selected` 退回索引路径解释（`"1"` → 第 2 个根节点）。
    #[test]
    fn default_selected_falls_back_to_index_path() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_selected = Some("1".to_string());
        tree.set_data(nested_nodes());
        assert_eq!(tree.get_selected_key().as_deref(), Some("B"));
    }

    /// `default-checked` 按 key 勾选并联动祖先：叶子全选中会把父节点顶成全选，
    /// 兄弟未选则父节点成半选（与手点复选框同一收尾）。
    #[test]
    fn default_checked_keys_sync_ancestors() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.checkable = true;
        tree.default_checked_keys = Tree::parse_key_list("A1a");
        tree.set_data(nested_nodes());
        // A1 只有一个子节点 A1a → 全选；A 的另一个子节点 A2 未选 → 半选
        assert_eq!(tree.get_checked_keys(), vec!["A1".to_string(), "A1a".to_string()]);
        let a = tree.find_node_by_path(&[0]).expect("根 A 应存在");
        assert!(!a.checked && a.indeterminate, "子节点没全选 → 父节点半选");
    }

    /// 默认值只应用一次：应用侧反复推送 `data` 不会把用户折叠过的分支又弹开。
    #[test]
    fn defaults_apply_once_and_survive_data_refresh() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expand_all = true;
        tree.default_selected = Some("B".to_string());
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 5);

        // 用户手动收起 A
        tree.collapse_node(&[0]);
        assert_eq!(tree.visible_count(), 2);

        // 再次推送同一份数据（sync_view_data 的常规节奏）
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 2, "用户折叠态不应被默认值重置");
        assert_eq!(tree.get_selected_key().as_deref(), Some("B"));
    }

    /// 复选框可配：`checkable` 关掉后点行首不再勾选；`show-checkbox` 是等价别名。
    #[test]
    fn checkable_toggle_gates_checkbox_hit() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 300.0);
        tree.set_data(vec![TNode::leaf("A")]);
        tree.set_attr("checkable", "false");
        assert!(!tree.checkable);
        // 关掉时点复选框列 = 普通选中，不产生勾选
        tree.handle_mouse_pressed(25.0, 10.0);
        assert!(tree.get_checked_keys().is_empty());

        tree.set_attr("show-checkbox", "true");
        assert!(tree.checkable);
        tree.handle_mouse_pressed(25.0, 10.0);
        assert_eq!(tree.get_checked_keys(), vec!["A".to_string()]);
    }

    /// 运行期改默认值立即重放（不必重建组件）：`set_attr("default-expand-level", "3")` 当场展开。
    #[test]
    fn set_attr_replays_defaults_at_runtime() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 2, "默认全折叠");

        tree.set_attr("default-expand-level", "3");
        assert_eq!(tree.visible_count(), 5);

        tree.set_attr("default-selected", "1");
        assert_eq!(tree.get_selected_key().as_deref(), Some("B"));
        // 未识别属性回落到公共几何兜底
        tree.set_attr("width", "260");
        assert_eq!(tree.width, 260.0);
    }

    // ======================== ·/ ========================

    /// `content_start_x` 与命中侧 depth-0 基线同源。
    /// 默认（不可勾选）⇒ x+20；`set_checkable(true)` ⇒ x+40（额外留 20px 复选框列）。
    #[test]
    fn tree_content_start_x_matches_hit_baseline() {
        // x = 12 非 0，能暴露「getter 把 x 抹平为一律 20」这类回归
        let mut tree = Tree::new(12.0, 0.0, 200.0, 600.0);
        assert_eq!(tree.content_start_x(), 12.0 + 20.0, "不可勾选时 depth-0 内容起点 = x + 20");
        tree.set_checkable(true);
        assert_eq!(tree.content_start_x(), 12.0 + 40.0, "勾选列占额外 20px ⇒ 内容起点再右移一档");
        tree.set_checkable(false);
        assert_eq!(tree.content_start_x(), 12.0 + 20.0, "回到未勾选时基线应逐字还原");
    }

    /// 搜索额外字段 `search-fields`。行内仅靠声明字段命中的节点，
    /// 声明该字段 ⇒ 可见；未声明 ⇒ 不可见（对照零回归：空表只看 display_value + key）。
    #[test]
    fn search_fields_match_hits_declared_field() {
        // 「仅靠 org_code 命中」的行：display_value = 人名、key = id，都不包含 needle
        let rows = vec![
            SearchNode { id: "u1", name: "张三", org_code: "HG-001" },
            SearchNode { id: "u2", name: "李四", org_code: "OTHER" },
        ];

        // 声明 org_code ⇒ 只有 u1 命中（org_code 包含 "hg"）
        let mut t1 = Tree::new(0.0, 0.0, 200.0, 600.0);
        t1.searchable = true;
        t1.set_attr("search-fields", "org_code");
        t1.set_data(rows.clone());
        t1.set_search_keyword("hg");
        assert_eq!(t1.visible_count(), 1, "声明字段命中 ⇒ 仅 u1 可见，实得 {}", t1.visible_count());

        // 未声明 ⇒ 逐字等于改造前（只看 display_value + key），同一 keyword 无人命中
        let mut t2 = Tree::new(0.0, 0.0, 200.0, 600.0);
        t2.searchable = true;
        t2.set_data(rows);
        t2.set_search_keyword("hg");
        assert_eq!(t2.visible_count(), 0, "search-fields 缺省 ⇒ 声明字段的命中不得回归性拉高可见行");
    }

    // ======================== ：Tree 搜索接入面 ========================

    fn search_rows() -> Vec<SearchNode> {
        vec![
            SearchNode { id: "u1", name: "张三", org_code: "HG-001" },
            SearchNode { id: "u9", name: "李四", org_code: "OTHER" },
        ]
    }

    /// 默认 `search-match-key = true` ⇒ 只出现在 `#[key]` 里的 needle 仍能命中
    /// （存量口径，零回归）。
    #[test]
    fn search_match_key_default_keeps_key_hits() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        assert!(tree.search_match_key, "search_match_key 默认应 true（存量口径）");
        tree.set_data(search_rows());
        // "u1" 只存在于 key；display_value（张三/李四）与 org_code 都不包含它
        tree.set_search_keyword("u1");
        assert_eq!(tree.visible_row_count(), 1, "默认口径下 key 参与匹配 ⇒ u1 行可见");
    }

    /// `search-match-key: false` ⇒ `key()` 退出匹配环，同一 needle 不再命中；
    /// display_value / search-fields 的命中照旧。
    #[test]
    fn search_match_key_off_excludes_key_from_hits() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.set_data(search_rows());
        tree.set_attr("search-match-key", "false");
        assert!(!tree.search_match_key);

        tree.set_search_keyword("u1");
        assert_eq!(tree.visible_row_count(), 0, "关掉 key 匹配后，仅 key 命中的行不得再可见");

        // 其余判据不受影响：display_value 命中照常
        tree.set_search_keyword("张");
        assert_eq!(tree.visible_row_count(), 1, "display_value 命中与 key 开关正交");

        // 运行期再打开 ⇒ 同一关键词重算后 key 命中重新生效
        tree.set_search_match_key(true);
        tree.set_search_keyword("u1");
        assert_eq!(tree.visible_row_count(), 1, "重新打开应立刻重建过滤集合");
    }

    /// `filter-text` 属性（及别名 `search-keyword`）直接写关键词 ⇒ 自动打开
    /// `searchable`；再关开关后用**同一个**关键词重设仍要重建（否则留下空可见集把整棵树藏掉）。
    #[test]
    fn filter_text_attr_auto_enables_searchable() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.set_data(search_rows());
        assert!(!tree.searchable);

        tree.set_attr("filter-text", "张");
        assert!(tree.searchable, "写了非空 filter-text 应顺带打开 searchable");
        assert_eq!(tree.search_keyword(), "张");
        assert_eq!(tree.visible_row_count(), 1, "关键词已生效 ⇒ 树应真的被过滤");

        // 关掉过滤（关键词不丢）再用同一关键词重设：这是「Input 点 × 后又打字回到原词」的形状
        tree.set_searchable(false);
        assert_eq!(tree.visible_row_count(), 2, "关掉搜索 ⇒ 全部行可见");
        tree.set_attr("search-keyword", "张");
        assert_eq!(tree.visible_row_count(), 1, "同一关键词也要重建过滤集合，否则可见集为空");
    }

    /// 公开计数与内部 `visible_count` 同一读数（含折叠与过滤）。
    #[test]
    fn visible_row_count_matches_visible_count() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_row_count(), tree.visible_count(), "默认全折叠");
        tree.expand_all();
        assert_eq!(tree.visible_row_count(), tree.visible_count(), "展开后同样同源");
    }

    /// `reapply-defaults` 关闭（默认）时保持既有「默认值只应用一次」语义。
    #[test]
    fn reapply_defaults_off_keeps_once_semantics() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expand_all = true;
        // 默认 false ⇒ 与既有回归 defaults_apply_once_and_survive_data_refresh 逐字同行为
        assert!(!tree.reapply_defaults, "reapply_defaults 默认应 false（零回归）");
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 5);
        tree.collapse_node(&[0]);
        assert_eq!(tree.visible_count(), 2);
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 2, "默认 false ⇒ 用户折叠态不得被重放默认值弹开");
    }

    /// `reapply-defaults` 开启后，每次 `set_data` 都强制重放默认展开。
    #[test]
    fn reapply_defaults_true_reapplies_on_data_refresh() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.default_expand_all = true;
        tree.set_attr("reapply-defaults", "true");
        assert!(tree.reapply_defaults);
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 5);
        tree.collapse_node(&[0]);
        assert_eq!(tree.visible_count(), 2);
        tree.set_data(nested_nodes());
        assert_eq!(tree.visible_count(), 5, "reapply-defaults=true ⇒ 二次 set_data 重新按 default-expand-* 铺开");
    }

    /// 关闭（模型清空 ⇒ 空推送）再打开（新数据到达）后，默认勾选必须重新应用。
    ///
    /// 业务背景（管理科室对话框）：关闭时 View 清空行模型，数据回灌推**空数组**；此前
    /// 空推送不会退回「无数据态」，`defaults_applied` 残留 true ⇒ 重开时全新（全未勾）节点
    /// 的默认勾选被跳过——真机实测：统计行「已选 4 个科室」在、树行在、勾选全丢。
    #[test]
    fn empty_push_resets_defaults_for_reopen() {
        let boxed = |v: Vec<TNode>| -> Vec<Box<dyn TreeItemData>> {
            v.into_iter().map(|n| Box::new(n) as Box<dyn TreeItemData>).collect()
        };
        let mut tree = Tree::new(0.0, 0.0, 200.0, 600.0);
        tree.checkable = true;
        tree.set_attr("default-checked", "A1,B");

        // 首次打开：数据到达，默认勾选应用（A1 + 容器 B + B1）
        tree.set_data_from_items(boxed(nested_nodes()));
        assert_eq!(tree.get_checked_keys().len(), 3, "首次打开：默认勾选生效");

        // 关闭：模型清空 ⇒ 数据回灌推空数组 → 必须退回无数据态
        tree.set_data_from_items(boxed(Vec::new()));
        assert_eq!(tree.root_count(), 0);
        assert!(!tree.defaults_applied, "空推送必须复位 defaults_applied（退回无数据态）");

        // 重新打开：新数据（全未勾的新节点）到达，默认勾选必须重新应用
        tree.set_data_from_items(boxed(nested_nodes()));
        assert_eq!(
            tree.get_checked_keys().len(),
            3,
            "重开后默认勾选必须重新应用（此前 defaults_applied 残留导致勾选全丢）"
        );
    }

    ///  搜索字段测试专用节点：`get_value("org_code")` 回返字段内容，其他字段回 `None`。
    #[derive(Clone)]
    struct SearchNode {
        id: &'static str,
        name: &'static str,
        org_code: &'static str,
    }

    impl TreeItemData for SearchNode {
        fn key(&self) -> String {
            self.id.to_string()
        }
        fn get_value(&self, field: &str) -> Option<String> {
            match field {
                "org_code" => Some(self.org_code.to_string()),
                "name" => Some(self.name.to_string()),
                _ => None,
            }
        }
        fn display_value(&self) -> String {
            self.name.to_string()
        }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
            Box::new(self.clone())
        }
        fn clone_box(&self) -> Box<dyn TreeItemData> {
            Box::new(self.clone())
        }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> {
            Vec::new()
        }
    }

    // ===== ：Tree 的行区间取自 `virtual_view` 基座（判据 1 的组件侧读数 + 零回归）=====

    /// 渲染探针（与 `list.rs` 的 `RectProbe` 同形）：记录所有矩形与文本，用来数
    /// 「真正落到绘制指令上的行」。Tree 此前没有任何渲染金标 ⇒ 区间裁剪是否少画一行无从判定，
    /// 本节的三条判据都挂在这个探针上。
    struct RectProbe {
        rects: Vec<(i32, i32, i32, i32)>,
        texts: Vec<(i32, i32, String)>,
    }

    impl RectProbe {
        fn new() -> Self {
            Self { rects: Vec::new(), texts: Vec::new() }
        }

        /// 行背景那一族矩形的顶缘 `y`（每行一条）。
        ///
        /// `w × h` 足以唯一锁定行背景：整件底纹是 `width × height`（本组用例里 height ≠ row_height），
        /// 滚动条宽 6，`draw_border` 未声明边框/焦点时直接早退不产生矩形。
        fn row_bands(&self, w: i32, h: i32) -> Vec<i32> {
            self.rects.iter()
                .filter(|&&(_, _, rw, rh)| rw == w && rh == h)
                .map(|&(_, y, _, _)| y)
                .collect()
        }

        /// 绘制出来的行文本（默认渲染每行恰一行文本，按绘制序 = 展平行序）。
        fn labels(&self) -> Vec<String> {
            self.texts.iter().map(|(_, _, t)| t.clone()).collect()
        }
    }

    impl Render for RectProbe {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(ShapeAttr(rect, _)) => {
                    self.rects.push((rect.x, rect.y, rect.width, rect.height));
                }
                Shape::Text(ShapeAttr(text, _)) => self.texts.push((text.x, text.y, text.content)),
                _ => {}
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

    /// 大数据量样本节点：`TNode` 的 label 是 `&'static str`，装不下成千上万个动态项，
    /// 而本节要按行号对账 ⇒ 另立一个持 `String` 的同形数据。
    #[derive(Clone)]
    struct BulkNode {
        label: String,
        kids: Vec<BulkNode>,
    }

    impl BulkNode {
        fn leaf(label: impl Into<String>) -> Self {
            Self { label: label.into(), kids: Vec::new() }
        }
    }

    impl TreeItemData for BulkNode {
        fn key(&self) -> String {
            self.label.clone()
        }
        fn get_value(&self, _field: &str) -> Option<String> {
            None
        }
        fn display_value(&self) -> String {
            self.label.clone()
        }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
            Box::new(self.clone())
        }
        fn clone_box(&self) -> Box<dyn TreeItemData> {
            Box::new(self.clone())
        }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> {
            self.kids.iter().map(|k| Box::new(k.clone()) as Box<dyn TreeItemData>).collect()
        }
    }

    /// 深度 `d` 的满二叉树，标签按**深度优先前序**编号（`n0 / n1 / …`）。
    /// 于是「展平后的第 i 行」必然叫 `ni`——区间裁剪（含整棵子树跳过）只要数错一行就会露出来。
    fn numbered_tree(d: usize, counter: &mut usize) -> BulkNode {
        let label = format!("n{counter}");
        *counter += 1;
        let kids = if d == 0 {
            Vec::new()
        } else {
            vec![numbered_tree(d - 1, counter), numbered_tree(d - 1, counter)]
        };
        BulkNode { label, kids }
    }

    /// 判据 1（本仓形态）：五千行、视口 100、行步进 30，深滚到第 1666 行附近 ⇒
    /// 落到绘制指令上的行数 = 基座区间行数（6 行），不是 5000。
    /// 文本侧一并断言：区间外的行**一次都不进**渲染递归的绘制体（旧写法虽不画却照样逐行计数下钻）。
    #[test]
    fn deep_scroll_walks_only_the_visible_rows() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 100.0);
        tree.set_data((0..5_000usize).map(|i| BulkNode::leaf(format!("N{i}"))).collect());
        assert_eq!(tree.visible_count(), 5_000);

        tree.scroll_offset = 50_000.0;
        let range = tree.visible_row_range(tree.visible_count(), tree.row_height);
        // first = floor(50000/30) = 1666，rows = ceil(100/30)+1 = 5 ⇒ end = 1671；上缓冲 1 行 ⇒ start = 1665。
        assert_eq!((range.start, range.end), (1665, 1671), "区间应随深滚平移而行数不失控");

        let mut probe = RectProbe::new();
        tree.render(&mut probe);
        let bands = probe.row_bands(200, 30);
        assert_eq!(bands.len(), range.len(), "绘制行数应逐行等于基座区间行数");
        assert!(bands.len() <= 8, "深滚仍在全量下钻：{} 行", bands.len());
        assert_eq!(
            probe.labels(),
            (1665..1671).map(|i| format!("N{i}")).collect::<Vec<String>>(),
            "画出的应是区间内那几行，且按展平序"
        );
        // 行顶缘 = y + i × pitch - offset（与命中侧同一条算式，跳过子树后仍须对上）
        assert_eq!(bands.first(), Some(&(1665 * 30 - 50_000)), "首行顶缘错位");
    }

    ///  的**对外读数口**：`virtual_stats()` 必须与组件内部那条唯一算式逐字段同源
    /// （`list.rs` 有一条同名金标守住同一件事；断「同源」而非断「值」，理由见 [`VirtualStats`]）。
    #[test]
    fn virtual_stats_mirror_the_single_visible_range_formula() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 100.0);
        tree.set_data((0..5_000usize).map(|i| BulkNode::leaf(format!("N{i}"))).collect());

        let top = tree.virtual_stats();
        let count = tree.visible_count();
        let range = tree.visible_row_range(count, tree.row_height);
        assert_eq!((top.total, top.walked, top.first), (count, range.len(), range.start), "读数应与基座区间逐字段同源");
        assert_eq!(count, 5_000);
        assert_eq!(top.extent, tree.content_height());
        assert_eq!(top.max_offset, tree.get_max_scroll_offset());
        assert_eq!(top.offset, 0.0);
        assert!(top.walk_ratio() < 0.002, "五千叶只该走几行，实得比值 {}", top.walk_ratio());

        // 深滚：起点平移、行数仍常数级 —— 这正是 D3 相对旧「逐行下钻计数」省下的那部分。
        tree.restore_scroll_offset(50_000.0);
        let deep = tree.virtual_stats();
        let deep_range = tree.visible_row_range(tree.visible_count(), tree.row_height);
        assert_eq!((deep.first, deep.walked), (deep_range.start, deep_range.len()));
        assert!(deep.first > top.first, "深滚后区间起点应随 offset 平移");
        assert!(deep.walked <= 10, "深滚后行数应仍是常数级，实得 {}", deep.walked);
        assert_eq!(deep.offset, tree.scroll_offset);
        assert!(deep.first + deep.walked <= deep.total, "区间不得越出可见行数");
    }

    /// 零回归金标：区间裁剪后**不得少画**旧浮点判据会画的任何一行——少一行就表现为滚动时缺一格
    /// 行背景/缺一截箭头。扫一片几何组合（行高 / 视口 / 滚动偏移），只要求「旧画 ⇒ 新在」：
    /// 区间允许多出裁剪区外的行（落在 `push_clip` 之外，逐像素不可见），换取循环上界可静态确定。
    #[test]
    fn render_covers_every_row_the_old_clip_drew() {
        for &pitch in &[16.0f32, 30.0, 45.0] {
            for &extent in &[60.0f32, 100.0, 300.0] {
                for &offset in &[0.0f32, 1.0, 17.5, 480.0, 10_000.0] {
                    let mut tree = Tree::new(0.0, 0.0, 200.0, extent);
                    tree.row_height = pitch;
                    tree.set_data((0..400usize).map(|i| BulkNode::leaf(format!("N{i}"))).collect());
                    tree.scroll_offset = offset;
                    let count = tree.visible_count();

                    let mut probe = RectProbe::new();
                    tree.render(&mut probe);
                    let drawn = probe.row_bands(200, pitch as i32);
                    assert!(
                        drawn.len() <= (extent / pitch).ceil() as usize + 3,
                        "pitch={pitch} extent={extent} offset={offset}：绘制行数失控：{} 行",
                        drawn.len()
                    );

                    for i in 0..count {
                        let item_y = tree.y + i as f32 * pitch - offset;
                        let old_drew = !(item_y + pitch < tree.y || item_y > tree.y + extent);
                        assert!(
                            !old_drew || drawn.contains(&(item_y as i32)),
                            "pitch={pitch} extent={extent} offset={offset}：旧判据会画第 {i} 行（y={item_y}），区间裁剪后漏了"
                        );
                    }
                }
            }
        }
    }

    /// 整棵子树一次跳过之后，行号仍必须与「深度优先展平序列」逐行对齐：
    /// `get_node_at_row_index` 是命中侧的展平口径，绘制侧跳错行数会立刻表现为文字错位。
    #[test]
    fn skipped_subtrees_keep_the_flattened_row_order() {
        let mut counter = 0usize;
        let root = numbered_tree(6, &mut counter); // 2^7-1 = 127 行
        let mut tree = Tree::new(0.0, 0.0, 200.0, 90.0);
        tree.set_data(vec![root]);
        tree.expand_all();
        assert_eq!(tree.visible_count(), 127);

        tree.scroll_offset = 1_500.0;
        let range = tree.visible_row_range(tree.visible_count(), tree.row_height);
        assert_eq!((range.start, range.end), (49, 54), "first=50、上缓冲 1 行、末行露头");

        let expect: Vec<String> = range
            .iter()
            .map(|i| tree.get_node_at_row_index(i).expect("区间内的行必有对应节点").2)
            .collect();
        let mut probe = RectProbe::new();
        tree.render(&mut probe);
        assert_eq!(probe.labels(), expect, "跳过子树后绘制行序应与展平序一致");
        assert_eq!(probe.row_bands(200, 30).len(), range.len());
    }

    /// 过滤态走同一区间：`subtree_visible_count` 在过滤档必须复现 `count_visible_in` 的行数口径，
    /// 数错就表现为「搜出来 3 行、画出来 2 行」（或反过来画进被过滤掉的分支）。
    #[test]
    fn filtered_tree_paints_only_the_matching_flattened_rows() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 90.0);
        tree.searchable = true;
        tree.set_data(vec![
            TNode::with("A", vec![TNode::leaf("A1"), TNode::leaf("A2")]),
            TNode::with("B", vec![TNode::leaf("B1")]),
            TNode::leaf("C"),
        ]);
        tree.set_search_keyword("a");
        let count = tree.visible_count();
        assert_eq!(count, 3, "过滤后只剩 A / A1 / A2（B / B1 / C 不进序列）");

        let range = tree.visible_row_range(count, tree.row_height);
        assert_eq!((range.start, range.end), (0, 3));

        let mut probe = RectProbe::new();
        tree.render(&mut probe);
        assert_eq!(
            probe.labels(),
            vec!["A".to_string(), "A1".to_string(), "A2".to_string()],
            "被过滤掉的分支一行都不该画"
        );
    }

    ///  的**收口金标**：内容总高改走基座 [`content_extent`](crate::component::virtual_view::content_extent)
    /// 之后，必须与收口前那四处内联 `行数 × row_height`（`gap` 恒 0）**逐位相等**，且与绘制区间自洽——
    /// 滚到底时末行既进区间、又被真画出来、滑块同时贴底。
    ///
    /// 这三件事此前各自写在 `get_max_scroll_offset` / `handle_mouse_drag` / `scrollbar_rect` /
    /// `draw_scrollbar` 里，是四份可以独立漂移的算式（漂移的观感就是快滑时滑块与内容错峰）。
    /// 本条断言不测「值等于多少」，测的是「四个出口是否同源」——只有收口才可能成立。
    #[test]
    fn content_height_agrees_with_range_scrollbar_and_hit_test() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 90.0);
        tree.set_data((0..120usize).map(|i| BulkNode::leaf(format!("N{i}"))).collect());
        let count = tree.visible_count();
        assert_eq!(count, 120);
        // 逐位等价（Tree 无行间距 ⇒ 基座那份与旧内联一样是 count × pitch）。
        assert_eq!(tree.content_height(), count as f32 * tree.row_height);
        assert_eq!(tree.get_max_scroll_offset(), count as f32 * tree.row_height - 90.0);

        // 滚到底：末行进区间 → 被画出来 → 滑块贴视口下缘，三者必须同时成立。
        let max = tree.get_max_scroll_offset();
        tree.restore_scroll_offset(max);
        let range = tree.visible_row_range(count, tree.row_height);
        assert_eq!(range.end, count, "滚到底却画不到末行：总高与绘制区间已分叉");
        let mut probe = RectProbe::new();
        tree.render(&mut probe);
        assert!(probe.labels().iter().any(|l| l == "N119"), "末行应落到绘制文本上：{:?}", probe.labels());
        let (_sx, sy, sh) = tree.scrollbar_rect().expect("内容超出视口应存在滑块");
        assert!(
            (sy + sh - (tree.y + tree.height)).abs() <= 1.5,
            "滚到底滑块应贴底，实得底缘 {sy}",
        );

        // 非法几何与 visible_range 同一条尺：行高 0 / 非有限一律「没有内容」⇒ 不出滑块、不可滚。
        for &pitch in &[0.0f32, -20.0, f32::INFINITY] {
            let mut bad = Tree::new(0.0, 0.0, 200.0, 90.0);
            bad.row_height = pitch;
            bad.set_data((0..120usize).map(|i| BulkNode::leaf(format!("N{i}"))).collect());
            assert_eq!(bad.content_height(), 0.0, "pitch={pitch} 不应算出内容高度");
            assert_eq!(bad.get_max_scroll_offset(), 0.0, "pitch={pitch} 竟可滚动");
            assert!(bad.scrollbar_rect().is_none(), "pitch={pitch} 竟画出滑块");
        }
    }

    /// advice §7 / §11 / §12：行模板颜色属性支持 `{{field}}` / `$field` / `var(--token)` 插值，
    /// 业务层无需为每行方法徽标预渲染 PNG 色板。
    #[derive(Clone)]
    struct ColorNode {
        label: &'static str,
        fg: &'static str,
        bg: &'static str,
        badge_width: &'static str,
    }

    impl TreeItemData for ColorNode {
        fn key(&self) -> String { self.label.to_string() }
        fn get_value(&self, field: &str) -> Option<String> {
            match field {
                "method_color" => Some(self.fg.to_string()),
                "method_bg" => Some(self.bg.to_string()),
                "badge_width" => Some(self.badge_width.to_string()),
                _ => None,
            }
        }
        fn display_value(&self) -> String { self.label.to_string() }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
        fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.clone()) }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
    }

    #[test]
    fn row_template_color_interpolates_fields_and_bare_dollar_fields() {
        let tree = Tree::new(0.0, 0.0, 260.0, 120.0);
        let data = ColorNode { label: "GET /users", fg: "#409EFF", bg: "#ecf5ff", badge_width: "40" };
        let comp = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Label { color: "{{method_color}}" background-color: "$method_bg" text: "{{name}} $method_color" }"#,
        ).remove(0);
        let fg = tree.resolve_template_color(&comp, &["color"], 0, "k", "GET /users", &data);
        assert_eq!(fg.map(|c| (c.red, c.green, c.blue)), Some((0x40, 0x9E, 0xFF)));
        let bg = tree.resolve_template_color(&comp, &["background-color"], 0, "k", "GET /users", &data);
        assert_eq!(bg.map(|c| (c.red, c.green, c.blue)), Some((0xEC, 0xF5, 0xFF)));
        let text = tree.resolve_template_with_data("{{name}} $method_color $row.method_bg $unknown", 0, "k", "GET /users", &data);
        assert_eq!(text, "GET /users #409EFF #ecf5ff $unknown");
    }

    /// advice §30：行模板子件 `width` / `height` / `space` 支持按行插值，
    /// 文件夹行与请求行可共用一份 `TreeItemLayout` 而不再预留固定徽标槽宽。
    #[test]
    fn row_template_size_interpolates_per_row_fields() {
        let tree = Tree::new(0.0, 0.0, 260.0, 120.0);
        let folder = ColorNode { label: "Folder", fg: "#000000", bg: "#ffffff", badge_width: "16" };
        let request = ColorNode { label: "GET /users", fg: "#409EFF", bg: "#ecf5ff", badge_width: "40" };
        let row = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"HLayout { space: "4" Image { width: "{{badge_width}}" height: "18" } Label { width: "120" } }"#,
        ).remove(0);
        fn ctx<'a>(d: &'a dyn TreeItemData) -> RowDataCtx<'a> {
            RowDataCtx { data: d, index: 0, key: "k".into(), display_value: "x".into() }
        }
        let p1 = tree.calc_hlayout_child_positions(&row, 0.0, 0.0, 260.0, 30.0, Some(&ctx(&folder)));
        let p2 = tree.calc_hlayout_child_positions(&row, 0.0, 0.0, 260.0, 30.0, Some(&ctx(&request)));
        assert_eq!(p1[0].2, 16.0, "文件夹行徽标槽应随行收窄");
        assert_eq!(p2[0].2, 40.0, "请求行徽标槽保持 40px");
        assert_eq!(p1[1].0 - (p1[0].0 + p1[0].2), 4.0);
        assert_eq!(p2[1].0 - (p2[0].0 + p2[0].2), 4.0);
        assert_eq!(p2[1].0 - p1[1].0, 24.0, "按行尺寸变化须同步推动后续兄弟与命中链");
    }

    #[test]
    fn auto_icon_false_disables_implicit_icon_field_hijack() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.auto_icon = false;
        tree.set_data(vec!["GET /users".to_string()]);
        assert_eq!(tree.node_icon_room(&[0]), 0.0, "关闭 auto-icon 后 icon 字段不得挤占模板");
        tree.auto_icon = true;
        assert_eq!(tree.node_icon_room(&[0]), 0.0, "无可用图标路径时仍为 0");
    }

    #[test]
    fn bindable_expand_level_and_expanded_keys() {
        use crate::component::widget::widget_trait::Widget;
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_data(vec![
            TNode::with("root", vec![TNode::with("child", vec![TNode::leaf("grand")])]),
        ]);
        tree.set_attr("expand-level", "3");
        assert!(tree.collect_expanded_paths().contains(&vec![0usize]), "expand-level 3 应展开根");
        assert!(tree.collect_expanded_paths().contains(&vec![0usize, 0]), "expand-level 3 应展开 child");
        tree.set_attr("expand-level", "0");
        assert!(!tree.collect_expanded_paths().contains(&vec![0usize]), "expand-level 0 应收起全部");
        tree.set_attr("expanded-keys", "child");
        assert!(tree.collect_expanded_paths().contains(&vec![0usize]), "按 key 展开应展开祖先");
        assert!(tree.collect_expanded_paths().contains(&vec![0usize, 0]), "按 key 展开应命中目标节点");
        tree.set_attr("expanded-keys", "child");
        assert!(tree.collect_expanded_paths().contains(&vec![0usize]), "同值重放不得冲掉当前展开态");
    }

    /// 0.1.16 回归：节点尚无子项时被 `expanded-keys` 展开，后续数据回填补上子项不得丢展开态。
    #[test]
    fn expanded_leaf_keeps_expansion_when_children_arrive_on_data_refresh() {
        use crate::component::widget::widget_trait::Widget;
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        let initial: Vec<Box<dyn TreeItemData>> = vec![Box::new(TNode::with("root", vec![TNode::leaf("conn")]))];
        tree.set_data_from_items(initial);
        tree.set_attr("expanded-keys", "root,conn");
        assert_eq!(tree.collect_expanded_paths(), vec![vec![0usize], vec![0usize, 0]]);
        // 模拟异步加载完成：conn 节点从叶子变为带库列表的父节点（走模型回灌入口）
        let refreshed: Vec<Box<dyn TreeItemData>> = vec![Box::new(TNode::with(
            "root",
            vec![TNode::with("conn", vec![TNode::leaf("db")])],
        ))];
        tree.set_data_from_items(refreshed);
        assert!(
            tree.collect_expanded_paths().contains(&vec![0usize, 0]),
            "数据回填后原已展开的 conn 节点必须保持展开"
        );
    }

    /// 0.1.16 回归：首次空 `expanded-keys` 重放不得收起用户已手动展开的节点。
    #[test]
    fn first_empty_expanded_keys_does_not_collapse_user_expansion() {
        use crate::component::widget::widget_trait::Widget;
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_data(vec![TNode::with("root", vec![TNode::leaf("child")])]);
        tree.expand_node(&[0usize]);
        assert!(tree.collect_expanded_paths().contains(&vec![0usize]));
        tree.set_attr("expanded-keys", "");
        assert!(
            tree.collect_expanded_paths().contains(&vec![0usize]),
            "首次空 spec 仅登记状态，不得冲掉已有展开态"
        );
        tree.set_attr("expanded-keys", "child");
        tree.set_attr("expanded-keys", "");
        assert!(
            tree.collect_expanded_paths().is_empty(),
            "从非空 spec 切回空 spec 仍应执行 collapse_all"
        );
    }

    /// advice #46：Tree 自绘 HLayout 行模板需逐行解析 `hidden: "{{field}}"`，
    /// 隐藏子件既不占位也不参与命中（⋯ 操作按钮只显示在激活行）。
    #[test]
    fn row_template_hlayout_hidden_interpolates_per_row() {
        #[derive(Clone)]
        struct HiddenNode { label: String, more_hidden: String }
        impl TreeItemData for HiddenNode {
            fn key(&self) -> String { self.label.clone() }
            fn get_value(&self, field_name: &str) -> Option<String> {
                match field_name {
                    "name" => Some(self.label.clone()),
                    "more_hidden" => Some(self.more_hidden.clone()),
                    _ => None,
                }
            }
            fn display_value(&self) -> String { self.label.clone() }
            fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
            fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.clone()) }
            fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
        }
        let tree = Tree::new(0.0, 0.0, 260.0, 120.0);
        let row = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"HLayout { space: "4" Label { width: "120" } Button { text: "⋯" width: "20" hidden: "{{more_hidden}}" @click: "on_more" } }"#,
        ).remove(0);
        fn ctx<'a>(d: &'a dyn TreeItemData) -> RowDataCtx<'a> {
            RowDataCtx { data: d, index: 0, key: "k".into(), display_value: d.display_value() }
        }
        let shown = HiddenNode { label: "active".into(), more_hidden: "false".into() };
        let hidden = HiddenNode { label: "idle".into(), more_hidden: "true".into() };
        let p1 = tree.calc_hlayout_child_positions(&row, 0.0, 0.0, 260.0, 30.0, Some(&ctx(&shown)));
        let p2 = tree.calc_hlayout_child_positions(&row, 0.0, 0.0, 260.0, 30.0, Some(&ctx(&hidden)));
        assert_eq!(p1.len(), 2, "激活行应显示 ⋯ 按钮");
        assert_eq!(p2.len(), 1, "非激活行应隐藏 ⋯ 按钮且不占位");
    }

    #[test]
    fn inline_edit_rect_for_node_matches_row_template_label_geometry() {
        let mut tree = Tree::new(10.0, 20.0, 300.0, 300.0);
        tree.set_data(vec![TNode::leaf("父"), TNode::leaf("目标")]);

        let mut badge = Component::new("Label".to_string());
        badge.attributes.insert("width".to_string(), AttrValue::Number(40.0, Some("px".to_string())));
        let mut name = Component::new("Label".to_string());
        name.attributes.insert("text".to_string(), AttrValue::Interpolation("name".to_string()));
        name.attributes.insert("inline-edit".to_string(), AttrValue::String("true".to_string()));
        name.attributes.insert("width".to_string(), AttrValue::Number(0.0, Some("px".to_string())));
        name.attributes.insert("weight".to_string(), AttrValue::Weight(1));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(30.0, Some("px".to_string())));
        row.attributes.insert("space".to_string(), AttrValue::Number(4.0, Some("px".to_string())));
        row.children.push(badge);
        row.children.push(name);
        tree.set_item_layout_template(row);

        // 内容起点 = x(10)+箭头列(20)=30；徽标 40 + 间距 4 ⇒ 名称列 x=74；
        // 第二行 y=20+30=50；弹性列宽 = 300-(74-10)=236。
        assert_eq!(
            tree.inline_edit_rect_for_node("目标"),
            Some((74.0, 50.0, 236.0, 30.0)),
            "原位编辑矩形应与行模板 Label 的绘制几何逐位一致"
        );
        assert_eq!(tree.inline_edit_rect_for_node("不存在"), None);
    }
}
