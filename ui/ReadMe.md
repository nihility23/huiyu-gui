一、解析用户手写xml文件


二、赋予窗口，布局，确定每个子组件大小


三、渲染

参考Flutter在以下情况需增加图层：

‌静态UI叠加‌：用Stack+ZIndex
‌动态全局组件‌：用Overlay/OverlayEntry
‌性能优化‌：用ClipRRect或PictureLayer‌
4
5。
‌状态隔离‌：用OverlayPortal‌


