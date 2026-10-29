//! 设计模式视图（`ui/designer`，crate 内 `assets/ui/designer.ui`）——对齐原型屏②。
//!
//! 承载可视化画布编辑：左控件库点击追加节点、中画布实时预览（`update_region("preview_slot")` 运行期局部重建）、
//! 右对象树选中 + 属性编辑。画布状态（`design_nodes`）为视图内部态，逻辑复用 [`crate::design`] 纯函数。
//! 由工作台经 `navigate_to_view_in_place("ui/designer")` 原地进入；「返回工作区 / 首页」再原地切回。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::mouse_area::MouseArea;
use huiyu_gui::core::event::Event;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_macros::view;

use crate::canvas::DesignCanvas;
use crate::design::{self, DesignTreeNode, PaletteItem};

/// 从 MouseArea `@click`/`@mousemove` 的 `"x,y"` 局部坐标字符串解析出坐标（区域左上角为原点）。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.text();
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// 设计模式视图模型（画布编辑）。
#[view("ui/designer.ui")]
pub struct DesignerView {
    /// 组件箱条目（`{{palette}}` 绑定到左 List.data）
    pub palette: Vec<PaletteItem>,
    /// 对象树行（`{{design_tree}}` 绑定到右 Tree.data；由 design_nodes 展平）
    pub design_tree: Vec<DesignTreeNode>,
    /// 选中节点属性清单文本（`{{prop_desc}}`）
    pub prop_desc: String,
    /// 属性面板初始/占位提示（`{{prop_hint}}`）
    pub prop_hint: String,
    /// 预览插槽占位提示（`{{designer_hint}}`，画布未注入预览时展示）
    pub designer_hint: String,
    /// 底部状态栏文本（`{{status}}`）
    pub status: String,
    /// 一次性初始化帧开关（`{{init_running}}`）：构建完成后注入预览即停帧。
    pub init_running: bool,

    // ===== 内部状态（不直接绑定展示）=====
    /// 画布（M9·B1 以 A1 无损 CST 为单一权威源，叠 B4 undo/redo + B1 命中反查）。
    pub canvas: DesignCanvas,
    /// 当前选中节点路径（空=未选中；如 "0"/"0.2"）。
    pub selected_path: String,
    /// 属性名暂存（@confirm 存值，「应用属性」读取）。
    pub prop_key: String,
    /// 属性值暂存（@confirm 存值，「应用属性」读取）。
    pub prop_value: String,
    /// **B5 直接操纵**：拖拽起点（MouseArea 局部坐标）；按下时记录、拖拽时增量应用。
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    /// **B5 直接操纵**：是否处于「按下-拖拽-抬起」序列中（@mousedown 起、@mouseup 止）。
    pub drag_active: bool,
    /// **C3 实时预览运行模式**：`true`=运行态（取点覆盖层失效，预览控件可真实交互/试悬停点击态）；
    /// `false`=编辑态（覆盖层拦截鼠标，供 B1 取点选中与 B5 拖拽直操）。
    pub run_mode: bool,
    /// 运行预览按钮文案（`{{run_btn_text}}`，随模式切换）。
    pub run_btn_text: String,
}

impl DesignerView {
    /// 画布 `.ui` 落盘路径：优先 crate 内目录，回退 `target/canvas.ui`。
    fn canvas_ui_path() -> std::path::PathBuf {
        let primary = std::path::Path::new("huiyu-gui-designer/assets/ui/canvas.ui");
        if primary.parent().map(|p| p.exists()).unwrap_or(false) {
            primary.to_path_buf()
        } else {
            std::path::Path::new("target/canvas.ui").to_path_buf()
        }
    }

    /// 重建设计器派生态：展平对象树 + 刷新选中节点属性描述 + 注入预览插槽片段。
    fn rebuild_design(&mut self) {
        self.design_tree = self.canvas.flatten();
        if self.selected_path.is_empty() {
            self.prop_desc = "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性。".to_string();
        } else if !self.canvas.node_exists(&self.selected_path) {
            self.selected_path = String::new();
            self.prop_desc = "（选中节点已失效，请重新选择）".to_string();
        } else {
            self.prop_desc = format!("{}\n—— {}", self.canvas.describe(&self.selected_path), self.layout_mode_hint(&self.selected_path));
        }
        let fragment = self.canvas.preview_fragment();
        global_api::get_instance().update_region("preview_slot", &fragment);
    }

    /// **B1 取点内核**：把覆盖层（`MouseArea`）局部坐标平移进片段布局坐标系（加回竖直滚动偏移），
    /// 借画布真实 id 命中索引反查被点组件的 CST UI 路径。预览视口尺寸取 `canvas_pick` 覆盖层实际大小。
    ///
    /// 依赖 preview_slot 未滚动时 MouseArea 与片段根左上角对齐（实机可再校准）；取不到尺寸时回退默认值。
    fn pick_path_at(&self, lx: f32, ly: f32) -> Option<String> {
        let mut vp = (720.0f32, 480.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            vp = (ma.width.max(1.0), ma.height.max(1.0));
        });
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| {
            scroll_y = sv.scroll_offset;
        });
        let (layouts, map) = self.canvas.pick_geometry(vp.0 as u32, vp.1 as u32);
        self.canvas.hit_select(&map, &layouts, lx, ly + scroll_y)
    }

    /// 预览视口实际尺寸（取 `canvas_pick` 覆盖层大小；取不到时回退默认值）。
    fn canvas_viewport(&self) -> (f32, f32) {
        let mut vp = (720.0f32, 480.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            vp = (ma.width.max(1.0), ma.height.max(1.0));
        });
        vp
    }

    /// **B5 直操基准**：在当前预览布局树中按 ui 路径定位节点，返回其渲染几何 `(x, y, width, height)`。
    /// `layouts[0]` 为包裹层，其子对应顶层 ui 段；路径失效则回退到最近可达节点。
    fn node_bounds(&self, ui_path: &str, vp: (f32, f32)) -> (f32, f32, f32, f32) {
        let (layouts, _map) = self.canvas.pick_geometry(vp.0 as u32, vp.1 as u32);
        let mut cur = match layouts.first() {
            Some(l) => l,
            None => return (0.0, 0.0, 0.0, 0.0),
        };
        for seg in ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()) {
            match cur.children.get(seg) {
                Some(c) => cur = c,
                None => break,
            }
        }
        (cur.x, cur.y, cur.width, cur.height)
    }

    /// **B5 布局模式提示**：根据父容器类型与是否受布局管理生成直操语义文本。
    fn layout_mode_hint(&self, ui_path: &str) -> String {
        let parent = self.canvas.parent_tag(ui_path);
        if self.canvas.is_layout_managed(ui_path) {
            format!("受序布局管理(父:{}) · 拖动=改尺寸，改序请用大纲", parent)
        } else {
            format!("自由定位(父:{}) · 拖动=改位置，边缘拖=改尺寸", parent)
        }
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DesignerView {
    /// 视图创建：播种组件箱 + 默认画布 + 初始文案（预览注入延后到首帧 tick）。
    async fn on_create(&mut self) {
        debug!("[Designer] view created");
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        self.palette = design::PALETTE
            .iter()
            .map(|(label, tag)| PaletteItem::new(label, tag))
            .collect();
        self.prop_hint = "属性名/值按 DSL 字面量填写：文本类含引号（如 \"确定\"），尺寸带单位（如 120px），颜色 #rrggbb。".to_string();
        self.designer_hint = "画布预览加载中…".to_string();
        self.canvas = DesignCanvas::default();
        self.design_tree = self.canvas.flatten();
        self.prop_desc = "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性。".to_string();
        self.status = "设计模式：编辑画布，实时预览在中间区域。".to_string();
        self.run_mode = false;
        self.run_btn_text = "▶ 运行预览".to_string();
        self.init_running = true;
    }

    /// 首帧 tick：视图与 preview_slot 已构建，注入初始预览后停帧。
    async fn on_init_tick(&mut self) {
        if self.init_running {
            self.rebuild_design();
            self.init_running = false;
        }
    }

    /// 原地切回工作台（`ui/main`）。
    #[callback]
    async fn back_to_workbench(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }

    /// 原地返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 关闭当前窗口。
    #[callback]
    async fn on_menu_exit(&mut self) {
        let wid = huiyu_gui::core::app::app::Application::get_current_window_id().unwrap_or(0);
        huiyu_gui::core::app::app::Application::close_window(wid);
    }

    /// 组件箱点击：按 index 取标签，追加一个模板节点到画布根，重建预览与对象树。
    #[callback]
    async fn add_design_node(&mut self, index: usize, _item_value: value::ItemValue<PaletteItem>) {
        let tag = match self.palette.get(index) {
            Some(p) => p.tag.clone(),
            None => return,
        };
        self.canvas.add_node(&design::template_text(&tag));
        self.status = format!("已添加组件：{}", tag);
        self.rebuild_design();
    }

    /// M15·C1 组件箱拖入画布（简化版落点：`preview_slot` 整块区域 → 追加到画布节点树末尾）。
    ///
    /// 载荷优先取 `item_data_any`——A3 行级协议下 List 会把被拖行的原结构体克隆交给总线
    /// （此处即 [`PaletteItem`]）；拿不到时回退用 `source_index` 索引 `self.palette`。
    /// 两者都不可得（如 OS 文件拖入落在此区）则静默忽略，保持点击路径不变。
    #[callback]
    async fn on_palette_drop(&mut self, event: &Event) {
        let from_item = event
            .item_data_any
            .as_ref()
            .and_then(|any| any.downcast_ref::<PaletteItem>())
            .map(|p| p.tag.clone());
        let tag = match from_item {
            Some(tag) => tag,
            None => match event.source_index.and_then(|i| self.palette.get(i)) {
                Some(p) => p.tag.clone(),
                None => return,
            },
        };
        if tag.is_empty() {
            return;
        }
        self.canvas.add_node(&design::template_text(&tag));
        self.status = format!("已拖入组件：{}", tag);
        self.rebuild_design();
    }

    /// 清空画布。
    #[callback]
    async fn clear_canvas(&mut self) {
        self.canvas = DesignCanvas::with_seed("");
        self.selected_path = String::new();
        self.status = "已清空画布".to_string();
        self.rebuild_design();
    }

    /// 手动刷新预览。
    #[callback]
    async fn refresh_preview(&mut self) {
        self.rebuild_design();
        self.status = "已刷新预览".to_string();
    }

    /// 撤销上一步编辑（B4 命令栈）。
    #[callback]
    async fn undo_edit(&mut self) {
        if self.canvas.undo() {
            self.selected_path = String::new();
            self.rebuild_design();
            self.status = "已撤销".to_string();
        } else {
            self.status = "没有可撤销的操作".to_string();
        }
    }

    /// 重做（B4 命令栈）。
    #[callback]
    async fn redo_edit(&mut self) {
        if self.canvas.redo() {
            self.selected_path = String::new();
            self.rebuild_design();
            self.status = "已重做".to_string();
        } else {
            self.status = "没有可重做的操作".to_string();
        }
    }

    /// 保存画布：序列化片段回写磁盘 canvas.ui。
    #[callback]
    async fn save_canvas(&mut self) {
        let fragment = self.canvas.save_text();
        let path = Self::canvas_ui_path();
        match std::fs::write(&path, fragment) {
            Ok(_) => {
                let s = path.to_string_lossy().to_string();
                self.status = format!("已保存到 {}", s);
            }
            Err(e) => {
                self.status = format!("保存失败：{}", e);
            }
        }
    }

    /// 对象树节点点击：选中后展示其属性清单。
    #[callback]
    async fn select_design_node(&mut self, key: Value, _item_value: value::ItemValue<DesignTreeNode>) {
        self.selected_path = key.as_str().unwrap_or("").to_string();
        self.prop_key = String::new();
        self.prop_value = String::new();
        self.rebuild_design();
        if !self.selected_path.is_empty() && self.canvas.node_exists(&self.selected_path) {
            self.status = format!(
                "已选中：{} · {}",
                self.canvas.tag_at(&self.selected_path),
                self.layout_mode_hint(&self.selected_path)
            );
        }
    }

    /// **B1 画布点击选中**：命中预览区某组件即选中，刷新属性面板/对象树并回报状态。
    /// 坐标取覆盖层 `MouseArea` `@click` 的局部 `"x,y"`（区域左上角为原点）。
    #[callback]
    async fn on_canvas_pick(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        match self.pick_path_at(lx, ly) {
            Some(path) => {
                let tag = self.canvas.tag_at(&path);
                let hint = self.layout_mode_hint(&path);
                self.selected_path = path.clone();
                self.prop_key = String::new();
                self.prop_value = String::new();
                self.rebuild_design();
                self.status = format!("已选中：{}（路径 {}） · {}", tag, path, hint);
            }
            None => {
                self.status = "点击处未命中可编辑组件".to_string();
            }
        }
    }

    /// **B1 悬停显示 tag+id**：随光标移动回报命中组件标签与路径（`MouseArea` `event-throttle` 限流）。
    #[callback]
    async fn on_canvas_hover(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        if let Some(path) = self.pick_path_at(lx, ly) {
            self.status = format!("悬停：{}（路径 {}）", self.canvas.tag_at(&path), path);
        }
    }

    /// **B5 直操起手**（`MouseArea` `@mousedown`）：按下即取点选中光标下组件，并记录拖拽起点。
    /// 选中后若布局模式变化则重建预览以刷新属性面板，状态栏回报布局语义。
    #[callback]
    async fn on_canvas_press(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        self.drag_start_x = lx;
        self.drag_start_y = ly;
        self.drag_active = true;
        // 按下即选中命中组件（随后拖拽直接操作该组件；与 @click 选中互不冲突）。
        if let Some(path) = self.pick_path_at(lx, ly) {
            if path != self.selected_path {
                self.selected_path = path.clone();
                self.prop_key = String::new();
                self.prop_value = String::new();
                self.rebuild_design();
            }
            self.status = format!("已选中：{} · {}", self.canvas.tag_at(&path), self.layout_mode_hint(&path));
        }
    }

    /// **B5 拖拽直操**（`MouseArea` `@mousedrag`）：对当前选中组件按增量 `dx/dy` 实时操纵。
    /// - 受序布局子件：`dx→width`、`dy→height`（改尺寸；改序请转大纲拖放）；
    /// - 自由定位（FloatLayout 子件）：`dx→x`、`dy→y`（改位置）。
    /// 微小抖动（<2px）忽略；每次应用后把起点推进到当前点，实现连续增量。
    #[callback]
    async fn on_canvas_drag(&mut self, event: &Event) {
        if !self.drag_active || self.selected_path.is_empty() {
            return;
        }
        if !self.canvas.node_exists(&self.selected_path) {
            self.drag_active = false;
            return;
        }
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        let dx = lx - self.drag_start_x;
        let dy = ly - self.drag_start_y;
        if dx.abs() < 2.0 && dy.abs() < 2.0 {
            return;
        }
        self.drag_start_x = lx;
        self.drag_start_y = ly;
        let vp = self.canvas_viewport();
        let (nx, ny, nw, nh) = self.node_bounds(&self.selected_path, vp);
        if self.canvas.is_layout_managed(&self.selected_path) {
            // 顺序布局：拖动改尺寸（x/y 由布局算法决定，设之无效）。
            let w = self.canvas.resize_by(&self.selected_path, "width", dx, nw).unwrap_or(0);
            let h = self.canvas.resize_by(&self.selected_path, "height", dy, nh).unwrap_or(0);
            self.status = format!("改尺寸：{} × {}px（顺序布局，改序用大纲）", w, h);
        } else {
            // 自由定位：拖动改位置。
            let (x, y) = self.canvas.move_by(&self.selected_path, dx, dy, nx, ny).unwrap_or((0, 0));
            self.status = format!("改位置：({}, {})px（自由布局）", x, y);
        }
        self.rebuild_design();
    }

    /// **B5 直操收尾**（`MouseArea` `@mouseup`）：退出拖拽态，状态栏定格当前几何。
    #[callback]
    async fn on_canvas_release(&mut self, _event: &Event) {
        if self.drag_active {
            self.drag_active = false;
            if !self.selected_path.is_empty() && self.canvas.node_exists(&self.selected_path) {
                let vp = self.canvas_viewport();
                let (_x, _y, w, h) = self.node_bounds(&self.selected_path, vp);
                self.status = format!(
                    "操纵完成：{} {}×{}px · {}",
                    self.canvas.tag_at(&self.selected_path),
                    w as u32,
                    h as u32,
                    self.layout_mode_hint(&self.selected_path)
                );
            }
        }
    }

    /// 属性名 Input `@confirm` 存值。
    #[callback]
    async fn cb_prop_key(&mut self, event: &Event) {
        self.prop_key = event.text();
    }
    /// 属性值 Input `@confirm` 存值。
    #[callback]
    async fn cb_prop_value(&mut self, event: &Event) {
        self.prop_value = event.text();
    }

    /// 应用属性：对选中节点 set(prop_key, prop_value)，重建预览/对象树。
    #[callback]
    async fn apply_prop(&mut self) {
        if self.selected_path.is_empty() {
            self.status = "先在右侧对象树选中一个节点".to_string();
            return;
        }
        let key = self.prop_key.trim().to_string();
        let value = self.prop_value.clone();
        if key.is_empty() {
            self.status = "属性名不能为空".to_string();
            return;
        }
        let hit = self.canvas.set_attr(&self.selected_path, &key, &value);
        if hit {
            self.status = format!("已设置 {} = {}", key, value);
            self.rebuild_design();
        } else {
            self.status = "选中节点已失效，请重新选择".to_string();
        }
    }

    /// 删除选中节点（从其父列表移除），重建预览/对象树。
    #[callback]
    async fn delete_selected(&mut self) {
        if self.selected_path.is_empty() {
            self.status = "先在右侧对象树选中一个节点".to_string();
            return;
        }
        let removed = self.canvas.remove_node(&self.selected_path);
        if removed {
            self.status = "已删除选中节点".to_string();
            self.selected_path = String::new();
            self.rebuild_design();
        } else {
            self.status = "删除失败：目标索引越界".to_string();
        }
    }

    /// **B2 拖拽重排**：对象树 Tree 行拖放后同步画布 AST 顺序。
    ///
    /// 事件 `source_index` = 被拖行的顶层索引（for 平铺 design_tree 即 root index）；
    /// `item_index` = 插入目标行索引。校验包裹层为容器后调 `canvas.move_child(from, to)`，
    /// 然后重建派生态（展平对象树 + 刷新预览）。非容器拒绝并提示。
    #[callback]
    async fn on_tree_reorder(&mut self, event: &Event) {
        let Some(from) = event.source_index else { return };
        let to = event.item_index.unwrap_or(from);
        if from == to {
            return;
        }
        // B2 容器规则校验：包裹层必须为容器才允许重排
        if !self.canvas.is_wrapper_container() {
            self.status = "重排失败：包裹层非容器，不允许拖拽重排".to_string();
            return;
        }
        if self.canvas.move_child(from, to) {
            self.status = format!("已重排：位置 {} → {}", from, to);
            self.rebuild_design();
        } else {
            self.status = format!("重排失败：索引越界({},{})", from, to);
        }
    }

    /// **C3 实时预览运行模式**（工具条按钮）：切换编辑态⇄运行态。
    /// 运行态下把取点覆盖层 `canvas_pick` 的 `enabled` 置 false（其 `try_press`/`try_hover` 对
    /// 禁用态返回 None），使鼠标事件不再被覆盖层抢占而落入 `preview_slot` 内的真实控件——
    /// 即可实时试穿悬停/按下/点击等交互态（同进程、已注入预览的重解重绘）。再点退出回编辑态。
    #[callback]
    async fn toggle_run_mode(&mut self) {
        self.run_mode = !self.run_mode;
        let intercept = !self.run_mode; // 编辑态才让覆盖层拦截鼠标
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            ma.enabled = intercept;
        });
        if self.run_mode {
            self.drag_active = false;
            self.run_btn_text = "⏹ 退出预览".to_string();
            self.status = "运行预览：控件可交互（悬停/按下/点击态试穿）。再点退出。".to_string();
        } else {
            self.run_btn_text = "▶ 运行预览".to_string();
            self.status = "编辑模式：画布取点/拖拽直操已恢复。".to_string();
        }
    }
}
