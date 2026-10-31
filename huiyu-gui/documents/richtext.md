# RichEditor 富文本编辑器

## 概述

富文本编辑器（RichEditor）用于带样式的多行文本输入场景。它在 `TextArea` 的编辑引擎（扁平文本 + 字符索引光标/选区、软换行、点击命中、键盘、滚动、IME）之上叠加了一层**样式模型**，并在**组件内自绘**一条**多行分组工具栏**（仿 wangEditor 风格，图标以矩形/线/三角/圆/文字等绘图原语手绘矢量图形，不依赖字体 emoji），支持：

- 字符样式：**加粗 / 斜体 / 下划线 / 删除线 / 字色 / 底色高亮 / 字号 / 字体族**；
- 段落排版：**左 / 居中 / 右 / 两端对齐**、**无序（项目符号）/ 有序（编号）列表**、**标题级别（标题 1~4，段落级字号倍率 + 加粗）**；
- 行内**链接**（Ctrl+K 唤起组件内 mini 输入行录入 URL）；
- **内联图片**（点图片按钮 → 派发 `@image` → 由 View 调用操作系统原生文件选择器 → 回插到光标处）；
- **内联表格**（点表格按钮 → 下拉网格选行列 → 插入可编辑表格，单元格独立编辑）；
- **撤销 / 重做**（快照历史栈，支持 Ctrl+Z / Ctrl+Y，或工具栏 ↶ / ↷ 按钮）。

> 工具栏中的 **代码 / 引用** 为**外观占位**（可点击、有 hover/图标，但暂不落地完整功能）。**正文 / 字号 / 字体 / 表格** 已接入下拉菜单且真实生效。

> 加粗 / 斜体走真实字形（渲染器按 `Weight` / `Style` shaping，斜体字型缺失时自动合成斜体）；下划线 / 删除线由组件按字符 run 的基线手绘细矩形实现。

## 代码演示

### 基础用法

```qml
RichEditor {
    name: "editor"          # 供 WidgetFactory 命令式 API 按名命中
    width: match_parent
    height: 0
    weight: 1
    rows: 12
    font-size: 15px
    placeholder: "开始输入，选中文字后点上方按钮设置样式…"
    @image: "on_pick_image"
    @change: "on_content_change"
}
```

### 指定初始内容与外观

```qml
RichEditor {
    name: "intro"
    width: 480px
    height: 240px
    value: "第一段\n第二段\n第三段"   # \n 表示换行
    line-height: 24px
    readonly: false
    background-color: #ffffff
    color: #1f2329
    border-width: 1px
    border-color: #dcdfe6
    border-radius: 6px
}
```

## RichEditor Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name / id | 组件名，供 `global_api::richtext_*` 按名命中 | string | — | 空 |
| placeholder | 空内容时的占位提示 | string | — | — |
| value | 初始纯文本（`\n` 换行） | string | — | 空 |
| rows | 显示行数（设置后按行高自动计算高度，配合 `height: 0 + weight` 时可被布局覆盖） | number | — | — |
| font-size | 正文字号 | number (px) | — | 14 |
| line-height | 行高 | number (px) | — | 组件默认 |
| readonly | 是否只读 | boolean | true / false | false |
| background-color | 背景色 | color | 颜色值 | #ffffff |
| color | 正文前景色 | color | 颜色值 | 深灰 |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | color | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |

> `RichEditor` 是 DSL 标签，同时接受别名 `RichText`（`create_widget` 内 `"RichEditor" | "RichText"`）。

## 工具栏交互

工具栏在组件顶部自绘为**两行分组**网格（图标手绘矢量图形），按分组从左到右依次为：

**第一行**

| 按钮 | 作用 |
|------|------|
| 正文 ▾ / 字号 ▾ / 字体 ▾ | 展开下拉菜单：**正文** 切换段落标题级别（正文 / 标题 1~4，字号倍率 + 加粗，可作用于选区覆盖的多个段落）；**字号** 对选区（或待输入样式）设定 run 级字号；**字体** 对选区（或待输入样式）设定字体族。当前值在菜单中高亮 |
| **B** | 切换选区**加粗**（无选区时切换"待输入样式"，后续键入生效） |
| **I** / **U** / **S** | 切换**斜体** / **下划线** / **删除线** |
| A（字色） | 打开**文字颜色**调色板：点色块应用到选区，首格为"清除"；无选区时作用于待输入样式 |
| A（底色） | 打开**背景高亮色**调色板，同上 |
| 项目符号 / 编号 | 切换光标所在段落的**无序 / 有序列表** |

**第二行**

| 按钮 | 作用 |
|------|------|
| 左 / 中 / 右 / 两端 | 设置光标所在段落的**对齐方式**（两端对齐当前按左对齐近似渲染） |
| 链接 | 进入链接录入态（组件内 mini 输入行），回车提交、Esc 取消 |
| 图片 | 派发 `@image` 事件，交由 View 调起原生文件选择器 |
| 表格 ▾ | 展开 8×8 行列网格下拉，悬停预览、点击插入对应行列的**可编辑表格**（占独立一行） |
| 代码 </> / 引用 | **外观占位**（可点击，暂不落地功能） |
| ↶ / ↷ | **撤销 / 重做**（无历史对应操作时以浅色禁用态呈现） |

对当前选区生效的样式按钮会以高亮底色提示；字色/底色按钮下方的小色条展示当前生效颜色。工具栏命中判定在 `is_focused` 前也有效，即**先点工具栏再选文字**也可用。

### 键盘快捷键

| 快捷键 | 作用 |
|--------|------|
| Ctrl+B / Ctrl+I / Ctrl+U | 加粗 / 斜体 / 下划线 |
| Ctrl+K | 进入链接录入态 |
| Ctrl+Z / Ctrl+Y | 撤销 / 重做 |
| Ctrl+A | 全选 |
| Ctrl+C / Ctrl+X / Ctrl+V | 复制 / 剪切 / 粘贴（系统剪贴板） |
| 方向键 / Home / End / Shift+方向键 | 光标移动与扩选 |
| Enter / Backspace / Delete | 换行 / 退格 / 删除（列表段回车自动继承段落类型） |

### 表格单元格编辑

插入表格后首格自动进入编辑态（`table_focus`），单元格的输入独立于主文本光标流：

| 操作 | 作用 |
|--------|------|
| 键入字符 / Backspace | 编辑当前聚焦单元格的文本 |
| Tab / Shift+Tab | 在单元格间循环移动焦点（末尾↔首格） |
| ↑ / ↓ / ← / → | 在单元格矩阵中移动焦点 |
| Esc | 退出单元格编辑态，恢复文档光标 |
| 点击单元格 | 直接命中并聚焦该格（点击表格外则清除单元格焦点） |

## RichEditor Events

`RichEditor` 实际派发以下 6 种事件（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @focus | 点击内容区获得焦点，且此前**未**聚焦时 | 无 value |
| @blur | 失去焦点时 | 无 value |
| @input | 每次文本改变时（键入、换行、删除、IME 上屏等） | `event.value` = 当前**纯文本** |
| @change | **失焦时**，若内容相对聚焦时发生变化才触发一次（Element 语义） | `event.value` = 当前**纯文本** |
| @select | 拖拽选区结束时 | `event.value` = 被选中的文本 |
| @image | 点击工具栏图片按钮时 | `event.value` = 组件 `name`（供 View 定位目标编辑器） |

```qml
RichEditor {
    name: "editor"
    @focus:  "on_re_focus"
    @blur:   "on_re_blur"
    @input:  "on_re_input"
    @change: "on_re_change"
    @select: "on_re_select"
    @image:  "on_pick_image"
}
```

::: tip @input 与 @change 的分工（与 Element 一致）
- `@input`：每次文本改变都触发，携带的是**去除样式后的纯文本**。
- `@change`：只在**失焦**且内容相对聚焦时发生变化时触发一次。
:::

## 命令式 API（`global_api` 门面）

图片内联等能力需要由 View 主动改写编辑器内容。`global_api` 提供按 `name` 命中 `RichEditor` 的辅助方法：

| 方法 | 说明 |
|------|------|
| `global_api::richtext_insert_image(name, path) -> bool` | 向 `name` 对应的编辑器在光标处内联插入图片；命中并插入返回 `true`，内部自动标脏重绘 |
| `global_api::richtext_get_plain(name) -> Option<String>` | 只读取编辑器当前纯文本（用于统计字数等），不标脏；未找到返回 `None` |
| `global_api::richtext_hit_by_name(name, f) -> bool` | 以 `|rich| { … }` 闭包对命中的编辑器做任意命令式改写并标脏重绘 |

## 完整示例（图片选择）

```rust
#[callback]
async fn on_pick_image(&mut self, event: &huiyu_gui_core::event::Event) {
    use huiyu_gui_core::common::global_api::{self, FileDialogMode};

    // @image 的 event.value 携带编辑器 name
    let editor = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("editor").to_string();
    if let Some(path) = global_api::open_native(
        &FileDialogMode::Open, "选择图片",
        &[("图片", &["png", "jpg", "jpeg", "bmp", "gif"][..])][..],
    ).await {
        global_api::richtext_insert_image(&editor, &path);
    }
    huiyu_gui_core::common::global_api::get_instance().request_redraw();
}
```

完整可运行示例见 `huiyu-gui-example` 的 `view/richtext.rs`（`ac/richtext` 演示页，从启动中心"富文本编辑器"卡片进入）。

## 已知边界

- **下划线 / 删除线**为组件层按字符 run 手绘的细矩形，非字体装饰线；基线随字号估算，极端字号下可能略有偏移。
- **加粗 / 斜体**依赖字体库具备对应字重 / 斜体字型：字重缺失时 shaping 会就近取字面；而 cosmic-text 对 `Style` 是**硬过滤**候选字面，所以斜体在字体库无 Italic 字面时（典型如 **Web**：只内嵌 msyh.ttc，无斜体）由渲染层自动改用 Normal 字面并在光栅化阶段 14° 斜切**合成斜体**（宽度与正体一致，仅轮廓倾斜）。
- **内联图片**以独占一行的块呈现，参与换行与滚动高度，但不参与文本光标逐字命中。
- **链接**为文本区间属性，渲染为主题链接色 + 下划线，点击行为需业务侧结合 `@select` / 自定义处理。
- **字色 / 底色**为字符区间属性（`SpanStyle::color` / `bg_color`），底色以整行高矩形铺于文字之下；无选区时经调色板设定的颜色会作为"待输入样式"被后续键入继承。
- **两端对齐**当前按左对齐近似渲染（不拉伸词间空隙），仅作为段落属性保留。
- **字号 / 字体** 为 run 级样式（`SpanStyle::font_size` / `font_family`），无选区时经下拉设定的值作为"待输入样式"被后续键入继承；字体族测量经渲染层 `get_text_width_font` 保证光标 / 选区 x 精确，若系统缺该字体将由 shaping 回退。**Web 上只有内嵌的一份微软雅黑**，工具栏字体下拉里的宋体 / 黑体 / Arial 等选项均静默回退到它（不报错，但看起来不换字体）。
- **标题级别** 为段落级字号倍率 + 加粗；与 run 级 `font_size` 叠加时，run 级字号优先。
- **内联表格** 以独占一行的块（`TABLE_MARK`）呈现，参与滚动高度但不参与文本光标逐字命中；采用独立单元格编辑态（`table_focus`），**不支持合并单元格 / 单元格内换行 / 列宽拖拽**。
- **撤销 / 重做** 以整份状态快照入栈（含文本/样式/段落/图片/表格），每次内容或样式变更前压入一步；历史深度上限 256 步。

## 滚动渐进与惯性

RichEditor 自带的纵向滚动（鼠标滚轮 / Android 触屏拖动合成的滚轮增量）默认接入与
[ScrollView](scrollview.md) 同一套滚动动画状态机（FOLLOW 追及 + fling 惯性）：

| 交互 | 行为 | 受控开关 |
|------|------|----------|
| 滚轮逐格 / 触屏拖动 | 增量先汇入动画目标，再沿指数平滑曲线追及到位 | `scroll-easing` |
| 连续滚动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下（撞边不反弹） | `scroll-inertia` |
| 拖拽右侧滚动条滑块 | 1:1 直接落位，期间取消并吞弃滚动动画（防叠加 2 倍速） | — |

`scroll-easing: "off"` 与 `scroll-inertia: "off"` 同时关闭时回到旧的「即时落位」行为（每格一步到位，无任何补间）。
滚动上下界均按渲染实测的内容高度钳制：内容未溢出时滚轮不消费、留给外层页面滚动（此前旧实现只钳下界，滚到底会继续叠加偏移致正文滑出视图，已修复）；嵌套在 ScrollView 内时共用宿主 `scroll-speed` 倍率，由宿主逐帧驱动其滚动动画。

## 文字选区拖拽（框架自动接管）

给 `RichEditor` 同时声明 `draggable: true` 与 `drop-target: true`，选中的文字即可拖拽：拖到**本编辑器内**别处 = **就地移动**；
拖到**另一个**声明了 `drop-target` 的文本框 = **复制插入**。只有按下落在已有非空选区内才起拖，其余按下仍走原生扩展选区
（该让位判定顶层按下与 `ScrollView` 宿主内容点击两条路径都已织入）；`readonly` 时不启用。

RichEditor 行高因标题/列表/字号/图片/表格而逐行不等，无法像 `TextArea` 那样用统一行高反算；故在**渲染期**直接捕获 `build_layout` 的
逐字符边界屏幕坐标，交互期在无 `render` 时反算落点光标与选区包围盒（拖拽命中依赖至少渲染过一帧）。完整机制见 [拖拽与放置 dragDrop](drag_drop.md)。

## 相关组件

- [Textarea 文本域](textarea.md)
- [Input 输入框](input.md)
