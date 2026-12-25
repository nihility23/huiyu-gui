# Style 样式块（M34·T1 / T2）

`Style` 块把「视觉属性」从组件上抽出来，按选择器批量下发。**本文件是层叠与选择器命中的金标基线**：
`huiyu-gui-ui/src/tree/style.rs` 的 20+ 例金标测试与本表逐条对应，实现不得偏离本表。

## 语法

```qml
# 顶层或与组件同级均可声明；Style 块不建 widget、不参与布局。
Style {
    selector: "Button.primary"
    background-color: "#409EFF"
    color: "#ffffff"
    border-radius: "4px"
}

VLayout {
    class: "card"
    Button { class: "primary" text: "保存" }
    Button { id: "cancel-btn" text: "取消" }
}
```

组件侧新增通用属性 `class`（空格分隔多个类名，如 `class: "primary large"`），已进入 `UNIVERSAL_ATTRS`。

### 私有 `Style`（作用域）

`Style` 块写在某个布局/容器内部时**默认私有**：规则只作用于该容器及其子树，不进入全局表、不泄漏到兄弟容器或其他视图。顶层 `Style` 保持历史全局语义。

```qml
VLayout {
    id: "panel"
    Style {                                  # 等价于 private: true
        selector: "Button.primary"
        background-color: "#409EFF"
    }
    Button { class: "primary" text: "只在该 VLayout 内生效" }
}
HLayout { Button { class: "primary" text: "不受影响" } }
```

显式开关：

| 写法 | 作用域 |
|---|---|
| 容器内 `Style { ... }` | 私有，限声明它的容器及子树 |
| 容器内 `Style { private: false ... }` | 全局，与顶层 `Style` 一致 |
| 顶层 `Style { private: true ... }` | 文件私有，只作用于本次 `.ui` 的根树 |
| 顶层 `Style { ... }` | 全局，进程级生效 |

私有规则与全局规则共用同一套选择器优先级与层叠顺序（inline > `#id` > `.class` > tag > theme，同层后者胜），只在命中作用域内叠加；`var(--token)` 与 `set_style_tokens` 换肤重放同样生效。作用域锚点为「根组件 + 子树路径」，自定义组件展开与解析缓存命中后仍稳定。

### 选择器（只做这四类，不扩展）

| 形态 | 示例 | 含义 |
|---|---|---|
| tag | `Button` | 命中所有 `Button` |
| `.class` | `.primary` | 命中 `class` 含 `primary` 的组件 |
| `#id` | `#cancel-btn` | 命中 `id: "cancel-btn"` 的组件 |
| 后代 | `VLayout .card Button` | 从右往左：`Button` 的祖先链上依次存在 `VLayout`、含 `card` 类的组件（不必相邻） |

复合简单选择器可组合：`Button.primary`、`Button#ok`、`#ok.primary`、`VLayout>.card` **不支持**（`>` 不在四类内）。
后代链用空白分隔；每条简单选择器按 `(#id 数, .class 数, tag 数)` 计权。

### 允许的样式属性

常规：`background-color`、`color`、`font-size`、`font-family`、`font-weight`、`border-width`、`border-color`、
`border-radius`、`opacity`、`padding`、`margin`。

伪类**属性**（换肤扩展，选择器仍不引入伪类）：`hover-background-color` / `hover-color` / `hover-border-color`、
`pressed-*`、`clicked-*`、`active-*`（各含 `background-color` / `color` / `border-color`），
分别写入组件对应伪类属性表，按同一层叠表覆盖；运行期换肤经 `set_widget_attr` 下发到
`hover-bg-color` / `hover-text-color` / `active-bg-color` 等字段，**不重建 widget**。

- 其余属性（如 `text`、`width`、`@click`、`data`、`hidden`）**不得**写进 `Style` 块，写了不生效。
- **不做 CSS 伪类选择器 / 媒体查询 / 动画时间轴**；非换肤场景的 `:hover` / `:pressed` 等仍写在组件上。
- `Style` 块内的 `{{field}}` 运行期绑定**不展开**（样式块是静态规则；需要动态配色请用 `Theme` 或运行期 `set_style_group`）。

## T2 层叠与优先级（唯一正确性来源）

> **inline 属性 > `#id` > `.class` > tag > theme**

1. **inline 属性**：组件自身已写的样式属性，永远压过一切 `Style` 规则（无论选择器多具体）。
2. **选择器优先级**：按 `(#id 数, .class 数, tag 数)` 三元组从左到右比较，大者胜。
   - `#save` `(1,0,0)` > `.primary` `(0,1,0)` > `Button` `(0,0,1)`；
   - `Button.primary` `(0,1,1)` > `.primary` `(0,1,0)`；
   - `VLayout .card Button` `(0,1,2)` > `Button.primary` `(0,1,1)`。
3. **同层后者胜**：三元组相等时，按所有**已启用**规则的文档顺序（含 `Include` 展开顺序）后者覆盖前者。
4. **theme 回退**：组件与 `Style` 都未指定的属性，回落到当前 `Theme` 的默认值（由各 widget 渲染时读取）。

按属性逐项层叠，不是整条规则互斥：规则 A 给 `color`、规则 B 给 `background-color`，两项同时生效。

### 皮肤分组 `group`（运行期换肤扩展）

`Style` 块可带 `group: "green"`：只有调用 `global_api::set_style_group(Some("green"))` 时该组规则才启用；
不带 `group` 的规则恒启用。切换分组时框架对**已建视图**按 `class`/`id`/`tag` 重放样式属性并标脏，
**不重建 widget**；同时可配合 `theme::set_theme_by_name` 切换 `Theme`（`:hover` 等伪类回落主题色）。
`group` 不参与优先级三元组，只决定规则是否进入层叠集合。

## 金标 20 例（选择器命中 × 层叠 × 主题回退）

下表每行对应 `style.rs::golden_cases` 的一条断言（`target` 为组件声明，`winner` 为最终属性值）：

| # | 场景 | 规则（按声明顺序） | 目标组件 | winner | 依据 |
|---|---|---|---|---|---|
| 1 | tag 命中 | `Style { selector: "Button" background-color: "#111111" }` | `Button {}` | `#111111` | tag |
| 2 | tag 不误伤 | `Style { selector: "Button" background-color: "#111111" }` | `Label {}` | `None`（theme） | tag 不匹配 |
| 3 | class 命中 | `Style { selector: ".primary" background-color: "#222222" }` | `Button { class: "primary" }` | `#222222` | .class |
| 4 | class 多值 | `Style { selector: ".primary" color: "#333333" }` | `Button { class: "large primary" }` | `#333333` | 空格分隔类集 |
| 5 | class 前缀不误中 | `Style { selector: ".pri" color: "#333333" }` | `Button { class: "primary" }` | `None` | 类名全等，非前缀 |
| 6 | id 命中 | `Style { selector: "#ok" background-color: "#444444" }` | `Button { id: "ok" }` | `#444444` | #id |
| 7 | 复合 `tag.class` | `Style { selector: "Button.primary" color: "#555555" }` | `Button { class: "primary" }` | `#555555` | tag + class |
| 8 | 复合 tag 不符 | `Style { selector: "Button.primary" color: "#555555" }` | `Label { class: "primary" }` | `None` | tag 必须同时匹配 |
| 9 | 复合 `#id.class` | `Style { selector: "#ok.primary" color: "#666666" }` | `Button { id: "ok" class: "primary" }` | `#666666` | id + class |
| 10 | 后代链 | `Style { selector: "VLayout .card Button" color: "#777777" }` | `VLayout { HLayout { class: "card" Button {} } }` | `#777777` | 祖先链有序 |
| 11 | 后代顺序反 | `Style { selector: ".card VLayout Button" color: "#777777" }` | `VLayout { class: "card" Button {} }` | `None` | 祖先必须按序 |
| 12 | 后代不要求相邻 | `Style { selector: "VLayout Button" color: "#888888" }` | `VLayout { HLayout { BoxLayout { Button {} } } }` | `#888888` | 后代≠直接子 |
| 13 | id > class | `.primary` `#222222`；`#ok` `#444444` | `Button { id: "ok" class: "primary" }` | `#444444` | `(1,0,0) > (0,1,0)` |
| 14 | class > tag | `Button` `#111111`；`.primary` `#222222` | `Button { class: "primary" }` | `#222222` | `(0,1,0) > (0,0,1)` |
| 15 | 复合 > 单类 | `.primary` `#222222`；`Button.primary` `#555555` | `Button { class: "primary" }` | `#555555` | `(0,1,1) > (0,1,0)` |
| 16 | 后代 > 复合 | `Button.primary` `#555555`；`VLayout .card Button` `#777777` | `VLayout { HLayout { class: "card" Button { class: "primary" } } }` | `#777777` | `(0,1,2) > (0,1,1)` |
| 17 | inline 压过 #id | `#ok` `#444444` | `Button { id: "ok" background-color: "#999999" }` | `#999999` | inline 最高 |
| 18 | 同层后者胜 | `Button` `#111111`；`Button` `#AAAAAA` | `Button {}` | `#AAAAAA` | 同三元组，后者胜 |
| 19 | 按属性逐项层叠 | `.primary` `color:#BBBBBB; background-color:#CCCCCC`；`#ok` `color:#DDDDDD` | `Button { id: "ok" class: "primary" }` | `color=#DDDDDD`, `bg=#CCCCCC` | 不整条互斥 |
| 20 | theme 回退 | `.primary` `font-weight: "bold"` | `Button { class: "primary" }` | `background-color` 未指定 → theme | 未指定属性回落主题 |
| 21 | group 未启用 | `Style { group: "green" selector: ".primary" color: "#00AA55" }` | `Button { class: "primary" }` | `None` | 组未激活 |
| 22 | group 启用后可压同层 | `Button` `#111111`；`Style { group: "green" selector: "Button" color: "#00AA55" }` | `Button {}`（`set_style_group("green")`） | `#00AA55` | 同层后者胜 |
| 23 | group 不越过 inline | `Style { group: "green" selector: "#ok" color: "#00AA55" }` | `Button { id: "ok" color: "#999999" }` | `#999999` | inline 最高 |

## 与 Include / Tab / Theme 的关系

- `Style` 块经 `Include` 内联后按展开后的文档顺序参与层叠，适合把一套皮肤规则收在 `common/skin_styles.ui` 一处复用。
- `Style` 只改视觉属性，**不替代 `Include` 条件占位**（标签栏高亮的结构分支仍需 `{{if}}`）；两者互补。
- 运行期换肤：命名 `Theme`（`Theme { name: "..." extends: "light" ... }` + `set_theme_by_name`）负责主题回退与伪类色；
  `Style { group: "..." }` + `set_style_group` 负责把 `class` 标记的内联强调色改掉。

## 相关文档

- [include.md](include.md)：`Include` slot / 条件占位
- [tab.md](tab.md)：`Tab` 视觉参数与子页内联
- [theme.md](theme.md)：主题与 `Theme` DSL 块（若存在）
