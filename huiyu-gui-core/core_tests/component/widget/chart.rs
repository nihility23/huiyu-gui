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
