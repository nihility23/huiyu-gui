#[cfg(test)]
mod tests {
    use super::*;

    /// `Table` 改造前的原始算式（逐位对照的基准，独立实现一遍，不用被测代码自己验自己）。
    fn table_formula(count: usize, pitch: f32, extent: f32, offset: f32) -> (usize, usize) {
        if count == 0 || pitch <= 0.0 {
            return (0, 0);
        }
        let start_row = (offset / pitch).floor() as usize;
        let visible_rows = (extent / pitch).ceil() as usize + 1;
        let end = (start_row + visible_rows).min(count);
        (start_row, end)
    }

    #[test]
    fn range_replicates_the_table_formula_bit_for_bit() {
        // 判据 6 的第一半：把 Table 换成消费基座后，零缓冲下的区间必须与旧算式逐位相同。
        // 扫一大片输入面（含负偏移、超末尾偏移、非整行高、视口小于行高）。
        for pitch in [1.0f32, 12.5, 24.0, 40.0, 101.0] {
            for extent in [0.0f32, 1.0, 39.0, 40.0, 100.0, 233.0, 800.0] {
                for offset in [-8.0f32, 0.0, 1.0, 39.9, 40.0, 240.0, 241.0, 10_000.0] {
                    for count in [0usize, 1, 3, 10, 25] {
                        let base = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        let (o_start, o_end) = table_formula(count, pitch, extent, offset);
                        // 旧算式 start 可越过 count（那段循环自然不执行）；基座钳到 count 并保证
                        // end>=start ⇒ 比的是**实际绘制到的行集合**，不是裸端点。
                        let mine: Vec<usize> = base.iter().collect();
                        let theirs: Vec<usize> = (o_start..o_end).collect();
                        assert_eq!(mine, theirs, "pitch={pitch} extent={extent} offset={offset} count={count}");
                    }
                }
            }
        }
    }

    #[test]
    fn range_never_exceeds_viewport_plus_overscan() {
        // 判据 1 的算式侧：一万行、视口 10 行、缓冲 2 ⇒ 绘制行数 ≤ 10 + 2×2（末半行 +1 已含在视口档里）。
        let pitch = 40.0;
        let extent = 400.0;
        for offset in [0.0, 40.0, 123.0, 4_000.0, 399_960.0] {
            let r = visible_range(&RowWindow::new(10_000, pitch, extent, offset).with_overscan(2));
            assert!(
                r.len() <= (extent / pitch).ceil() as usize + 1 + 2 * 2,
                "offset={offset} 绘了 {} 行",
                r.len()
            );
            assert!(r.len() < 10_000, "全量遍历没被消掉：{}", r.len());
        }
    }

    #[test]
    fn same_offset_always_yields_the_same_rows() {
        // 判据 2：同一滚动位置反复求解 ⇒ 区间逐次相同（虚拟化的「错位/重复行」事故都表现为此处不稳）。
        let w = RowWindow::new(5_000, 24.0, 260.0, 1_007.0).with_overscan(1);
        let first = visible_range(&w);
        for _ in 0..8 {
            assert_eq!(visible_range(&w), first);
        }
        // 平移一格后必须真的变了（只比行数的实现会在这里被抓住）。
        let moved = visible_range(&RowWindow { offset: 1_031.0, ..w });
        assert!(!moved.same_as(&first));
        assert_eq!(moved.start, first.start + 1);
    }

    #[test]
    fn illegal_geometry_degrades_to_empty_range() {
        // pitch<=0 / NaN / inf / count==0 都必须落空区间，而不是炸出一屏越界下标。
        for pitch in [0.0, -40.0, f32::NAN, f32::INFINITY] {
            assert_eq!(visible_range(&RowWindow::new(100, pitch, 400.0, 0.0)), VisibleRange::EMPTY);
            // 命中侧同一条尺：这类非法行高既画不出行，也不许「凭空命中第 0 行」。
            assert_eq!(row_index_at(100.0, 0.0, pitch, 120.0, 100), None, "pitch={pitch} 命中侧没对齐");
        }
        assert_eq!(visible_range(&RowWindow::new(0, 40.0, 400.0, 0.0)), VisibleRange::EMPTY);
        // 非有限的 offset/extent 折成 0，不污染区间：只剩「视口 0 高也要画露头的那一行」。
        let r = visible_range(&RowWindow::new(50, 40.0, f32::NAN, f32::INFINITY));
        assert_eq!((r.start, r.end), (0, 1));
    }

    #[test]
    fn overscan_extends_upward_but_never_past_content() {
        let base = visible_range(&RowWindow::new(100, 40.0, 400.0, 400.0));
        let wide = visible_range(&RowWindow::new(100, 40.0, 400.0, 400.0).with_overscan(3));
        assert_eq!(base.start - wide.start, 3);
        assert_eq!(wide.end, base.end);
        // 顶到第一行时不能再减：saturating_sub 兜住，且末行档不越 count。
        let top = visible_range(&RowWindow::new(100, 40.0, 400.0, 0.0).with_overscan(7));
        assert_eq!(top.start, 0);
        let bottom = visible_range(&RowWindow::new(8, 40.0, 400.0, 0.0).with_overscan(7));
        assert_eq!(bottom.end, 8);
    }

    #[test]
    fn row_top_and_hit_row_are_inverse_of_each_other() {
        // 绘制口径与命中口径互逆：行 i 的顶缘 + 半行高，命中必须回到 i。缝隙（行间距）算上一行。
        let (view_top, offset, pitch) = (100.0f32, 37.0f32, 40.0f32);
        for i in 0..25usize {
            let top = row_top(view_top, offset, pitch, i);
            let hit = row_index_at(view_top, offset, pitch, top + pitch * 0.5, 25).unwrap();
            assert_eq!(hit, i, "行 {i} 顶缘 {top} 反算成 {hit}");
        }
        // 首行的内容起点在 `view_top - offset` 处（滚动后已顶到视口上方）：其内 0.5px 命中第 0 行，
        // 再往上一分就越过首行 ⇒ None（越过末行同理，见下一组断言）。
        assert_eq!(row_index_at(view_top, offset, pitch, view_top - offset + 0.5, 25), Some(0));
        assert_eq!(row_index_at(view_top, offset, pitch, view_top - offset - 0.5, 25), None);
        // 末行之后（尾部空白区）不算命中：与 List/Tree 现有口径一致，点到空白不选最后一行。
        let past_last = view_top - offset + 25.0 * pitch + 0.5;
        assert_eq!(row_index_at(view_top, offset, pitch, past_last, 25), None);
        assert_eq!(row_index_at(view_top, offset, pitch, past_last - 1.0, 25), Some(24));
        assert_eq!(row_index_at(view_top, offset, 0.0, 200.0, 25), None);
        assert_eq!(row_index_at(view_top, offset, pitch, 200.0, 0), None);
    }

    #[test]
    fn content_extent_subtracts_only_the_trailing_gap() {
        assert_eq!(content_extent(0, 40.0, 8.0), 0.0);
        assert_eq!(content_extent(3, 48.0, 8.0), 3.0 * 48.0 - 8.0);
        // 负 gap 视作 0（行间距不可能为负，写了也不该把内容算短）。
        assert_eq!(content_extent(3, 40.0, -5.0), 120.0);
        // 非法几何与 visible_range / row_index_at 同一条尺：非正与非有限一律「没有内容」。
        // inf 这一档是本轮补的——旧写法返回 inf 总高，配合滚动侧的 `total > height` 判据
        // 会得到「可滚范围无穷 + 一帧不画」。
        assert_eq!(content_extent(3, 0.0, 0.0), 0.0);
        assert_eq!(content_extent(3, -20.0, 0.0), 0.0);
        assert_eq!(content_extent(3, f32::INFINITY, 0.0), 0.0);
        assert_eq!(content_extent(3, f32::NEG_INFINITY, 0.0), 0.0);
        assert!(content_extent(3, f32::NAN, 0.0).is_nan() || content_extent(3, f32::NAN, 0.0) == 0.0);
        assert_eq!(content_extent(3, 40.0, f32::INFINITY), 0.0, "gap 为 inf 时相减得 -inf，由末道钳回收敛为 0");
    }

    /// 内容总高与绘制区间的**自洽金标**（收口的真正目的）：把偏移钳到
    /// `content_extent − 视口`（即「滚到底」），末行必须落进区间（`end == count`）。
    ///
    /// 断的是两家共用同一份算式之后才成立的性质：总高写短 ⇒「滚到底仍看不到最后一行」，
    /// 写长 ⇒「末尾拖出一段永远空白的可滚区」。二者都是 List / Tree 的滚动条事故形状。
    ///
    /// 表里只取 `gap <= pitch` 的组合：`List::row_pitch` 定义为 `row_height + gap`
    /// ⇒ 真实配置下间距恒不超过行步进，`gap > pitch` 属畸形几何（区间算式对它本就不保证覆盖）。
    #[test]
    fn scrolled_to_bottom_the_last_row_is_always_in_range() {
        for &count in &[1usize, 3, 7, 40, 1000] {
            for &pitch in &[1.0f32, 16.0, 30.5, 44.0] {
                for &gap in &[0.0f32, 0.5, 8.0] {
                    if gap > pitch {
                        continue;
                    }
                    for &extent in &[20.0f32, 100.0, 301.0, 1000.0] {
                        let total = content_extent(count, pitch, gap);
                        let offset = (total - extent).max(0.0);
                        let r = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        assert_eq!(
                            r.end, count,
                            "count={count} pitch={pitch} gap={gap} extent={extent} offset={offset}：\
                             滚到底却画不到末行（总高与区间分叉）"
                        );
                        assert!(!r.is_empty(), "count={count} pitch={pitch} gap={gap}：滚到底不该一行都不画");
                    }
                }
            }
        }
    }

    #[test]
    fn cell_range_boundaries_always_landing_on_whole_rows() {
        let w = CellWindow {
            cells: 100,
            columns: 5,
            row_pitch: 60.0,
            extent: 130.0,
            offset: 0.0,
            overscan_rows: 0,
        };
        let r = visible_cell_range(&w);
        // 视口 130 / 行步进 60 ⇒ 露出 2.17 行，ceil + 露头 +1 = 4 个整行 × 5 列 = 20 个单元。
        assert_eq!((r.start, r.end), (0, 20));
        assert_eq!(r.start % w.columns, 0);
        assert_eq!(r.end % w.columns, 0, "区间边界必须落在整行上");
        // 末行不满一格时按 cells 收尾，绝不给出越界单元。
        let tail = CellWindow { cells: 12, columns: 5, row_pitch: 60.0, extent: 600.0, offset: 120.0, overscan_rows: 0 };
        let t = visible_cell_range(&tail);
        assert_eq!((t.start, t.end), (10, 12));
        // 滚过全部内容 ⇒ 空区间（start 也被钳住，不会返出越界下标）。
        let over = CellWindow { cells: 12, columns: 5, row_pitch: 60.0, extent: 600.0, offset: 600.0, overscan_rows: 0 };
        assert!(visible_cell_range(&over).is_empty());
        assert_eq!(visible_cell_range(&over).start, 12);
        // columns 未布局（0）⇒ 空区间，不出现除零。
        let none = CellWindow { cells: 50, columns: 0, row_pitch: 60.0, extent: 300.0, offset: 0.0, overscan_rows: 0 };
        assert_eq!(visible_cell_range(&none), VisibleRange::EMPTY);
    }

    /// 变高算式与等距算式的**一致金标**：顶缘表按等距生成时，`visible_row_range_var` 必须
    /// 与 `visible_range` 同起点，且**不多画**——等距式的末行故意多补偿一行
    /// （`ceil(extent/pitch) + 1` 是「宁多勿缺」的粗补偿），变高式按顶缘精确取相交集，
    /// 所以正确关系是 `start 相同 && end ≤ uniform.end`（不是逐位相等）。
    #[test]
    fn var_range_matches_uniform_range_on_equal_pitch() {
        for pitch in [24.0f32, 40.0, 101.0] {
            for extent in [0.0f32, 100.0, 400.0] {
                for offset in [0.0f32, 37.0, 400.0, 4_000.0] {
                    for count in [1usize, 5, 40, 200] {
                        let tops: Vec<f32> = (0..=count).map(|i| i as f32 * pitch).collect();
                        let var = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent, offset, overscan: 0 });
                        let uni = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        assert_eq!(
                            var.start, uni.start,
                            "pitch={pitch} extent={extent} offset={offset} count={count}：起点分叉"
                        );
                        assert!(
                            var.end <= uni.end,
                            "pitch={pitch} extent={extent} offset={offset} count={count}：\
                             变高式比等距式多画（{var:?} vs {uni:?}）"
                        );
                    }
                }
            }
        }
    }

    /// 变高算式的独立判据：行高两档（20/40）交替时，视口只覆盖真正相交的行，
    /// 滚到底仍能看到末行（与等距式的「滚到底含末行」金标同一性质）。
    #[test]
    fn var_range_covers_intersecting_rows_only_and_reaches_last_row() {
        // 20 行，行高 20/40 交替，gap 计入步进（此处 gap=0，顶缘 = 前缀和）
        let heights: Vec<f32> = (0..20).map(|r| if r % 2 == 0 { 20.0 } else { 40.0 }).collect();
        let mut tops = vec![0.0f32];
        for h in &heights {
            tops.push(tops.last().unwrap() + h);
        }
        // offset=0：视口 100 应覆盖顶缘 < 100 的行 = 前 4 行（顶缘 0/20/60/80）
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 0 });
        assert_eq!((r.start, r.end), (0, 4), "顶缘 0/20/60/80 都 < 100 ⇒ 4 行");
        // 滚到底（total=600，视口 100 ⇒ offset=500）：末行（顶缘 560，高 40）必须入区间
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 500.0, overscan: 0 });
        assert_eq!(r.end, 20, "滚到底必须能看到末行");
        assert!(r.start >= 15, "深滚时 start 应平移，而不是停在头部");
        // 缓冲：overscan=1 只向两侧各扩一行
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 1 });
        assert_eq!((r.start, r.end), (0, 5));
        // 非法输入回落：空表 / 单点表 / 非有限 offset 折 0
        assert_eq!(visible_row_range_var(&VarRowWindow { row_tops: &[0.0], extent: 100.0, offset: 0.0, overscan: 0 }), VisibleRange::EMPTY);
        assert_eq!(
            visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: f32::NAN, overscan: 0 }),
            visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 0 })
        );
    }

    /// 变高命中与变高绘制互逆：每行的顶缘 + 半高命中必须回到该行；缝隙归上一行、
    /// 越过末行返 None——与 [`row_index_at`] 的语义逐条对齐。
    #[test]
    fn var_hit_and_draw_are_inverse_of_each_other() {
        let heights: Vec<f32> = (0..10).map(|r| if r % 3 == 0 { 30.0 } else { 50.0 }).collect();
        let mut tops = vec![0.0f32];
        for h in &heights {
            tops.push(tops.last().unwrap() + h);
        }
        for r in 0..10usize {
            let mid = tops[r] + heights[r] * 0.5;
            assert_eq!(row_index_at_var(&tops, mid, 10), Some(r), "行 {r} 中点命中错位");
            // 行顶缘本身（含缝隙语义）也归该行
            assert_eq!(row_index_at_var(&tops, tops[r], 10), Some(r));
        }
        assert_eq!(row_index_at_var(&tops, -0.5, 10), None, "内容系负坐标不命中");
        let past = tops[10] + 1.0;
        assert_eq!(row_index_at_var(&tops, past, 10), None, "越过末行不命中");
    }

    #[test]
    fn sort_proxy_is_a_bijection_and_stable_on_equal_keys() {
        // 判据 5 前半：纯排序档必须是双射（`order` 为 0..count 的排列）且等键保序。
        let keys = ["b", "a", "b", "c", "a"];
        let order = sort_order_by_key(keys.len(), false, |i| keys[i].to_string());
        assert_eq!(order.len(), keys.len());
        let mut seen = vec![false; keys.len()];
        for &s in &order {
            assert!(!seen[s], "源行 {s} 出现两次");
            seen[s] = true;
        }
        assert!(seen.iter().all(|&v| v));
        // 等键的 "a"(1,4) 与 "b"(0,2) 各自保持原相对序。
        assert_eq!(order, vec![1, 4, 0, 2, 3]);
        let proxy = RowProxy::from_order(order.clone(), keys.len());
        assert!(!proxy.is_identity());
        for view in 0..order.len() {
            assert_eq!(proxy.source_to_view(proxy.view_to_source(view).unwrap()), Some(view));
        }
    }

    #[test]
    fn numeric_keys_sort_numerically_not_lexically() {
        // "9" 必须排在 "10" 前（按文本会反过来），与  表达式的「数值优先」同一条尺。
        let vals = ["9", "10", "100", "1.5", "abc", "2"];
        let order = sort_order_by_key(vals.len(), false, |i| vals[i].to_string());
        let sorted: Vec<&str> = order.iter().map(|&i| vals[i]).collect();
        assert_eq!(sorted, vec!["1.5", "2", "9", "10", "100", "abc"]);
        let desc = sort_order_by_key(vals.len(), true, |i| vals[i].to_string());
        let dsorted: Vec<&str> = desc.iter().map(|&i| vals[i]).collect();
        assert_eq!(dsorted, vec!["abc", "100", "10", "9", "2", "1.5"]);
    }

    #[test]
    fn filter_proxy_is_injective_and_drops_filtered_rows() {
        let keep = [true, false, true, true, false];
        let order = filter_order_by_predicate(keep.len(), |i| keep[i]);
        assert_eq!(order, vec![0, 2, 3]);
        let proxy = RowProxy::from_order(order, keep.len());
        assert_eq!(proxy.view_count(), 3, "视图行数 = 保留行数，不是源行数");
        assert_eq!(proxy.source_count(), 5);
        // 被滤掉的源行没有视图行号（判据 5 后半的单射侧）。
        assert_eq!(proxy.source_to_view(1), None);
        assert_eq!(proxy.source_to_view(4), None);
        assert_eq!(proxy.view_to_source(1), Some(2));
        assert_eq!(proxy.view_to_source(3), None);
    }

    #[test]
    fn identity_proxy_short_circuits_without_building_a_table() {
        let proxy = RowProxy::identity(10);
        assert!(proxy.is_identity());
        assert!(proxy.order().is_empty(), "恒等档不该分配映射表");
        assert_eq!(proxy.view_to_source(9), Some(9));
        assert_eq!(proxy.view_to_source(10), None);
        assert_eq!(proxy.source_to_view(3), Some(3));
        // 显式给出 0..count 的排列也判为恒等（组合口传回恒等序时不留冗余表）。
        let built = RowProxy::from_order(identity_order(10), 10);
        assert!(built.is_identity());
    }

    #[test]
    fn composed_order_is_sort_then_filter_in_one_table() {
        // 「先排序再过滤」叠加后仍是一张表：outer = 全排列（排序结果），inner = 子序列（过滤结果）。
        let outer = vec![3, 1, 4, 0, 2];
        let inner = vec![0, 2, 4]; // 过滤保留的是**排序后**视图位 0/2/4
        let composed = compose_orders(&outer, &inner);
        assert_eq!(composed, vec![3, 4, 2]);
        // 越界的排序位被丢弃，不会把非法下标喂给数据层。
        assert_eq!(compose_orders(&[0, 1], &[1, 5]), vec![1]);
        assert_eq!(map_view_to_source(&composed, 1, 5), Some(4));
        assert_eq!(map_view_to_source(&[], 1, 5), Some(1), "空表 = 恒等透传");
        assert_eq!(map_view_to_source(&[], 7, 5), None);
    }

    #[test]
    fn sort_order_text_and_case_matching_follow_the_dsl_conventions() {
        assert_eq!(SortOrder::from_text(" DESC "), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("descending"), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("-"), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("asc"), SortOrder::Ascending);
        // 不可识别的词回落升序（与 gravity 词表「不可识别按未声明」同族口径：绝不猜反方向）。
        assert_eq!(SortOrder::from_text("whatever"), SortOrder::Ascending);
        assert!(text_contains_ignore_case("Hello 世界", "ll"));
        assert!(text_contains_ignore_case("Hello", "LO"));
        assert!(!text_contains_ignore_case("Hello", "xyz"));
        // 空关键词 = 不过滤（清空搜索框不能白屏）；空串配非空关键词仍是不匹配。
        assert!(text_contains_ignore_case("abc", ""));
        assert!(!text_contains_ignore_case("", "abc"));
    }
}
