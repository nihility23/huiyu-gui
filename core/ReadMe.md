## 组件树分析
#### 组件树例子

    Window
        |__ Widget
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

#### ui渲染流程
    1.加载ui的xml文件，将其转化成组件树，处理布局还要绑定各种事件及处理逻辑，逻辑修改最终影响后续步骤
    2.根据组件树，生成虚拟dom，只为布局使用
    3.根据虚拟dom的生成渲染树，只为布局使用

#### 通过ui宏关联ui文件和代码
    1.ui宏关联文件
    2.生成对应的组件，类似于qt的ui成员可以直接关联某个组件
    3.提供类似于qt的回调方法，去除信号槽等其他方式，统一使用onClick这种
    4.ui宏关联文件，只支持布局相关的属性， 不支持类似js的脚本，只能通过代码逻辑