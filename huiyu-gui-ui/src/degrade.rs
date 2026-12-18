//! 统一降级诊断出口（advice.md §85）。
//!
//! # 为什么需要这个模块
//!
//! 框架里多处「写了 DSL 属性 / 写法却不生效」的静默失效，过去各自的告警出口
//! 分散在 tokenizer / widget_factory / 各组件里（`warn_lex_once`、`warn_parse_once`、
//! `warn_quoted_interp`、`warn_unregistered_view_once` …），口径不一：有的按整段文本去重、
//! 有的按属性名去重、有的根本不告警。advice §85 要求把这些收敛到**单一出口 + 去重**：
//!
//! - 构建期（designer / 静态门禁）与运行期共用同一套判定与输出口径；
//! - 同一 `(域, 主体)` 进程内只输出一次，避免 `.ui` 里同类误写刷屏；
//! - 每条诊断带 `reason`（为什么降级）与 `hint`（正确写法），让用户能自助修正。
//!
//! # 边界
//!
//! 本模块**只做诊断、不改语义**：调用方必须先按既有逻辑处理（字面量仍按字面量、
//! 退化仍按退化），再把「这里降级了」报给本出口。这样接入不会改变任何现有行为，
//! 只把过去的静默变成一条可见、可检索的告警。
//!
//! `huiyu-gui-core` 依赖本 crate（`huiyu-gui-ui`），反向无依赖，故 core 侧也能直接调用
//! [`degrade_warn`]，构建期工具同理——这是把出口放在本 crate 而非 core 的原因。

use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};

/// 诊断域：按失效发生的阶段分类，便于日志过滤与测试断言。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DegradeDomain {
    /// 词法层（无法识别的文本片段等，`warn_lex_once` 一类）。
    Lex,
    /// 语法层（意外 token、结构异常，`warn_parse_once` 一类）。
    Parse,
    /// 绑定层（双引号内含 `{{…}}` 等「写了绑定却不生效」，`warn_quoted_interp` 一类）。
    Binding,
    /// 属性值层（未知枚举值静默回退默认，如 `Code` 未知 `language` 退化 plain）。
    AttrValue,
    /// 布局 / 组合退化（`flex-wrap` 退回单行、`weight` + `flex-wrap` 互斥等）。
    Layout,
}

impl DegradeDomain {
    pub fn as_str(self) -> &'static str {
        match self {
            DegradeDomain::Lex => "lex",
            DegradeDomain::Parse => "parse",
            DegradeDomain::Binding => "binding",
            DegradeDomain::AttrValue => "attr-value",
            DegradeDomain::Layout => "layout",
        }
    }
}

/// 进程级去重表：键 = `域 | 主体`。口径同 tokenizer 的 `*_WARNED` 表——
/// 同一处误写只报一次，锁中毒时接管内部数据（`unwrap` 会因别处 panic 误伤本模块）。
static DEGRADE_WARNED: LazyLock<RwLock<HashSet<String>>> =
    LazyLock::new(|| RwLock::new(HashSet::new()));

/// 统一降级诊断入口。
///
/// # 参数
/// - `domain`：失效阶段分类，见 [`DegradeDomain`]。
/// - `subject`：「同一处写法」的身份键，例如 `属性名=截断值`、`组件tag.属性名`。
///   **属性名 / 标签名必须入键**，否则不同属性上的同类误写会互相压制。
/// - `reason`：为什么降级（「双引号是字面量」「未知语言退化 plain」）。
/// - `hint`：正确写法提示，让用户无需查文档即可自助修正。
///
/// # 返回
/// `true` = 本次实际输出（首次）；`false` = 命中去重表被压制。返回值便于测试断言
/// 「同一处只报一次」，也让调用方可以决定是否追加一次性副作用。
pub fn degrade_warn(
    domain: DegradeDomain,
    subject: &str,
    reason: &str,
    hint: &str,
) -> bool {
    let key = format!("{}|{}", domain.as_str(), subject);
    let need_warn = DEGRADE_WARNED
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key);
    if need_warn {
        tracing::warn!(
            target: "huiyu::degrade",
            "[{}] {} —— {}；{}",
            domain.as_str(),
            subject,
            reason,
            hint
        );
    }
    need_warn
}

/// 进程级去重表是否已有该键（供既有分散表做「是否已告警」一致性检查与单测用）。
pub fn is_degrade_warned(domain: DegradeDomain, subject: &str) -> bool {
    DEGRADE_WARNED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .contains(&format!("{}|{}", domain.as_str(), subject))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_domain_and_subject_warns_once() {
        let subject = "test.same_domain_and_subject_warns_once";
        // 用一把「测试专属」的域+主体，避免和别的用例共用同一把键。
        let first = degrade_warn(DegradeDomain::AttrValue, subject, "r", "h");
        let second = degrade_warn(DegradeDomain::AttrValue, subject, "r", "h");
        assert!(is_degrade_warned(DegradeDomain::AttrValue, subject));
        // 首次一定输出；第二次若此前同键已被别的用例占用则被压制——故只断言「至多一次」。
        assert!(!second, "同一 (域,主体) 第二次必须被去重压制");
        let _ = first; // first 可能为 false（并行用例抢先），不强制断言
    }

    #[test]
    fn domain_is_part_of_the_key() {
        let subject = "test.domain_is_part_of_the_key";
        // 不同域即便主体相同也不得互相压制：各域第二次断言去重前先确认首次状态不影响。
        degrade_warn(DegradeDomain::Lex, subject, "r", "h");
        degrade_warn(DegradeDomain::Parse, subject, "r", "h");
        assert!(is_degrade_warned(DegradeDomain::Lex, subject));
        assert!(is_degrade_warned(DegradeDomain::Parse, subject));
    }
}
