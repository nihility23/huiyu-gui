# AnimalDialog 动物选择对话框

## 概述

动物选择对话框（AnimalDialog）是一个模态对话框组件，供用户从预定义动物列表中选择一项。它继承 Dialog 的遮罩 + 标题栏 + 按钮布局范式：列表项以图标字符、名称、描述三行展示，选中项以半透明蓝色高亮，底部提供 Cancel / OK 两个操作按钮，确认后通过 `AnimalDialogResult::Ok(index)` 返回选中索引。

::: warning 注意
AnimalDialog **不是 DSL 组件**，无法在 `.ui` 文件中声明，只能通过 Rust API 构建与驱动。它是一个演示性的专用对话框实现，业务上通常用 [MessageDialog](message_dialog.md) 或 [Picker](picker.md) 替代。
:::

## 代码演示

```rust
use huiyu_gui_core::component::widget::animal_dialog::{AnimalDialog, AnimalDialogResult};

let mut dlg = AnimalDialog::new(100.0, 100.0, 360.0, 300.0)
    .with_title("Choose a pet");
dlg.add_animal("Cat", '🐱', "Friendly and independent");
dlg.add_animal("Dog", '🐶', "Loyal companion");

dlg.show();                 // 显示并复位选择状态
dlg.select_animal(1);       // 选中第 2 项
dlg.confirm();              // 确认 → result = Some(Ok(1))，并隐藏

match dlg.result {
    Some(AnimalDialogResult::Ok(idx)) => println!("selected {}", idx),
    Some(AnimalDialogResult::Cancel) => println!("canceled"),
    None => {}
}

dlg.render(render);
```

## AnimalOption 结构

| 字段 | 说明 | 类型 |
|------|------|------|
| `name` | 动物名称 | String |
| `icon` | 图标字符 | char |
| `description` | 描述文本 | String |

`AnimalOption::new(name, icon, description)` 创建实例。

## AnimalDialogResult 枚举

| 变体 | 说明 |
|------|------|
| `Ok(usize)` | 用户确认，携带选中项索引 |
| `Cancel` | 用户取消 |

## AnimalDialog 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `x` / `y` | 对话框左上角坐标 | f32 | 由 `new` 传入 |
| `width` / `height` | 对话框宽高 | f32 | 由 `new` 传入 |
| `is_visible` | 是否可见 | bool | `false` |
| `is_modal` | 是否模态（显示半透明遮罩） | bool | `true` |
| `title` | 标题文本 | String | `"Select Animal"` |
| `animals` | 可选动物列表 | `Vec<AnimalOption>` | `[]` |
| `selected_animal` | 当前选中索引 | `Option<usize>` | `None` |
| `result` | 操作结果 | `Option<AnimalDialogResult>` | `None` |
| `is_focused` | 是否获得焦点 | bool | `false` |

## AnimalDialog API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建对话框 | `AnimalDialog` |
| `with_title(title)` | 设置标题（链式调用） | `AnimalDialog` |
| `add_animal(name, icon, description)` | 追加一个可选项 | — |
| `show()` | 显示并复位 `selected_animal` / `result` | — |
| `hide()` | 隐藏对话框 | — |
| `select_animal(index)` | 选中指定索引（越界忽略） | — |
| `confirm()` | 若有选中项则置 `result = Ok(index)` 并隐藏 | — |
| `cancel()` | 置 `result = Cancel` 并隐藏 | — |
| `render(render)` | 渲染遮罩/主体/边框/标题栏/列表项/按钮 | — |

::: warning 注意
- 仅 `is_visible == true` 时 `render` 才绘制内容。
- 模态遮罩当前固定绘制为 `800×600` 的半透明黑色矩形（`rgba(0,0,0,180)`），并非按实际窗口尺寸自适应。
- 列表项高度固定 `40px`，从标题栏下方 40px 起依次排列；选中项背景为 `rgba(100,150,250,80)`。
- `confirm()` 仅在已有选中项时才写入结果，否则无副作用；按钮点击的事件派发需由外部交互逻辑接入。
- 配色为内置深色方案，暂不支持属性自定义。
:::

## 相关组件

- [Dialog 对话框](dialog.md)
- [MessageDialog 消息框](message_dialog.md)
- [Picker 选择器](picker.md)
