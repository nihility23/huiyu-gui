# 命令行参数与单实例 App Args & Single Instance

本页覆盖两项桌面能力：命令行 argv 预解析、单实例（同 `app_id` 只跑一个进程）。
二者都在 `app_main!` 生成的 `desktop_main()` 里、`Application::new()` **之前**接线（见 [application.md · §9](application.md)）。

- argv：[`huiyu-gui-core/src/app/argv.rs`](../../../huiyu-gui-core/src/app/argv.rs) —— 纯 std、可无头单测。
- 单实例：[`huiyu-gui-core/src/app/single_instance.rs`](../../../huiyu-gui-core/src/app/single_instance.rs) —— loopback TCP 锁。

---

## 1. argv 预解析

`argv::pre_parse(std::env::args())` 把命令行归成**两张进程级表**：

| 表 | 内容 | 读取门面 |
|----|------|----------|
| **框架保留位** | 以 `--hy-` 起头的实参（如 `--hy-theme`） | `global_api::framework_args()` |
| **应用可读表** | 其余实参（不含 `argv[0]` 程序名） | `global_api::app_args()` |

**分词规则**（`classify`，纯函数）：

1. `argv[0]`（程序名）**恒被跳过**；
2. 首个独立的 `--` 之后的一切**原样透传**进应用可读表 —— **即便形如 `--hy-*` 也按字面归应用**，框架不再解释；`--` 本身作分隔符**不入表**（POSIX 约定）；
3. `--` 之前以 [`FRAMEWORK_PREFIX`](../../../huiyu-gui-core/src/app/argv.rs)（`--hy-`）起头者归框架保留位；
4. 其余按**保序**入应用可读表，交应用自解析。

```text
$ myapp --hy-theme alpha --hy-locale -- --hy-verbatim beta gamma
框架保留位: ["--hy-theme", "--hy-locale"]
应用可读表: ["alpha", "--hy-verbatim", "beta", "gamma"]   # -- 之后原样透传，含形似 --hy-* 者
```

> **一期框架保留位仅识别、不赋义**：`--hy-*` 只是为 `--hy-theme` / `--hy-locale` 等后续框架参数**预留命名空间**、
> 避免与应用参数撞名，当前不消费任何具体语义。裸 `-x` / `--other` 不带 `--hy-` 前缀 ⇒ 归应用。

## 2. 单实例（桌面专属）

保证「同一 `app_id` 只有一个实例在跑」：次实例启动**不新开窗口**，而是把自身 argv 转发给首实例后退出。

### 机制：loopback TCP 锁（无锁文件、天然自愈）

- 由 `app_id` 经 FNV-1a 哈希**稳定派生**一个 loopback 端口（区间 `[21780, 21780+4096)`），跨进程一致 ⇒ 同 id 命中同端口；
- `TcpListener::bind` 该端口：
  - **绑定成功** ⇒ 本进程是**首实例**，listener 存入进程守卫；进程退出后端口由 OS 回收，**无残留锁文件问题**（判据 4）；
  - **`AddrInUse`** ⇒ 端口已被首实例占用 ⇒ 本进程是**次实例**，转发 argv 后 `std::process::exit(0)`；
  - 其它绑定异常 / 非桌面 ⇒ 保守放行（`Unavailable`），不阻断启动。

### 流程与门面

| 函数 | 签名 | 说明 |
|------|------|------|
| `acquire_or_forward` | `pub fn acquire_or_forward(app_id) -> bool` | 入口判定：`true` = 首实例（或降级继续），listener 已入守卫；`false` = 次实例，argv 已转发，调用方随即 `exit(0)`。 |
| `default_app_id` | `pub fn default_app_id() -> String` | 无显式应用标识时的默认 `app_id`：取当前可执行文件名（`file_stem`）。`desktop_main` 用它驱动上表（一期不在宏参面强加 `app_id`，保持既有参数顺序不变）。 |
| `start_server` | `pub fn start_server()` | 首实例侧启动 accept 后台线程；由 `platform_desktop::run()` 在 `event_loop_proxy` 就绪后调用。非首实例（守卫空）⇒ no-op。 |
| `last_secondary_args` | `pub fn last_secondary_args() -> Vec<String>` | 首实例最近一次收到的次实例 argv（进程级观测位，供应用轮询消费）。 |

**首实例侧**：accept 线程读到次实例 argv 后 → 记入 `last_secondary_args` → 经 `event_loop_proxy` 投递
`UserEvent::SecondaryArgs(Vec<String>)` 回主线程 → desktop handler 据此**尽力显窗**。

**转发分帧**：`forward_argv` 对每条 argv 写「长度(u32 LE) + 字节」，末了半关闭写端让首实例读到 EOF 收束
——长度前缀而非换行，**容忍 argv 含任意字节**（中文 / 空格 / `=`）。

### 「激活已有窗口」= 尽力 / 降级

次实例转发后，首实例收到事件会遍历全部窗口 `set_minimized(false)` + `set_visible(true)`（尽力将窗口带回可见）。
真正的 **OS 级前台焦点置前**需平台焦点 API、与「零 C-FFI」铁律冲突 ⇒ **登记为降级不做**（偏差登记 4）。
本期只交付 argv 转发 + 尽力显窗；argv 的具体消费（如打开文件）由应用轮询 `last_secondary_args` 自行处理，框架不代跑用户回调。

## 3. 跨平台口径（写死：可用 / 降级 / 不适用）

| 能力 | 桌面 | Web / Android / iOS |
|------|------|---------------------|
| argv 预解析 | ✅ 可用（`pre_parse` 在 `Application::new()` 前调一次） | ❌ **不适用**：入口不调 ⇒ `app_args` / `framework_args` **恒为空表**（`std::env::args()` 在 wasm 不适用、移动端实参语义另议） |
| 单实例 | ✅ 可用（`SUPPORTED=true`） | ❌ **不适用**：`SUPPORTED=false`，`acquire_or_forward` 恒 `true`（视作普通单实例继续、不阻断启动）、`start_server` / `forward_argv` no-op；`UserEvent::SecondaryArgs` 各 backend 兜底忽略 |

单实例逻辑本身平台中立、纯 `std::net`；`argv` 逻辑纯 std、可无头单测。差异只体现在「入口是否调用」与 cfg 常量。

## 4. 偏差登记

1. **单实例用 loopback TCP 锁**（无锁文件、天然自愈），非平台原生单实例 API。
2. **「激活已有窗口」的系统级前台置前登记为降级 / 尽力**，不做 OS 焦点 API（零 C-FFI 铁律）；本期只做 argv 转发 + `set_minimized(false)`/`set_visible(true)`。
3. **argv / 单实例 Web/Android/iOS 不适用**（文档写死）：`std::env::args()` 在 wasm 不适用、移动端单实例语义另议。

---

## 相关

- [应用入口 application](application.md)（`desktop_main` 接线点）
- [国际化 i18n](i18n.md)、[设置持久化 settings](settings.md)
- 示例：`huiyu-gui-example` 的 `ac/settings`（展示 `global_api::app_args()`，非桌面如实显示「（无）」）
