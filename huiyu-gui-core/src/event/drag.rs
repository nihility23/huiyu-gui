//! 拖拽（DnD）基座核心状态机 —— 。
//!
//! 本模块只提供**纯逻辑**的拖拽会话协调器 [`DragCoordinator`]：把「按下 → 移动 → 抬起 / 取消」
//! 的原始鼠标序列转译为 `@dragstart / @dragover / @drop / @dragend` 事件族语义，内置**起拖阈值**
//! （按下后需移动越过 [`DRAG_THRESHOLD_PX`] 才判定为拖，杜绝慢点 / 微抖误触发）与 **Escape /
//! 移出窗口取消**收尾。无渲染 / 无 widget 依赖，便于独立单测钉死事件时序（A1 验收）。
//!
//! 后续增量：
//! - **A2** 由 `WidgetRegistry` 的按下 / 移动 / 抬起链持有并驱动本协调器，叠加命中落点、幽灵影像、
//!   边缘自动滚动（Overlay 绘制）；
//! - **A3** 组件经 DSL `draggable` / `drop-target` 声明「谁是拖拽源 / 谁是落点」，协调器只认调用方
//!   传入的 `on_press`（源）与 `on_release(over_target)`（是否命中落点）布尔结果，本身不做命中判定。
//!
//! 坐标约定：一律窗口逻辑像素**绝对坐标**，与既有事件派发链路一致（value="x,y"）。

use crate::event::{Event, EventType};

/// 起拖阈值（逻辑像素）：按下后需移动**严格大于**该距离才判定为拖拽。
///
/// 取 ~4px 与主流桌面（Windows/macOS 系统拖拽阈值、IntelliJ）经验一致：小于它视为点击抖动，
/// 不进入拖拽；恰好等于阈值不起拖（边界单测钉死），避免「按下即拖」的过敏手感。
pub const DRAG_THRESHOLD_PX: f32 = 4.0;

/// 拖拽会话阶段。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragPhase {
    /// 空闲：无按下。
    #[default]
    Idle,
    /// 已按下、尚未越过阈值（待定——可能是普通点击）。
    Pending,
    /// 已越过阈值，拖拽进行中。
    Active,
}

/// 拖拽协调器：把原始鼠标序列转译为 DnD 事件族。
///
/// 用法（A2 接入时）：按下命中**可拖拽源**时 [`on_press`](Self::on_press)；每次移动喂
/// [`on_move`](Self::on_move)（可能返回 `DragStart` 或 `DragOver`）；抬起时先由调用方判定落点命中，
/// 喂 [`on_release`](Self::on_release)（返回 `Drop` / `DragEnd` / `None`）；Escape 或光标移出窗口喂
/// [`on_cancel`](Self::on_cancel)。所有收尾路径均复位回 [`DragPhase::Idle`]。
#[derive(Clone, Debug, Default)]
pub struct DragCoordinator {
    phase: DragPhase,
    /// 按下原点（起拖阈值判据 + 取消时收尾坐标）。
    origin: (f32, f32),
    /// 拖拽源 widget id（Pending 即按下命中者），作为事件的 `widget_id` 路由回调查找键。
    source_id: Option<u64>,
    /// 拖拽源携带的行 / 项索引（A3 行拖拽时由源组件填入，随事件透传）。
    item_index: Option<usize>,
    /// 拖拽源携带的项数据文本（同上）。
    item_data: Option<String>,
}

impl DragCoordinator {
    /// 新建空闲协调器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前阶段。
    pub fn phase(&self) -> DragPhase {
        self.phase
    }

    /// 是否处于拖拽进行中（越过阈值后）。
    pub fn is_active(&self) -> bool {
        self.phase == DragPhase::Active
    }

    /// 是否处于按下待定（未越阈值）。
    pub fn is_pending(&self) -> bool {
        self.phase == DragPhase::Pending
    }

    /// 拖拽源 widget id。
    pub fn source_id(&self) -> Option<u64> {
        self.source_id
    }

    /// 按下原点。
    pub fn origin(&self) -> (f32, f32) {
        self.origin
    }

    /// 起拖源行 / 项索引（A3 行级拖拽按下时填入）；无行级概念或非拖拽期为 `None`。
    ///
    /// 协调器在 `on_release` 内即复位载荷，注册表需在抬起前读取本值以驱动
    ///  的「同源自动重排/分屏」落地。
    pub fn item_index(&self) -> Option<usize> {
        self.item_index
    }

    /// 按下命中可拖拽源：进入 [`DragPhase::Pending`]，记录原点与源 id。
    pub fn on_press(&mut self, x: f32, y: f32, source_id: u64) {
        self.on_press_with_item(x, y, source_id, None, None);
    }

    /// [`on_press`](Self::on_press) 的带载荷变体：额外记录源行 / 项索引与数据文本（A3 行拖拽用），
    /// 后续每个拖拽事件都会透传它们。
    pub fn on_press_with_item(
        &mut self,
        x: f32,
        y: f32,
        source_id: u64,
        item_index: Option<usize>,
        item_data: Option<String>,
    ) {
        self.phase = DragPhase::Pending;
        self.origin = (x, y);
        self.source_id = Some(source_id);
        self.item_index = item_index;
        self.item_data = item_data;
    }

    /// 移动：返回本次应派发的 DnD 事件（0 或 1 个）。
    ///
    /// - [`DragPhase::Pending`] 且位移**严格越过**阈值 → 转 [`DragPhase::Active`]，派发 [`EventType::DragStart`]；
    /// - [`DragPhase::Active`] → 派发 [`EventType::DragOver`]；
    /// - [`DragPhase::Idle`] / 未越阈值的 Pending → 不派发（`None`）。
    pub fn on_move(&mut self, x: f32, y: f32) -> Option<Event> {
        match self.phase {
            DragPhase::Idle => None,
            DragPhase::Pending => {
                if distance(self.origin, (x, y)) > DRAG_THRESHOLD_PX {
                    self.phase = DragPhase::Active;
                    Some(self.build(EventType::DragStart, x, y))
                } else {
                    None
                }
            }
            DragPhase::Active => Some(self.build(EventType::DragOver, x, y)),
        }
    }

    /// 抬起：仅当处于 [`DragPhase::Active`] 才产出事件——`over_target` 为真（命中合法落点）派发
    /// [`EventType::Drop`]，否则派发 [`EventType::DragEnd`]。非 Active 视作普通点击（返回 `None`，
    /// 交由既有 click 逻辑处理）。无论结果均复位回 [`DragPhase::Idle`]。
    pub fn on_release(&mut self, x: f32, y: f32, over_target: bool) -> Option<Event> {
        let ev = if self.phase == DragPhase::Active {
            let ty = if over_target { EventType::Drop } else { EventType::DragEnd };
            Some(self.build(ty, x, y))
        } else {
            None
        };
        self.reset();
        ev
    }

    /// 取消（Escape / 移出窗口）：仅当处于 [`DragPhase::Active`] 才派发 [`EventType::DragEnd`]
    /// （收尾坐标取按下原点）；无论结果均复位。
    pub fn on_cancel(&mut self) -> Option<Event> {
        let ev = if self.phase == DragPhase::Active {
            Some(self.build(EventType::DragEnd, self.origin.0, self.origin.1))
        } else {
            None
        };
        self.reset();
        ev
    }

    /// 复位到空闲态，清除源与载荷。
    pub fn reset(&mut self) {
        self.phase = DragPhase::Idle;
        self.source_id = None;
        self.item_index = None;
        self.item_data = None;
    }

    /// 构造一个拖拽事件：`widget_id` = 源 id，value="x,y"，透传 item 载荷。
    ///
    /// 源行索引同时写入 `source_index`（与 `item_index` 同值起步）：注册表随后会把
    /// `item_index` 改写为**落点插入位**，而 `source_index` 始终保持为起拖源索引，
    /// 使回调侧能同时拿到 from / to。
    fn build(&self, ty: EventType, x: f32, y: f32) -> Event {
        let mut e = Event::new(ty, self.source_id.unwrap_or(0))
            .with_value(format!("{:.1},{:.1}", x, y));
        if let Some(idx) = self.item_index {
            e = e.with_item_index(idx).with_source_index(idx);
        }
        if let Some(data) = &self.item_data {
            e = e.with_item_data(data.clone());
        }
        e
    }
}

/// 两点欧氏距离。
fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
include!("../../core_tests/event/drag.rs");
