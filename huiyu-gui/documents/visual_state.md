# 状态机与隐式动画 visual_state

## 概述

一段「视觉状态」在容器上**声明一次**，运行期随模型字段自动切换该容器**自身**的属性，并对
数值 / 颜色属性做**声明式补间过渡**；再配一个「隐式动画」声明，任何对该容器属性的普通写入
（回调 / 绑定）都会**自动带上过渡**——无需为每次赋值手写动画。

三个**非可视结构标签**（仿 [`Action`](action.md) 先例，构建期从树中摘除、折叠进 `WidgetRegistry`）：

```qml
VLayout {
    id: "card"
    width: 300px
    height: 80px
    background-color: #409EFF

    // ① 命名状态：when 为真则激活，激活时把覆盖块下发到宿主（card）自身属性
    VisualState {
        name: "expanded"
        when: "{{expanded}}"
        height: 240px
        background-color: #67C23A
    }
    VisualState {
        name: "collapsed"
        when: "{{!expanded}}"
        height: 80px
    }

    // ② 状态跃变过渡：collapsed↔expanded 之间 height / 背景色补间 250ms
    VisualStateTransition {
        from: "collapsed"
        to: "expanded"
        property: "height"
        duration: 250
        easing: "ease-in-out"
    }
    VisualStateTransition {
        property: "background-color"   # from/to 缺省 "*" = 任意跃变都补间
        duration: 250
    }

    // ③ 隐式动画：宿主任意经 set_widget_attr 写入的可补间属性都自动过渡（此处限定 bg）
    ImplicitAnimation {
        property: "background-color"
        duration: 200
        easing: "ease-out"
    }
}
```

- 数据模型：`huiyu-gui-core/src/app/state.rs`（`VisualStateDef` / `StateTransitionDef` / `ImplicitAnimDef` + `CollectedStates`）。
- 构建期摘除：`huiyu-gui-core/src/ui/widget_factory.rs`（`collect_state_declarations`，与 `layout_results` **锁步同步摘除**）。
- 运行期重评估：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`reconcile_states` 状态跃变、`set_widget_attr` 隐式拦截、`tick_loading_widgets` 补间驱动）。
- 补间值模型：`huiyu-gui-core/src/component/widget/property_animation.rs`（`TweenValue` + `parse_tween_value`，复用同一 `EasingCurve`）。
- 唯一接线点：`register_view_with_box`（`build_widgets_recursive` **之前**摘除、之后 `set_state_declarations` 登记）。
- 可运行演示：组件示例库（全部组件 `ac/all_components`）→「状态机/隐式动画」分类。

> **作用域铁律：仅宿主自身。** 状态覆盖块只改**声明它的那个容器 / 视图根自己的**属性，不支持命名后代
> `target:` 叠加。三标签必须是宿主的**直接子节点**；写在顶层 / `Window` 直属（无宿主可归属）会告警并丢弃。

---

## 1. `VisualState` 标签语法

| 属性 | 必填 | 语义 |
|---|---|---|
| `name` | ✅ | 状态名；`VisualStateTransition` 的 `from`/`to` 以此引用 |
| `when` | | 激活条件原文：`{{表达式}}` / 裸字段名 / 布尔字面量。缺省或求值失败 ⇒ 该态不激活（回落基态） |
| 其余属性 | | **覆盖块** `(属性名 = 目标值)`：跃变到本态时逐条下发到宿主自身。值可为字面量，也可含 `{{}}`（动态，运行期经唯一求值器解析） |

- **优先级 = 声明顺序**：同一宿主多个状态时，`reconcile_states` 取**第一个 `when` 为真**者；全假 ⇒ 基态。
- **`when` 求值走同一求值器**（`WidgetFactory::eval_binding_expr` → `interp::render_template`），
  框架**不另立第二求值器**。真值口径：空串 / `"false"` 为假；可转数者按 `!= 0`；其余非空串为真。
- 节点在 `collect_state_declarations` 阶段被**从组件树摘除**，不建 widget、不进焦点链 / 无障碍树。

## 2. `VisualStateTransition` 标签语法

声明「从 `from` 态跃变到 `to` 态、针对 `property`」时对该属性做补间过渡（而非立即赋值）。

| 属性 | 必填 | 语义 | 默认 |
|---|---|---|---|
| `from` | | 起始态名；`"*"` 匹配任意源态（含基态） | `"*"` |
| `to` | | 目标态名；`"*"` 匹配任意目标态 | `"*"` |
| `property` | | 目标属性名；空串 = 匹配该次跃变的**全部**覆盖属性 | `""`（全部） |
| `duration` | | 补间时长（毫秒） | `300` |
| `easing` | | 缓动曲线（同 [PropertyAnimation](property_animation.md) 别名表） | `ease-in-out` |

基态（`when` 全假）以**空串**参与 `from`/`to` 匹配：`from: "*"` 或显式 `from: ""` 都匹配「从基态起跳」。

## 3. `ImplicitAnimation` 标签语法

App.js 的 `behavior` 式声明：宿主**自身**经 `set_widget_attr` 写入某属性时自动起补间，无需为该次赋值写过渡。

| 属性 | 必填 | 语义 | 默认 |
|---|---|---|---|
| `property` | | 目标属性名；空串 = 匹配宿主**任意**经 `set_widget_attr` 写入的可补间属性 | `""`（任意） |
| `duration` | | 补间时长（毫秒） | `200` |
| `easing` | | 缓动曲线 | `ease-in-out` |

> 隐式动画拦截点就在 `set_widget_attr` 主路径：命中即起补间、**不立即写**；值未变 / 非可补间 / 无声明 ⇒
> 照常立即写。因此绑定重放、回调里的 `set_widget_attr` 都会自然享受隐式过渡。

## 4. 补间覆盖范围（诚实边界）

| 属性类别 | 处理 | 说明 |
|---|---|---|
| **数值**（x/y/width/height 及任意可 `set_attr` 的数值） | ✅ 补间 | 线性 `from+(to-from)·e`；已剥离单位后缀（`400px`↔`200px` 可插值） |
| **颜色**（`*-color` / `background` 等，`AttrKind::Color`） | ✅ 补间 | 逐通道 RGBA 插值，回格式 `#rrggbb`（带透明度 `#rrggbbaa`） |
| **文本内容**（`text` 等字符串） | ⛔ 立即赋值 | 字符串不可插值 ⇒ 终值即目标串；文本的淡入观感经颜色 / 背景过渡体现 |
| **opacity** | ✅ 补间 | 已接通：`AttrKind::Number` 族 ⇒ 两端点可插值，tick 的 `"opacity"` 拦截腿把每帧值写进渲染层透明度作用域（`ALPHA_OWN` 唯一真源），顶层件与宿主内层件同口径 |

非可补间属性（解析失败 / 类型不一致）一律落「立即赋值」，绝不 panic。

## 5. 运行期时机与高频门

- **重评估入口**：`invoke_callback` 内、回调收尾的绑定重放（`apply_callback_replay`）**之后**调 `reconcile_states`。
  稳态（状态未跃变）每轮零下发，只有跃变才写。
- **补间驱动**：`tick_loading_widgets` 每帧推进 `active_tweens`（首帧锚定起点、缓动插值、`set_attr` 直写 + 标脏 +
  固化 `attr_value_memo`）；完成即移除。`has_animation_widgets` 在 `active_tweens` 非空时保持 `LoadingTick` 节拍。
- **高频零补间**：Scroll / Wheel / MouseMove / MouseDrag / Input 等高频回调轮次内
  （`in_high_freq_round` = `callback_pump::is_high_frequency`），过渡与隐式动画**一律落立即赋值、不起补间**，
  避免每帧塞满 `active_tweens` 拖垮帧率。判据唯一、复用现成高频表，不另立。

## 6. V5 绑定优先（状态与 `{{}}` 争同一属性）

若某覆盖属性**同时**被 `{{}}` 模板绑定声明，则**绑定优先**：`reconcile_states` 对该属性
**去重告警一次**（`warn_state_conflict_once`）并**跳过**状态覆盖（不生效），避免两路写入互相拉扯。
如需状态驱动，请把该属性的 `{{}}` 绑定移除。

## 7. 与 PropertyAnimation / BehaviorAnimation 的三别

| 维度 | [PropertyAnimation](property_animation.md) | [BehaviorAnimation](behavior_animation.md) | **本模块 visual_state** |
|---|---|---|---|
| 触发 | 时间轴（`from`→`to`，一次性 / 循环） | 每帧轮询**源控件**采集量映射到**目标控件** | 命名**状态跃变** / 宿主属性**写入** |
| 目标 | 按 `target: "<id>"` 指向它件 | 按 `source`/`target` 跨件联动 | **仅宿主自身**（声明处的容器 / 视图根） |
| 载体 | 独立非可视 DSL 件（有 `@finished`） | 独立非可视 DSL 件（区间映射） | 无独立可视件；折叠进 `WidgetRegistry.active_tweens` |
| 覆盖 | x/y/w/h/opacity/3D/路径 | x/y/w/h/opacity | 任意数值（含 `opacity`）+ 颜色（文本立即） |

一句话：PropertyAnimation 是「时间驱动的一次性补间」，BehaviorAnimation 是「源件实时驱动目标件」，
visual_state 是「**宿主按命名状态自我切换 + 自我过渡**」，三者互补、可共存。

## 8. catalog 与保留标签

- 三标签进 `catalog::RESERVED_TAGS`：由 `is_builtin_tag → is_reserved_tag` 拦截，自定义组件不得占用；
  非可创建件 ⇒ 无工厂臂、不进 `ATTRS`（门禁⑬校验其不可创建）。

## 9. 已知边界与不做（诚实偏差登记）

- **仅宿主自身**：不支持命名后代 `target:` 叠加、多状态合并、状态继承。
- **无 `onEntry`/`onExit` 脚本钩子**、状态不持久化。
- **非数值 / 非颜色补间**（文本内容本身、图片切换等）一律立即赋值。
- **resize / 热重载**：声明随视图存活（`clear()` 不清声明字段），`active_state` 亦保留以不重复下发；
  整树重建后若停在同一状态，需下一次跃变或写入才重新下发覆盖（已知取舍）。
- 不依赖属性系统 / property-change 通知（边界不动）。

## 10. 实现位置

- 数据模型：`huiyu-gui-core/src/app/state.rs`（`CollectedStates` / `VisualStateDef` / `StateTransitionDef` / `ImplicitAnimDef` + `matches`）。
- 构建期摘除：`huiyu-gui-core/src/ui/widget_factory.rs`（`collect_state_declarations` / `collect_states_walk` / `parse_visual_state` / `parse_state_transition` / `parse_implicit_anim`）。
- 运行期：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`WidgetRegistry` 的 `reconcile_states` / `maybe_start_implicit_tween` / `push_tween` / `tween_endpoints` / `current_attr_str`，及 `set_widget_attr` V4 拦截、`tick_loading_widgets` 补间驱动、`has_animation_widgets` 保节拍门）。
- 接线：`huiyu-gui-core/src/ui/widget_factory.rs`（`invoke_callback` 内取视图锁 + 绑定快照调 `reconcile_states`）。
- 补间值：`huiyu-gui-core/src/component/widget/property_animation.rs`（`TweenValue` / `parse_tween_value`）。
- catalog：`huiyu-gui-core/src/catalog.rs`（`RESERVED_TAGS` 加三标签）。

---

## 相关

- [属性动画 propertyAnimation](property_animation.md) / [行为联动动画 behaviorAnimation](behavior_animation.md)（三别见 §7）
- [表达式绑定 bindingExpression](binding_expression.md)（`when` 与动态覆盖值走同一求值器）
- [声明式动作 action](action.md)（同为构建期摘除的非可视结构标签范式）
- [颜色表示 color](color.md)（颜色补间的解析 / 回格式口径）
