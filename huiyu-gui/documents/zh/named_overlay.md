# 类型安全弹窗与菜单服务（0.1.12）

过程式 API（`global_api::show_dialog_by_name` / `hide_dialog_by_name` / `show_context_menu`）以 `&str`
按 `name` 寻址，业务层容易硬编码魔法字符串，名称与 `.ui` 声明失配时只能在运行期静默失效。
0.1.12 提供强类型句柄与编译期名称校验，把这类失配提前到 `cargo check`。

## 快速用法

```rust
use huiyu_gui::huiyu_gui_macros::overlay_names;

#[overlay_names(ui = "assets/ui/main.ui")]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AppOverlay {
    #[dialog("name_dialog")]
    NameDialog,
    #[menu("tree_menu")]
    TreeMenu,
}

// 打开 / 关闭 / 切换对话框
AppOverlay::NameDialog.show();
AppOverlay::NameDialog.hide();
AppOverlay::NameDialog.toggle();

// 按光标坐标弹出右键菜单
AppOverlay::TreeMenu.popup(event.pointer_pos.unwrap_or((0.0, 0.0)).0,
                           event.pointer_pos.unwrap_or((0.0, 0.0)).1);
```

`ui = "..."`，路径相对宏 invocation 所在源文件，与 `include_str!` 同口径。宏在编译期读取该 `.ui`
并逐名断言存在 `name: "<...>"` 或 `ui-name: "<...>"` 声明；拼错或重复名称直接编译失败。

## 生成的能力

- `as_str(self) -> &'static str`：只读名称（日志/诊断用）。
- `dialog_name(self) -> Option<DialogName>` / `menu_name(self) -> Option<MenuName>`：强类型句柄，
  按语义分型，不能把菜单名误传给弹窗 API。
- `show()` / `hide()` / `toggle()`：仅 Dialog 变体生效；菜单变体为 no-op。
- `popup(x, y) -> bool`：仅菜单变体生效，返回是否命中；Dialog 变体返回 `false`。
- `ALL`：`&'static [Self]`，全部声明的浮层句柄。

## 不使用 `.ui` 校验时

可直接构造强类型句柄（`huiyu-gui-core` 门面位于 `huiyu_gui::core::common::named_overlay`）：

```rust
use huiyu_gui::core::common::named_overlay::{self, DialogName, MenuName};

const NAME: DialogName = DialogName::new("name_dialog");
named_overlay::show_dialog(NAME);
named_overlay::popup_menu(MenuName::new("tree_menu"), x, y);

// 也可以在 const 上下文手动校验某段 .ui 源码
const _: () = named_overlay::assert_overlay_name_in_ui(include_str!("assets/ui/main.ui"), "name_dialog");
```

## 兼容与回退

- 既有 `global_api::*` 过程式入口保留不变，未使用该宏的工程零改动。
- `overlay_name_declared` 只认 `name:` / `ui-name:` 声明的引号字符串，不会把 `text: "tree_menu"` 误判为已声明。
- 业务回退建议把所有魔法字符串集中到一个 `#[overlay_names(ui = "...")]` 枚举，替换散落各处的字面量。
