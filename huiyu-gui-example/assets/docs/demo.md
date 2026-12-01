# 文档预览演示（Markdown）

这是 **Preview** 组件的演示文档。Preview 会把 `src` 指向的文档（`pdf` / `word` /
`excel` / `markdown`）渲染成真实的视觉页面位图，画进组件自己的矩形区域——与
`Image` / `Video` 完全同源的渲染模型，不依赖任何平台原生视图。

## 分页与交互

- **滚轮**：在预览区上下滚动可上 / 下翻页。
- **工具栏**：`show-toolbar: true` 时底部出现 `‹ 当前页 / 总页 ›`，点左 / 右三分之一区域翻页。
- **键盘**：聚焦后 `PageUp` / `PageDown` / `Home` / `End` / 方向键翻页。
- **事件**：每次翻页派发 `@change`（值 = 当前页），首次取到页面后冲刷一次 `@load`。

## 支持的类型

| 类型 | 扩展名 | 后端 | 保真度 |
| --- | --- | --- | --- |
| PDF | `.pdf` | zpdf | 像素级 |
| Word | `.doc` `.docx` | docboss | 较高（复杂排版可能偏差） |
| Excel | `.xls` `.xlsx` `.xlsm` | betteroffice-xlsx | 表格还原 |
| Markdown | `.md` | pulldown-cmark + 自绘分页 | 完整 |

## 代码块

```rust
Preview {
    src: "assets/docs/demo.md"
    width: match_parent
    height: 360px
    show-toolbar: true
    @change: "on_page_change"
}
```

## 平台边界

真实渲染仅在**桌面**且开启 `preview` feature 时可用；Web / Android / iOS 或未开
feature 时，组件照常解析、布局，仅退化为占位色块与一行提示（零回归）。

> 本页正文较长，正是为了演示 Markdown 后端的虚拟分页——按显示高度把整篇切成多页，
> 复用与 PDF / Word 相同的分页导航机制。向下滚动即可翻到后续页面。

## 第二页之后……

（若你已翻到这一页，说明分页导航工作正常。）

Markdown 渲染支持：

1. 标题层级（`#` ~ `######`）
2. 粗体、*斜体*、`行内代码`
3. 有序 / 无序列表
4. 引用块（本段即是引用的续行）
5. 表格
6. 代码块
7. 链接与图片占位

- [x] 后台渲染线程 + 全局页缓存
- [x] 按物理像素出图（DPI 折算，避免上采样发虚）
- [x] in-flight 去重 + 失败护栏（不逐帧重排线程）

再填充若干段落以保证内容跨页，滚动到底部即可看到分页边界的效果。文档预览把每一页
栅格化成一张 RGBA 位图，按需惰性渲染：只渲染当前可见页，不一次性渲染整本，因此打开
很长的文档时内存占用依旧可控。页缓存有字节预算上限，超预算时按先进先出淘汰最早的页。
