# 代码编辑器 code

## 概述

`Code` 是**等宽字体**的源码呈现/编辑组件：按语言做逐 token 着色、左侧行号槽、当前行高亮、内容溢出自带纵向
滚动条。源码位于 `huiyu-gui-core/src/component/widget/code.rs`，DSL 构建臂见
`widget_trait.rs` 的 `create_widget("Code")`。

```qml
Code {
    width: 520px height: 110px
    language: rust                 # 见下文《支持的语言》
    # 字符串可跨行，但串内不能再出现双引号（不支持 \" 转义），见《.ui 里的写法》
    text: "fn main() {
    let name = compute(2, 3);
    print(name);
}"
    font-size: 14px tab-size: 4 show-line-numbers: true readonly: false
    @input: "on_code_input"
}
```

设计器（`huiyu-gui-designer`）的编辑区就是一个 `Code`，可运行演示见示例应用 `ac/code_editor` 页。

## 支持的语言（只有 4 种）

`language`（别名 `lang`）的取值由 `CodeLang::from_str` 决定，**不认识的值一律落 `plain`（不高亮）**：

| 值 | 语言 | 行注释前缀 | 别名 |
|----|------|------------|------|
| `rust` | Rust | `//` | `rs` |
| `ui` | Huiyu `.ui` DSL | `#` | `huiyu`、`dsl` |
| `toml` | TOML | `#` | `cargo` |
| 其余任意 | Plain（不高亮） | — | — |

::: warning 没有 python / javascript / go
`language: python` 不会报错，但会静默退化为 `plain`（整行不着色）。语言表由框架决策，新增语言需扩展
`CodeLang` 与 `tokenize`，不是 DSL 侧能配出来的。
:::

## 属性（DSL）

下表是**工厂臂真正读取**的全集（`catalog.rs` 的 `Code` 条目与之逐项一致）：

| 属性 | 说明 | 默认 |
|------|------|------|
| `text` / `value` / `code` | 源码全文（三者同义，任一即可） | 空 |
| `language` / `lang` | 语言键，见上表 | `plain` |
| `font-size` | 字号（px） | 14 |
| `line-height` | 行高（px）；`<=0` 时按 `font-size × 1.5` 计算 | 自动 |
| `tab-size` | Tab 展开为几个空格（最小 1） | 4 |
| `show-line-numbers` | 是否显示行号槽 | true |
| `readonly` / `read-only` | 只读 | **true** |
| `font-family` | 字体族名（**须等宽**，见下） | `Consolas` |
| `background-color` | 编辑区底色 | `#1e1e23` |
| `color` | 普通文本前景色 | `#d2d6de` |
| `keyword-color` / `type-color` / `func-color` / `string-color` / `number-color` / `comment-color` | 六类 token 配色 | VSCode 暗色系 |

运行期 `set_attr`（绑定推送 / `set_widget_attr`）除上表外还认：

| 属性 | 说明 |
|------|------|
| `path` / `file` / `source-file` | 直接交文件路径，框架按**扩展名**推语言（`CodeLang::from_path`），应用侧无需自维护映射表 |

::: warning 这几项目前**不能**用 DSL 配
`property-color`（属性 token）、`punct-color`（标点）、`current-line-color`（当前行底）、`selection-color`（选区底）、
`scrollbar-color`（滚动条）、行号槽的前景色与底色都是 `Code` 的 `pub` 字段，但工厂臂与 `set_attr` **都不读取**——
写在 `.ui` 里会被静默忽略。要改只能 Rust 侧构造后直接赋字段（或先补齐双路径，属后续增强）。
:::

## 事件

| DSL | 触发时机 | `value` 内容 |
|------|----------|--------------|
| `@input` | 每插入/删除一个字符、每按一个编辑键、以及**文字选区拖拽落地**之后 | **全文** |
| `@select` | 按下拖动扩展选区并松手，且选区非空 | 选中的文本 |
| `@focus` | 点击聚焦（**仅 `readonly: false`**；只读框不抢焦点也不发此事件） | — |
| `@blur` | 可编辑态失去焦点（不清文本、不补发 `@change`） | — |

::: warning `Code` 没有 `@keydown` / `@keyup`
按键的按名派发由注册表的 `dispatch_key_event` 统一完成，其名单只有 `Input` / `TextArea` / `RichEditor`
（及 `ScrollView` 的内层转发），**不含 `Code`**——写了 `@keydown` 也不会被触发。`Code` 的按键只体现在
编辑结果上（发 `@input`）。需要监听原始按键请用挂在根容器上的 `@globalkeydown` / `@globalkeyup`。
:::

::: warning 编辑型用法必须写 `@input` 回调
`Code` **不在**框架的 widget→model 反向回写清单里（`get_input_bindings` 只覆盖 `Input` / `TextArea` /
`CheckBox` / `Switch` 及其容器内层）。因此 `text: {{field}}` 只有「模型→视图」方向：视图里的编辑
**不会自动写回模型**，必须由 `@input: "on_xxx"` 回调把 `event.text()` 赋回字段——设计器编辑区正是这个范式
（`on_code_input` 写回 `current_code_text`）。漏写这条回调的表现是「能打字，但下一次绑定重放把内容盖回」。
:::

## 交互

- **点击**：非只读时聚焦并把光标定位到点击处（`(行, 列)`）；**只读时不抢占焦点**，仍可滚轮浏览。
- **按键**：`Enter` 换行、`Tab` 插入 `tab-size` 个空格、`Backspace` / `Delete`、`←→↑↓` / `Home` / `End`
  （`Home`/`End` 是本行首/尾）；有非空选区时任何插入先替换选区。
- **组合键**：`Ctrl+A` 全选、`Ctrl+C` 复制、`Ctrl+X` 剪切、`Ctrl+V` 粘贴，经 `platform::clipboard_put/get`
  （与 `Input` 同一套组合键编码）。
- **鼠标拖动**：按下拖动扩展选区（`@select`）；若同时声明了 `draggable` 且按下落在**已有非空选区内**，
  则让位给拖拽总线（见下）。
- **滚轮**：光标在框内即滚 `scroll_y`（内部已夹取 `[0, 内容高 − 框高]`）；内容溢出时右缘出现滚动条。
- **行号槽宽** = 总行数的位数 × 单字符宽 + 字号；长行与多行一律裁剪到内容框，不会溢出到兄弟组件上。

## 文字选区拖拽（M15·B4 残余）

与 `TextArea` / `RichEditor` / `Input` 共用同一套总线钩子，语义与只读保护逐字一致：同时声明
`draggable: true` + `drop-target: true` 即得「框内拖动=移动选区、拖到别的框=复制插入」，无需任何 `@drop` 代码。

坐标反算靠渲染期缓存的**三个标量** `dnd_geom = (单字符宽, 内容区绝对 x, 有效行高)`（等宽字体下三者足够），
故拖拽命中依赖该 `Code` **至少渲染过一帧**。同源移动按 `(行, 列)` 三分支位移校正（同行选区 / 跨行尾行 /
落点在选区下方）。完整机制见 [拖拽与放置 dragDrop](drag_drop.md)。

## 等宽假设与字体

光标列、选区高亮、行号槽宽全部按「单字符宽 = 测 `"0"` 得 `char_w`，列号 × `char_w`」折算，即**假定严格等宽**。
`font-family` 给比例字体（如默认中文字体）时，英文仍可近似对齐，但中文/全角字符会整体偏移（表现为选区与光标错位）。
需要中文混排时请显式指定等宽字体族。

## `.ui` 里的写法（两条硬限制）

1. **字符串值内不能再出现双引号**：DSL 的词法把 `"…"` 作为**一个整体**吞下（内部换行、花括号原样保留），
   但**不支持 `\"` 转义**——串里的 `"` 会被当成字符串结束符，后半段则被误当作新属性解析。演示 Rust/C 代码时
   请避开 `"…"`（改单引号字符形态或换一段代码）。
2. **`Code::set_text` 不做 `\n` → 换行的反转义**（`TextArea` / `RichEditor` 才做）：把多行代码写成
   `"line1\nline2"` 会原样显示反斜杠。多行演示请直接写**真实跨行的多行字符串**：

```qml
Code {
    language: ui readonly: true font-size: 13px background-color: #1e1e23
    text: "Window {
    width: 400px height: 200px
    # 注释按 # 识别，字符串按双引号识别
    Label { text: 你好 }
}"
}
```

## API（Rust 侧）

| 方法 | 说明 |
|------|------|
| `set_text(&str)` | 重写全文（并作废旧选区坐标） |
| `set_language(CodeLang)` | 切换语言并整体失效按行着色缓存 |
| `insert_char(c)` / `insert_str(&str)` / `backspace()` / `delete_forward()` | 编辑原语（有选区先替换） |
| `move_cursor(key)` / `handle_key(key)` / `set_cursor_from_click(x, y, render)` | 光标与命名按键 |
| `has_nonempty_selection()` / `clear_selection()` / `select_all()` / `get_selected_text()` / `delete_selection()` | 选区原语 |
| `content_height()` / `scroll_by(delta)` / `set_focused(bool)` | 滚动与焦点 |
| `tokenize(line, lang)`（自由函数） | 单行分词，返回 `(片段, 类别)` 序列，拼接可还原原文 |

着色结果按**行文本**缓存（`tokens_cached`，超 8192 行整体清空防无界增长），滚动/重绘时相同行零重分词。

## 相关组件

- [输入框 input](input.md)（单行）
- [多行文本 textarea](textarea.md)
- [富文本 richtext](richtext.md)
- [拖拽与放置 dragDrop](drag_drop.md)
