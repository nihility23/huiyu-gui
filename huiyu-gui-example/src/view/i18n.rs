//! 国际化 i18n 示例（实机页）
//!
//! 演示「源串即 key」的三处消费路径，以及语言切换**不重建视图**、仅全视图绑定重放的即时刷新：
//!
//! 1. **静态 `tr`**：`{{tr("确定")}}` —— 编译期已知 key，切语言即时重放（画面里 ① 那一栏）。
//! 2. **动态 `tr`**：`{{tr(current_key)}}` —— key 由视图字段提供，「换动态 key」按钮在「保存 / 提交」间切换，
//!    验证同一绑定不同源串各自命中 catalog。
//! 3. **`tr_fmt` 可变长实参**：`{0}` 占位无法写进 DSL `{{}}`（外层词法器 `\{\{[^{}]*\}\}` 禁 `{{}}` 内含 `}`，
//!    见 i18n 文档偏差登记），故由 Rust 侧「生成欢迎语」按钮经 [`global_api::tr_fmt`] 生成、落到普通字段绑定
//!    `{{welcome}}` 显示。
//!
//! ## catalog 从哪来
//! - 首选运行期资源装载：[`global_api::load_locale`] 经 `AssetProvider` 读 `assets/locales/{lang}.toml`
//!   （桌面文件系统命中）；
//! - Web/Android/iOS 的 `.toml` 未进 build.rs 内嵌白名单 ⇒ `load_locale` 返回 `false` ⇒ 回退到 `include_str!`
//!   的**编译期 baked catalog**（同样走 `common::i18n::parse_catalog`），四端一致可用、无头测试可断言。
//!
//! 根为 `VLayout`（非 `Window`）：进入本页为原地替换，「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")`。UI 见 `assets/ui/ac/i18n.ui`。

use tracing::debug;
use huiyu_gui::common::i18n;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// i18n 演示视图模型。
#[view("ui/ac/i18n.ui")]
pub struct I18nDemo {
    /// tr_fmt 的实参（欢迎语里替换 `{0}` 的名字）。
    pub name: String,
    /// 动态 `tr` 的源串 key（「换动态 key」在「保存 / 提交」间翻转）。
    pub current_key: String,
    /// tr_fmt 生成结果（`{{welcome}}` 绑定显示）。
    pub welcome: String,
    /// 语言诊断文本（`{{locale_text}}` 绑定：当前语言 + 已登记语言清单）。
    pub locale_text: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl I18nDemo {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：装载 catalog（先试运行期资源、失败回退 baked）、置初始语言、刷新派生文本。
    ///
    /// catalog 装载与 `set_locale` 都在首个绑定重放**之前**完成，故注册流程随后的全量重放即按已生效
    /// 语言出译文（本页首帧即为中文）。
    async fn on_create(&mut self) {
        debug!("[I18nDemo] View created");
        self.name = "huiyu".to_string();
        self.current_key = "保存".to_string();

        // ① 运行期资源装载（桌面命中 assets/locales/*.toml）。
        let ok_en = global_api::load_locale("en");
        let ok_zh = global_api::load_locale("zh");
        // ② 非桌面 `.toml` 未内嵌 ⇒ 回退编译期 baked catalog，保证四端一致可用。
        if !ok_en {
            i18n::register_catalog("en", i18n::parse_catalog(include_str!("../../assets/locales/en.toml")));
        }
        if !ok_zh {
            i18n::register_catalog("zh", i18n::parse_catalog(include_str!("../../assets/locales/zh.toml")));
        }

        global_api::set_locale("zh").await;
        self.refresh_derived();
    }

    /// 切到中文：`set_locale` 触发全视图 `{{tr}}` 重放 + 整帧重绘（不重建）。
    #[callback]
    #[allow(clippy::wrong_self_convention)] // DSL 回调名固定
    async fn to_zh(&mut self) {
        global_api::set_locale("zh").await;
        self.refresh_derived();
    }

    /// 切到英文。
    #[callback]
    #[allow(clippy::wrong_self_convention)] // DSL 回调名固定
    async fn to_en(&mut self) {
        global_api::set_locale("en").await;
        self.refresh_derived();
    }

    /// 翻转动态 `tr` 的源串 key（「保存」↔「提交」），演示同一 `{{tr(current_key)}}` 绑定换 key 换译。
    #[callback]
    async fn change_key(&mut self) {
        self.current_key = if self.current_key == "保存" {
            "提交".to_string()
        } else {
            "保存".to_string()
        };
    }

    /// 用 `tr_fmt` 生成欢迎语：把 `{0}` 替换为 `name`（可变长实参，仅 Rust 门面侧可含花括号占位）。
    #[callback]
    async fn make_greeting(&mut self) {
        self.welcome = global_api::tr_fmt("欢迎, {0}！", &[self.name.as_str()]);
    }

    /// 刷新诊断文本与欢迎语（切语言后二者也应随译文更新）。
    fn refresh_derived(&mut self) {
        self.locale_text = format!(
            "当前语言：{} ｜ 已登记：{}",
            global_api::locale(),
            global_api::available_locales().join(", ")
        );
        self.welcome = global_api::tr_fmt("欢迎, {0}！", &[self.name.as_str()]);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use std::collections::HashMap;

    /// 门禁：本页须真的把三条路径写进 `.ui`（静态 tr / 动态 tr / tr_fmt 落字段），且回调齐备。
    /// 钉的是「演示不退化成纯静态文本」，与 catalog 内容无关。
    #[test]
    fn i18n_view_is_registered_and_uses_tr_bindings() {
        let v = global_api::create_view("ui/ac/i18n")
            .expect("view 'ac/i18n' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "i18n empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/i18n"), "根应为 VLayout");
        // ① 静态 tr（含 `#` 无关，验字符串字面量完好进入表达式）。
        assert!(ui.contains(r##"text: {{tr("确定")}}"##), "missing static tr binding");
        assert!(ui.contains(r##"text: {{tr("取消")}}"##), "missing second static tr binding");
        // ② 动态 tr（key 来自字段）。
        assert!(ui.contains("{{tr(current_key)}}"), "missing dynamic tr binding");
        // ③ tr_fmt 结果经普通字段显示。
        assert!(ui.contains("{{welcome}}"), "missing tr_fmt output field binding");
        // 回调齐备。
        for h in ["to_zh", "to_en", "change_key", "make_greeting", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// baked catalog + tr / tr_fmt 门面的联合口径（**单测串行**：进程级 i18n 是全局态，
    /// 拆成两个 #[test] 会被并行跑手互相 `clear_catalogs` 串扰，故合为一例、逐段断言后复位）：
    /// - en catalog 装载后 `tr("确定")` → "OK"，未登记串原样回退（缺译不空）；
    /// - `tr_fmt` 译模板后按序替换 `{0}`，缺译时源串作模板仍完成替换。
    #[test]
    fn catalog_translates_and_tr_fmt_substitutes() {
        // baked catalog 可解析性（不依赖进程态）：en.toml 应含 确定→OK。
        let map = huiyu_gui::common::i18n::parse_catalog(include_str!("../../assets/locales/en.toml"));
        assert_eq!(map.get("确定").map(|s| s.as_str()), Some("OK"), "en.toml 应含 确定→OK");

        // —— tr：命中 + 缺译回退源串 ——
        huiyu_gui::common::i18n::clear_catalogs();
        let mut m: HashMap<String, String> = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        huiyu_gui::common::i18n::register_catalog("en", m);
        huiyu_gui::common::i18n::set_locale("en");
        assert_eq!(global_api::tr("确定"), "OK");
        assert_eq!(global_api::tr("未登记串"), "未登记串", "缺译应原样回退源串");

        // —— tr_fmt：译模板后替换 {0}；缺译时源串作模板仍替换 ——
        huiyu_gui::common::i18n::clear_catalogs();
        let mut fmt_map: HashMap<String, String> = HashMap::new();
        fmt_map.insert("欢迎, {0}！".to_string(), "Welcome, {0}!".to_string());
        huiyu_gui::common::i18n::register_catalog("en", fmt_map);
        huiyu_gui::common::i18n::set_locale("en");
        assert_eq!(global_api::tr_fmt("欢迎, {0}！", &["huiyu"]), "Welcome, huiyu!");
        assert_eq!(global_api::tr_fmt("你好 {0}", &["世界"]), "你好 世界");

        huiyu_gui::common::i18n::clear_catalogs();
        huiyu_gui::common::i18n::set_locale("");
    }
}
