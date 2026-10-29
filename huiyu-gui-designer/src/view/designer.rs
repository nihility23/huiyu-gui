//! 设计模式视图（`ui/designer`，crate 内 `assets/ui/designer.ui`）——对齐原型屏②。
//!
//! 承载可视化画布编辑：左控件库点击追加节点、中画布实时预览（`update_region("preview_slot")` 运行期局部重建）、
//! 右对象树选中 + 属性编辑。画布状态（`design_nodes`）为视图内部态，逻辑复用 [`crate::design`] 纯函数。
//! 由工作台经 `navigate_to_view_in_place("ui/designer")` 原地进入；「返回工作区 / 首页」再原地切回。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_macros::view;

use crate::canvas::DesignCanvas;
use crate::design::{self, DesignTreeNode, PaletteItem};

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
            self.prop_desc = self.canvas.describe(&self.selected_path);
        }
        let fragment = self.canvas.preview_fragment();
        global_api::get_instance().update_region("preview_slot", &fragment);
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
}
