use crate::common::layout::{LayoutBase, VisualComponent};
use crate::common::visible::{Bounds, Visible};

struct WidgetBase{

}
pub struct Widget {
    // 用户直接配置
    layout_base: LayoutBase,
    parent: Option<Box<VisualComponent>>,
    children: Option<Vec<VisualComponent>>,

    // 布局后的实际定位信息，相对坐标/绝对坐标
    real_relative_bounds:Bounds,
    real_absolute_bounds:Bounds,
    // 布局后需要剪切的区域
    clip_relative_bounds:Bounds,
    clip_absolute_bounds:Bounds,
}

impl Visible for Widget {
    fn get_real_visible_bounds(&self) -> Bounds {
        self.real_absolute_bounds
    }

    fn calculate_real_visible_bounds(&self) -> Bounds {
        // 根据父节点获取子节点的可渲染起点
        let (base_x, base_y) = self.get_real_base_pos();
        Bounds{
            x: base_x,
            y: base_y,
            width: 200.0,
            height: 100.0
        }
    }

}

impl Widget {
    fn get_real_base_pos(&self) -> (f32, f32) {
        (0.0, 0.0)
    }
}