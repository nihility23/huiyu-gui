# Loader 动态装载

## 概述

`Loader` 是一个**运行期**按需实例化子树的中转容器：它自己不绘制任何东西，只在装载条件成立时
把一段独立的 `.ui` 片段读出来、解析好、挂进自己的子节点，条件不成立时把整棵子树反向撤掉。

```qml
Loader {
    source: "ui/part/header.ui"     # 片段路径（也可写成 {{pagePath}}，随模型换源）
    active: {{show_header}}         # 装载开关（缺省 true）
    as: "header"                    # 命名句柄（仅供反查/文档，不是作用域、不是对象池）
    on-loaded: "on_header_loaded"   # 装载完成回调（沿用 #[callback]，不新造事件类型）
    on-unloaded: "on_header_unloaded"
}
```

装载前那块界面**不建 widget、不进布局的渲染内容、不请求片段资源**；但 Loader 自身仍按声明尺寸
**占位**（见下文「占位与布局」）——它是「等它加载」的空位，不是「凭空少一块」。

## 与 `Include` / `Repeater` / 条件分支的分工

四者都保留，不是重复建设：

| 能力 | 时机 | 可否撤下 | 由什么决定 | 典型用途 |
|------|------|----------|------------|----------|
| `Include` | **解析期**纯文本内联（`#[view]` 宏烤入时展开） | 否 | 写在 DSL 里就永远在 | 同一份页头/页脚抄在很多页里 |
| `Loader` | **运行期**装载 / 卸载，可异步 | 是 | `active` + `source` | 这页现在要不要、挂哪一块界面 |
| `Repeater` | 运行期按**数据条数**展开委托 | 随数据增删 | 绑定的 `Vec` 字段长度 | N 行同构列表项 |
| `if` / `else if` 条件分支 | 构建期折叠为 `hidden` | 随条件显隐 | 条件表达式 | 兄弟互斥的几块固定界面 |

> `Loader` 与条件分支复用**同一个求值出口**（M25 的 `interp::eval`），但两者正交：
> 条件分支是「早就建好的兄弟块只显其一」，`Loader` 是「子树根本不存在，要了才现建」。

## 代码演示

### 按需装载（随布尔字段）

```qml
VLayout {
    width: match_parent
    height: match_parent
    Label { text: "常驻标题" }
    Loader {
        id: "detail_loader"
        source: "ui/part/detail.ui"
        active: {{show_detail}}
        on-loaded: "on_detail_loaded"
        on-unloaded: "on_detail_unloaded"
        width: match_parent
        height: 200px
    }
}
```

`show_detail` 翻真 ⇒ 读 `ui/part/detail.ui` → 解析 → 挂进 `detail_loader` 的 children → 重排重建；
翻假 ⇒ 清空 children 并把这批件从控件注册表、绑定表里摘干净。

### 换源（同一块位置挂不同片段）

```qml
Loader {
    source: {{tab == 1 ? "ui/part/tab_a.ui" : "ui/part/tab_b.ui"}}
    active: true
    as: "tab_body"
}
```

`source` 支持 `{{}}` 绑定：字面路径、纯字段名（`source: {{pagePath}}`）、含运算符的表达式都可以。
带引号写 `source: "{{pagePath}}"` 同样按绑定看——DSL 约定双引号串内不做插值，
「加个引号就静默失效」是不合理的，两种写法必须同判。

### 片段文件本身

片段就是一份普通 `.ui`，走的是**和宿主完全相同**的解析链（themes、自定义组件展开、
`Include` 内联、属性绑定登记全在里头）：

```qml
# ui/part/detail.ui
VLayout {
    width: match_parent
    Label { text: {{detail_title}} font-size: 18px }
    Button { text: "提交" @click: "submit_detail" }
}
```

- 片段只有一个 `Window` 根时取其**子节点**挂上（装载的是页面片段，不是独立窗口，
  把 `Window` 本体挂进树会凭空多一层根容器）；裸 `Label`、`VLayout`、多根并列都原样接受。
- 片段里的 `@click: "submit_detail"` 登记进**宿主视图**的回调路由表，与手写在宿主里等价。
- 片段里的 `{{detail_title}}` 取的是**宿主视图模型**的字段——`Loader` 不引入作用域隔离。

## Loader 属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| source | 片段路径；可写 `{{}}` 绑定随模型换源 | string / binding | 任意 `.ui` 资源路径 | —（缺则保持空白并告警一次） |
| active | 装载开关；可写 `{{}}` 绑定 | bool / binding | `true` / `false` / `{{flag}}` / `{{rows > 0}}` | `true` |
| as | 命名句柄，仅用于反查与日志点名 | string | 任意标识串 | — |
| on-loaded | 装载完成回调名 | string | 宿主 `#[callback]` 方法名 | — |
| on-unloaded | 卸载回调名 | string | 宿主 `#[callback]` 方法名 | — |
| id | DSL 字符串 id | string | — | — |

布局与样式属性（`width` / `height` / `margin` / `padding` 等）由泛化通路消费，与普通容器一致。
片段建议以单个 `VLayout` / `HLayout` 为根：Loader 是非布局容器（与 `ScrollView` / `Dialog` 同族），
多根并列时它们按父容器的流式方向排布。

## 装载与卸载语义

- **容器式挂载**：装载 = 把解析好的片段节点整体写进 Loader **自身**的 `children`，
  卸载 = `children.clear()`。于是子树的建件、绑定登记、事件派发全部沿用工厂主递归的既有通路，
  不存在任何专用旁路——旁路正是「改一处漏一处」的形态。
- **幂等**：同一个 `source` 已经挂上 ⇒ 后续每轮回调重评都不重读盘、不重挂、不重派回调。
  接线点（回调收尾）每轮都会跑一次 `sync_loaders`，这条幂等是成本底线。
- **id 复用与换发**：卸载后再挂回同一份片段**保留原 id**（按 id 登记的事件回调、聚焦、
  增量脏件才不会整批错位）；同一片段被两条 Loader 同时挂上时会撞宿主 id ⇒ 第二份**统一换发**，
  两份内容互不重叠。
- **边沿回调**：`on-loaded` / `on-unloaded` 只在真正的出现/消失边沿派发一次。
  **换源只派 `on-loaded`、不派 `on-unloaded`** —— 这两个回调描述的是「这块界面出现/消失了」，
  换源期间界面一直都在，硬派一对会让业务误以为整块被撤过。
  事件类型取既有的 `VisibleChange`、`widget_id` 为 Loader 自身 id，**不新造事件类型**。

## 占位与布局（装载前后）

`Loader` 既不在 `locate::is_floating_component` 里（参与父容器流式排布），也不走 `hidden: true`
表达「未装载」——`hidden` 的口径是「零尺寸 + 空 children ⇒ 兄弟自动补位」，与「留白等它加载」正好相反。

| 状态 | 布局表现 |
|------|----------|
| 未装载（`active` 为假 / 装载失败 / 空 `source`） | 按**声明宽高**占位；未声明宽高时按容器内容兜底高度（children 为空 ⇒ 50px 档） |
| 已装载 | 同一区域由子件填满；`height: wrap_content` 时按片段内容估算（locate 把 Loader 当容器认账） |

## 异步与同步回落

有任务调度平台的端（桌面 / Android / iOS）把「读片段字节 + 解析」放到后台段，结果经
`UiMessage::LoaderLoaded` 回投 UI 泵，**挂载一律在主线程**；无调度处（Web 单线程、无头测试）
就地同步执行一次，行为等价、不分两套语义。

- 装载期间**绝不**持有 `VIEW_REGISTRY` 读锁，也不 await 视图锁；
  锁序恒为 `VIEW_REGISTRY(短读) → view_ref(求值, 放开) → 后台读片段 → VIEW_REGISTRY(短写)`。
- 回投落地只认两条：「还在不在期待」（在途登记的来源串是否就是这一份）与「同源是否已挂上」。
  回调期间模型又变了几轮都不要紧——迟到的结果要么照挂、随后被最新模型收敛，要么整包作废。

## 失败与诊断

全部诊断走**进程级去重**告警（同一个键只报一次，避免坏 `source` 每轮回调刷屏）：

| 情形 | 行为 |
|------|------|
| 片段文件不存在 / 读盘失败 | `warn` 一次 + 落一条失败账，占位保留，**不 panic**；同一个坏源不再重试读盘，**换源才会再试** |
| 片段解析后没有任何可视节点 | 同上（空文件、整体被注释都归这一类） |
| 没写 `source` | 建件期告警一次，装载区保持空白（要常态不装载请显式写 `active: false`） |
| `source` 求值为空串 | 告警一次并保持现状——空串是「没配置」，不是「装载失败」，已挂内容不受影响 |
| `active` / `source` 求值失败（字段名写错、表达式语法错） | **冻结**在上一轮的装载态，绝不按空串猜一个值把已挂的界面收掉 |
| 片段互相指回（自引用装载链） | 祖先链命中同一份来源即拒绝挂载并告警；另有 `MAX_LOADER_DEPTH = 8` 兜底 |
| `on-loaded` / `on-unloaded` 写成表达式或数字 | 建件期告警一次：二者必须是带引号的 `#[callback]` 方法名字符串 |

## 验收判据

判据 1-3、5 与循环防护均为 `huiyu-gui-core` 的无头断言（走生产同一入口：
`register_view_with_components_and_view_ref` 建视图 + `sync_loaders(rebuild: true)` 落地），
位于 `widget_factory::loader_criteria_tests`：

| 判据 | 用例 |
|------|------|
| 1 未激活 ⇒ 不建件、不留账，但仍按声明尺寸占位 | `criterion1_inactive_loader_builds_nothing_but_keeps_its_box` |
| 2 反复装卸 1000 轮 ⇒ 绑定表 / 布局表 / 控件注册表逐字段回到基线（泄漏判据） | `criterion2_a_thousand_toggle_cycles_leave_no_residue` |
| 3 激活后片段内绑定照常生效 / 两份同源片段 id 互不重叠 | `criterion3_activation_mounts_fragment_and_its_bindings_take_effect`、`criterion3_same_fragment_in_two_loaders_gets_disjoint_ids` |
| 5 缺文件只落一条失败账、不 panic、换源才重试 | `criterion5_missing_fragment_fails_once_and_recovers_on_source_change` |
| L5 回调只在边沿派发 | `criterion_l5_callbacks_fire_on_edges_only` |
| 自引用片段链被拦停 | `self_referencing_fragment_chain_is_stopped` |

声明抽取、绑定三形态（裸字段 / `{{表达式}}` / 模板）、祖先链与深度记账的纯逻辑单测在
`component::widget::loader::tests`。判据 4（装载期间 UI 帧不阻塞，`HYGUI_PERF=1` 下 `callback=`
无长尾）属真机项，读数记入 Roadmap。

## 边界与不做

- 不做对象池、不做虚拟内存式伪装：`as` 只是一个命名句柄。
- 不做子树热重载（既有 `.ui` 热重载通道已覆盖）。
- 不做 QML 匿名 `Component` 原型——本框架里 **DSL 文件即原型**。
- 不做装载作用域隔离：片段读的是宿主视图模型的字段（与 `Include` 同一口径）。

## 相关组件

- [Include 引入](include.md)
- [重复器 repeater](repeater.md)
- [条件分支指令](conditional_branch.md)
- [表达式绑定](binding_expression.md)
- [容器 container](container.md)
