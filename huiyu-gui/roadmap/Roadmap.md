# Huiyu GUI Roadmap

> 本文件是项目路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

## 已完成基线（2026-10）

| 能力 | 状态 | 依据 |
|------|------|------|
| 桌面（Windows / Linux / macOS） | ✅ 实测 | winit + softbuffer + tiny-skia 全软渲；exe 单文件分发 |
| Web（WASM） | ✅ 实测 | wasm-pack 出包，canvas 全屏（CSS 100vw/100vh），浏览器渲染验证通过 |
| Android（arm64-v8a） | ✅ debug APK 实测出包 | rust-lld + NDK sysroot 交叉链接，Gradle 壳工程由 `huiyu-gui-build` 内嵌模板生成到 `huiyu-gui-example/android/`（含 SAF 回投 Activity），33MB 可 adb install |
| 组件库 | ✅ 50+ DSL 组件 | 索引见 ReadMe §2；文档 `huiyu-gui/documents/` |
| 主题 / 数据绑定 / 快捷键 / 脏矩形增量提交 | ✅ | ReadMe §5/§6.9/§6.10 |
| 平台后端成员拆分 | ✅ | `huiyu-gui-platform-desktop / -web / -android` 三成员 + 门面六 feature（windows/linux/mac/web/android/ios） |
| 三端统一入口宏 `app_main!` | ✅ | 门面 `huiyu-gui/src/lib.rs`；用法 ReadMe §3.1 |
| 触摸事件接通（原 M1.5） | ✅ | 三平台 handler Touch→鼠标语义映射 + web `touch-action:none`；真机/浏览器联动验证经用户确认 |
| 平台能力补齐（原 M2，P1） | ✅ | 三端剪贴板/文件选择统一抽象（能力槽+`picked://` 动态资源表）、Upload 接线、Android AAB+签名模板、`huiyu-gui-build` 内嵌构建管线（`assets/build_android.ps1`）、Android sys-audio 编译通路；能力矩阵无空洞（Web 音频明确「不支持」记录） |
| 组件体验与主题（原 M2.5，P1） | ✅ | 经用户确认处理完毕 |
| 渲染与文本（原 M3，P1） | ✅ | 经用户确认处理完毕 |
| 工程质量（原 M4，P2） | ✅ | 经用户确认处理完毕 |
| iOS 集成（原 M1，P0） | ✅ 关闭 | 经用户确认不再作为待办跟踪 |

---

## M5 · 生态（P3，远期）

- [x] 组件文档站点化（mdBook：`site/book.toml` + `huiyu-gui/documents/SUMMARY.md` 索引 60 篇分 8 组；
      `mdbook build site` 通过（64 页 + 全文检索索引 searchindex 生成），`mdbook serve site` 本地预览，
      静态产物 `site/_build/` 已 gitignore；用法见 ReadMe §11）
- [ ] `.ui` 可视化设计器（所见即所得生成 DSL，反解现有 `.ui` 全集为前提）
- [ ] 图表等高级组件持续扩充（对照 `assets/ac/` 示例覆盖面）

**验收**：文档站点已达成（mdbook serve 可浏览 + 内置全文检索）；设计器/图表项按分期计划推进。

---

## M6 · 平台与渲染扩展（P2）

> 触发来源：用户诉求（2026-10）

- [ ] iOS 适配（重新纳入待办）：`huiyu-gui-platform-ios` 后端在既有两段式打包（Windows 编译 staticlib + Mac XcodeGen 组装）基础上补齐真机运行与交互事件接通，达可交付验收
- [ ] 通过 wgpu 支持 3D 渲染：在 `gpu` feature 下引入 wgpu 后端承载 3D 图元/场景；**3D 能力为 `gpu` feature 门控的硬前提**——未开启 `feature/gpu` 时 3D 组件不可用（编译期剔除、运行期拒绝），2D 仍走既有 tiny-skia 软渲通路

**验收**：iOS 项以真机安装运行 + 鼠标/触摸联动为准；3D 项以 `cargo run --features gpu` 渲染 3D 示例通过为准，且关闭 `gpu` 时示例明确失败提示需开启该 feature。

---

## 维护规则

1. 完成项移入「已完成基线」表并附依据（实测/链接）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因。
