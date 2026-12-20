# 通用手势识别层

手势识别层把「按下 → 移动 → 抬起」的坐标序列与毫秒时间戳转译为语义事件：`@tap` / `@doubletap` /
`@longpress` / `@pan` / `@swipe` / `@pinch` / `@rotate`。框架只做**识别与派发**，手势产生后业务怎么写由应用决定。

实现锚点：`huiyu-gui-core/src/event/gesture.rs` 的 `GestureRecognizer`（纯几何 + 时间状态机）。
**本文件的互斥仲裁表是唯一正确性来源**：识别器每个分支对应表里一行，改语义先改表再改实现与单测。

## 设计边界

- **不持视图锁**：识别器只认坐标 / 时间戳 / 调用方给的 widget_id，绝不访问注册表；喂入由 `WidgetRegistry`
  在鼠标链上完成，锁序与既有按下/移动/抬起链一致（window → widget_registry）。
- **opt-in 启用**：只有写了 `gesture-enabled: true` 的组件才把事件喂进识别器。既有 `SwipeLayout` / `Slider` /
  `ScrollView` 的私有手势保持现状，**不做大爆炸替换**（H6）——一次性替换会把已验收的手感全部打回。
- **不做**：学习式手势识别；>2 指复杂姿态；OS 原生拖出（M15 维持不做）；`preventDefault` 类阻断语义
  （M24 已定案，本层只做归属仲裁，不吞掉其他事件）。

## 互斥仲裁表（正确性唯一来源）

| 场景 | 触发条件 | 归属事件 | 互斥结果 |
|------|---------|---------|---------|
| 轻点 | 按下到抬起位移 ≤ `tap_slop`（8px）、未触发长按、未移动 | `@tap`（value=`count@t_ms`） | — |
| 双击 | 两次 tap 抬起间隔 ≤ `double_tap`（300ms） | 第二次发 `@doubletap`（value=`count@t_ms`） | 第二次不再单独发 `@tap` |
| 长按 | Pending 且静止时长 ≥ `long_press`（500ms） | `@longpress`（value=时长毫秒） | **只发一次**；触发后抬起**不再发 tap** |
| 平移 | Pending 位移**严格大于** `pan`（8px） | 转 Panning，每拍 `@pan`（value=`axis,dx,dy`） | **越过阈值即取消 LongPress**（即便时间够长也不发） |
| 滑动 | Panning 抬起，总位移 ≥ `swipe`（40px）且时长 ≤ 400ms | `@swipe`（value=方向 left/right/up/down） | 发 Swipe 后不再发 Pan 收尾 |
| 双指缩放 | 第二指按下进入 Multi，双指移动 | 每拍 `@pinch`（value=scale，相对初始指间距） | scale 单调；抬起复位为 1.0，**不残留** |
| 双指旋转 | 同 Multi，连线角度变化 | 预留 `@rotate`（value=累计弧度） | 当前识别器经 Pinch 的 value 第二分量携带，独立 Rotate 双发待后续 |
| 两指→一指 | Multi 中抬起一指，仍有一指在册 | 降级 `@pan`（value=`axis,0,0`），进入 Panning | 不再发 Pinch；剩余指可继续 Pan |
| 取消 | Escape / 失焦 / 视图切换 | 无收尾事件 | 复位到 Idle，long_fired / moved / 双指基线全清 |

**三条铁律**（对应 Roadmap M32 验收判据 1/2/3）：

1. **长按与 Pan 互斥**：谁先成立谁归属。移动越过阈值 → LongPress 永久取消；静止先达时长 → LongPress 只发一次，
   后续移动不再补 Pan 的"取消"（已经发了就是发了）。
2. **抬起不残留**：任何收尾路径都复位状态；Pinch 的 scale 回到 1.0，不会让下一帧视频/图像停在缩放态。
3. **高频不回灌**：`@pan` / `@pinch` 归高频档（同 `MouseDrag`），走 M23 两级合并、**不回灌数据**；
   `@tap` / `@doubletap` / `@longpress` / `@swipe` 是离散收尾，落低频档（复用 M25·B4 三档判据）。

## DSL 用法

```qml
MouseArea {
    id: pinch_area
    width: 300px
    height: 300px
    gesture-enabled: true
    gesture-threshold: "80"      # 可选：覆盖默认滑动阈值（像素），其余阈值取常量缺省

    @tap: "on_tap"
    @doubletap: "on_double_tap"
    @longpress: "on_long_press"
    @pan: "on_pan"               # value = "axis,dx,dy"
    @swipe: "on_swipe"           # value = 方向
    @pinch: "on_pinch"           # value = scale
}
```

宿主回调（View 侧）：

```rust
#[callback]
fn on_swipe(&mut self, dir: String) { /* dir = left/right/up/down */ }

#[callback]
fn on_pinch(&mut self, scale: String) { /* scale = 相对初始指间距 */ }
```

`gesture-enabled` 与 `draggable` 同族：静态字面量在构建期 `apply_gesture_caps` 登记，`{{field}}` 绑定经
`WidgetRegistry::set_widget_attr` 运行期折叠进同一份 `gesture_ids`（静态 + 运行期双路径，遵循 ReadMe §11.3）。

## 事件载荷口径

| 事件 | value | 说明 |
|------|-------|------|
| `@tap` | `"1@t_ms"` | count=1 |
| `@doubletap` | `"2@t_ms"` | count=2 |
| `@longpress` | `"500"`（毫秒字符串） | 触发时长 |
| `@pan` | `"x,dx,dy"` / `"y,dx,dy"` | 主轴 + 本拍位移增量 |
| `@swipe` | `"left"` / `"right"` / `"up"` / `"down"` | 抬起时按主轴判定 |
| `@pinch` | `"1.2500"` | scale（相对初始指间距） |
| `@rotate` | 弧度字符串 | 预留，当前未独立派发 |

## 事件表一致性（验收判据 4）

`EventType` 新增的每个手势变体都在 `EventType::from_str` 登记 DSL 名，并接受长/短两种写法：
`tap` / `doubletap`|`double-tap` / `longpress`|`long-press` / `pan` / `swipe` / `pinch` / `rotate`。
`callback_pump` 的常驻单测遍历断言这套映射，专防"漏一个 match 臂 ⇒ DSL 写 `@pinch:` 静默不响"。

## 无头可测（验收判据 5）

识别器纯函数化：`GestureRecognizer::new()` 后喂 `TouchStamp{id, x, y, t_ms}` 序列即可断言，
不依赖真机、不依赖渲染句柄。`event/gesture.rs` 的常驻单测覆盖：单击 / 双击窗口 / 长按只发一次 /
Pan 取消 LongPress / Swipe 主轴 / Pinch scale 单调与复位 / 两指降级 Pan / 取消复位。

## 相关

- [拖拽](./drag.md)（DnD 基座，与手势识别同族但语义独立）
- [事件系统](./events.md)（EventType 全表与高频分档）
