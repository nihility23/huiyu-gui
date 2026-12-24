# 设置持久化 Settings

## 概述

Settings 是进程级键值存储，用于把少量应用偏好（计数、开关、最近文本等）**跨会话持久**。

- 数据层：[`huiyu-gui-common/src/settings.rs`](../../../huiyu-gui-common/src/settings.rs) —— 内存表 + 原子写盘 + 节流，纯 std、零依赖。
- 门面：[`huiyu-gui-core/src/common/global_api.rs`](../../../huiyu-gui-core/src/common/global_api.rs) —— `settings_*` 系列（cfg 门控）。

**跨平台一句话**：桌面落文件、真正跨会话持久；Web/Android/iOS **内存降级**（进程内可用、不跨会话持久，`load`/`flush` 为 no-op）。
谓词 `settings_persistent()` 如实回报当前端属于哪一档。

---

## 1. 门面 API

| 函数 | 签名 | 说明 |
|------|------|------|
| `settings_init` | `pub fn settings_init(app_id: &str)` | 按 `app_id` 定位配置目录并落定目标文件；**桌面**尝试读回既有文件。通常在 `configure` 阶段调一次。 |
| `settings_get` | `pub fn settings_get(key) -> Option<Value>` | 读一个键（会话内保真返回当初写入的 `Value`）。 |
| `settings_set` | `pub fn settings_set(key, value: Value)` | 写一个键，**仅标脏、不即时落盘**（由节流或 `settings_flush` 决定落盘时机）。 |
| `settings_remove` | `pub fn settings_remove(key) -> Option<Value>` | 删除一个键，返回被删值（真删才标脏）。 |
| `settings_flush` | `pub fn settings_flush() -> bool` | 强制落盘（桌面写文件、其它端 no-op 返 `false`）。 |
| `settings_persistent` | `pub fn settings_persistent() -> bool` | 当前端是否真正跨会话持久（桌面 `true`、Web/Android/iOS `false`）。 |
| `settings_keys` | `pub fn settings_keys() -> Vec<String>` | 全部键（排序，供诊断 / 遍历）。 |

`Value` 为 [`huiyu_gui_common::Value`](../../../huiyu-gui-common/src/value.rs)（Bool / 各宽度整数 / F32·F64 / Char / String / Array）。

## 2. 配置目录口径（std env 推导，纯 Rust）

| 平台 | 目录 |
|------|------|
| **Windows** | `%APPDATA%\<app_id>` |
| **macOS** | `$HOME/Library/Application Support/<app_id>` |
| **Linux** | `$XDG_CONFIG_HOME/<app_id>`，缺则 `$HOME/.config/<app_id>` |

目标文件为 `<配置目录>/settings.toml`。取不到相应环境变量时回退相对 `<app_id>`。`settings_init` 只定路径、不预建目录；
目录在**首次落盘**时 `create_dir_all`。非桌面平台不触碰文件系统，`config_dir` 仅具诊断意义。

## 3. 文件格式：极简 typed flat-TOML（无第三方依赖）

一行一条 `key = value`，右值**按类型**读写（与 i18n catalog 共用同一读写原语 `scan_quoted`，偏差登记 2）：

```toml
"count" = 7
"pi" = 3.14
"flag" = true
"name" = "hui yu"
```

- 写：整数各宽度写裸整数；`F32`/`F64` 写含小数点形态（`{:?}`，`2.0` 而非 `2`）；串 / 字符加引号并转义 `\\` `\"` `\n` `\t`；
- 读（**归一到四型**）：引号串 ⇒ `String`、`true`/`false` ⇒ `Bool`、整数 ⇒ `I64`、小数 ⇒ `F64`、其余裸文本 ⇒ 容错 `String`（手改坏值不阻断整表）；
- 键、坏行、注释：无 `=` 的坏行静默跳过；`#` 起始行 / 空行忽略；行尾 `#` **不**作注释（源值可能含 `#`）。

> 会话内 `get` 返回当初 `set` 进去的精确 `Value`；**跨会话读回**按上表归一（如写入 `I32(7)`，读回为 `I64(7)`）。
> `Array` 非本期持久化面：写其字符串表示、读回归一为 `String`（极简 flat 子集的最小实现取舍，同偏差登记 1）。

## 4. 原子写与节流

- **原子写**：先写 `<name>.toml.tmp`、再 `fs::rename` 原子替换目标（判据「kill 中途仍可解析、不残留 `.tmp`」）。
- **节流**：`set` 只标脏 + 记录；`maybe_flush()` 距上次落盘 ≥ 阈值（`800ms`）才落盘；`flush()` 强制落盘并刷新基准、清脏位。
  `flush_if_needed(since)` 供测试用 `since=0` 绕过阈值定死断言。
- 干净存储（非脏）时 `maybe_flush` / `flush_if_needed` 均**不落盘、返回 `false`**。

## 5. 跨平台口径（写死：可用 / 降级 / 不适用）

| 端 | 内存读写 | 跨会话持久 | `load`/`flush` |
|----|----------|------------|----------------|
| **桌面** | ✅ 可用 | ✅ `FILE_BACKEND=true`，落 `<配置目录>/settings.toml` | ✅ 真实文件 IO |
| **Web / Android / iOS** | ✅ 可用（进程内） | ❌ **降级**：不跨会话持久 | ⚠ `no-op`（`load`/`flush` 返 `false`） |

本轮**不加** `StorageOps` 能力槽（登记为可选后续），移动端 / Web 即为纯内存、退出即失。演示页据此如实显示「本端不跨会话持久」。

## 6. 偏差登记

1. **`.toml` 采用手写极简 flat 子集**读写，不引 `toml`/`serde` 依赖（与 i18n 共用读写器，守最小依赖与 wasm 体积）。
2. **仅桌面落盘**；Web/Android/iOS 登记为「内存降级、不跨会话持久」（本轮不加 StorageOps 槽）。

---

## 相关

- [Web 端 KV 存储（localStorage / sessionStorage）](web_storage.md)（仅 Web 端直连浏览器原生 Storage）
- [国际化 i18n](i18n.md)（共用极简 flat-TOML 读写原语）
- [应用入口 application](application.md)
- 示例：`huiyu-gui-example` 的 `ac/settings`（计数 + 文本写入，重启读回；非桌面如实显示不持久）
