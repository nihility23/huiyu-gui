# 声明式动作 action

## 概述

一段可复用的动作（文本 + 快捷键 + 处理函数）在视图里**声明一次**，即可被 `Button`、`MenuItem`、
`ToolBar` 三处**引用同一 id**——三处折叠出**同一个 `@click` handler + 同一个全局快捷键**。

```qml
VLayout {
    // ① 声明：一段动作（非可视件，构建期从树中摘除、折叠进进程级注册表）
    Action {
        id: "save"
        text: "保存"
        shortcut: "Ctrl+S"
        on-trigger: "on_save"
    }

    // ② 三处引用同一 id ⇒ 同一 handler + 同一快捷键
    Button { action: "save" }                       // 文本缺省取「保存」、@click 走 on_save

    MenuBar {
        Menu { label: "文件"
            MenuItem { action: "save" }             // 文本取「保存」、行尾提示 Ctrl+S、点击走 on_save
        }
    }

    ToolBar {
        ToolButton { action: "save" }               // label 取「保存」、点击走 on_save
    }
}
```

- 定义结构：`huiyu-gui-core/src/app/action.rs`（`ActionDef` + 进程级 `ACTION_REGISTRY` + `normalize_shortcut`）。
- 组合键类型：`huiyu-gui-core/src/event/keyboard.rs` 的 `Shortcut` / `ShortcutKey` 枚举（运行期唯一表示）。
- 构建期折叠：`huiyu-gui-core/src/ui/widget_factory.rs`（`collect_action_definitions` 摘除 + `apply_action_bindings` 三消费）。
- 唯一接线点：`register_view_with_box`（条件分支 / StackLayout 折叠之后、建件之前）。
- 可运行演示：示例应用 `ac/focus_accessibility` 的 ③ 分区。

---

## 1. `Action` 标签语法

`Action` 是**结构 / 元标签**（仿 `Menu`/`MenuItem` 先例），本身不建 widget、不进 `ATTRS`。属性：

| 属性 | 必填 | 语义 |
|---|---|---|
| `id` | ✅ | 动作 id，供 `action: "<id>"` 引用 |
| `text` | | 动作文本；缺省回退 `id`。供引用件文本缺省 |
| `shortcut` | | 快捷键原文（如 `"Ctrl+S"`），折叠成全局快捷键 + 菜单行尾提示 |
| `on-trigger` | | 触发回调 handler 名，即三消费折叠后的 `@click` 目标 |

`Action` 节点在 `collect_action_definitions` 阶段被**从组件树中摘除**，之后不再被当组件建件、
不进焦点链、不进无障碍树。

## 2. 折叠流程（构建期，一次登记）

`register_view_with_box` 顶部按序：

1. `collect_action_definitions(&mut components, ui_name)` —— 递归摘出所有 `Action` 节点，解析成
   `Vec<ActionDef>`（纯结构 pass，不触碰注册表）。
2. 逐个 `action::register_action(def)`：
   - **重复 id ⇒ `warn` 诊断 + 保留先者**（不 panic、不覆盖）；`register_action` 仅对新 id 返回 `true`。
   - 登记成功且有 `shortcut` 且有 handler ⇒ `shortcut.parse::<Shortcut>()`（或
     `normalize_shortcut(shortcut)`）解析成**组合键枚举**后
     `register_global_shortcut(combo, handler)`——复用既有全局快捷键通道（合成 widget id +
     `callback_handlers[(id, GlobalKeyDown)]`），运行期 `dispatch_global_key` 按枚举相等命中即派发到 handler。
3. `apply_action_bindings(&mut components)` —— 把带 `action:` 引用的消费件就地改写（§3）。

> 解析走 `Shortcut::parse` / `normalize_shortcut`，产出 `Shortcut` 枚举；其 `Display` 严格对齐运行期
> `app.rs::combo_key` 的规范编码：前缀固定顺序 `Ctrl+`/`Shift+`/`Alt+`、基础键字母小写、命名键 /
> 功能键首字母大写（`Enter`/`F4`/`ArrowLeft`）。字符串只留在 DSL 与 `Event.value` 两个边界，
> 注册表去重与命中判定全部按枚举 `PartialEq`，不再拼字符串。
> 修饰键别名：`ctrl`/`control`/`cmd`/`command`/`meta`/`super`/`win`→Ctrl，`alt`/`option`/`opt`→Alt。

## 3. 三消费折叠（读的是各宿主既有属性键，零新增消费点）

对每个带 `action:` 的组件，按所引用 `ActionDef` 就地改写其 `attributes`：

| 消费件 | `@click` | 文本缺省 | 快捷键提示 |
|---|---|---|---|
| `Button` | ← `handler` | 无 `text` 时 `text` ← `ActionDef.text` | —（Button 无行尾提示位） |
| `ToolButton` | ← `handler` | 无 `label` 时 `label` ← `ActionDef.text` | — |
| `MenuItem` / `Menu` | ← `handler` | 无 `label` 且无 `text` 时 `label` ← `ActionDef.text` | 无 `shortcut` 且 Action 有 ⇒ `shortcut` ← 其原文 |

- 三处引用**同一 id** ⇒ 折叠出**同一 `@click` handler 名**（判据 3「同一 handler」）。
- 菜单行尾的快捷键提示（`shortcut`）与设计器门禁 `menu_shortcut_hints_are_all_bound_in_key_handlers`
  天然一致——Action 注册的那条 `global_shortcut` 正是对应按键分支。
- **引用了未登记的 id ⇒ 静默跳过**（该 `action` 属性不消费、不改写），不 panic、不误伤其余属性。

## 4. catalog 与保留标签

- `Action` 进 `catalog::RESERVED_TAGS`（自定义组件命名冲突守卫覆盖，同 `Menu`）：由
  `is_builtin_tag → is_reserved_tag` 拦截，自定义组件不得占用 `Action` 名。`Action` 不进 `ATTRS`（非可创建件）。
- `action`（`AttrKind::Text`，值 = action id）进 `UNIVERSAL_ATTRS`；消费点在
  `widget_factory::apply_actions_rec`（`attr_text(&c.attributes, "action")` 字面量）⇒ 满足门禁⑭。

## 5. 已知边界与不做（诚实偏差登记）

- **`Action` 非可视件**：走 `Menu`/`MenuItem` 那类 **reserved-tag 通道**，**无工厂臂、无布局 tag**
  ⇒ 对 roadmap「五处同步 ⇒ ①②（工厂臂 / LayoutType）全适用」作**诚实偏差登记**（不适用）。
- **定义随进程存续、不随视图销毁自动反注册**：同一 `ui_name` 多开窗口 / 重导航时按名删除会误删仍存活的
  共享定义（且孤儿视图共享 `ui_name`）。`unregister_actions_of_view(owner)` 仅供测试 / 显式清理，未接入销毁链。
  已登记的 `GLOBAL_SHORTCUTS` 组合键本就随进程存续、不在此回收。
- 不做 Action 的可视化编辑 / 运行时增删 API / 分组（separator、子菜单级快捷键继承等）——超出无障碍最小集。

## 6. 实现位置

- 注册表 + 解析：`huiyu-gui-core/src/app/action.rs`（`ActionDef` / `ACTION_REGISTRY` /
  `register_action` / `get_action` / `normalize_shortcut`）。
- 组合键枚举：`huiyu-gui-core/src/event/keyboard.rs`（`Shortcut` / `ShortcutKey` / `ShortcutParseError`）。
- 折叠 pass：`huiyu-gui-core/src/ui/widget_factory.rs`（`collect_action_definitions` /
  `collect_actions_rec` / `parse_action_def` / `apply_action_bindings` / `apply_actions_rec`）。
- catalog：`huiyu-gui-core/src/catalog.rs`（`UNIVERSAL_ATTRS` 加 `action` + `guess_kind` + `RESERVED_TAGS` 加 `Action`）。
- 常驻测试：`action.rs` 的归一 / 去重 / 反注册测 + `widget_factory.rs` 的 `action_k3_tests`
  （解析摘除 / text 回退 id / 三消费同 handler+shortcut / 未登记静默跳过 / collect→apply 端到端）。

---

## 相关

- [键盘焦点导航 focus_navigation](focus_navigation.md)（激活动作件的 `Enter`/`Space`）
- [按钮 button](button.md) / [菜单栏 menuBar](menu_bar.md) / [工具栏 toolBar](tool_bar.md)（三消费宿主）
- [表达式绑定 bindingExpression](binding_expression.md)（`on-trigger` handler 的运行期派发）
