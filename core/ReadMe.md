## 组件树分析
#### 组件树例子

    Window
      |__ Layout
            |__ Layout
                |__ Button
                |__ TextInput
            |__ Layout
                |__ Button
                |__ TextInput

#### 组件树布局定位
    1.创建窗口大小为800*600
    2.递归调用cal_real_bounds计算window子节点布局(大小及起始位置)
        1.如果父类是window，那么起始位置(base_x,base_y)为(0,0),将当前节点的bounds中的(base_x+margin_left,base_y+margin_top)
        2.如果父类不是window,那么起始位置根据父组件(parent_base_x,parent_base_y,parent_width,parent_height)确定
            1.match_parent:由父组件决定
                bounds(
                    parent_base_x + margin_left,
                    parent_base_y + margin_top,
                    parent_width-margin_left-margin_right,
                    parent_height-margin_top-margin_bottom
                )
            2.wrap_content,由子组件决定
            3.指定具体数值：