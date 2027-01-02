#[cfg(test)]
mod tests {
    use super::*;

    /// 纯分类器：覆盖「`--hy-*` 保留 / `--` 透传 / 其余入 app / `argv[0]` 跳过 / 保序」五条判据。
    #[test]
    fn classify_routes_framework_passthrough_and_app() {
        let input = ["prog", "--hy-theme", "alpha", "--hy-locale", "--", "--hy-verbatim", "beta", "gamma"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let (app, framework) = classify(input);
        // 框架保留位：仅 `--` 之前那两个 --hy-*
        assert_eq!(framework, vec!["--hy-theme".to_string(), "--hy-locale".to_string()]);
        // 应用可读表：`alpha` + `--` 之后原样透传（含形似 --hy-* 者）+ beta + gamma；不含程序名、不含 `--`
        assert_eq!(
            app,
            vec!["alpha".to_string(), "--hy-verbatim".to_string(), "beta".to_string(), "gamma".to_string()],
            "`--` 之后须按字面透传、即便形如 --hy-*"
        );
    }

    #[test]
    fn classify_skips_program_and_handles_empty() {
        // 只有程序名 ⇒ 两表皆空
        let (app, fw) = classify(vec!["prog".to_string()]);
        assert!(app.is_empty() && fw.is_empty());
        // 空输入（连程序名都没有）也不 panic
        let (app, fw) = classify(Vec::<String>::new());
        assert!(app.is_empty() && fw.is_empty());
        // 裸 `-x` / `-abc` 不带 `--hy-` 前缀 ⇒ 归应用（前缀是 `--hy-` 整段，非单/双横线）
        let (app, fw) = classify(["prog", "-x", "--other", "--hy-z"].iter().map(|s| s.to_string()));
        assert_eq!(app, vec!["-x".to_string(), "--other".to_string()]);
        assert_eq!(fw, vec!["--hy-z".to_string()]);
    }

    #[test]
    fn pre_parse_populates_process_store() {
        let input = ["prog", "--hy-a", "app1", "--", "app2"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        pre_parse(input);
        assert_eq!(app_args(), vec!["app1".to_string(), "app2".to_string()]);
        assert_eq!(framework_args(), vec!["--hy-a".to_string()]);
        // 复位为空表，避免与后续任何读全表的用例串扰（覆盖语义：再次 pre_parse 清空）。
        pre_parse(Vec::<String>::new());
        assert!(app_args().is_empty() && framework_args().is_empty());
    }

    #[test]
    fn shape_helper_matches_prefix() {
        assert!(is_framework_shape("--hy-theme"));
        assert!(!is_framework_shape("--theme"));
        assert!(!is_framework_shape("-hy-x"));
    }

    /// 启动视图覆盖：只认 `=` 形态；空值/只有参数名/写在 `--` 之后都不生效。
    #[test]
    fn start_view_override_takes_the_equals_form_only() {
        let set = |args: &[&str]| {
            pre_parse(args.iter().map(|s| s.to_string()));
            start_view_override()
        };
        assert_eq!(set(&["prog", "--hy-start-view=ui/ac/callback_stress"]).as_deref(), Some("ui/ac/callback_stress"));
        assert_eq!(set(&["prog", "--hy-start-view=  ui/x  "]).as_deref(), Some("ui/x"));
        assert_eq!(set(&["prog", "--hy-start-view"]), None, "缺值不得被当成空视图名");
        assert_eq!(set(&["prog", "--hy-start-view="]), None);
        assert_eq!(set(&["prog", "--hy-start-view", "ui/x"]), None, "两段式会把意图拆进两张表，不采纳");
        assert_eq!(
            set(&["prog", "--", "--hy-start-view=ui/x"]),
            None,
            "`--` 之后一律按字面归应用，框架不得再解释"
        );
        pre_parse(Vec::<String>::new());
    }
}
