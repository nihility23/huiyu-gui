# 自定义组件 custom_component

> M22：无需在 core 工厂 `match` 臂逐个 case，也能让新 tag 进 DSL。两条通道对标 QML 的两种自定义组件方式，
> 全部 API 以 `huiyu-gui-core/src/ui/component_registry.rs`、`huiyu-gui-core/src/ui/custom_widget.rs`、
> `huiyu-gui-core/src/catalog.rs` 源码为准。完整示例：`huiyu-gui-example/assets/ui/ac/custom_component.ui`
> + `huiyu-gui-example/src/view/custom_component.rs`（启动中心 →「自定义组件」卡片）。

## 总览

| | A 通道 · DSL 声明式 | B 通道 · 源码实现式 |
|---|---|---|
| 对标 | QML「写一个 MyThing.qml」 | QML「C++ 注册 QML_ELEMENT」 |
| 定义 | `.ui` 顶层 `Component { name: "X" ... }` 块 | Rust `impl Widget + CustomWidget` + 工厂函数 |
| 生效机制 | **解析期提取注册 → 布局前展开**为内置子树克隆 | 工厂 `create_widget_inner` 的 `_` 分支命中注册表 |
| 渲染/布局/事件 | 全部由模板内**内置组件**承担，零新代码 | 组件自身 `render`/`set_attr` 全手写 |
| 同名优先级 | 内置 > **A 模板** > B 工厂 | 见「冲突规则」 |

## A 通道：DSL `Component { }` 模板

### 定义与使用

```dsl
# 顶层定义块：解析期被提取注册，本身不进布局（定义与使用不分先后、可同文件）
Component {
    name: "ScoreCard"     # 注册名 = 使用处的 tag（必填；命中内置 tag/别名则整块忽略并 warn）
    title: "总分"          # 以下均为「形参 + 默认值」（声明即默认）
    score: 0
    accent: #409EFF

    VLayout {             # 定义体 = 一棵普通内置组件子树
        width: match_parent
        height: wrap_content
        space: 6px
        padding: 14px
        Label { text: {{title}} font-size: 15px color: #1f2329 }
        Label { text: {{score}} font-size: 26px color: {{accent}} }
        Button { text: "悬停" :hover { background-color: {{accent}} } }   # 伪类内形参同样替换
    }
}

# 使用处：直接当 tag 写，属性即实参
ScoreCard { width: 240px title: "动态分数" score: {{score}} accent: #E6A23C }
ScoreCard { width: 240px }                     # 全用默认形参
```

### 属性（形参）声明

- **声明**：定义块顶层除 `name` 元键外的每个属性即「形参名 + 默认值」（D4 声明即默认），命名
  建议同内置属性走 kebab（如 `max-score`）；默认值支持字符串/数值(带单位)/颜色/布尔全部字面态。
- **传入**：使用处对同名键赋值即实参，两种形态——字面值（确定性替换）或 `{{view字段}}`
  （运行期绑定，仅**整值插值**可透传，模板内该槽位继续由 View 驱动）。
- **消费**：定义体内写 `{{形参名}}` 占位，位置不限——普通属性、伪类块（`:hover`/`:clicked`/
  `:pressed`/`:active`）内同样替换；反引号模板串内逐 `{{token}}` 文本替换（实参为运行期绑定时
  槽位原样保留，即上文 ⚠️ 边界）。
- **两级查找**：`{{x}}` 先查形参表——命中则展开期字面替换；未命中原样保留，交宿主 View 字段
  运行期绑定兜底。同一属性里两种槽位可混用：

```dsl
Component {
    name: "StatBox"  label: "总分"  accent: #409EFF
    Label { text: `{{label}}：{{score}}` color: {{accent}} }   # label=形参，score=宿主 View 字段
}
```

### 回调（`@event`）声明

全声明式通道没有 QML 的 `signal`（自定义事件带载荷对外发射），回调统一是「handler 名字符串 →
宿主 View 的 `#[callback]` 方法」，事件名限 `EventType::from_str` 有效集（`click`/`change`/
`input`/`focus`/`blur`/`keydown`/… 全集见事件文档）。接线三种，可同时使用：

1. **模板体内接线**（组件内部行为，对外零感知）：在定义体的内置元素上直接写
   `@event: "handler"`。展开后该属性随子树落进实例内部节点（新换发 id），绑定采集在
   **使用处所在 View** 的上下文里注册——handler 必须是每个使用该组件的 View 都有的 `#[callback]`
   方法名。⚠️ 同模板多实例都路由到同名 handler，回调内区分不了是哪个实例（内部 id 不对外）。
2. **回调形参**（推荐，对标 QML `onClicked` 赋值）：把 handler 名做成形参——定义块声明
   `onTap: ""`，体内写 `Button { @click: {{onTap}} }`，使用处 `MyThing { onTap: "score_up" }`。
   `@` 前缀属性与普通属性一样参与形参替换（门禁⑬钉死），各实例各接各的回调；未传的实例落
   默认空串——空 handler 名命不中任何 `#[callback]` 方法，等效未接线，天然充当可选回调。
3. **使用处组件级接线**：直接在 tag 上写 `@click: "handler"`——`@event` 属非形参属性，与
   `id`/`width` 一同**透传插回实例根**（门禁⑭），与把事件写在那个根元素上完全等效：根为
   可交互元素（如 Button）即整组件可点；根为布局容器时按该容器自身的事件语义生效。

```dsl
Component {
    name: "ScoreCard"
    title: "总分"  score: 0  onTap: ""          # onTap = 回调形参，默认可选
    VLayout {
        Label { text: {{title}} }
        Button { text: "查看" @click: {{onTap}} }   # 形参槽位收 handler 名
    }
}
ScoreCard { title: "甲" onTap: "open_detail" }       # 实例 1 → View 的 open_detail
ScoreCard { title: "乙" }                            # 实例 2 → 未接线，点「查看」无副作用
```

值回推不走回调——运行期数据流由 `{{}}` 绑定（View 字段 → 形参实参透传）承担；命令式访问走
使用处 `id` + `with_widget_by_id`（对外契约以使用处写的 `id` 为准，模板内部 id 不对外）。

### 展开语义（源码 `expand_custom_components`，必须发生在 `locate()` 之前）

- **克隆内联**：使用点被替换为定义体克隆，形参 `{{slot}}` 就地替换为实参——展开产物全是普通内置
  子树，布局/事件/绑定/增量渲染/`update_region` 局部重建全套机制**零改动**识别它。
- **形参两级查找**：属性值整体 `{{k}}` 命中形参表 → 字面替换；未命中 → 原样保留交运行期 View 字段绑定。
- **运行期绑定透传**：实参本身是 `{{field}}`（如 `score: {{score}}`）时透传回 Interpolation，
  模板内该属性继续由 View 驱动（示例页按钮 ±10 即由此联动）。
  ⚠️ 边界：透传仅对**整值插值**成立；反引号混合模板串（`` `总分 {{score}} 分` ``）内的槽位若传
  运行期绑定实参，`{{score}}` 原样保留按**槽位名**参与运行期查找——请让槽位名与 View 字段名一致。
- **透传属性**：使用处的非形参属性（`id/width/height/@click` 等）插回实例根，令实例继承使用点写定的
  尺寸与事件；形参同名键则按形参消费。
- **多根定义体**：定义体有 ≥2 个顶层子节点时自动包一层 `VLayout`（默认 match_parent，可被透传覆盖）；
  定义体为空则使用处丢弃并 warn。
- **嵌套复合**：模板内可再用其它自定义 tag（含自身间接引用），递归展开，深度守卫 64 层，超限 warn 停止。
- **id 换发**：每次实例化对整棵实例子树**统一换发进程级全新 id**（`Component::assign_new_ids`），
  两次展开的 id 集合必不相交——同模板多实例天然不冲突。对外契约以**使用处写的 `id`** 为准
  （透传到实例根），模板内部 id 不对外。

### Rust 侧显式注册（跨文件复用的二期入口，本一期已留 API）

```rust
use huiyu_gui::core::ui::component_registry::{register_component_def, ComponentDef};
register_component_def(ComponentDef {
    name: "ScoreCard".into(),
    template: /* 解析产物 Component */,
    params: /* 形参默认值表 */,
});
```

## B 通道：Rust 源码组件 + 工厂注册

### 最小实现（必填面 = `Widget` 的 7 个方法；示例 `GaugeWidget`）

```rust
use huiyu_gui::core::component::widget::widget_trait::{Widget, widget_common_attr};
use huiyu_gui::core::ui::custom_widget::{CustomWidget, CustomWidgetFactory};

pub struct GaugeWidget { /* x,y,w,h,value,max,color（dsl_id 可选，见下） */ }

impl Widget for GaugeWidget {
    fn render(&self, render: &mut dyn Render) { /* 自绘：Rectangle/Text + DrawAttr */ }
    fn set_position(&mut self, x: f32, y: f32) { /*..*/ }
    fn set_size(&mut self, width: f32, height: f32) { /*..*/ }
    fn get_position(&self) -> (f32, f32) { /*..*/ }
    fn get_size(&self) -> (f32, f32) { /*..*/ }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    // 可选覆写（按需）：
    fn set_attr(&mut self, name: &str, value: &str) {
        // 运行期 {{}} 绑定重放入口：模型变化后框架按属性名回投字符串值
        match name {
            "value" => self.value = parse(value),
            _ => widget_common_attr(self, name, value),   // 公共 width/height 几何兜底
        }
    }
    fn dsl_id(&self) -> &str { &self.dsl }               // 可选：仅为 dsl_id() 自述/兼容路径；按 id 寻址不依赖它
    fn set_dsl_id(&mut self, id: &str) { self.dsl = id.into(); }
}

impl CustomWidget for GaugeWidget {}   // 标记 trait：零必填方法，与 Widget 叠加
```

### 工厂与注册（时机：应用装配期 `configure()`，启动页解析之前）

```rust
fn gauge_factory(c: &Component, layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    // 自读「静态属性」初值（B3 辅助，返回 Option，未写返回 None）：
    let mut g = GaugeWidget::default();
    // ⚠️ 几何必须工厂自己从 layout 应用（框架外壳不设）：否则组件停在 (0,0) 零尺寸、实机看不见
    g.set_position(layout.x, layout.y);
    g.set_size(layout.width, layout.height);
    g.value = get_attr_float(c, "value").unwrap_or(0.0);
    g.max   = get_attr_float(c, "max").unwrap_or(100.0);
    if let Some(col) = get_attr_color(c, "color") { g.bar_color = col; }
    Some(Box::new(g))            // 返回 None = 本实例放弃创建（记 debug，节点跳过）
}

describe_custom_widget("Gauge", &["value", "max", "color"]);   // 属性元数据 → 进设计器目录（可选，建议）
register_custom_widget("Gauge", gauge_factory);                // 注册；同名覆盖返回 true 并 warn
```

- 工厂签名 `fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>`；经 trait upcasting
  直接进 `WidgetPtr` 管线，与内置组件同形态。
- **几何不在免费项内**：`create_widget` 外壳只收口 `hidden` 与 `set_dsl_id`，**不调 `set_position`/`set_size`**；
  内置臂在各自构造函数里吃 `layout`，B 通道工厂必须同样自取（已上无头门禁钉死）。
- **外壳语义免费生效**（`create_widget` 统一收口，早于/后于 `_` 分支）：`hidden: true` 整子树不创建；
  使用处 `id` 自动回填 `set_dsl_id`。主注册表内按 `id` 寻址由构建期 `WidgetRegistry::register_dsl_id`
  索引承担（任何 tag 只要写了 `id:` 即可命中）；宿主内部件（`ScrollView` 内容 / `Tab` 页 / `Splitter`
  面板 / `Dialog`、`Drawer`、`FloatLayout` 内容区）由宿主自持模板 `id:` 明细（`Widget::inner_dsl_entries`）
  承担。故 `dsl_id`/`set_dsl_id` 只是**可选**覆写：**组件放在哪里、写不写这两方法，都不影响按 id 命中**，
  它们只用于 `dsl_id()` 自述与旧路径兼容。
- 属性读取辅助全集：`get_attr_string / get_attr_float / get_attr_bool / get_attr_color /
  get_attr_color_style / get_attr_url`（`core::ui::custom_widget` 门面再导出）。
- **回调与伪类（B4①/B4③，已交付）**：组件自身覆写 `is_interactive()` 能力位 +
  `on_mouse_press`/`on_mouse_release`/`on_mouse_hover` 三个通用钩子后，在 `.ui` 里**自己**写的
  `@click: "handler"` 由注册表以本组件 id 派发回投 View 回调（按下即派发、恒消费返 `true`；
  ScrollView 内命中由容器代转）；`:hover`/`:pressed` 伪类色由工厂经
  `get_pseudo_color(component, "hover", "background-color")` 自读，框架不做通用兜底、未声明即
  `None`。活样板与门禁见示例 `GaugeWidget`（example 门禁⑪–⑬）。

### 逐帧自绘动画：`wants_tick` + `tick`

B 通道组件拿 ~30fps 节拍的唯一正规通道（不改 core 任何 `match` 臂、不自建定时器）：

```rust
// 活样板 `WaterRippleWidget`（水波纹进度球）：tick 返回 true 即被自动标脏重绘
fn wants_tick(&self) -> bool { self.wave_speed.abs() > f32::EPSILON }
fn tick(&mut self, now_ms: u64) -> bool {
    if self.wave_speed.abs() <= f32::EPSILON { return false; }
    let prev = std::mem::replace(&mut self.last_ms, now_ms);
    if prev == 0 { return true; }                       // 首帧只记基准
    let dt = now_ms.saturating_sub(prev) as f32 / 1000.0;
    self.phase = (self.phase + dt * self.wave_speed).rem_euclid(std::f32::consts::TAU);
    true                                                 // 状态变了 → 标脏 → 本帧重画
}
```

三条语义（易踩）：① `wants_tick` **只在组件入注册表时被问一次**，故静止初值要取非 0、静止与否由
`tick` 自己短接（运行期把速度从 0 改回非 0 **不会**重新入表）；② `tick` 由框架 `LoadingTick`（~30fps）
驱动，Web 平台空闲保活标志已并入该判定；③ `now_ms` 是真实毫秒时间戳，**按时间差算增量**，掉帧不失真。

## 冲突规则与告警

- **内置 tag / 别名不可覆盖**：A 定义名与 B 注册名命中 `catalog` 内置主名或别名时拒绝并 warn
  （内置优先；换肤请走 Theme）。
- **A/B 同名**：两者都可注册，但布局前展开先于工厂查表——B 工厂**不可达**（注册时 warn 提示）。
- **未知 tag**：两通道均未命中时首次使用 `warn` 一次（按名去重，`Component` 保留字跳过），
  提示检查拼写 / 定义块是否在顶层 / 工厂是否已注册；节点跳过不 panic。

## catalog 目录（C1 第二来源）

自定义组件无需登记进静态表即进设计器目录数据：

```rust
use huiyu_gui::core::catalog::{entry, custom_entries, total_registered_count};

entry("ScoreCard");        // Some(CatalogEntry { source: DslTemplate, attrs: 形参名排序 })
entry("Gauge");            // Some(CatalogEntry { source: CustomWidget, attrs: describe 声明；未声明为空 })
custom_entries();          // A ∪ B 全量（同名只出 A 一条，按主名排序）
total_registered_count();  // 内置静态 + 注册表；registered_count() 保持内置口径
```

## 限制与后续（登记于 Roadmap M22）

- 跨文件级联加载（`X.ui` 定义、`Y.ui` 使用）二期；当前仅**同一解析单元**内即扫即注。
- 混合模板串内槽位传运行期绑定实参的重命名场景见上文 ⚠️ 边界。
- 自定义 `signal`（QML 带载荷的 `signal`/`function` 语义：模板内部对外发射具名事件）**本期不做**；
  回调只有「handler 名字符串」一种契约（三种接法见上文「回调声明」节），值回推靠 `{{}}` 绑定、
  命令式访问靠使用处 `id` + `with_widget_by_id`（该 `id` 已登记进主表索引；放在容器内部也同样可命中，
  `T` 为实例本身类型即可）。
- 设计器工具箱/属性面板消费 `custom_entries()` 的交互面归 C2。

## 示例

- 启动中心 →「自定义组件」页（`custom_component.ui`）：A 通道 `ScoreCard` 双实例（一个吃运行期绑定
  实参、一个全默认）与 B 通道 `Gauge` 双实例（一个 `value: {{score}}` 绑定重放、一个静态自读）同屏，
  ±10 按钮同时驱动两侧。
- **B 通道第二例 `WaterRipple`（水波纹进度球）**：同页第三列，圆形/方形两档，属性名对齐设计器属性
  面板九栏（`progress` / `shape` / `wave-density` / `background-color` / `water-height` / `border-width` /
  `font-color` / `border-color` / `unfilled-color`，另有 `font-size` / `wave-speed` / `wave-phase` / `text`）。
  它覆写 `tick` 驱动水面持续流动，并同时验证工厂自读初值、`set_attr` 重放数值/枚举/颜色三类绑定。
  注：`Render` 只有矩形裁剪，圆形内水面靠「逐列解析求交」折返成填充带（见 `wave_band_points`）。
- 无头门禁：`huiyu-gui-core` `ui::component_registry`（14 测，含回调形参替换与使用处 `@event`
  透传两条）/ `ui::custom_widget`（6 测，含 `tick` 钩子
  由注册表驱动）/ `catalog`（3 测）；`huiyu-gui-example` `view::custom_component`（13 测，含「工厂必须
  应用 layout 几何」与默认色对齐参考面板）。
- 实机取证（`tools/drive.ps1` 截图）：水波纹球在位、随 `score` 联动升降、形状/波动开关按钮生效；
  波动关闭后经「最小化→还原」强制全量重绘帧，球体区域像素级不变（B 通道在全量与增量两条渲染
  路径下均正常绘制）。
