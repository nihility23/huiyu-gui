#### 整体实现思路及效果

  - [ ] 1.ui文件，xml形式
  - [ ] 2.xml布局强烈参考android布局方式，增加一些border等没有的属性，方便用户配置
  - [ ] 3.ui树，解析用户配置的ui
  - [ ] 4.根据ui树(组件层级属性描述信息)，生成实际功能的对象树，携带逻辑和渲染
  - [ ] 5.渲染和组件要组织好关系，能最大节省空间和性能，复用相关
  - [ ] 6.web导出通过wasm方式导出wasm文件
  - [ ] 7.嵌入html，将来考虑wry等webview方式，可用性有待测试
  - [ ] 8.多图层渲染混合
  - [ ] 9.不支持继承，使用组合复用，组合按钮等有button有text，对外布局考虑
  - [ ] 10.自定义控件
  - [ ] 11.控件的整体api考虑


#### 问题
  
  开发方式可选如下：
- [ ] 1.android(逻辑通过java代码,ui通过代码显示加载)
- [ ] 2.qt(逻辑通过非脚本，ui通过宏自动嵌入widget类)
- [ ] 3.vue(界面逻辑通过脚本,仿造后分三个关联文件：a.ui,a.rs,a.sty)
- [ ] 4.makepad(打包工具扩展)
- [ ] 5.cocos(每个平台有自己的文件夹)不考虑

总结：

    上面5种方式各有优略，vue方式rs不适合脚本嵌入，qt和android方式，动态更新不方便，cocos每个平台单独开发，容易混乱
    普通项目：则android方式，但是ui文件不好处理
    自定义项目格式：打包费劲，框架引入不方便，自定义打包工具得非常完善

    cocos那种适合不通平台功能差不多，但是ui布局相差较大的项目,典型不同就是横屏和竖屏展现要不同
    其他类型的，布局不考虑的情况，每个文件夹这种麻烦，有些逻辑可能分不通平台情况下不通处理，如调用硬件等
    不分文件夹，可能出现代码非常混乱

#### 跨平台
-  web: WebAssembly
-  windows/linux/macOs: winit
-  android: winit
-  ios: winit

#### 涉及到的开源库
- tiny-sika
- winit
- softbuffer 
- quick-xml
- cosmic-text



#### 即将实现的组件

- [ ] 窗口类
  - [ ] modal
  - [ ] dialog 
    - [ ] file_dialog 文件选择框，跨平台时候注意
  - [ ] window 内置winit的window实现跨平台



- [ ] 布局类
  - [ ] layout 布局
    - [ ] linear_layout 线性布局
    - [ ] grid_layout 网格布局
    - [ ] flex_layout 弹性布局
    - [ ] absolute_layout 绝对布局
    - [ ] relative_layout 相对布局
    - [ ] frame_layout 帧布局
  - [ ] spacer 空白条，类似qt中的弹簧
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
  - [ ] canvas 收集绘制命令
  - [ ] theme  主题
  - [ ] sytle  样式
  - [ ] render 真实绘制
  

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

##### android绘制步骤
  
    View::Draw(Canvas)
      1.绘制背景(drawBackground(Canvas))
      2.绘制自身内容(onDraw(Canvas))
      3.绘制子内容(传递给子)(drawChildren(Canvas))
      4.绘制装饰(滚动条之类的)(drawForeground(Canvas))
##### 渲染
    如何组合方式增加功能，如：
- [ ] 可点击
- [ ] 可滚动
- [ ] 可拖拽
- [ ] 可渲染(所有容器类也都设计成可渲染，原则上这条必备)
- [ ] 可聚焦
- [ ] 可滑动(鼠标滑动事件变色等)
- [ ] 动画(支持动画,Input焦点闪烁需要动画，Loading的旋转)
- [ ] 输入(支持键盘输入,Input焦点闪烁需要动画)

##### 自定义组件
  
    1.WidgetTrait覆盖复制
    2.像qt似的都是自定义，通过覆写父类，但是rust没有继承，如何组合，或者通过接口默认方法，但是无法解决成员问题，widget需要宽高等属性
    3.用户开发的界面如何，提供逻辑代码的编写，当成自定义组件？

##### 样式考虑
    
    1.是否提供像qt似的整体的类似css选择器的样式

##### 滚动条
    
是否增加新图层，参考android及qt,vue

技术栈	默认图层行为	触发独立层的条件	性能影响
Android	视版本而定	硬件加速+复杂样式/动画	中等，GPU内存增加
Qt Widgets	通常不创建	OpenGL后端/特殊属性	较低
Qt Quick	可能创建	透明/动画/显式启用	中等
HTML	浏览器决定	3D变换/透明/滤镜等	较高，影响合成


###### 以下回答来自deepseek:

  ✅ 创建图层的黄金法则

    动画元素必分层：持续运动的元素
    固定定位必分层：视口固定的元素
    混合效果必分层：模糊、半透明叠加
    滚动容器分层：复杂滚动内容
  
  ❌ 避免图层的情况
 
    大量静态内容：列表项、网格单元格
    频繁文本更新：计时器、计数器
    简单背景元素：纯色、渐变背景
    内存敏感环境：移动设备、嵌入式系统
  
  ⚠️ 需要实测的场景

    中等复杂度动画：测试两种方案
    偶尔更新的元素：权衡创建成本
    平台差异大时：不同浏览器/设备表现不同

总结：采用cpu暂时不考虑分层，qt滚动时的流畅是使用委托缓存，脏标记方式，优化