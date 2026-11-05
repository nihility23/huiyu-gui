# Tree 树形控件

## 概述

树形控件（Tree）用清晰的层级结构展示信息，可展开或折叠，并支持复选框勾选。节点数据由 Rust 模型字段绑定（递归 `children` 结构）。

## 代码演示

### 基础用法

```qml
Tree {
    width: match_parent
    height: 220px
    row-height: 28px
    indent-width: 20px
    data: {{tree_data}}          # 绑定树节点 Vec
    @click: "click_tree_item"
}
```

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,          // #[key] 标记节点唯一键
    pub name: String,
    pub children: Vec<ZooTreeData>,
}

#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### 带复选框

```qml
Tree {
    width: match_parent
    height: 220px
    checkable: true
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

### 自定义节点模板

通过 `TreeItemLayout` 子节点声明节点行布局，模板内用 `$字段` 引用当前节点。

```qml
Tree {
    data: {{tree_data}}
    TreeItemLayout {
        HLayout {
            height: 28px
            Label { text: $name }
        }
    }
}
```

::: tip 节点行内垂直对齐（v-align）
模板 `HLayout` 上的 `v-align` 作用于整行子件：比行高矮的子件（如 36px 行内的 26px `Button`）在行内居中，
命中区与绘制同步。子件自身写 `v-align` 可覆盖模板声明；两者都不写时子件贴行顶（与旧行为一致）。
:::

### 可搜索过滤（searchable）

`searchable: true` 开启过滤能力（关键词经命令式 `set_search_keyword` 接入，常搭配一个搜索 `Input`）；命中节点及其祖先链保留可见，未命中隐藏。配合 `id` 供 `global_api::with_tree_by_id` 定位。

```qml
Input { placeholder: "搜索…" @input: "on_tree_search" }
Tree {
    id: "ac_tree"
    searchable: true
    checkable: true
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

```rust
#[callback]
async fn on_tree_search(&mut self, event: &Event) {
    let kw = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    huiyu_gui_core::common::global_api::with_tree_by_id("ac_tree", |tree| {
        tree.set_search_keyword(kw);
    });
}
```

## Tree Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 树节点数据（含 `children` 递归字段，`#[key]` 标记唯一键） | — | — | — |
| id | 字符串标识，供 `global_api::with_tree_by_id` 命令式定位 | string | — | — |
| checkable | 节点是否显示复选框 | boolean | true / false | false |
| searchable | 是否可搜索过滤（关键词经 `set_search_keyword` 接入） | boolean | true / false | false |
| row-height | 节点行高 | number (px) | — | — |
| indent-width | 每级缩进宽度 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| border | `border: 1px solid #x` 简写（仅当未显式写 border-width/color 时生效） | string | — | — |
| scroll-easing | 滚动渐进（缓动）曲线开关：滚轮/触屏逐格输入补间追及到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |
| :hover 块 | 节点悬停背景（background-color） | — | 颜色值 | 主题色 |
| :clicked 块 | 选中（锁定）行背景（background-color） | — | 颜色值 | 主题色 |

## Tree Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击某个节点时 | `event.item_index` = 可见行号；`event.item_data` = 该节点 `#[key]` 值；`event.item_data_any` 可 downcast 为节点数据结构体 |
| 节点模板内组件的 @click | 节点内带 handler 的交互组件被点击时 | 额外派发一个 @click，`event.value` = 子组件 handler 名，并携带同样的 `item_index` / `item_data` |

::: warning 注意
展开/折叠箭头触发的节点折叠**不派发**事件（仅改变可见行并触发重绘）；`@click` 只在点击到具体节点行时产生。
:::

## 运行时方法（命令式）

推荐经 `global_api::with_tree_by_id(id, |tree| ..)` 命中并自动标脏重绘：

| 方法 | 说明 |
|------|------|
| `set_data(Vec<T>)` / `set_data_any` / `clear_data()` | 运行时替换 / 清空树数据 |
| `set_search_keyword(&str)` / `search_keyword()` | 设置 / 读取过滤关键词（需 `searchable`） |
| `expand_all()` / `collapse_all()` | 展开全部 / 折叠全部 |
| `expand_node(path)` / `collapse_node(path)` | 按路径展开 / 折叠单节点 |
| `set_checked(path, bool)` / `set_checked_synced(path, bool)` | 设置勾选（后者联动子孙/祖先） |
| `get_checked_keys()` | 读取全部已勾选节点的 `#[key]` |
| `get_selected_key()` / `get_selected_path()` / `get_selected_display_value()` | 读取当前选中节点 |
| `set_selection_mode(mode)` | 单选 / 多选 / 不选 |

## 滚动渐进与惯性

Tree 自带的纵向滚动（鼠标滚轮 / Android 触屏拖动合成的滚轮增量）默认接入与
[ScrollView](scrollview.md) 同一套滚动动画状态机（FOLLOW 追及 + fling 惯性）：

| 交互 | 行为 | 受控开关 |
|------|------|----------|
| 滚轮逐格 / 触屏拖动 | 增量先汇入动画目标，再沿指数平滑曲线追及到位 | `scroll-easing` |
| 连续滚动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下（撞边不反弹） | `scroll-inertia` |
| 拖拽右侧滚动条滑块 | 1:1 直接落位，期间取消并吞弃滚动动画（防叠加 2 倍速） | — |

`scroll-easing: "off"` 与 `scroll-inertia: "off"` 同时关闭时回到旧的「即时落位」行为（每格一步到位，无任何补间）。
嵌套在 ScrollView 内的 Tree 共用宿主 `scroll-speed` 倍率，由宿主逐帧驱动其滚动动画。

## 拖拽重排与嵌套搬运（框架自动接管）

Tree 也声明自身为**同源默认落点**：只写一行 `draggable: true`（无需 `drop-target`、无需 `@drop`）即可拖动节点：
拖动时插入指示跟随光标、贴近上/下缘自动滚动。根据起拖源层与落点位置，分两种语义：

### 根层拖拽 = 平铺换序

拖起**根节点**（路径长度 1）放到根层两行之间 = 根列表按行插入换序（手感与 List 一致）：

- 子节点随父整棵位移，展开/折叠态与勾选态跟着走（它们存于节点自身）；选中路径按首级索引同步位移，
  悬停行则置空（旧行号已不再对应原来那行）。
- 松手后框架把同一步移动写回 `data: {{field}}` 的 `Vec<T>` 根字段（回写前提同 [List 行拖拽重排](list.md)）。

### 嵌套节点 = 跨父级搬运（M15·B2 一期）

拖起**非根节点**（路径长度 ≥ 2）时，按释放点落在目标行的**三分区**决定父子关系：

| 落点分区 | 语义 | 结果 |
|----------|------|------|
| 行上 1/3 | `Before` | 插到目标节点**之前**（成为其同父同级兄弟） |
| 行中 1/3 | `Into` | 插到目标节点**子集末尾**，并自动展开该父节点 |
| 行下 1/3 | `After` | 插到目标节点**之后**（成为其同父同级兄弟） |

- **防成环校验**：不得把父节点拖进自己的子树（目标前缀 = 源路径则拒绝）；`Before`/`After` 不能落在自身。
  校验不过则不介入，仅照常 `@drop`。
- **同父级路径校正**：源摘除后目标路径中穿过同一父列表的那一级索引自动 −1（仅受影响那一层），保证同父 Before/After 与跨父 Into 都落到正确位置。
- **不回写模型**：嵌套搬运只改 Tree 内部 `roots` 结构并重绘（`Restructured`），**不入**行模型回写队；
  要持久化请在 `@drop` 里按 `source_index`（源可见行）/ `item_index`（落点行）/ `item_data_any`（节点完整数据）同步应用侧树模。

::: warning 两种不接管的情况
- **过滤生效中不接管**：搜索/过滤命中的行号与路径缓存按当前顺序编址，换序会使缓存失效，故直接不动数据。
- **非法落点不接管**：嵌套搬运的目标若落在源子树内（会成环）或为自身前/后，框架不介入，仅发 `@drop` 交应用侧。
:::

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [List 列表](list.md)
- [Collapse 折叠面板](collapse.md)
- [Checkbox 多选框](checkbox.md)
