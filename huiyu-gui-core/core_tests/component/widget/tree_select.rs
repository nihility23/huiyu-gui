#[cfg(test)]
mod searchable_tests {
    use super::*;

    /// 清除按钮（✕）：hover 且已有选中时出现在下拉箭头位置，点击清空并以空串派发 @change。
    #[test]
    fn clear_zone_click_empties_selection_and_reports_change() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.set_nodes(flat_sample());
        ts.set_value_csv("心内科,呼吸科");
        assert!(ts.has_selection());
        // 命中清除热区（触发框右端；handle_click 吃内容坐标）
        let (z0, z1) = ts.clear_zone();
        let mx = (z0 + z1) / 2.0;
        match ts.handle_click(mx, 16.0, 1) {
            TreeSelectClickAction::Change(Some(v)) => assert_eq!(v, "", "清除应以空串派发 @change"),
            TreeSelectClickAction::Change(None) => panic!("清除不应命中 None 分支"),
            TreeSelectClickAction::Open(_) | TreeSelectClickAction::Close | TreeSelectClickAction::Ignored => {
                panic!("清除热区点击不应落入其他动作分支")
            }
        }
        assert!(!ts.has_selection());
        assert_eq!(ts.display_text(), "");
        // 再点同一位置（无选中）：清除区失效，回到「切换展开」语义
        match ts.handle_click(mx, 16.0, 1) {
            TreeSelectClickAction::Open(_) => {}
            TreeSelectClickAction::Change(_) | TreeSelectClickAction::Close | TreeSelectClickAction::Ignored => {
                panic!("无选中时同一点应展开面板")
            }
        }
    }

    /// 清除区只在「有选中」时接管：热区命中判定随选中态翻转；搜索态不显示/不命中。
    #[test]
    fn clear_zone_gating() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.set_value_csv("心内科");
        ts.is_hovered = true;
        let (z0, z1) = ts.clear_zone();
        let mx = (z0 + z1) / 2.0;
        assert!(ts.clear_zone_hit(mx, 16.0), "有选中 + hover ⇒ 热区命中");
        ts.checked.clear();
        assert!(!ts.clear_zone_hit(mx, 16.0), "无选中 ⇒ 热区不接管");
        ts.set_value_csv("心内科");
        ts.is_expanded = true; // 搜索态：触发框变成搜索输入框，✕ 让位
        ts.insert_search_char('心');
        assert!(!ts.clear_zone_hit(mx, 16.0), "搜索态 ⇒ 热区不接管");
    }

    /// clear_selection 供应用侧直接清选：有勾选返回 true 并清空，空时返回 false。
    #[test]
    fn clear_selection_is_idempotent() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.set_nodes(nested_sample());
        ts.set_value_csv("心内科");
        assert!(ts.clear_selection());
        assert!(!ts.clear_selection());
        // 清除不动展开态：父节点保持展开
        assert!(ts.expanded.contains("内科系统"));
    }

    fn flat_sample() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("全部科室", "全部科室"),
            TreeSelectNode::new("呼吸科", "呼吸科"),
            TreeSelectNode::new("心内科", "心内科"),
            TreeSelectNode::new("心外科", "心外科"),
            TreeSelectNode::new("急诊科", "急诊科"),
        ]
    }

    /// 两级树：父节点「内科系统」下挂心内科/呼吸科
    fn nested_sample() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("内科系统", "内科系统")
                .with_children(vec![
                    TreeSelectNode::new("心内科", "心内科"),
                    TreeSelectNode::new("呼吸科", "呼吸科"),
                ]),
            TreeSelectNode::new("急诊科", "急诊科"),
        ]
    }

    #[test]
    fn search_filters_rows_by_label_substring() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        assert_eq!(ts.cur_rows.len(), 5);
        ts.insert_search_char('心');
        let labels: Vec<&str> = ts.cur_rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["心内科", "心外科"]);
        // 退格恢复全量
        assert!(ts.delete_search_char_before_cursor());
        assert_eq!(ts.cur_rows.len(), 5);
    }

    #[test]
    fn parent_match_shows_whole_subtree_and_forces_expand() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        // 默认全展开：内科系统 + 心内科 + 呼吸科 + 急诊科 = 4 行
        assert_eq!(ts.cur_rows.len(), 4);
        // 收起父节点后：内科系统(收起) + 急诊科 = 2 行
        ts.expanded.remove("内科系统");
        ts.rebuild_rows();
        assert_eq!(ts.cur_rows.len(), 2);
        // 搜索「内」：父命中 ⇒ 整子树强制展开显示（内科系统 + 心内科 + 呼吸科），急诊科隐藏
        ts.insert_search_char('内');
        assert_eq!(ts.cur_rows.len(), 3, "父节点命中应整子树显示");
        assert!(ts.cur_rows[0].expanded);
    }

    #[test]
    fn ancestor_shown_as_path_when_only_descendant_matches() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        ts.insert_search_char('呼');
        let labels: Vec<&str> = ts.cur_rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["内科系统", "呼吸科"], "祖先作路径显示");
        assert!(ts.cur_rows[0].expanded);
    }

    #[test]
    fn no_match_hides_everything() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.insert_search_char('z');
        assert!(ts.cur_rows.is_empty());
    }

    #[test]
    fn close_expanded_clears_search_text() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.is_expanded = true;
        ts.insert_search_char('呼');
        assert_eq!(ts.cur_rows.len(), 1);
        ts.close_expanded();
        assert!(ts.search_text.is_empty());
        assert_eq!(ts.search_cursor, 0);
        assert_eq!(ts.cur_rows.len(), 5);
    }

    #[test]
    fn search_does_not_mutate_expanded_state() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        ts.expanded.remove("内科系统");
        ts.insert_search_char('呼');
        // 搜索态：内科系统作路径强制展开 + 呼吸科，急诊科隐藏
        assert_eq!(ts.cur_rows.len(), 2);
        ts.reset_search_state();
        assert!(!ts.expanded.contains("内科系统"), "搜索展开是纯显示态");
        assert_eq!(ts.cur_rows.len(), 2, "清空搜索恢复原展开态（内科系统收起）");
        assert!(!ts.cur_rows[0].expanded);
    }

    #[test]
    fn dsl_searchable_attr_maps_to_is_searchable() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.set_attr("searchable", "true");
        assert!(ts.is_searchable, "searchable 属性应映射到 is_searchable");
        ts.set_attr("filterable", "true");
        assert!(ts.is_searchable, "filterable 为等价别名");
        // 非搜索态下 is_searching 恒 false
        ts.is_expanded = true;
        assert!(ts.is_searching());
    }

    #[test]
    fn cursor_movement_and_ime_insert() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.insert_search_str("呼吸");
        assert_eq!(ts.search_text, "呼吸");
        assert_eq!(ts.search_cursor, 2);
        assert!(ts.move_search_cursor(-1));
        ts.insert_search_char('科');
        assert_eq!(ts.search_text, "呼科吸");
        assert_eq!(ts.search_cursor, 2);
        // 「呼科吸」无命中科室
        assert!(ts.cur_rows.is_empty());
    }

    /// 下拉 chevron 必须关于 cy 严格居中、宽度固定 10px、展开时翻向上。
    /// 这条钉住「⌄ 字形偏 em-box 下沿且窄」的回归——几何化后不再依赖字形墨迹。
    #[test]
    fn chevron_is_centered_and_fixed_width() {
        let (cx, cy) = (100.0_f32, 16.0_f32);
        let [left, tip, right] = super::chevron_points(cx, cy, false);
        // 上沿两端同高、关于 cx 对称、宽 10px
        assert_eq!(left.1, right.1);
        assert_eq!(right.0 - left.0, 10);
        assert_eq!((left.0 + right.0) / 2, cx as i32);
        // V 形包围盒关于 cy 对称：end_y = cy-3, tip = cy+3 → 中点 = cy
        assert_eq!(left.1, (cy - super::CHEVRON_HALF_H) as i32);
        assert_eq!(tip.1, (cy + super::CHEVRON_HALF_H) as i32);
        assert_eq!((left.1 + tip.1) / 2, cy as i32);

        // 展开态翻向上：tip 在 cy-3、两端在 cy+3
        let [ul, utip, ur] = super::chevron_points(cx, cy, true);
        assert_eq!(utip.1, (cy - super::CHEVRON_HALF_H) as i32);
        assert_eq!(ul.1, (cy + super::CHEVRON_HALF_H) as i32);
        assert_eq!(ul.1, ur.1);
    }
}
