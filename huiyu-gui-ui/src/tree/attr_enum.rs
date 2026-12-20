//! DSL 语义枚举的统一解析层（"字符串 → 语义枚举"收口）。
//!
//! # 为什么需要这一层
//!
//! 词法层 [`super::tokenizer::AttrValue`] 已经是枚举，但它只回答"值的词法形态"
//! （Number / Color / String / Interpolation …），不回答"这个值在语义上是什么方向 /
//! 什么适配模式 / 什么对齐"。后者过去散落在各消费点：布局层 `flow_is_vertical`
//! 手搓 `to_lowercase().replace('_', "-")`、工厂臂 `Image::set_attr` 手写
//! `match value`、运行期 `layout_attr_value` 又抄一遍词表——同一份词表三四份拷贝，
//! 改一处漏一处就是"值写了却不生效"的静默失效。
//!
//! 本模块把两件事收成**单一真源**：
//!
//! 1. [`AttrValue::keyword`]——词法层取值口径：哪些变体当作"关键词字符串"读
//!    （String / Color / Url / Interpolation / Expression / Template），统一两个 crate
//!    里各自复制的 `get_attr_string`。
//! 2. [`KeywordEnum`] + [`parse_enum`]——语义层解析：归一化（trim / 小写 / `_`↔`-`）
//!    + 别名收敛 + 失败**去重告警 + 回落默认**，接 [`crate::degrade`] 统一出口。
//!
//! # 分层边界（不要越过）
//!
//! - **不碰词法层**：`AttrValue` 保持现有变体，本模块只在此之上加方法。
//! - **不覆盖开放属性**：`type` / `mode` / `size` 这类同名不同义的属性，词表由各控件
//!   自己定义，本模块只收**跨多处消费的封闭小词表**（style enum），不强行统一。
//! - **不lint 属性名**：属性名是否登记仍由 `catalog::ATTRS` 门禁负责，与本模块正交。
//!
//! # 依赖方向
//!
//! `huiyu-gui-ui` 是底层 crate，`huiyu-gui-core` 依赖它。本模块放这里，布局层
//! （`locate`）、core 工厂臂 / 控件、设计器（经门面）才能共用同一份词表与解析口径。

use crate::degrade::{degrade_warn, DegradeDomain};
use super::tokenizer::AttrValue;

/// 关键词归一化：去首尾空白 → 转小写 → `_` 统一成 `-`。
///
/// 与历史 `flow_is_vertical` / `layout_attr_value` 的口径逐字一致，保证收敛后
/// 存量页面（`HORIZONTAL` / `fit_width` / ` left `）行为不变。
pub fn normalize_keyword(raw: &str) -> String {
    raw.trim().to_ascii_lowercase().replace('_', "-")
}

/// 语义枚举的统一解析契约。
///
/// 实现者只需给出**规范词表**（用于设计器下拉与告警 hint）与**单关键字解析**
/// （别名在此收敛，输入已由 [`normalize_keyword`] 归一）。`Default` 提供
/// "写错/没写时的回落值"——存量页面零回归的关键。
pub trait KeywordEnum: Sized + Default {
    /// 规范取值词表（小写 kebab）——设计器下拉选项与运行期校验共用同一份。
    fn keywords() -> &'static [&'static str];
    /// 从单个已归一化的关键字解析；`None` 表示不在词表内。
    fn from_keyword(kw: &str) -> Option<Self>;
}

/// 从归一化关键词解析语义枚举：命中返回 `Some`，未命中**去重告警 + 返回 `None`**。
///
/// `subject` 是诊断身份键，必须含属性名与组件 tag（如 `"Image.fit"`），否则不同控件
/// 上的同类误写会互相压制——口径见 [`crate::degrade::degrade_warn`]。
///
/// 供"非法值要按上下文兜底而非固定默认"的消费点（如 `flow_is_vertical` 按 tag 兜底）
/// 复用：告警只发一次，兜底策略留给调用方。
pub fn parse_enum_opt<E: KeywordEnum>(raw: &str, subject: &str) -> Option<E> {
    let key = normalize_keyword(raw);
    match E::from_keyword(&key) {
        Some(v) => Some(v),
        None => {
            degrade_warn(
                DegradeDomain::AttrValue,
                subject,
                &format!("未知枚举值 `{raw}`"),
                &format!("合法取值：{}（缺省回落默认）", E::keywords().join(" | ")),
            );
            None
        }
    }
}

/// 从归一化关键词解析语义枚举：命中返回值，未命中**去重告警 + 回落 `Default::default()`**。
///
/// 是 [`parse_enum_opt`] 的固定默认版——绝大多数消费点（控件属性）直接用它即可。
pub fn parse_enum<E: KeywordEnum>(raw: &str, subject: &str) -> E {
    parse_enum_opt::<E>(raw, subject).unwrap_or_default()
}

/// 从 `Component` 属性读语义枚举：缺属性 = 回落默认（**不告警**，没写不是错）。
pub fn get_attr_enum<E: KeywordEnum>(
    attrs: &std::collections::HashMap<String, AttrValue>,
    key: &str,
    subject: &str,
) -> E {
    match attrs.get(key).and_then(|v| v.keyword()) {
        Some(raw) => parse_enum::<E>(&raw, subject),
        None => E::default(),
    }
}

/// 容器主轴方向——`Layout` / `VLayout` / `HLayout` 共用。
///
/// 历史 `flow_is_vertical` 的 `bool` 升级为枚举：`true`↔`Vertical`、
/// `false`↔`Horizontal`。规范词表 `vertical | horizontal`，兼容 `v | h` 简写。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// 主轴纵向（自上而下）——`VLayout` 语义，`Layout` 缺省。
    #[default]
    Vertical,
    /// 主轴横向（自左而右）——`HLayout` 语义。
    Horizontal,
}

impl Direction {
    /// 规范DSL关键字（写回 Component 树时用它，避免 `v`/`h` 简写散落）。
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Vertical => "vertical",
            Direction::Horizontal => "horizontal",
        }
    }

    /// 是否纵向——历史 `flow_is_vertical` 的直接替代。
    pub fn is_vertical(self) -> bool {
        matches!(self, Direction::Vertical)
    }
}

impl KeywordEnum for Direction {
    fn keywords() -> &'static [&'static str] {
        DIRECTION_KEYWORDS
    }

    fn from_keyword(kw: &str) -> Option<Self> {
        match kw {
            "vertical" | "v" => Some(Direction::Vertical),
            "horizontal" | "h" => Some(Direction::Horizontal),
            _ => None,
        }
    }
}

// ==================== 封闭属性词表（设计器下拉 + 运行期校验共用真源） ====================
//
// 只收**跨控件/跨层消费的封闭小词表**。`type` / `mode` / `size` 等同名不同义的开放
// 属性不在此列——它们的词表属于各控件，集中到这里反而丢失差异（见模块头"分层边界"）。
// 词表常量是规范值（小写 kebab）；别名（v/h、left-to-right 等）只在各枚举
// `from_keyword` 里收敛，不进词表——下拉只给规范值，避免用户写出别名。

/// `direction` / `orientation` 规范词表。
pub const DIRECTION_KEYWORDS: &[&str] = &["vertical", "horizontal"];
/// `fit` 规范词表（Image / Icon / Video / Preview 共用）。
pub const FIT_KEYWORDS: &[&str] = &["contain", "cover", "fill", "fit-width", "fit-height", "scale-down", "none"];
/// `text-direction` 规范词表（M35 RTL）。
pub const TEXT_DIRECTION_KEYWORDS: &[&str] = &["ltr", "rtl"];
/// `elide` 规范词表。
pub const ELIDE_KEYWORDS: &[&str] = &["start", "middle", "end"];
/// `h-align` 规范词表。
pub const H_ALIGN_KEYWORDS: &[&str] = &["left", "center", "right"];
/// `v-align` 规范词表。
pub const V_ALIGN_KEYWORDS: &[&str] = &["top", "center", "bottom"];

/// 按属性名取封闭词表；开放式枚举属性（`type`/`mode`/`size`…）返回 `None`。
///
/// 设计器属性面板据此渲染下拉选项（`catalog::enum_values` 门面转发），运行期校验
/// 与 [`parse_enum`] 共用同一份规范值——消除"面板给的选项"与"运行期认的值"分叉。
pub fn enum_values(attr: &str) -> Option<&'static [&'static str]> {
    match attr {
        "direction" | "orientation" => Some(DIRECTION_KEYWORDS),
        "fit" => Some(FIT_KEYWORDS),
        "text-direction" => Some(TEXT_DIRECTION_KEYWORDS),
        "elide" => Some(ELIDE_KEYWORDS),
        "h-align" => Some(H_ALIGN_KEYWORDS),
        "v-align" => Some(V_ALIGN_KEYWORDS),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_keyword_matches_legacy() {
        assert_eq!(normalize_keyword(" HORIZONTAL "), "horizontal");
        assert_eq!(normalize_keyword("fit_width"), "fit-width");
        assert_eq!(normalize_keyword("Right-To-Left"), "right-to-left");
    }

    #[test]
    fn direction_keywords_and_aliases() {
        assert_eq!(Direction::keywords(), &["vertical", "horizontal"]);
        assert_eq!(Direction::from_keyword("vertical"), Some(Direction::Vertical));
        assert_eq!(Direction::from_keyword("v"), Some(Direction::Vertical));
        assert_eq!(Direction::from_keyword("horizontal"), Some(Direction::Horizontal));
        assert_eq!(Direction::from_keyword("h"), Some(Direction::Horizontal));
        assert_eq!(Direction::from_keyword("diagonal"), None);
    }

    #[test]
    fn parse_enum_falls_back_to_default() {
        // 缺省枚举 Default = Vertical；未知值回落它而不是 panic。
        assert_eq!(parse_enum::<Direction>("diagonal", "test.parse_enum_falls_back"), Direction::Vertical);
        assert_eq!(parse_enum::<Direction>("H", "test.parse_enum_falls_back"), Direction::Horizontal);
    }

    #[test]
    fn get_attr_enum_absent_is_default_without_warn() {
        let attrs = std::collections::HashMap::new();
        assert_eq!(get_attr_enum::<Direction>(&attrs, "direction", "test.absent"), Direction::Vertical);
    }

    #[test]
    fn enum_values_covers_closed_vocabs_only() {
        assert_eq!(enum_values("direction"), Some(DIRECTION_KEYWORDS));
        assert_eq!(enum_values("fit"), Some(FIT_KEYWORDS));
        assert_eq!(enum_values("text-direction"), Some(TEXT_DIRECTION_KEYWORDS));
        assert_eq!(enum_values("elide"), Some(ELIDE_KEYWORDS));
        assert_eq!(enum_values("h-align"), Some(H_ALIGN_KEYWORDS));
        assert_eq!(enum_values("v-align"), Some(V_ALIGN_KEYWORDS));
        // 开放式枚举属性不收——词表归各控件，不在此假造。
        assert_eq!(enum_values("type"), None);
        assert_eq!(enum_values("mode"), None);
    }

    #[test]
    fn direction_keywords_match_enum_values() {
        // Direction::keywords 与 enum_values 必须同一份（防下拉选项与解析漂移）。
        assert_eq!(Direction::keywords(), enum_values("direction").unwrap());
    }
}
