# PathLayout 路径布局

## 概述

路径布局（PathLayout）是**容器组件**：声明一条路径（SVG path 或预设形状），把直接子控件按弧长**采样分布**到路径上——子件的**中心点**落在采样点，而非常见的左上角对齐。适合做弧形菜单带、环形刻度、曲线时间轴等非常规排布。

路径解析与 [PathAnimation](path_animation.md) 共用同一套几何模块（弧长参数化采样）。

## 代码演示

```qml
VLayout {
    # 半圆弧上均匀分布 5 个按钮
    PathLayout {
        width: 620px
        height: 240px
        path: "M 40,200 A 260,260 0 0 1 560,200"
        distribute: "uniform"
        offset: 0

        Button { text: "首页" width: 72px height: 32px }
        Button { text: "数据" width: 72px height: 32px }
        Button { text: "报表" width: 72px height: 32px }
        Button { text: "设置" width: 72px height: 32px }
        Button { text: "帮助" width: 72px height: 32px }
    }

    # 直线预设 + 固定间距分布（spacing 模式）
    PathLayout {
        width: match_parent
        height: 60px
        path-preset: "line(20,30,580,30)"
        distribute: "spacing"
        spacing: 90

        Label { text: "①" font-size: 20px }
        Label { text: "②" font-size: 20px }
        Label { text: "③" font-size: 20px }
        Label { text: "④" font-size: 20px }
        Label { text: "⑤" font-size: 20px }
        Label { text: "⑥" font-size: 20px }
    }
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/path_layout.ui`（启动中心「路径布局 PathLayout」分类页：半圆弧按钮组 + 直线 Label 序列）。

## PathLayout Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| path | SVG path 字符串（`M/L/C/Q/A/Z` 等命令），坐标为**容器左上角局部坐标** | string | — | — |
| path-preset | 预设形状（`path` 存在时忽略本属性） | string | `line(x1,y1,x2,y2)` / `arc(cx,cy,r,startDeg,endDeg)` / `ellipse(cx,cy,rx,ry,startDeg,endDeg)` | — |
| distribute | 分布模式 | string | `uniform`（按个数均匀）/ `spacing`（按固定间距） | uniform |
| spacing | `spacing` 模式下相邻采样点的间距（px）；≤0 时回退为 `总弧长/子件数` | number (px) | — | 0 |
| offset | 沿路径的起始偏移（px） | number | — | 0 |
| rotate-along | 子件朝向是否跟随切线 | boolean | true / false | false |

两个路径属性均缺失（或预设串非法）时回退为水平线段 `M 0,0 L 100,0`。

## 落位语义

- 子件**中心**置于采样点：`x = 采样点x - 子件宽/2`，`y = 采样点y - 子件高/2`；子件未声明 `width/height` 时按 **40×40** 参与计算。
- `uniform` 模式：开放路径第 0 个在起点、最后一个在终点均匀取样；封闭路径（圆/椭圆/闭合 Z）按 `i/n` 取样，**首尾不重叠**。
- `spacing` 模式：从 `offset` 起每 `spacing` 弧长取一点，超出弧长的子件落在路径末端附近。
- 子件为浮层组件（Popup / Dialog 等）时跳过路径分布，走浮层自身定位。

## PathLayout Events

容器自身无事件；子件事件（如 `@click`）按各自组件文档派发。

::: warning 注意
- **`rotate-along` 暂不生效**：属性已解析存储，但当前布局/渲染管线均未消费该角度，子件只做位置分布、不会沿切线旋转。
- 存在两处落位管线：PathLayout 位于**主注册表**时由 locate 阶段按均匀直线近似计算；位于 **ScrollView 内**时走真实弧长采样分布（但忽略角度）。复杂曲线路径建议放入 ScrollView 内容区以获得准确形状。
- 容器自身 `render` 为空实现——不绘制路径辅助线、不绘制自身背景之外的内容。
- `path` 局部坐标需与容器尺寸匹配，采样点超出容器可视范围时子件会被裁剪（ScrollView 内）或显示在容器外（主注册表）。
:::

## 相关组件

- [PathAnimation 路径动画](path_animation.md)
- [Container 布局容器](container.md)（HLayout / VLayout / BoxLayout / GridLayout / FrameLayout）
