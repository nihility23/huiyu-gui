# ColorPicker 颜色选择器

## 概述

点击色块弹出调色面板（Overlay 悬浮层），面板内含 SV 饱和度/明度面板、色相滑条、透明度滑条、预览色块与数值行（HEX/HSB/RGB 格式循环切换）。收起面板或滑条拖拽结束时，若颜色发生变化则派发 `@change`（value=hex 字符串）。

## 基本用法

```xml
<ColorPicker value="#1677FF" width="32px" height="28px" @change="on_color_change"/>
```

## 属性

| 属性 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `value` / `color` | String | `#1677FF` | 初始颜色，支持 `#RGB` / `#RRGGBB` / `#RRGGBBAA` |
| `show-alpha` | Boolean | `true` | 是否显示透明度滑条与百分比框；`false` 时面板更矮且不含 alpha 行 |
| `format` | String | `hex` | 面板数值行初始格式：`hex` / `hsb` / `rgb` |
| `width` / `height` | Length | — | 色块按钮尺寸（推荐 32×28 左右） |

`set_attr` 同名动态属性（`{{}}` 绑定重放时生效）：`value`、`color`、`show-alpha`/`showAlpha`、`format`。

## 面板布局（Overlay，屏幕坐标）

- **SV 面板**（240×150）：横向饱和度 0→1，纵向明度 1→0，色相取当前 h；白圆环游标
- **色相滑条**（204×12）：彩虹渐变，游标横向位置对应 h∈[0,360)
- **透明度滑条**（204×12，`show-alpha` 时）：棋盘格底 + 当前色透明→实色渐变
- **预览色块**：滑条右侧 28 宽，实时显示 rgba（半透明时棋盘格底纹）
- **数值行**：格式按钮（HEX/HSB/RGB 点击循环切换）+ 可编辑数值框 + 透明度百分比框

数值框点击即进入编辑（主色边框标出当前格）：可直接键入 HEX 色值 / RGB 通道 0~255 / HSB 色相 0~360 与饱和度明度百分比 / 透明度 0~100%；`←`/`→` 移光标、`Backspace` 退格、`Enter` 解析回写并派发 `@change`、`Esc` 取消。取色仍可通过面板内按下拖拽完成，两种方式并存。

## 事件

| 事件 | 触发时机 | value |
|------|----------|-------|
| `@change` | 面板收起（再点色块 / 点面板外 / 滚动收起）时颜色有变化；或滑条拖拽抬起时颜色有变化 | hex 字符串，如 `#1677FF`；透明度 <1 时为 `#RRGGBBAA` |

内部以提交快照 diff：与上次已派发值一致时不重复派发。

## 交互说明

- 点击色块展开面板；面板展开期间色块与面板区域的点击均由 Overlay 接管
- 面板内按下 SV/色相/透明度滑条即开始拖拽，鼠标移出面板仍可续传（registry 在
  `handle_mouse_move`/`handle_mouse_drag` 顶部对拖拽中的 ColorPicker 做前置路由）
- 鼠标释放或面板收起时结束拖拽并提交 `@change`
- 位于 ScrollView 内部时：滚动即收起面板（Overlay 定锚屏幕坐标，不随内容滚动），
  点击/悬停经 ScrollView 内容派发路径接线，`scroll_offset` 由容器写入用于屏幕/内容坐标换算

## 实现要点

- 组件：`huiyu-gui-core/src/component/widget/color_picker.rs`
- 面板渐变不走 `ColorStyle::Gradient`（tiny-skia 后端渐变尚未实现），而是代码生成
  RGBA 位图经 `Render::draw_image` 拉伸绘制：SV 面板 240×150 逐像素、色相条 120×1、
  透明度条 2×1；棋盘格以 6px 矩形逐格绘制
- 颜色模型内部为 HSV + alpha；`set_attr`/初始值按 hex 解析，`@change` 按 hex 输出
- Overlay 重绘优化：面板动态状态（h/s/v/a/format）经 `Arc<Mutex<CpVisual>>` 与
  render_fn 共享，拖拽/格式切换仅需 `overlay_dirty` 重绘 Overlay 层，无需重注册条目

## 相关组件

- [Color 色彩](color.md)
- [Slider 滑块](slider.md)
