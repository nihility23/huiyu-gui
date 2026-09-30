# Huiyu GUI 组件文档

> 本手册仿照 [Element UI 官方文档](https://element.eleme.io/#/zh-CN/component/installation) 的风格编写，
> 每个组件一个独立文件，包含 **概述**、**代码演示**、**API（属性 / 事件）** 三部分。
> 所有示例均为仓库中真实可运行的 `.ui` 声明语法（基于 `assets/zoo.ui` 与组件源码核实）。

## 基础

| 组件 | 说明 |
|------|------|
| [Button 按钮](button.md) | 常见的操作按钮 |
| [Link 文字链接](link.md) | 文字形式的超链接操作 |
| [Border 边框](border.md) | 边框与圆角样式说明 |
| [Color 色彩](color.md) | 框架内置主题色 |
| [Container 布局容器](container.md) | 用于布局的容器组件（HLayout / VLayout / BoxLayout） |
| [Layout 布局框架](layout.md) | 内部布局类型体系（LinearLayout / GridLayout / LayoutBase 等） |
| [ScrollView 滚动容器](scrollview.md) | 内容超出可视区域时滚动显示 |

## 表单

| 组件 | 说明 |
|------|------|
| [Input 输入框](input.md) | 通过鼠标或键盘输入内容 |
| [Textarea 文本域](textarea.md) | 多行文本输入容器 |
| [Radio 单选框](radio.md) | 在一组选项时，只能选择其中一项 |
| [Checkbox 多选框](checkbox.md) | 一组多选控件 |
| [Select 选择器](select.md) | 下拉选择组件 |
| [Switch 开关](switch.md) | 常见的开关组件 |
| [Slider 滑块](slider.md) | 拖动滑块改变数值 |
| [Form 表单](form.md) | 带标签布局与自动校验的表单容器（Form / FormItem） |

## 数据与展示

| 组件 | 说明 |
|------|------|
| [Label 文本标签](label.md) | 显示一段文本 |
| [Image 图片](image.md) | 图片容器，支持多种填充模式 |
| [List 列表](list.md) | 数据列表，支持模板化条目 |
| [Table 表格](table.md) | 用于展示多条结构化数据 |
| [Tree 树形控件](tree.md) | 层级结构的展示与交互 |
| [Collapse 折叠面板](collapse.md) | 折叠展开一组内容区 |
| [Progress 进度条](progress.md) | 展示操作的进度 |
| [Loading 加载中](loading.md) | 加载数据的占位指示器 |
| [Badge 徽标](badge.md) | 内容右上角的数字 / 圆点标记 |

## 反馈与浮层

| 组件 | 说明 |
|------|------|
| [Dialog 对话框](dialog.md) | 模态对话框 |
| [Popover 弹出面板](popover.md) | 点击/悬停弹出的信息容器（Popup） |
| [Notification 通知](notification.md) | 悬浮在窗口四角的常驻通知提示 |
| [Divider 分割线](divider.md) | 区隔内容的分割线 |

## 附：快速开始

```rust
use huiyu_gui_core::app::app::Application;

fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).init();
    let app = Application::new();
    app.set_start_view("zoo");   // 与 #[view("zoo.ui")] 的视图名对应
    app.run();
}
```

```rust
#[view("zoo.ui")]
pub struct ZooModel {
    pub options: Vec<ZooOption>,  // 可被 {{options}} 绑定
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    async fn on_create(&mut self) { /* 初始化数据 */ }

    #[callback]
    async fn on_button_click(&mut self) { /* @click 回调 */ }
}
```
