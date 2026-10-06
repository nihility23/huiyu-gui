# Collapse 折叠面板

## 概述

折叠面板（Collapse）通过折叠/展开组织并列内容，节省空间。支持两种模式：`accordion`（手风琴，同时只展开一个）与 `multiple`（多选）。

## 代码演示

### 基础用法

```qml
Collapse {
    width: match_parent
    mode: accordion              # accordion / multiple
    CollapseItem {
        title: "Panel 1 - Introduction"
        content: "This is the content of panel 1."
        expanded: true
    }
    CollapseItem {
        title: "Panel 2 - Features"
        content: "Features of panel 2."
    }
    CollapseItem {
        title: "Panel 3 - Disabled"
        content: "This panel cannot be toggled."
        disabled: true
    }
}
```

## Collapse Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| mode | 展开模式 | string | accordion / multiple | multiple |
| header-height | 面板头高度 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |

## CollapseItem Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| title | 面板标题 | string | — | — |
| content | 面板内容（文本；缺失时回退 text） | string | — | — |
| expanded | 初始是否展开 | boolean | true / false | false |
| disabled | 是否禁用（不可展开/折叠） | boolean | true / false | false |

## Collapse Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击面板标题时触发 | `event.value.as_f64()` = 被点击面板的索引；`event.widget_id` 为组件 ID |
| @change | 点击面板标题展开/折叠时触发 | `event.value.as_f64()` = 被切换面板的索引；`event.widget_id` 为组件 ID |

::: warning 注意
`@click` 与 `@change` 均在**每次点击面板标题**时触发（不区分展开/折叠方向），回调里通过索引判断是哪个面板被切换。`@click` 语义为「被点击」，`@change` 语义为「展开/收起状态变化」，两者可择一使用。
:::

## 相关组件

- [Tree 树形控件](tree.md)
- [Dialog 对话框](dialog.md)
