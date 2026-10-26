# SwipeLayout 滑动操作容器

## 概述

滑动操作容器（SwipeLayout）是**列表行滑动揭示动作**组件：纵向排布若干内容行，按住某行**横向拖动**（跟手 + 方向锁定）从对侧揭示操作按钮区，松手自动回弹吸附；点击动作项派发回调并收起。同一时刻**仅一行**保持展开。等效于移动端 ToDo 列表左滑删除的交互。

## 代码演示

```qml
VLayout {
    Label { text: "待办事项（向左拖动行）" font-size: 15px font-weight: bold }

    SwipeLayout {
        width: 560px
        item-height: 48px
        action-width: 140px

        # 内容行：Label 子件逐条成为可滑动的行
        Label { text: "完成发布计划评审" }
        Label { text: "整理接口文档" }
        Label { text: "修复列表分页缺陷" }

        # Button 子件 = 行尾动作区按钮，@click 声明回调名
        Button { text: "删除" @click: "on_swipe_delete" }
    }
}
```

```rust
// 动作项点击：event.value = Button 声明的 @click 回调名，
// event 同时携带 item_index（行序号）与行文本，供回调内区分操作哪一行
#[callback]
async fn on_swipe_delete(&mut self, event: &Event) {
    let row = event.item_index.unwrap_or(0);
    self.status = format!("删除第 {} 行", row + 1);
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/swipe_layout.ui`（启动中心「滑动操作 SwipeLayout」分类页：5 条任务行 + 1 个「删除」动作）。

## SwipeLayout Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| item-height | 每个内容行的行高 | number (px) | — | 50 |
| action-width | 揭示出的动作区宽度（拖拽跟手 clamp 上限） | number (px) | — | 120 |
| width / height | 容器尺寸（高度缺省按 `行数 × item-height` 自适应） | number (px) | — | — |

## 子节点

| 子节点 | 角色 | 说明 |
|--------|------|------|
| `Label { text }` | 内容行 | 按声明顺序逐条成为可滑动的行 |
| `Button { text @click }` | 行尾动作项 | `text` 为按钮显示字，`@click` 为点击派发的回调名 |

## 交互行为

| 交互 | 行为 |
|------|------|
| 按住行横向拖动 | 方向锁定（水平位移 > 8px 且 > 垂直位移 × 1.5 才进入拖拽），内容行跟手平移，最大 `action-width` |
| 松手 | 200ms 回弹吸附：拖过动作区一半则保持展开，否则回弹收起 |
| 点击动作按钮 | 派发 `@click` 回调并收起该行 |
| 点击已展开行 / 其他行 / 容器外 | 收起当前展开行（点其他行时该行进入新的拖拽） |

## SwipeLayout Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击揭示出的动作按钮 | 经宿主冒泡派发：`event.value` = 动作 `Button` 声明的回调名，`event.item_index` = 行序号，item 文本 = 该行内容 |

内容行（Label）本身不派发事件；仅动作按钮触发 @click。

::: warning 注意
- **`background-color` 在 DSL 中不生效**：`create_widget` 未读取该属性（示例 .ui 中的声明会被忽略），行/动作区配色为内置硬编码。
- 仅支持**尾部动作**（左滑揭示右侧按钮区）：数据结构预留了 leading_actions（右滑揭示左侧动作），但 DSL 尚无配置入口。
- 拖拽、展开状态为运行期瞬态：整树重建（切页 / resize）后回到初始收起态。
- 位于 ScrollView 内容区内时事件分发已适配，可正常滚动容器内滑动。
:::

## 相关组件

- [List 列表](list.md)
- [ScrollView 滚动容器](scrollview.md)
- [Button 按钮](button.md)
- [MouseArea 鼠标区域](mouse_area.md)
