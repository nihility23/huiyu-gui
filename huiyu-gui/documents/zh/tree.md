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

::: tip 行模板支持的标签（自绘，不是真组件）
节点行由 Tree **自己画**：模板里只识别三类标签，其余一律不画。写在这三档上的属性只有下表列出的几项
会生效——它们不会转交给真正的 [Label](label.md) / [Button](button.md) / [Image](image.md) 组件。

| 标签 | 生效属性 | 说明 |
|------|----------|------|
| `Label` / `Text` | `text` `font-size` `color` `background-color`（等价 `background`） `h-align` | `text` 缺省回退 `$name`；字号缺省 14；底色铺**整格**（无圆角、无内边距）；文字垂直自动居中 |
| `Button` | `text` `font-size` `color` `hover-color` `background-color` `hover-background-color` `h-align` `@click` | 实心矩形 + 文本（无圆角、无边框）；`h-align` 缺省 `center`；`@click` 路由到视图同名回调并携 `item_index` / `item_data`（见[事件](#tree-events)） |
| `Image` | `src` `width` `height` | ** 起可用**：`src` 支持 `{{field}}` / `$字段` 逐行插值，按 Contain 等比缩放并在声明的宽高槽内居中；未写 `width`/`height`、算出非正尺寸、路径为空或原图为 0×0 时**一笔不画**（同一路径加载失败会被负缓存，不逐行重试磁盘与解码） |

```qml
Tree {
    data: {{tree_data}}
    TreeItemLayout {
        HLayout {
            height: 28px
            Image { src: "{{badge}}" width: 16px height: 16px }   // 逐行取节点的 badge 字段
            Label { text: $name }
            Button { text: "详情" @click: "on_tree_detail" }
        }
    }
}
```

- 三类标签之外（`Input` / `Checkbox` / 嵌套 `VLayout` …）**不递归解析**：`HLayout`（等价 `BoxLayout`）只认自己的直接子件，
  行内横向排布、`v-align` 与命中宽度都由该 `HLayout` 给定（子件宽度 / 占比按[容器统一口径](container.md#自绘容器的统一布局口径) 的 `width` / `weight` 算）。
- `@click` 的命中判定按模板子件矩形走（见 `get_clicked_child`），**不限 `Button`** —— 任何一档标签写了 `@click` 都能命中。
- 数据里带**非空 `icon` 字段**时，框架已在内容起始处自动画一枚 16px 节点图标并把模板整体右移；
  此时模板内再写 `Image { src: "{{icon}}" }` 会**出现两枚同图**，故模板里请改用别的字段名（如上例的 `badge`）。
- 与 [Table](table.md) 的列内自定义子件模板（`Column` 内的 `Label` / `Button` / `Image`）同一条自绘口径
  （同一套取值与插值出口）：`src` / `text` 都按当前行数据逐行解析，故同类写法在两处观感一致。
:::

::: tip 节点行内垂直对齐（v-align）
模板 `HLayout` 上的 `v-align` 作用于整行子件：比行高矮的子件（如 36px 行内的 26px `Button`）在行内居中，
命中区与绘制同步。子件自身写 `v-align` 可覆盖模板声明；两者都不写时子件贴行顶（与旧行为一致）。
:::

### 可搜索过滤（searchable）

`searchable: true` 开启过滤能力；命中节点及其祖先链保留可见，未命中隐藏。配合 `id` 供 `global_api::with_tree_by_id` 定位。

关键词有**两条**入口，语义完全等价（都落到 [`set_search_keyword`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-core/src/component/widget/tree.rs)）：

| 接法 | 写法 | 何时用 |
|------|------|--------|
| DSL 绑定（推荐） | `Tree { filter-text: {{search_kw}} }` | 关键词来自宿主状态/模型字段，随 `{{}}` 重放自动刷新 |
| 命令式 | `with_tree_by_id(id, \|t\| t.set_search_keyword(kw))` | 关键词来自回调局部运算，或需同时改别的属性 |

`filter-text` 与 List 的 `filter-text` 同形（`search-keyword` 为等价别名）：只要写了**非空**关键词就顺带把 `searchable` 打开 ⇒ 忘了声明 `searchable: true` 不会表现为「搜了没反应」。

```qml
Input { placeholder: "搜索…" @input: "on_tree_search" @clear: "on_tree_search_clear" }
Tree {
    id: "ac_tree"
    searchable: true
    checkable: true
    filter-text: {{keyword}}          // 与下面的事务式写法二选一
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

::: warning Input 的 `@clear` 不派发 `@input`
点搜索框右侧的 × 只派发 `@clear`，**不会**再派发一次 `@input`。只接 `@input` 时，清空动作会停在「关键词还在、行还是被过滤」的状态。两条路都要接：

```rust
#[callback]
async fn on_tree_search_clear(&mut self, _event: &Event) {
    huiyu_gui_core::common::global_api::with_tree_by_id("ac_tree", |tree| {
        tree.set_search_keyword("");
    });
}
```

或干脆改走 `filter-text: {{keyword}}` 绑定——清空即重放为空串，语义天然自洽，不必额外接 `@clear`。
:::

#### 匹配判据开关：`search-match-key`

默认 `true` = 存量口径：`display_value`、`#[key]`（主键）、以及 `search-fields` 声明的字段全部参与子串匹配。

把 `#[key]` 关掉需要一个开关，原因是**主键本身也是被显示/被搜索的内容**在多数表里成立，但存在两类反例：

- 主键是雪花/自增的数字串（`1003829`），用户搜 `100` 会把大量无关行一起捞出来；
- 主键带业务无关前缀（`org_0001`），搜 `org` 时整棵树全中，过滤形同虚设。

`search-match-key: false` 把 `key()` 从匹配环里摘掉，其余判据不变：

```qml
Tree {
    id: "ac_tree"
    searchable: true
    search-match-key: false      // 只看 display_value + search-fields，主键不参与命中
    search-fields: "org_code,pinyin"
    data: {{tree_data}}
}
```

未声明时逐字等于改造前（金标 `search_match_key_off_excludes_key_from_hits` / `search_match_key_default_keeps_key_hits` 双向钉住）。运行期同名属性与 `set_search_match_key(bool)` 均可改，改后立即重建过滤集合并重绘。

#### 拓展匹配面：`search-fields`

默认只看行内两个数据：`display_value`（行主显示）与 `#[key]`（主键） ⇒ 当业务希望“按 `org_code`/工号/拼音首字母”这类旁路字段也能搜索时，旧行为会直接搜不到。

`search-fields: "org_code,pinyin"` 把 `TreeItemData::get_value(field)` 拉进匹配环——逗串切分、trim、跳空，对每个声明字段拿一行字符串参与子串匹配（大小写不敏感）。**空表为默认 ⇒ 逐字等于改造前**（只看 `display_value + key`），不开关则无新行为。

```qml
Tree {
    id: "ac_tree"
    searchable: true
    search-fields: "org_code,pinyin"   // 将行内旁路字段纳入搜索命中
    data: {{tree_data}}
}
```

金标 `search_fields_match_hits_declared_field`（`tree.rs`）：同一 keyword 下，声明字段 ⇒ 行内仅靠 `org_code` 命中的可见；未声明 ⇒ 逐字不命中（零回归对照）。

### 默认重放开关：`reapply-defaults`

默认值（`default-expand-*` / `default-selected` / `default-checked`）只在**数据首次到达时**应用一次，之后 `sync_view_data` 反复推同一份不会把用户手动折叠过的分支又弹开（金标 `defaults_apply_once_and_survive_data_refresh`）。`reapply-defaults: true` 把这一约束关掉 ⇒ 每次 `set_data` 都强制重放：

| 字段 | 默认 | 行为 |
|------|------|------|
| `reapply-defaults: false` | ✅ | 默认值仅首次应用，后续刷新不盖用户交互 |
| `reapply-defaults: true` |  | 每次 `set_data` 都重放 `default-expand-*` / `default-selected` / `default-checked` |

典型开启场景：后端推了一份「默认展开到 2 层」的新列表，业务想确保 UI 同新默认同拍（而非默认保持用户旧折叠态）；开启后行侧自己处理「重放会抹掉用户手改」的代价。金标：`reapply_defaults_off_keeps_once_semantics`（默认保持既有行为）与 `reapply_defaults_true_reapplies_on_data_refresh`（开关开启 ⇒ 二次 `set_data` 重新铺开）。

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
| searchable | 是否可搜索过滤（写了非空 `filter-text` 会自动打开） | boolean | true / false | false |
| filter-text | 搜索关键词（`search-keyword` 为等价别名）；可写 `{{}}` 绑定 | string | 任意文本 | — |
| search-match-key | 匹配是否包含 `#[key]`（关掉可避免自增 id / 业务前缀污染命中） | boolean | true / false | true |
| search-fields | 参与搜索的额外字段名（逗串），空 ⇒ 只看 display_value + key | string | 如 `"org_code,pinyin"` | — |
| reapply-defaults | 默认值重放开关（默认仅首次应用）；开 ⇒ 每次 `set_data` 重放 default-* | boolean | true / false | false |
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

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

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
| `set_search_keyword(&str)` / `search_keyword()` | 设置 / 读取过滤关键词（非空关键词会自动开启 `searchable`） |
| `set_search_match_key(bool)` | 切换「`#[key]` 是否参与匹配」并立即重建过滤集合 |
| `visible_row_count()` | 过滤 + 折叠之后的**可见行数**（与滚动条内容总高同一读数，业务侧算分页/空态用） |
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

## 自建表头如何与内容列对齐

在 `Tree` 之外自建表头行（HLayout + Label）时，列头想跟第一列数据对齐，旧写法只能业务自己采基线（`x + 20 + if checkable { 20 } else { 0 }`）。现成可取自 [`Tree::content_start_x()`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-core/src/component/widget/tree.rs)（无头、`&self`）：

```rust
let header_left = tree_guard.content_start_x();
```

返回值与命中侧 [`Tree::get_clicked_child`] depth-0 基线同源（金标 `tree_content_start_x_matches_hit_baseline`）：

| 前提 | `content_start_x()` |
|------|----------------------|
| 不可勾选 | `self.x + 20.0`（箭头列 20px） |
| `checkable: true` | `self.x + 40.0`（箭头 20 + 复选框 20） |

::: tip 行内图标的 22px 不在本 getter
数据自带的节点图标（`TreeItemData::get_value("icon")` 非空）会把模板内容右移 22px；模板里的 `Label` 自身另有 `x+10` 内缩。这两段属于数据/模板层 ⇒ 业务自行射到列头上；`content_start_x` 只给「不靠数据、不靠模板」那一段基线。
:::

## 虚拟可视区间

Tree 的可见行本来就是**深度优先展平后的一维序列**（折叠节点及其子树、[过滤](#可搜索过滤searchable)掉的节点
都不进序列），因此「滚动偏移 → 该渲染哪几行」与 [List](list.md#虚拟可视区间m31d2) 完全同形 ⇒ 两者共用全仓
唯一的虚拟化算式（`huiyu-gui-core/src/component/virtual_view.rs` 的 `visible_range`），Tree 侧**不存在**
第二套「按深度裁剪」的判据。

| 输入 | Tree 侧取值 | 备注 |
|------|-------------|------|
| 行总数 | `visible_count()`（每帧**只数一次**） | 同一读数兼作滚动条的内容总高，不再于滚动条绘制内递归重数 |
| 行步进 | 无模板 = `row-height`；有模板 = 行模板 `height` | `set_item_layout_template` 已把模板高同步进 `row_height` |
| 视口高 / 偏移 | 组件 `height` / `scroll_offset` | 与滚动动画、可滚上限共用**同一个** `visible_count()` 读数（Tree 无行间距，行步进即行高） |
| 缓冲 | 上下各 1 行 | 兜住视口顶那半行的箭头 / 复选框与惯性过冲；越界部分被裁剪吃掉，逐像素不可见 |

区间带来的两棵「跳过」（深滚时省的是**遍历**，不只是绘制）：

- **区间之上的整棵子树一次跳过**：步长取自该子树的可见行数，行位置一次乘到位
  （`rows × 行步进`，与命中侧 `y + row × 行步进 − 偏移` 同形，不再逐行累加出浮点漂移）；
- **越过区间末缘即收尾**：行号随深度优先单调递增，本行之后（含所有兄弟与祖先的兄弟）都在视口之下，整层返回。

对使用方的可见影响（如实登记）：

- **悬停行号与绘制行同源**：改造前「行在视口之上而子孙仍在视口内」的每个祖先都会少计一次，
  深滚进子树时行号整体滞后 ⇒ hover 高亮与行内容错位、`@click` 回传的 `row_index` 也跟着错。现已由金标
  `skipped_subtrees_keep_the_flattened_row_order` 逐行钉住（绘制行序列必须等于命中侧的展平行序列）。
- `row-height` 为 0 或非有限值 ⇒ 区间为空、**一行都不画**，而不是把所有行叠画在同一 y（旧写法会）。
- 每帧真正绘制的行数只有「可视行数 + 缓冲」量级，与节点总数无关
  （金标 `deep_scroll_walks_only_the_visible_rows`：5000 叶深滚到偏移 50 000 只画 6 行）。
- 过滤态同样走区间：命中的那几行展平后照常裁剪（金标 `filtered_tree_paints_only_the_matching_flattened_rows`）。

### 结构读数出口 `virtual_stats()`

与 [List 的同名出口](list.md#结构读数出口-virtual_statsm93h54) 共用同一个返回结构
`virtual_view::VirtualStats`，说的是「**五千叶全展开、本帧真正下钻了几行**」= `walked`
（`total` 取 `visible_count()`，即折叠子树与过滤隐藏节点都不计入的**视图行数**）。

| 字段 | Tree 侧取值 |
|------|-------------|
| `total` / `walked` / `first` | `visible_count()` / `visible_row_range().len()` / `.start` |
| `offset` / `max_offset` | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | `content_height_of(visible_count())` |

::: warning 这是**探针口**，不是每帧状态
`total` 那一路要递归数一遍可见节点（线性代价）。渲染热路径用的是本帧已数好的那份 `visible_count`，
所以 `virtual_stats()` 只该出现在滚动结束、遥测采样、调试回显这类场合 —— **别把它的返回值存成
每帧都刷的绑定字段**，那会把 D3 省下来的遍历代价从另一条路加回去。
:::

金标 `virtual_stats_mirror_the_single_visible_range_formula`（`tree.rs`）：与 `list.rs` 的同名金标
成对，断的是读数与基座区间**逐字段同源**；消费侧现场见示例 `ui/ac/m93_perf_probe` 的 5000 叶段。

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

### 嵌套节点 = 跨父级搬运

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

## 行代理（2026-12-09）

Tree 将全树 DFS 源序与展开/过滤后的显示序列分开，用 RowProxy 定位可见行。折叠、过滤、结构搬运及换绑会使代理缓存失效；事件保持既有节点路径语义。树模型仍完整同步，不宣称按可视行惰性复制整个树。
