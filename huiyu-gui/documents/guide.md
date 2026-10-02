# Huiyu GUI 组件文档索引

> 本目录下每个组件一个独立 `.md`，统一包含 **概述 / 代码演示 / Attributes / Events / 相关组件** 结构。
> 所有属性、默认值、事件均**逐一核实自源码**：`huiyu-gui-core/src/component/widget/widget_trait.rs`
> 的 `create_widget`（DSL 构造权威来源）与 `huiyu-gui-core/src/event/event.rs` 的 `EventType`，
> 不照搬任何第三方 UI 库。完整总手册与快速上手见仓库根目录 **[ReadMe.md](../../ReadMe.md)**。

**DSL 组件**可直接写在 `.ui` 里；**API 组件**仅能在 Rust 侧命令式调用（不在 `create_widget` 中）。

## 基础

| 组件 | 类型 | 说明 |
|------|------|------|
| [Button 按钮](button.md) | DSL | 常见操作按钮 |
| [Link 文字链接](link.md) | DSL | 文字形式的超链接 |
| [Label 文本标签](label.md) | DSL | 显示一段文本（别名 `Text`） |
| [Image 图片](image.md) | DSL | 图片容器，多种填充模式 |
| [QrCode 二维码](qr_code.md) | DSL | 二维码编码组件 |
| [Barcode 条形码](barcode.md) | DSL | 一维条码编码组件 |
| [Divider 分割线](divider.md) | DSL | 区隔内容的分割线 |
| [Tooltip 工具提示](tooltip.md) | DSL | 悬停提示 |
| [Badge 徽标](badge.md) | DSL | 内容右上角数字 / 圆点标记 |
| [Border 边框](border.md) | 通用 | 边框与圆角通用属性 |
| [Color 色彩](color.md) | 通用 | 主题色板与颜色写法 |
| [Container 布局容器](container.md) | DSL | Window / H/V/Box/Grid Layout / StackedWidget |
| [Layout 布局框架](layout.md) | 内部 | `component/layout/` 底层布局类型体系 |
| [ScrollView 滚动容器](scrollview.md) | DSL | 超出可视区域滚动 |
| [Splitter 分隔器](splitter.md) | DSL | 可拖拽分隔条（`direction`/`ratio`） |
| [Tab 标签页](tab.md) | DSL | 选项卡（TabControl / TabPage） |

## 表单

| 组件 | 类型 | 说明 |
|------|------|------|
| [Input 输入框](input.md) | DSL | 单行文本输入 |
| [Textarea 文本域](textarea.md) | DSL | 多行文本输入 |
| [Radio 单选框](radio.md) | DSL | 单选组（RadioGroup / Radio） |
| [Checkbox 多选框](checkbox.md) | DSL | 单个多选控件 |
| [Select 选择器](select.md) | DSL | 下拉选择，支持 filterable |
| [Switch 开关](switch.md) | DSL | 开关切换 |
| [Slider 滑块](slider.md) | DSL | 拖动改变数值 |
| [Form 表单](form.md) | DSL | Form / FormItem 标签布局与校验 |

## 数据与展示

| 组件 | 类型 | 说明 |
|------|------|------|
| [List 列表](list.md) | DSL | 模板化数据列表 |
| [Table 表格](table.md) | DSL | 结构化表格（Column / TableRowLayout） |
| [Tree 树形控件](tree.md) | DSL | 层级展示与勾选 |
| [Collapse 折叠面板](collapse.md) | DSL | 折叠展开内容区 |
| [Progress 进度条](progress.md) | DSL | 进度展示 |
| [Loading 加载中](loading.md) | DSL | 加载占位指示器 |
| [Calendar 日历](calendar.md) | DSL | 月历视图 |
| [DatePicker 日期选择](date_picker.md) | DSL | 日期选择器 |
| [Carousel 轮播](carousel.md) | DSL | 轮播（CarouselItem） |
| [Canvas 画布](canvas.md) | DSL | 自定义绘制 |
| [Surface 曲面](surface.md) | DSL | 独立双缓冲绘制曲面（仿 SurfaceView） |

## 反馈与浮层

| 组件 | 类型 | 说明 |
|------|------|------|
| [Dialog 对话框](dialog.md) | DSL | 模态对话框 |
| [Popup 弹出面板](popup.md) | DSL | 浮层弹出面板 |
| [Mask 遮罩层](mask.md) | DSL | 半透明蒙层 / 聚光灯镂空 |
| [Popover 弹出说明](popover.md) | 概念 | Popup 的浮层语义说明 |
| [Notification 通知](notification.md) | DSL | 窗口四角常驻通知 |

## 动画

| 组件 | 类型 | 说明 |
|------|------|------|
| [PropertyAnimation 属性动画](property_animation.md) | DSL | 目标属性 from→to 插值 |
| [FrameAnimation 帧动画](frame_animation.md) | DSL | 每帧 `@triggered` 驱动 |
| [SpriteAnimation 精灵动画](sprite_animation.md) | DSL | 逐帧图片 / 精灵图播放 |

## API 组件（Rust 命令式，无 `.ui` 标签）

| 组件 | 说明 |
|------|------|
| [Breadcrumb 面包屑](breadcrumb.md) | 路径导航 |
| [Menu 菜单栏](menu_bar.md) | 顶部菜单 |
| [ToolBar 工具栏](tool_bar.md) | 工具按钮条 |
| [StatusBar 状态栏](status_bar.md) | 窗口底部状态 |
| [Steps 步骤条](steps.md) | 流程步骤 |
| [FileDialog 文件对话框](file_dialog.md) | 文件选择 |
| [MessageDialog 消息对话框](message_dialog.md) | 模态消息 |
| [ProgressDialog 进度对话框](progress_dialog.md) | 阻塞式进度 |
| [Picker 选择器](picker.md) | 滚轮选择 |
| [Upload 上传](upload.md) | 文件上传 |
| [AnimalDialog 示例弹窗](animal_dialog.md) | 示例封装 |

## 快速开始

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

> 完整语法、数据绑定、事件与全部组件参考见 **[ReadMe.md](../../ReadMe.md)**。
