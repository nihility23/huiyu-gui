# Repeater 重复器

## 概述

重复器（Repeater）是一个**非可视化容器**：绑定一个视图 `Vec` 字段，按数据项数量把「委托模板」（Repeater 的**直接子节点**）克隆若干份，把模板里的 `{{字段}}`/`{{index}}` 烘成字面值后**注入父布局容器的 children**，使每个展开项都成为父布局的直接成员、原生参与布局与事件派发。

与 [List](list.md) 的区别：List 自绘行、行内子件由 List 内部管理（点击靠 `item_index` 反算）；Repeater 把每一项**真正展开成父容器里的兄弟节点**，展开项就是普通的 `Label`/`Button`/`VLayout`……布局、命中、`@click` 全部沿用框架既有机制，无需专用行协议。

## 代码演示

```qml
VLayout {                       # Repeater 必须置于某个布局容器内
    Label { text: "总计 {{count}}" }   # 顶层视图字段绑定（与 Repeater 无关）
    Repeater {
        model: {{items}}        # 或 data: {{items}}；绑定视图 Vec 字段
        VLayout {               # 直接子节点 = 委托模板，每项复制一份
            height: 44px
            Label { text: {{name}} }         # 读当前项字段
            Label { text: "序号 {{index}}" }  # 读当前项索引
            Button { text: "选中" @click: onPick }
        }
    }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct RowData {
    pub name: String,
}

// 视图模型需持有绑定字段：pub items: Vec<RowData>
```

## 委托（delegate）

Repeater 的**全部直接子节点**整体作为委托模板：

- 单一子节点（如上面那个 `VLayout`）：每项复制一份该子树。
- 多个直接子节点：**每个子节点各自复制一份**，展开项按「每项 × 每个模板节点」的顺序连续注入到 Repeater 之后。

委托模板内可用两种占位：

| 占位 | 含义 | 取值来源 |
|------|------|----------|
| `{{字段名}}` | 当前数据项的字段值 | `Vec<T>` 的 `T`（需 `#[derive(FieldAccessor)]`），语义同 [List 的 `$字段`](list.md) |
| `{{index}}` | 当前项序号（从 0 起） | 框架注入 |

`{{字段}}` 支持三种书写形态：整值绑定 `text: {{name}}`、反引号模板 `text: \`你好 {{name}}\``、以及双引号串内混排 `text: "序号 {{index}}"`。展开时逐项烘成字面值。

::: tip 未命中项字段时回退视图绑定
若委托里写了 `{{someField}}` 而当前数据项**没有**这个字段，Repeater 不会强行清空它，而是**原样保留**为绑定，交给视图级 `{{someField}}` 属性绑定兜底解析——与自定义组件的字段透传口径一致。
:::

## Repeater Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | 组件字符串 id | string | — | — |
| model | 数据集合，绑定视图 `Vec<T>` 字段 | `{{字段}}` | — | — |
| data | 与 `model` 等价的别名，二者写哪个都识别 | `{{字段}}` | — | — |

::: warning Repeater 必须位于布局容器内
展开项是作为**父容器的兄弟节点**注入并参与排布的。若把 Repeater 直接放在某个非布局叶子组件里，展开项将无处正确排布（框架会告警）。请把它放进 `VLayout` / `HLayout` / `Box` / `GridLayout` / `ScrollView` 等布局容器中。
:::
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

## 更新与增量复用

数据源变化时 Repeater 会重排整棵视图（与 `height: wrap_content` 的 Table 同一套「克隆组件树 → 改树 → 重定位 → 重建」流程）。为尽量保留交互态：

- **按 index 增量复用**：项数 3→5 时前 3 项复用原有节点（保留其 id），只在尾部补 2 份；5→2 时截断尾部。
- **同值跳过**：项数与模板引用字段的值都未变时，直接跳过重建——点击等高频 `sync_view_data` 路径不会反复重排一个内容稳定的 Repeater。
- **无变化时连树都不拷贝**：跳过判定发生在**克隆组件树之前**——先只读遍历比对签名（项数 + 模板引用字段值），
  判出「无变化」就只刷新反查快照、直接返回。否则每轮同步都要先深拷贝一份整棵含全部展开项的组件树再丢弃它。
- **骨架与注入零冗余拷贝**：重建时旧骨架整体**移动**进新记账（不再深拷贝一遍全部骨架），
  新注入节点用**一次 `splice`** 插入父容器（此前的逐条 `Vec::insert` 是 O(行数²) 的连续搬移）。
- **模板静态分析只算一次**：委托模板引用到的字段表、是否含内层 Repeater 存在展开记账里复用，不逐轮重走模板。

## 事件与当前项反查

注入项里的 `@click` 等事件照常工作（依赖新分配的唯一 id，彼此不冲突）。若回调需要知道「点的是第几项 / 该项的字段值」，可用命令式反查通道：

```rust
// event.widget_id 为被点击的注入子件（或其任意后代）id：
if let Some((repeater_id, item_index)) =
    WidgetFactory::repeater_context(view_id, event.widget_id) {
    // 该项绑定字段值：
    let name = WidgetFactory::repeater_item_field(view_id, event.widget_id, "name");
    info!("第 {item_index} 项被点击，name = {name:?}（repeater={repeater_id}）");
}
```

| API | 作用 |
|------|------|
| `WidgetFactory::repeater_context(view_id, widget_id)` | 反查注入子件**就近**（嵌套时为最内层）的 `(repeater_id, item_index)`；传注入项本身或其任意后代 id 均可命中 |
| `WidgetFactory::repeater_item_field(view_id, widget_id, field)` | 反查注入子件**就近项**的指定字段值 |
| `WidgetFactory::repeater_context_path(view_id, widget_id)` | 沿嵌套链返回 **outer→inner 完整链** `[(rid, index), …]`；单层时单元素 |
| `WidgetFactory::repeater_item_field_path(view_id, widget_id, field)` | 沿链反查字段：**就近项优先**命中，未命中则逐层向外层项查找 |

::: tip 回调内的便捷门面
在 `#[callback]` 里通常拿不到 `view_id`，可直接用 `global_api` 的同名门面（内部自取当前视图 id）：
`global_api::repeater_context(event.widget_id)`、`global_api::repeater_item_field(event.widget_id, "name")`，
以及嵌套用的 `global_api::repeater_context_path(event.widget_id)`、`global_api::repeater_item_field_path(event.widget_id, "name")`。
:::

## 嵌套（nested）

Repeater 支持**逐项嵌套、任意深度**（类 QML）：内层 Repeater 的 `model` 绑定的不再是视图字段，
而是「**外层当前项**」的一个 `Vec` 子字段——每个外层项按自己的子列表展开各自的内层内容。

```qml
VLayout {
    Repeater {                       # 外层：model 绑视图字段 groups
        model: {{groups}}
        VLayout {                    # 外层委托（一个分组卡片）
            Label { text: {{title}} }         # 外层项字段
            HLayout {                # 内层 Repeater 须包在委托内的布局容器里
                Repeater {           # 内层：model 绑「外层当前项」的 rows 子字段
                    model: {{rows}}
                    Label { text: "{{name}} #{{index}}" }   # 内层项字段 + 内层序号
                }
            }
        }
    }
}
```

```rust
#[derive(Clone, FieldAccessor)]
pub struct NestedRow { pub name: String }        // 内层项：需 FieldAccessor

#[derive(Clone, FieldAccessor)]
pub struct NestedGroup {
    pub title: String,
    pub rows: Vec<NestedRow>,       // Vec<T> 字段：derive 生成 get_field_items 供内层取子列表
}
// 视图模型持有：pub groups: Vec<NestedGroup>
```

要点：

- **数据来源双轨**：顶层 Repeater 的 `model` 绑视图 `Vec` 字段；内层 Repeater 的 `model` 读「外层当前项」
  的 `Vec` 子字段（经 `#[derive(FieldAccessor)]` 为 `Vec` 字段生成的 `get_field_items` 就地取子列表）。
- **`{{index}}` 就近**：每层委托里的 `{{index}}` 是**本层（就近）**序号，从 0 起。
- **内层须置于布局容器内**：把内层 Repeater 放进外层委托内的 `VLayout`/`HLayout` 等布局容器（与顶层同规）。
- **事件反查就近 + 路径**：`repeater_context`/`repeater_item_field` 返回**最内层**归属；要拿到外层字段，
  用 `repeater_item_field_path` 沿链向外查找，`repeater_context_path` 得到 outer→inner 完整链。

::: warning 嵌套场景的增量口径
含内层 Repeater 的顶层委托**每次数据同步都会强制重建**（禁用「同值跳过」快路径），以保证内层数据变化
不被陈旧签名漏判；内层项的 id 在每次外层重建时**全新换发**（不跨帧保留焦点/滚动位置）。单层 Repeater
不受此影响，增量复用与同值跳过的行为完全不变。
:::

## 暂不支持（v1）

- 仅支持绑定视图 `Vec` 字段（`model` / `data: {{field}}`）；不支持 QML 的 `model: N` 静态计数与内联字面数组。
- **不做虚拟化（硬约束，非「以后再说」）**：Repeater 把**每一行**展开成父布局的真实件，
  没有任何可见范围裁剪；行数一多，布局与逐绑定字段同步的成本随行数线性上涨。
  - **阈值：超过 64 行必须使用 `GridView`（网格）或 `List`（单列）**，两者都接了
    `virtual_view::visible_range / visible_cell_range` 可见范围基座，只展开视口内的行。
    运行期展开超过 64 行时框架会打一条 `Repeater 展开 64 行以上（无虚拟化）` 的 WARN（每进程一次）。
  - **迁移示例**（词汇库 128 张卡片，原写法 `GridLayout { columns: 3 }` 套
    `Repeater { model: {{words}} }`）：改为 `GridView { columns: 3 model: {{words}} ... }`，
    行模板原样搬进 `GridView` 的委托；原先用 `repeater_item_field(widget_id, field)` 反查的地方，
    改读 `event.item_index`（**源数据下标**，见 `grid_view.md`「索引口径」）再索引模型里的 `Vec`。
    实测原写法切分类 `layout≈19.7ms / sync≈22.4ms`。
  - 行数固定且本来就少（如 5 个导航项、8 个菜单项）继续用 Repeater，无迁移必要。
- 嵌套已支持逐项、任意深度，但内层委托**暂无 `{{../x}}` 之类的「显式引用外层序号/字段」语法**
  （跨层取值可用 `repeater_item_field_path` 在回调内反查代替）；内层不做 id 稳定复用、不做虚拟化，
  同样受上面的 64 行硬约束（按**各层自己的行数**分别计）。

## 完整示例

启动中心 → 「Repeater 重复器」卡片 → 进入独立演示页 `ac/repeater`：静态展开、反查当前项、数据变化（追加 / 移除 / 重置）触发按 index 增量复用，以及**两层嵌套**（外层逐组、内层逐项 + 就近/沿链反查）一并演示。源码见 `huiyu-gui-example/src/view/repeater.rs` 与 `huiyu-gui-example/assets/ui/ac/repeater.ui`。
