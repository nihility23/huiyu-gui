# Huiyu GUI Roadmap

> 本文件是项目路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

## 已完成基线（2026-10）

| 能力 | 状态 | 依据 |
|------|------|------|
| 桌面（Windows / Linux / macOS） | ✅ 实测 | winit + softbuffer + tiny-skia 全软渲；exe 单文件分发 |
| Web（WASM） | ✅ 实测 | wasm-pack 出包，canvas 全屏（CSS 100vw/100vh），浏览器渲染验证通过 |
| Android（arm64-v8a） | ✅ debug APK 实测出包 | rust-lld + NDK sysroot 交叉链接，Gradle 壳工程（`huiyu-gui-example/android/`），26MB 可 adb install |
| 组件库 | ✅ 50+ DSL 组件 | 索引见 ReadMe §2；文档 `huiyu-gui/documents/` |
| 主题 / 数据绑定 / 快捷键 / 脏矩形增量提交 | ✅ | ReadMe §5/§6.9/§6.10 |
| 平台后端成员拆分 | ✅ | `huiyu-gui-platform-desktop / -web / -android` 三成员 + 门面六 feature（windows/linux/mac/web/android/ios） |
| 三端统一入口宏 `app_main!` | ✅ | 门面 `huiyu-gui/src/lib.rs`；用法 ReadMe §3.1 |

---

## M1 · iOS 集成（P0）

技术方案已就绪（ReadMe §10.4 A 部分），关键事实验过：softbuffer 0.4.8 不支持 iOS
（cg 后端只匹配 `RawWindowHandle::MacOS`）；Windows 上 `cargo check --target aarch64-apple-ios`
在精简 feature 下全依赖树已通过（2026-10 实测）。

- [ ] 新建 `huiyu-gui-platform-ios` 成员；门面 `ios` feature 由空占位接为 `dep`
- [ ] 像素提交层：`CAMetalLayer`（objc2-metal）自建 surface，替换 softbuffer 职责
- [ ] `objc2` AppDelegate + `UIApplicationMain` 入口；产物 staticlib（`.a`），禁动态加载
- [ ] example 的 target cfg 块补 ios 分支（现状：ios 会误入桌面全特性块，`rfd` 等编译失败）
- [ ] Windows 侧完成全部 Rust 代码开发与 check 验证
- [ ] macOS（借调机或 GitHub Actions runner）：链接 → 模拟器运行 → 真机 → 签名归档 `.ipa`

**验收**：iOS 模拟器内 launcher 启动页可交互；真机 TestFlight 分发一轮。
（阶段边界：当前无 Mac 环境下，以全部 Rust 代码 Windows `cargo check` 通过 + Mac 侧打包脚本/壳工程模板交付为阶段验收。）

## M1.5 · 触摸事件接通（P0，bug —— 触摸/点击无反应）

根因已定位（源码核实）：平台成员事件桥只接鼠标事件（`CursorMoved`/`MouseInput`），
而触屏设备 winit 只派发 `WindowEvent::Touch`，触摸全被丢弃（画面正常渲染、交互全部无效）。

- [ ] `huiyu-gui-platform-android/src/handler.rs`：补 `WindowEvent::Touch` 分支合成鼠标语义——
      Down → 更新坐标（物理像素按 scale_factor 转逻辑，与 CursorMoved 同款处理）+ `MousePressed`/`MouseClick`；
      Moved → `MouseMove`；Up/Cancel → `MouseRelease`
- [ ] `huiyu-gui-platform-web/src/handler.rs`：同源缺口，手机浏览器一并补 Touch 映射（桌面浏览器行为不变）
- [ ] 联动验证：ScrollView / List 触摸滚动与拖拽手势依赖本接通

**验收**：Android 真机点击 launcher 卡片可进入示例页、滚动正常；手机浏览器同样可交互。

## M2 · 平台能力补齐（P1）

- [ ] Web：`sys-clipboard`（Clipboard API）
- [ ] Android：`sys-clipboard`、`sys-audio`（cpal/AAudio 通路验证）
- [ ] 文件选择跨平台（现为仅桌面的 rfd，三端统一）：
      - 统一抽象：`open_native` 选择结果改为「虚拟路径 + 文件字节」——选中字节注册进动态资源表
        （复用 `EmbeddedAssetProvider` 式 map），框架内按路径读取的链路（richtext 插图 / Upload 缩略图）
        三端不变；桌面仍返回真实路径（零回归）
      - Web：File System Access API（`showOpenFilePicker`）优先，不支持的浏览器回退
        `<input type=file>`；经 `wasm-bindgen-futures` 取 File → `arrayBuffer` 得字节（浏览器拿不到真实路径，虚拟路径替代）
      - Android：经 `android-activity` 的 `activity().call_with` 发 SAF `ACTION_OPEN_DOCUMENT` Intent，
        `on_result` 回调收 content URI → `ContentResolver` 读字节注册虚拟路径
- [ ] Upload 组件跨平台接线：`upload.rs` 的 `open_image_picker` 现直接调 `rfd::FileDialog`
      （Web/Android 无此 feature，仅提示「当前平台不支持本地图片选择」）；改调上述统一抽象，
      缩略图经字节/虚拟路径载入。**验收**：Web 与 Android 上 Upload 可选图并显示缩略图
- [ ] Android 发布形态：AAB + release 签名（现状仅 debug APK）；targetSdk 跟进 Google Play 要求
- [ ] 构建管线优化（二次打包不重复下载依赖）：
      - Gradle：`huiyu-gui-example/android/settings.gradle` repositories 前置国内镜像
        （腾讯云/阿里云 maven 代理）；`GRADLE_USER_HOME` 固定到仓外持久目录（现状每次干净下载 AGP 及传递依赖）
      - cargo：registry 镜像源（rsproxy.cn）写入可共享建议配置（换机/新克隆场景）
      - 流程脚本化：`scripts/build_android.ps1` 入仓（.so 编译 → jniLibs 拷贝 → gradle assembleDebug 一键），
        路径从环境变量/`local.properties` 发现而非硬编码；`.cargo/config.toml` 去除本机绝对路径
      - **验收**：二次打包零外网依赖（断网或仅镜像可达时能出 APK）
- [ ] 桌面：硬件加速渲染评估（纯软渲在大画布/高帧率场景的瓶颈实测数据先行，再决策）

**验收**：三端 `sys-*` 能力矩阵表无空洞或有明确「不支持」结论记录。

## M2.5 · 组件体验与主题（P1）

- [ ] Tab 组件样式优化：选中态/悬停/指示条与主题色联动，视觉细节对齐原生控件观感
- [ ] 日历统一为点击后弹出：现状两脉——`Calendar` 是常驻内嵌面板（无 Overlay），
      `DatePicker` 已是输入框 + Overlay 弹出；日期选择统一收敛到「点击后弹出」交互形态
- [ ] 日历增加首尾范围模式（range selection）：选起始/结束日、区间高亮、范围值随事件派发；
      DSL 增加 range 属性开关（`calendar.rs` 已有「日期范围高亮」底层，在此之上成对选择交互）
- [ ] 内置三主题完整重写 + 全组件示例工程：
      - 重写 `theme.rs` 内置 light / gray / dark_gray 三主题（`light_theme`/`gray_theme`/`dark_gray_theme`），
        按统一设计规范重建色阶与语义色角色，覆盖全部组件的主题字段
      - 新建涵盖 50+ 全部组件的示例 app（按组件分类分页的 gallery，含真实渲染用例），
        作为三主题的验收载体
      - **验收**：全组件工程下三主题切换无组件缺色/错位；launcher 入口可达

## M3 · 渲染与文本（P1）

- [ ] 逐字形颜色合成：子像素路径由「整幅单色着色」升级为 per-glyph 混合
      （彩色 emoji / 富文本混色；现状 `GlyphJob` 已不携带 color，重引入时一并做对）
- [ ] 字体子集化工具链：Web/Android 内嵌完整 `msyh.ttc`（约 19MB）→ 按实际字符裁剪，包体目标 -80%
- [ ] wasm 产物体积优化：wasm-opt 开启前置条件（custom section 兼容性）验证

**验收**：emoji 混排渲染正确；Web/Android 包体较基线下降 ≥50%。

## M4 · 工程质量（P2）

- [ ] CI 矩阵：host + `wasm32-unknown-unknown` + `aarch64-linux-android`（build）；
      macOS runner 补 `aarch64-apple-ios`（check）
- [ ] 组件级回归测试：渲染快照 + DSL 解析用例（词法器已有单测先例 `color_8_hex_alpha_single_token`）
- [ ] crates.io 发布：LICENSE 补齐 → `cargo package` 预检 → 拓扑序发布（ReadMe §10.5）

**验收**：主干 push 触发全矩阵绿；`huiyu-gui = "0.1"` 可从 crates.io 安装。

## M5 · 生态（P3，远期）

- [ ] 组件文档站点化（现 `huiyu-gui/documents/` 离线 Markdown → 可检索站点）
- [ ] `.ui` 可视化设计器（所见即所得生成 DSL，反解现有 `.ui` 全集为前提）
- [ ] 图表等高级组件持续扩充（对照 `assets/ac/` 示例覆盖面）

---

## 维护规则

1. 完成项移入「已完成基线」表并附依据（实测/链接）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因。
