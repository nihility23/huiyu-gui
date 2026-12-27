//! 树形结构模块
//! 
//! 组织 UI 树形结构相关的子模块，包括布局定位和 UI 文件解析。
//! 
//! # 子模块
//! - `locate`: 组件布局定位计算
//! - `tokenizer`: UI 文件词法分析和语法解析
//! - `interp`:  组 `{{}}` 绑定表达式（子词法器 + 递归下降 + 求值 + 模板渲染统一出口）
//! - `ast`:  无损具体语法树（CST，供设计器保真编辑/回写）
//! - `edit`:  编辑命令与 undo/redo（作用于 `ast` CST）
//! - `index`:  示例模板索引（`.ui` 逐节点切片可按 tag/场景检索）
//! - `scaffold`:  ViewModel 骨架生成（从 CST 反推字段/回调）
//! - `hitmap`:  画布命中反查（几何 + widget id ↔ CST 路径索引）
//! - `include`: `Include` 标签展开（引用/复用其它 .ui 文件内容）
//! - `diagnostics`: 结构化多诊断契约（0.1.8 · F1，供编译期门禁 / lint / 设计器共用）

pub mod diagnostics;
pub mod attr_enum;
pub mod locate;
pub mod tokenizer;
pub mod interp;
pub mod ast;
pub mod index;
pub mod edit;
pub mod scaffold;
pub mod hitmap;
pub mod include;
pub mod style;
pub mod case_when;
