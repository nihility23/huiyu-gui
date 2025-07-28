#### 跨平台
web: WebAssembly
windows/linux/macOs: tiny-skia
android: tiny-skia桥接(jni)
ios: tiny-skia桥接(objc/swift)

#### 涉及到的开源库
- tiny-sika
- winit
- softbuffer 
- quick-xml
- ab_glyph


#### 即将实现的组件

- [ ] 窗口类
  - [ ] modal
  - [ ] dialog
    - [ ] file_dialog
  - [ ] window



- [ ] 布局类
  - [ ] layout 布局
    - [ ] linear_layout 线性布局
    - [ ] grid_layout 网格布局
    - [ ] flex_layout 弹性布局
    - [ ] absolute_layout 绝对布局
    - [ ] relative_layout 相对布局
    - [ ] frame_layout 帧布局
  - [ ] spacer 空白条
  - [ ] splitter 拆分


- [ ] 基础组件类
  - [ ] widget 基础部件
  - [ ] text_input 文本输入框
  - [ ] label 文本标签
  - [ ] link_label 文本链接
  - [ ] checkbox 复选框
  - [ ] radio 单选框
  - [ ] button 按钮
  - [ ] menu 菜单栏
  - [ ] image 图片
  - [ ] popup 弹出框
  - [ ] scroll 滚动条
  - [ ] combobox 下拉选
  - [ ] divider 分割线
  - [ ] progress_bar 进度条
  - [ ] slider 滑杆
  - [ ] list_widget 列表
  - [ ] table_widget 表格
  - [ ] tab_widget 选项卡
  - [ ] stack_widget 栈式组件
  - [ ] tree_widget 树形组件
  - [ ] date_picker 日期组件
  - [ ] date_range_picker 日期范围组件
  - [ ] datetime_picker 时间组件
  - [ ] calendar 日历组件
  - [ ] color_picker 颜色选择框
  - [ ] tooltips 工具提示
  - [ ] switch 开关选择器
  - [ ] loading 加载框
  - [ ] message 消息
  - [ ] message_box 消息提示框
  - [ ] notification 提醒
  - [ ] steps 步骤组件
  - [ ] audio 播放音频
  - [ ] video 播放视频(h264/h265)
  - [ ] html 嵌入html用


- [ ] 绘图渲染类
  - [ ] canvas
  - [ ] theme
  - [ ] sytle
  

- [ ] 操作类
  - [ ] app 应用主类
  - [ ] animation 动画
  - [ ] focus 焦点
  - [ ] cursor 光标
  - [ ] mouse 鼠标
  - [ ] keyboard 键盘
  - [ ] touch 触屏
  - [ ] event 事件
    - [ ] mouse_event 鼠标事件
    - [ ] key_event 键盘事件
    - [ ] drag_event 拖拽事件

