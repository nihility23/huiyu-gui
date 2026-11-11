//! 树形结构模块
//! 
//! 组织 UI 树形结构相关的子模块，包括布局定位和 UI 文件解析。
//! 
//! # 子模块
//! - `locate`: 组件布局定位计算
//! - `tokenizer`: UI 文件词法分析和语法解析
//! - `interp`: M25·A 组 `{{}}` 绑定表达式（子词法器 + 递归下降 + 求值 + 模板渲染统一出口）
//! - `ast`: M9·A1 无损具体语法树（CST，供设计器保真编辑/回写）
//! - `edit`: M9·B4 编辑命令与 undo/redo（作用于 `ast` CST）
//! - `index`: M9·A3 示例模板索引（`.ui` 逐节点切片可按 tag/场景检索）
//! - `scaffold`: M9·C2 ViewModel 骨架生成（从 CST 反推字段/回调）
//! - `hitmap`: M9·B1 画布命中反查（几何 + widget id ↔ CST 路径索引）
//! - `include`: `Include` 标签展开（引用/复用其它 .ui 文件内容）

pub mod locate;
pub mod tokenizer;
pub mod interp;
pub mod ast;
pub mod index;
pub mod edit;
pub mod scaffold;
pub mod hitmap;
pub mod include;
