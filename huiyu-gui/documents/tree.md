# Tree 树形控件

## 概述

树形控件（Tree）用清晰的层级结构展示信息，可展开或折叠，并支持复选框勾选。节点数据由 Rust 模型字段绑定（递归 `children` 结构）。复选框可显示可不显示，展开与选中状态支持在 DSL 里声明初始值（默认展开 / 默认选中 / 默认勾选）。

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

`checkable: true` 显示复选框（写 `false` 或不写则整列不绘制、点行首只选中不勾选）。`show-checkbox` 是等价别名，与 Element Plus 口径一致：

```qml
Tree {
    width: match_parent
    height: 220px
    checkable: true
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

### 默认展开 / 默认选中 / 默认勾选

初始状态也是 DSL 属性，在**数据首次到达时**应用一次：

| 属性 | 作用 | 取值 | 默认值 |
|------|------|------|--------|
| default-expand-all | 整棵树铺开 | boolean | false |
| default-expand-level | 展开到第 N 层（根层为第 1 层，`2` = 露出子节点） | number | 0（全折叠） |
| default-expanded | 指定展开的节点，索引路径逗号分隔 | string，如 `"0,1/0"` | — |
| default-selected | 默认选中节点：先按 `#[key]` 匹配，未命中再当索引路径 | string | — |
| default-checked | 默认勾选的节点 key，逗号分隔（需 `checkable`） | string | — |

优先级：`default-expand-all` 最高；否则 `default-expanded` 与 `default-expand-level` 可叠加生效。

```qml
Tree {
    id: "org_tree"
    width: match_parent
    height: 240px
    checkable: true              // 带复选框
    default-expand-level: 2      // 展开根层，露出第 2 层
    default-selected: "3"        // 选中 #[key] = 3 的节点
    default-checked: "11,12"     // 预勾选 #[key] = 11、12
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

```qml
# 1) 全部铺开
Tree { default-expand-all: true data: {{tree_data}} }

# 2) 只展开指定分支（索引路径：根 → 子 → 孙，下标从 0 开始）
Tree { default-expanded: "0,1/0" data: {{tree_data}} }

# 3) 不带复选框：勾选类属性不生效，展开/选中照常
Tree { checkable: false default-expand-level: 2 default-selected: "3" data: {{tree_data}} }
```

::: tip 默认值的几条约定
- **只应用一次**：数据首次到达时生效；之后应用侧刷新 `data`（`sync_view_data` 每次都会重推）不会把用户手动折叠/切换的展开与选中改回去。`clear_data()` 之后再填数据会重新应用。
- **选中兼带展开**：`default-selected` 命中节点时自动展开它的祖先链，避免「选中了却看不见」。
- **勾选联动与手点一致**：`default-checked` 走与点击复选框同一套收尾（叶子勾满会把父节点顶成全选，只勾一部分则父节点成半选）。
- **key 的来源**：`#[key]` 字段（即 `TreeItemData::key()`）；key 重复时取先序第一个匹配。
- **路径写法**：`default-expanded` 的路径用 `/` 分层、用 `,` 分条，必须整体加双引号（否则逗号会被 DSL 当成属性分隔符）。
:::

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
| checkable | 节点是否显示复选框（`show-checkbox` 为等价别名） | boolean | true / false | false |
| drop-into | 是否允许把**根层**节点也放入另一节点内部（改父子）；详见[拖拽重排与嵌套搬运](#根层拖拽--平铺换序) | boolean | true / false | false |
| default-expand-all | 数据首次到达时展开全部节点（优先于另两个展开属性） | boolean | true / false | false |
| default-expand-level | 默认展开到第 N 层（根层为第 1 层） | number | ≥ 0 的整数，`0` / `1` 为不展开 | 0 |
| default-expanded | 默认展开的节点索引路径 | string | 如 `"0,1/0"`（`/` 分层、`,` 分条） | — |
| default-selected | 默认选中的节点（先按 `#[key]`，未命中再当索引路径） | string | `#[key]` 值或 `"0/1"` | — |
| default-checked | 默认勾选的节点 key（需 `checkable`） | string | 逗号分隔的 `#[key]` 值 | — |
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
| `set_data(Vec<T>)` / `set_data_any` / `clear_data()` | 运行时替换 / 清空树数据（`clear_data` 后再次填数据会重新应用默认值） |
| `set_search_keyword(&str)` / `search_keyword()` | 设置 / 读取过滤关键词（需 `searchable`） |
| `expand_all()` / `collapse_all()` | 展开全部 / 折叠全部 |
| `expand_node(path)` / `collapse_node(path)` | 按路径展开 / 折叠单节点 |
| `find_path_by_key(key)` | 按 `#[key]` 查节点索引路径（默认值解析与外部定位共用） |
| `set_checkable(bool)` | 切换复选框显隐（打开时补做默认勾选） |
| `set_default_expand_all(bool)` / `set_default_expand_level(n)` / `set_default_expanded(spec)` | 改默认展开并当场重放 |
| `set_default_selected(spec)` / `set_default_checked(spec)` | 改默认选中 / 默认勾选并当场重放 |
| `set_checked(path, bool)` / `set_checked_synced(path, bool)` | 设置勾选（后者联动子孙/祖先） |
| `get_checked_keys()` | 读取全部已勾选节点的 `#[key]` |
| `get_selected_key()` / `get_selected_path()` / `get_selected_display_value()` | 读取当前选中节点 |
| `set_selection_mode(mode)` | 单选 / 多选 / 不选 |

默认值类属性也可运行期下发（写后立即重放，与 DSL 属性同一套解析）：

```rust
huiyu_gui_core::common::global_api::with_tree_by_id("org_tree", |tree| {
    tree.set_checkable(false);            // 隐藏复选框
    tree.set_default_expand_all(true);    // 铺开整棵树
    tree.set_default_selected("3");       // 选中 #[key] = 3
    tree.set_default_checked("11,12");    // 预勾选（需 checkable）
});
```

等价写法（`set_attr` 走 `Widget` trait，与 `{{}}` 绑定同一入口）：`tree.set_attr("default-selected", "3")`。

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
拖动时插入指示跟随光标、贴近上/下缘自动滚动。根据起拖源层与落点位置，分两种语义（根层能否进「放入内部」
取决于 `drop-into`）：

### 根层拖拽 = 平铺换序

拖起**根节点**（路径长度 1）放到根层两行之间 = 根列表按行插入换序（手感与 List 一致）：

- 子节点随父整棵位移，展开/折叠态与勾选态跟着走（它们存于节点自身）；选中路径按首级索引同步位移，
  悬停行则置空（旧行号已不再对应原来那行）。
- 松手后框架把同一步移动写回 `data: {{field}}` 的 `Vec<T>` 根字段（回写前提同 [List 行拖拽重排](list.md)）。
- **默认只认上/下沿两档**：`Vec<T>` 根字段与根层一一对应，就地改父子不会回流模型，故根层源落在行中间
  也仍按行插入换序。要让根层源也能「放入内部」，声明 `drop-into: true`：

```text
Tree { draggable: true drop-into: true data: {{tree_data}} }
```

开启后根层源同样按三分区分流，只有**中间 1/3（Into）**改走搬运（`Restructured`，不回写模型），
上/下沿仍是换序（`Reordered`，回写模型）；悬停期间该行以整行主色淡底 + 上下细边提示「松手即放入」，
此时不再画插入线（线说的是「插到这行之前」，与 Into 语义相反）。落点非法（如放进自己的子树）则退回换序。

> 典型缺口即「把子节点拖出提升为根后拖不回父节点」：不开 `drop-into` 时，拖出来的那一行已成根层源，
> 再拖向任何父节点都只会同级换序。开了 `drop-into` 即可拖回（父节点被掏空后仍成立，判据是开关而非目标有无子）。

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
