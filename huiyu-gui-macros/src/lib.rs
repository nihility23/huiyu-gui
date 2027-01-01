//! Huiyu GUI 过程宏库
//! 
//! 提供 Huiyu GUI 框架所需的自定义派生宏和属性宏，
//! 用于简化视图定义、组件创建和事件处理等代码生成工作。
//! 
//! # 主要功能
//! - `#[view]` 属性宏：解析 UI 文件并自动生成视图结构体
//! - `#[view_impl]` 属性宏：为视图实现生命周期管理和回调处理
//! - `#[derive(SelectOption)]` 派生宏：将结构体转换为选择器选项
//! - `#[derive(Widget)]` 派生宏：为组件实现 WidgetBase trait
//! - `#[derive(FieldAccessor)]` 派生宏：为数据结构体生成字段访问器

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input, DeriveInput, Data, Fields, Ident, LitStr, Type, Pat,
};
use std::fs;
use std::path::{Path, PathBuf};
use regex::Regex;

/// 创建单个选择器选项的过程宏
/// 
/// 将输入表达式转换为 SelectOption 实例，
/// 自动提取 label 和 value 字段。
#[proc_macro]
pub fn make_option(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::Expr);
    
    let expanded = quote! {
        {
            let __opt = #input;
            ::huiyu_gui_core::component::widget::select::SelectOption::new(
                &::std::format!("{}", __opt.label),
                &::std::format!("{}", __opt.value)
            )
        }
    };
    
    expanded.into()
}

#[proc_macro]
pub fn make_options(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::Expr);

    let expanded = quote! {
        {
            let __items = #input;
            let mut opts = Vec::new();
            for __opt in __items {
                opts.push(::huiyu_gui_core::component::widget::select::SelectOption::new(
                    &::std::format!("{}", __opt.label),
                    &::std::format!("{}", __opt.value)
                ));
            }
            opts
        }
    };
    
    expanded.into()
}

/// 编译期 `.ui` 体检宏（§29 建议 2）：只校验、**不生成任何件代码**，展开结果恒为 `()`。
///
/// 寻径与 `#[view]` 完全同约定（相对 `assets/`，先找工作区根 `../assets/`、再找本 crate
/// `assets/`），校验内容也与 `#[view]` 同口径：`@include` 展开 + 花括号配平 + `{{…}}` 闭合
/// （`validate_layout_structure`，走运行期同一个 logos 词法器）。任一环节失败即 `compile_error!`，
/// 错误信息带文件绝对路径与行号。
///
/// 典型 CI 用法——在任意测试里集中列出全部界面文件，`cargo test` 一行完成体检：
///
/// ```ignore
/// #[test]
/// fn ui_files_are_well_formed() {
///     huiyu_gui_macros::check_ui!("ui/launcher.ui");
///     huiyu_gui_macros::check_ui!("ui/ac/button.ui");
/// }
/// ```
///
/// 大批量文件建议改用 `hyui-ui-lint` 二进制（目录级遍历，免逐个列路径）。
#[proc_macro]
pub fn check_ui(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as syn::LitStr);
    match read_ui_file(&lit.value()) {
        Ok(_) => quote! { () }.into(),
        Err(e) => {
            let msg = format!("check_ui! 校验失败（{}）：{}", lit.value(), e);
            quote! { compile_error!(#msg) }.into()
        }
    }
}

#[proc_macro_derive(SelectOption, attributes(label, value, disabled))]
pub fn select_option(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;
    
    let mut label_field: Option<Ident> = None;
    let mut key_field: Option<Ident> = None;
    let mut disabled_field: Option<(Ident, syn::Type)> = None;
    
    if let Data::Struct(data_struct) = &input.data
        && let Fields::Named(fields_named) = &data_struct.fields {
            for field in &fields_named.named {
                for attr in &field.attrs {
                    if attr.path().is_ident("label") {
                        if let Some(ident) = &field.ident {
                            label_field = Some(ident.clone());
                        }
                    } else if attr.path().is_ident("value") {
                        if let Some(ident) = &field.ident {
                            key_field = Some(ident.clone());
                        }
                    } else if attr.path().is_ident("disabled")
                        && let Some(ident) = &field.ident {
                            disabled_field = Some((ident.clone(), field.ty.clone()));
                        }
                }
            }
        }
    
    let label_field = if let Some(f) = label_field { f } else {
        let expanded = quote! {
            compile_error!("SelectOption requires a field marked with #[label]");
        };
        return expanded.into();
    };
    
    let key_field = if let Some(f) = key_field { f } else {
        let expanded = quote! {
            compile_error!("SelectOption requires a field marked with #[value]");
        };
        return expanded.into();
    };
    
    // 可选的可用性字段：`bool` 直取，`Option<bool>` 缺省视为可用
    let disabled_expr = if let Some((ident, ty)) = &disabled_field {
        let ty_str = quote!(#ty).to_string().replace(' ', "");
        if ty_str == "Option<bool>" {
            quote! { self.#ident.unwrap_or(false) }
        } else {
            quote! { self.#ident }
        }
    } else { quote! { false } };
    
    let expanded = quote! {
        impl #struct_name {
            pub fn to_select_option(&self) -> ::huiyu_gui::core::component::widget::select::SelectOption {
                let mut __opt = ::huiyu_gui::core::component::widget::select::SelectOption::new(
                    &::std::format!("{}", self.#label_field),
                    &::std::format!("{}", self.#key_field)
                );
                __opt.disabled = #disabled_expr;
                __opt
            }
            
            pub fn to_select_options(items: &[Self]) -> Vec<::huiyu_gui::core::component::widget::select::SelectOption> {
                items.iter()
                    .map(|item| item.to_select_option())
                    .collect()
            }
        }
    };
    
    expanded.into()
}

#[proc_macro_derive(Widget)]
pub fn widget_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    let has_core_field = has_widget_core_field(&input.data);

    if !has_core_field {
        let expanded = quote! {
            compile_error!("Widget derive requires a field named 'core' of type WidgetCore");
        };
        return expanded.into();
    }

    let expanded = quote! {
        impl crate::component::widget::widget_core::WidgetBase for #struct_name {
            fn core(&self) -> &crate::component::widget::widget_core::WidgetCore {
                &self.core
            }

            fn core_mut(&mut self) -> &mut crate::component::widget::widget_core::WidgetCore {
                &mut self.core
            }
        }
    };

    expanded.into()
}

fn has_widget_core_field(data: &Data) -> bool {
    match data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields_named) => {
                    fields_named.named.iter().any(|field| {
                        field.ident.as_ref().map(|ident| ident == "core").unwrap_or(false)
                    })
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// FieldAccessor 派生宏实现
/// 
/// 为具有命名字段的结构体自动生成字段访问器方法：
/// - set_field(): 按名称设置字段值
/// - get_field(): 按名称获取字段值
///   支持 bool、数值类型、String 等基本类型的自动转换。
#[proc_macro_derive(FieldAccessor, attributes(key))]
pub fn field_accessor_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    let fields = if let Data::Struct(data_struct) = &input.data {
        if let Fields::Named(fields_named) = &data_struct.fields { &fields_named.named } else {
            let expanded = quote! {
                compile_error!("FieldAccessor can only be used on structs with named fields");
            };
            return expanded.into();
        }
    } else {
        let expanded = quote! {
            compile_error!("FieldAccessor can only be used on structs");
        };
        return expanded.into();
    };

    let mut set_arms = Vec::new();
    let mut get_arms = Vec::new();
    let mut get_field_any_arms = Vec::new();
    let mut get_field_items_arms = Vec::new();
    let mut field_names_str = Vec::new();

    // 查找被 #[key] 标记的字段
    let mut key_field_ident: Option<Ident> = None;
    let mut key_field_type_str: Option<String> = None;

    for field in fields {
        let field_ident = match &field.ident {
            Some(ident) => ident,
            None => continue,
        };

        // 检查是否有 #[key] 属性
        if field.attrs.iter().any(|attr| attr.path().is_ident("key")) {
            key_field_ident = Some(field_ident.clone());
            let ty = quote!(#field.ty).to_string().replace(" ", "");
            key_field_type_str = Some(ty);
        }
        let field_name_str = field_ident.to_string();
        field_names_str.push(field_name_str.clone());
        let field_type = &field.ty;
        let ty_str = quote!(#field_type).to_string().replace(" ", "");

        // get_field_any 为所有字段生成（包括 Vec<T> 等非基础类型）
        get_field_any_arms.push(quote! {
            #field_name_str => Some(Box::new(self.#field_ident.clone()) as Box<dyn ::std::any::Any + Send + Sync>),
        });

        // get_field_items 只为 `Vec<T>` 字段生成：把子列表元素逐项包成 Box<dyn ListItemData>，
        // 供嵌套 Repeater 就地读取「外层当前项」的子列表（元素需实现 ListItemData，
        // 如 derive(FieldAccessor) 的子结构体或基础类型）。
        if ty_str.starts_with("Vec<") {
            get_field_items_arms.push(quote! {
                #field_name_str => Some(
                    self.#field_ident
                        .iter()
                        .cloned()
                        .map(|i| Box::new(i) as Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>)
                        .collect(),
                ),
            });
        }

        let (_variant, extract_expr, wrap_expr) = match ty_str.as_str() {
            "bool" => ("Bool", quote! { if let ::huiyu_gui::common::Value::Bool(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::Bool(self.#field_ident) }),
            "i8" => ("I8", quote! { if let ::huiyu_gui::common::Value::I8(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::I8(self.#field_ident) }),
            "i16" => ("I16", quote! { if let ::huiyu_gui::common::Value::I16(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::I16(self.#field_ident) }),
            "i32" => ("I32", quote! { if let ::huiyu_gui::common::Value::I32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::I32(self.#field_ident) }),
            "i64" => ("I64", quote! { if let ::huiyu_gui::common::Value::I64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::I64(self.#field_ident) }),
            "i128" => ("I128", quote! { if let ::huiyu_gui::common::Value::I128(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::I128(self.#field_ident) }),
            "isize" => ("ISize", quote! { if let ::huiyu_gui::common::Value::ISize(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::ISize(self.#field_ident) }),
            "u8" => ("U8", quote! { if let ::huiyu_gui::common::Value::U8(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::U8(self.#field_ident) }),
            "u16" => ("U16", quote! { if let ::huiyu_gui::common::Value::U16(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::U16(self.#field_ident) }),
            "u32" => ("U32", quote! { if let ::huiyu_gui::common::Value::U32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::U32(self.#field_ident) }),
            "u64" => ("U64", quote! { if let ::huiyu_gui::common::Value::U64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::U64(self.#field_ident) }),
            "u128" => ("U128", quote! { if let ::huiyu_gui::common::Value::U128(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::U128(self.#field_ident) }),
            "usize" => ("USize", quote! { if let ::huiyu_gui::common::Value::USize(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::USize(self.#field_ident) }),
            "f32" => ("F32", quote! { if let ::huiyu_gui::common::Value::F32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::F32(self.#field_ident) }),
            "f64" => ("F64", quote! { if let ::huiyu_gui::common::Value::F64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::F64(self.#field_ident) }),
            "char" => ("Char", quote! { if let ::huiyu_gui::common::Value::Char(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::Char(self.#field_ident) }),
            "String" => ("String", quote! { if let ::huiyu_gui::common::Value::String(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui::common::Value::String(self.#field_ident.clone()) }),
            _ => continue,
        };

        set_arms.push(quote! {
            #field_name_str => { #extract_expr }
        });
        get_arms.push(quote! {
            #field_name_str => Some(#wrap_expr),
        });
    }

    let key_method = match (&key_field_ident, &key_field_type_str) {
        (Some(ident), Some(_ty_str)) => {
            // 根据字段类型生成对应的 key() 方法
            quote! {
                pub fn key(&self) -> String {
                    ::std::format!("{}", self.#ident)
                }
            }
        }
        _ => {
            // 没有 #[key] 标记时不生成 key() 方法
            quote! {}
        }
    };

    // 注册 TreeItemData 类型转换函数（用于运行时 Box<dyn Any> -> Box<dyn TreeItemData> 转换）
    let converter_fn_name = syn::Ident::new(
        &format!("__register_tree_item_converter_{}", struct_name.to_string().to_lowercase()),
        struct_name.span()
    );

    let expanded = quote! {
        impl #struct_name {
            pub fn set_field(&mut self, name: &str, value: ::huiyu_gui::common::Value) {
                match name {
                    #(#set_arms)*
                    _ => {}
                }
            }

            pub fn get_field(&self, name: &str) -> Option<::huiyu_gui::common::Value> {
                match name {
                    #(#get_arms)*
                    _ => None,
                }
            }

            #key_method

            /// 将自身转换为 TreeItemData（如果类型支持）
            /// 用于 #[view] 宏生成的 get_field_as_tree_items 方法
            pub fn as_tree_item_data(&self) -> Option<Box<dyn ::huiyu_gui::core::component::widget::tree::TreeItemData>> {
                Some(Box::new(self.clone()) as Box<dyn ::huiyu_gui::core::component::widget::tree::TreeItemData>)
            }
        }

        #[::huiyu_gui::core::ctor::ctor(unsafe, crate_path = ::huiyu_gui::core::ctor)]
        fn #converter_fn_name() {
            ::huiyu_gui::core::component::widget::tree::register_tree_item_converter::<#struct_name>(
                |any: Box<dyn ::std::any::Any + Send + Sync>| {
                    if let Ok(concrete) = any.downcast::<#struct_name>() {
                        Some(Box::new(*concrete) as Box<dyn ::huiyu_gui::core::component::widget::tree::TreeItemData>)
                    } else {
                        None
                    }
                }
            );
            // 注册字段读取函数（用于 AnyTreeItemData 的 key/display_value）
            ::huiyu_gui::core::component::widget::tree::register_tree_item_field_readers::<#struct_name>(
                |any: &dyn ::std::any::Any| {
                    if let Some(concrete) = any.downcast_ref::<#struct_name>() {
                        Some(::huiyu_gui::core::component::widget::tree::TreeItemData::key(concrete))
                    } else {
                        None
                    }
                },
                |any: &dyn ::std::any::Any| {
                    if let Some(concrete) = any.downcast_ref::<#struct_name>() {
                        Some(::huiyu_gui::core::component::widget::tree::TreeItemData::display_value(concrete))
                    } else {
                        None
                    }
                }
            );
            // 注册通用字段读取函数（用于模板 {{field_name}} 插值）
            ::huiyu_gui::core::component::widget::tree::register_tree_item_field_getter::<#struct_name>(
                |any: &dyn ::std::any::Any, field_name: &str| {
                    if let Some(concrete) = any.downcast_ref::<#struct_name>() {
                        ::huiyu_gui::core::component::widget::tree::TreeItemData::get_value(concrete, field_name)
                    } else {
                        None
                    }
                }
            );
            // 注册克隆函数（用于 AnyTreeItemData::clone_any 返回实际类型，而非 ArcAnyWrapper）
            ::huiyu_gui::core::component::widget::tree::register_tree_item_clone_fn::<#struct_name>();
            // 注册 Table 组件的字段读取函数和克隆函数
            ::huiyu_gui::core::component::widget::table::register_table_item_field_getter::<#struct_name>(
                |any: &dyn ::std::any::Any, field_name: &str| {
                    if let Some(concrete) = any.downcast_ref::<#struct_name>() {
                        ::huiyu_gui::core::component::widget::table::TableItemData::get_value(concrete, field_name)
                    } else { None }
                }
            );
            ::huiyu_gui::core::component::widget::table::register_table_item_clone_fn::<#struct_name>();
        }

        impl ::huiyu_gui::core::component::widget::list::FieldGettable for #struct_name {
            fn get_field_value(&self, name: &str) -> Option<::huiyu_gui::common::Value> {
                self.get_field(name)
            }

            fn get_field_any(&self, name: &str) -> Option<Box<dyn ::std::any::Any + Send + Sync>> {
                match name {
                    #(#get_field_any_arms)*
                    _ => None,
                }
            }

            fn get_field_items(&self, name: &str) -> Option<Vec<Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>>> {
                match name {
                    #(#get_field_items_arms)*
                    _ => None,
                }
            }

            // advice #33：枚举本结构体的全部字段名，供 Tab 声明式 `pages:` 逐页 header_vars。
            fn get_field_names(&self) -> Vec<String> {
                vec![#(#field_names_str.to_string()),*]
            }
        }
    };

    expanded.into()
}

#[proc_macro_attribute]
pub fn widget(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;

    let fields = if let Data::Struct(data_struct) = &input.data {
        if let Fields::Named(fields_named) = &data_struct.fields { &fields_named.named } else {
            let expanded = quote! {
                compile_error!("Widget attribute can only be used on structs with named fields");
            };
            return expanded.into();
        }
    } else {
        let expanded = quote! {
            compile_error!("Widget attribute can only be used on structs");
        };
        return expanded.into();
    };

    let field_names: Vec<&Ident> = fields.iter()
        .filter_map(|f| f.ident.as_ref())
        .filter(|ident| *ident != "core")
        .collect();

    let field_types: Vec<&Type> = fields.iter()
        .filter(|f| f.ident.as_ref().map(|ident| *ident != "core").unwrap_or(false))
        .map(|f| &f.ty)
        .collect();

    let expanded = quote! {
        #[derive(huiyu_gui_macros::Widget)]
        pub struct #struct_name {
            pub core: huiyu_gui_core::component::widget::widget_core::WidgetCore,
            #(pub #field_names: #field_types,)*
        }
    };

    expanded.into()
}

/// Parse UI content to extract @-prefixed attribute values (handler names).
/// Attributes like `@click: "login"` or `@blur: "on_blur_username"` are collected.
/// Deduplicates handler names.
fn parse_callback_handlers(ui_content: &str) -> Vec<String> {
    let mut handlers = Vec::new();
    let mut seen = std::collections::HashSet::new();

    let re = Regex::new(r#"@[\w-]+\s*:\s*"([^"]+)""#).unwrap();
    for cap in re.captures_iter(ui_content) {
        if let Some(m) = cap.get(1) {
            let handler = m.as_str().to_string();
            if seen.insert(handler.clone()) {
                handlers.push(handler);
            }
        }
    }

    handlers
}

/// Resolve the UI file path from the `#[view("...")]` attribute on the struct
/// in the same source file.
///
/// Strategy: use `CARGO_MANIFEST_DIR` to find the project root, then scan
/// the `src/` directory for `.rs` files containing `#[view("...")]` on a struct
/// with the given name. The result is cached in `target/` for performance.
fn resolve_view_ui_file(struct_name: &Ident) -> Option<String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").ok()?;
    let src_dir = Path::new(&manifest_dir).join("src");

    // Walk .rs files to find #[view("...")] on the target struct
    if let Some(ui_file) = find_view_attr_in_dir(&src_dir, &struct_name.to_string()) {
        return Some(ui_file);
    }

    None
}

fn find_view_attr_in_dir(dir: &Path, target_struct: &str) -> Option<String> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_view_attr_in_dir(&path, target_struct) {
                return Some(found);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let content = fs::read_to_string(&path).ok()?;
            if let Some(found) = parse_view_attr_from_source(&content, target_struct) {
                return Some(found);
            }
        }
    }
    None
}

/// 从源代码内容中解析指定结构体的 #[view("...")] 属性值
/// 
/// # 参数
/// * `source` - Rust 源文件的内容
/// * `target_struct` - 目标结构体名称
/// 
/// # 返回值
/// 如果找到 view 属性则返回 UI 文件名，否则返回 None
fn parse_view_attr_from_source(source: &str, target_struct: &str) -> Option<String> {
    let file = syn::parse_file(source).ok()?;

    for item in &file.items {
        if let syn::Item::Struct(item_struct) = item {
            if item_struct.ident != target_struct {
                continue;
            }
            for attr in &item_struct.attrs {
                if attr.path().is_ident("view")
                    && let Ok(lit) = attr.parse_args::<LitStr>() {
                        return Some(lit.value());
                    }
            }
        }
    }
    None
}

/// 字段是否标了 `#[state]`（决策 D5：纯交互态字段，不参与 DSL 双向绑定）。
///
/// 背景：`#[view]` 为**每个**字段生成一对 `value.parse()` / `.to_string()` 臂，
/// 于是坐标元组、拖拽锚点这类交互态只能塞进无键 `thread_local!`（既没有可对偶的
/// DSL 文本，也常常不满足 `Clone`/`Display`）。`#[state]` 就是把这类字段从绑定臂里
/// 摘出来的显式标记——字段照常存在于结构体、照常 `Default`，只是不再被读写为字符串。
///
/// 该属性只给本宏自己看：展开时会被 [`strip_state_attrs`] 剥掉，业务侧无需注册。
fn field_is_state(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("state"))
}

/// 提取字段上的 `#[default = "字面量"]` 内容（advice.md §5.2）。
///
/// 用途：`#[view]` 生成 `impl Default` 时，若字段带此属性，用
/// `::core::str::FromStr::from_str(#lit).unwrap_or_default()` 替代 `Default::default()`——
/// 让业务能声明字段初值，不必再靠 `do_join` 类入口「空值 + 回落」样板。字面量类型限定为
/// `LitStr`：解析失败（写法非法 / 属性缺失）返回 `None`，回落 `Default::default()` 保持旧语义。
///
/// 该属性同样只给本宏看：`strip_state_attrs` 会一并剥除，业务侧无需注册。
fn field_default_lit(attrs: &[syn::Attribute]) -> Option<String> {
    for attr in attrs {
        // 两种等价写法（advice §27）：`#[default = "lit"]` 与 `#[state(default = "lit")]`。
        if !attr.path().is_ident("default") && !attr.path().is_ident("state") {
            continue;
        }
        if let Some(v) = meta_default_lit(&attr.meta) {
            return Some(v);
        }
    }
    None
}

/// 从 `Meta::NameValue`（`#[default = "lit"]`）或 `Meta::List`（`#[state(default = "lit")]`）
/// 中抽出字符串字面量初值。
fn meta_default_lit(meta: &syn::Meta) -> Option<String> {
    match meta {
        syn::Meta::NameValue(nv) if nv.path.is_ident("default") => {
            if let syn::Expr::Lit(expr_lit) = &nv.value
                && let syn::Lit::Str(s) = &expr_lit.lit
            {
                return Some(s.value());
            }
            None
        }
        syn::Meta::List(list) => {
            let nested = list
                .parse_args_with(syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
                .ok()?;
            for m in nested {
                if let Some(v) = meta_default_lit(&m) {
                    return Some(v);
                }
            }
            None
        }
        _ => None,
    }
}

/// 重发结构体定义前剥掉字段上的 `#[state]` / `#[default = "..."]` 属性
/// （其余 token 与逗号逐字保留）。
///
/// 不剥不行：属性宏的输出会在 name resolution 阶段被重新解析，届时已没有任何
/// proc_macro 认领 `state` / `default` 这个名字，残留即 `unknown attribute` 编译错误。
fn strip_state_attrs(
    fields: &syn::punctuated::Punctuated<syn::Field, syn::Token![,]>,
) -> syn::punctuated::Punctuated<syn::Field, syn::Token![,]> {
    let mut emitted = fields.clone();
    for field in &mut emitted {
        field.attrs.retain(|attr| !attr.path().is_ident("state") && !attr.path().is_ident("default"));
    }
    emitted
}

/// 从同一源文件中解析指定结构体的字段定义
/// 
/// # 参数
/// * `struct_name` - 目标结构体的标识符
/// 
/// # 返回值
/// `(字段名, 字段类型, 是否 #[state])` 的列表；第三位供调用方过滤绑定臂（决策 D5）
fn parse_struct_fields(struct_name: &Ident) -> Vec<(Ident, Type, bool)> {
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => dir,
        Err(_) => return Vec::new(),
    };
    let src_dir = Path::new(&manifest_dir).join("src");
    
    find_struct_fields_in_dir(&src_dir, &struct_name.to_string())
}

fn find_struct_fields_in_dir(dir: &Path, target_struct: &str) -> Vec<(Ident, Type, bool)> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };
    
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let result = find_struct_fields_in_dir(&path, target_struct);
            if !result.is_empty() {
                return result;
            }
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && let Ok(content) = fs::read_to_string(&path) {
                let result = parse_struct_fields_from_source(&content, target_struct);
                if !result.is_empty() {
                    return result;
                }
            }
    }
    Vec::new()
}

fn parse_struct_fields_from_source(source: &str, target_struct: &str) -> Vec<(Ident, Type, bool)> {
    let file = match syn::parse_file(source) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    for item in &file.items {
        if let syn::Item::Struct(item_struct) = item {
            if item_struct.ident != target_struct {
                continue;
            }
            
            let mut fields = Vec::new();
            if let syn::Fields::Named(fields_named) = &item_struct.fields {
                for field in &fields_named.named {
                    if let Some(ident) = &field.ident {
                        fields.push((ident.clone(), field.ty.clone(), field_is_state(&field.attrs)));
                    }
                }
            }
            return fields;
        }
    }
    Vec::new()
}

/// 扫描目标结构体的 impl 块是否声明了同步 `fn on_init(&mut self)` 钩子
/// （advice.md §5.2 · 生命周期钩子）。
///
/// 与 `#[view_impl]` 使用的 async `on_create` / `on_destroy` / `on_update` / `on_render` /
/// `on_leave` 不同，`on_init` 是**普通 inherent method**：在 `Self::default()` 之后同步调用一次，
/// 用于覆盖 `#[default = "..."]` 未表达的派生初值、拼接常量、注册一次性副作用等——不涉及视图挂窗、
/// 也不进 View trait。因此不需要 `#[callback]` 标注，也不需要走 `#[view_impl]` 的扫描链。
///
/// 判据：同 impl 块内存在一个签名严格匹配 `fn on_init(&mut self)` 的方法（返回 `()` 隐式；
/// 名称、参数类型是唯一硬要求，`pub` 与否都算）。找到即返回 `true`。
fn impl_has_on_init(struct_name: &Ident) -> bool {
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => dir,
        Err(_) => return false,
    };
    let src_dir = Path::new(&manifest_dir).join("src");
    find_on_init_in_dir(&src_dir, &struct_name.to_string())
}

fn find_on_init_in_dir(dir: &Path, target_struct: &str) -> bool {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if find_on_init_in_dir(&path, target_struct) {
                return true;
            }
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && let Ok(content) = fs::read_to_string(&path)
                && parse_file_has_on_init(&content, target_struct) {
                    return true;
                }
    }
    false
}

fn parse_file_has_on_init(source: &str, target_struct: &str) -> bool {
    let file = match syn::parse_file(source) {
        Ok(f) => f,
        Err(_) => return false,
    };
    for item in &file.items {
        let syn::Item::Impl(impl_block) = item else { continue };
        // 只吃直接 `impl Foo` 的 inherent block（`impl Trait for Foo` 上的 on_init 不参与）。
        if impl_block.trait_.is_some() {
            continue;
        }
        let syn::Type::Path(tp) = &*impl_block.self_ty else { continue };
        let Some(seg) = tp.path.segments.last() else { continue };
        if seg.ident != target_struct {
            continue;
        }
        for it in &impl_block.items {
            let syn::ImplItem::Fn(m) = it else { continue };
            if m.sig.ident != "on_init" {
                continue;
            }
            // 参数须是 `&mut self`（不接受 `self` / `&self` / `self: Box<Self>` 变体，
            // 也不允许额外参数——业务若想传参可先存字段再 on_init 里读）。
            let ok = matches!(
                m.sig.inputs.first(),
                Some(syn::FnArg::Receiver(r)) if r.reference.is_some() && r.mutability.is_some()
            );
            let no_extra_args = m.sig.inputs.len() == 1;
            // 返回类型必须是 `()`（省略即视为 unit）。
            let returns_unit = matches!(m.sig.output, syn::ReturnType::Default);
            if ok && no_extra_args && returns_unit {
                return true;
            }
        }
    }
    false
}

/// Read and parse UI file, returning the content.
///
/// 读取后展开其中的 `Include` 标签（递归引用其它 .ui 文件内容），
/// 相对路径以当前 .ui 文件所在目录为基准解析。展开结果被烤入 `ui_str`，
/// 使编译期烤入与回调 handler 收集均覆盖 include 内容。
///
/// 路径解析顺序：先 `<crate 父目录>/assets/<name>`（workspace 公共资源惯例），
/// 命中不到再回退 `<crate 自身>/assets/<name>`（资源随 crate 归档，如 designer/example）。
///
/// 返回 `(展开后内容, 命中的真实文件路径, 被 `Include` 递归读进去的文件清单)`：真实路径烤入
/// 视图的 `ui_path` 字段，使运行期热重载（文件监控 / `reload_ui` 读盘）不再依赖工作目录对
/// 相对串的猜测；依赖清单供 [`ui_dep_anchor`] 生成 `include_bytes!` 锚点。
fn read_ui_file(ui_file_name: &str) -> Result<(String, String, Vec<std::path::PathBuf>), String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|e| format!("Failed to get CARGO_MANIFEST_DIR: {}", e))?;
    // 与 `start_view = "ui/main"` 同口径：`#[view("ui/main")]` 省略扩展名时也自动补 `.ui`，
    // 避免「文件明明在 assets/ui/main.ui，却报 Failed to get UI file」。
    let names: Vec<String> = if ui_file_name.ends_with(".ui") {
        vec![ui_file_name.to_string()]
    } else {
        vec![format!("{ui_file_name}.ui"), ui_file_name.to_string()]
    };
    let bases: Vec<PathBuf> = [
        Path::new(&manifest_dir).parent().map(|p| p.join("assets")),
        Some(Path::new(&manifest_dir).join("assets")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut tried: Vec<String> = Vec::new();
    let mut ui_path: Option<PathBuf> = None;
    for base in &bases {
        for name in &names {
            let p = base.join(name);
            tried.push(p.display().to_string());
            if p.is_file() {
                ui_path = Some(p);
                break;
            }
        }
        if ui_path.is_some() {
            break;
        }
    }
    let ui_path = ui_path.ok_or_else(|| {
        format!("找不到 UI 文件 '{}'（已按以下顺序查找：{}）", ui_file_name, tried.join(", "))
    })?;
    let resolved = ui_path.to_string_lossy().into_owned();
    let content = fs::read_to_string(&ui_path)
        .map_err(|e| format!("Failed to read UI file '{}': {}", ui_path.display(), e))?;
    let base_dir = ui_path.parent().unwrap_or(Path::new("."));
    let mut deps = Vec::new();
    let expanded = huiyu_gui_ui::tree::include::expand_includes_with_deps(&content, base_dir, &mut deps)?;
    // 结构门禁：把「运行期静默白屏」提前为「编译期红编」。走与运行期同一个 tokenizer 词法器，
    // 只校花括号配平与 `{{}}` 闭合，字符串/模板/插值内的花括号不误计（见 validate_layout_structure）。
    if let Err(e) = huiyu_gui_ui::tree::tokenizer::validate_layout_structure(&expanded) {
        return Err(format!("UI 结构校验失败（{}）：{}", resolved, e));
    }
    Ok((expanded, resolved, deps))
}

/// 生成一条「`.ui` 依赖锚点」常量（框架侧首选方案）。
///
/// **要解决的问题**：`#[view("ui/x.ui")]` 在**宏展开期**用 `std::fs::read_to_string` 读盘并把内容
/// 内联进生成代码。proc-macro 发不出 `cargo:rerun-if-changed`，于是 `.ui` 与 crate 在 cargo 的
/// 指纹体系里**没有任何依赖边**：只改 `.ui` 时 `cargo build` 直接 `Finished`、无警告、产物里仍是
/// 旧布局——静默陈旧，极易被误判成渲染或事件派发问题。
///
/// **做法**：宏仍需在展开期读盘（要据此生成 handler 分发与 `{{}}` 绑定臂，纯 `include_str!` 延迟
/// 解析做不到），但额外为**主文件与每一个被 `Include` 读进去的文件**生成一条 `include_bytes!`。
/// `include_bytes!` 由 rustc 记入 `dep-info`，因此拿到「改 `.ui` 即重编」这条直觉，零额外机制。
/// 锚点只被编译器用作依赖记录，不占运行期内存（`const` 未被引用即不物化）。
///
/// 命名按结构体区分（`__HYGUI_UI_DEPS_<视图名>`），同一模块内多个视图不会撞名。
/// 只有 `#[view]` 发锚点：`#[view_impl]` 读的是同一个文件，不需也不应重复登记。
fn ui_dep_anchor(const_name: &str, paths: &[PathBuf]) -> proc_macro2::TokenStream {
    // `const_name` 由调用方用结构体名拼装，必然是合法标识符；为空（异常调用）时直接不发锚点，
    // 免得 `Ident::new` 在 proc-macro 内部 panic（那种报错定位不到用户代码）。
    if const_name.is_empty() {
        return proc_macro2::TokenStream::new();
    }
    let name = syn::Ident::new(const_name, proc_macro2::Span::call_site());
    let entries: Vec<proc_macro2::TokenStream> = paths
        .iter()
        .map(|p| {
            let lit = proc_macro2::Literal::string(&p.to_string_lossy());
            quote! { ::core::include_bytes!(#lit) as &[u8] }
        })
        .collect();
    quote! {
        /// 由 `huiyu-gui` 宏生成：把本视图实际读过的 `.ui` 文件登记进 rustc 的
        /// `dep-info`，使「只改 `.ui`」也能触发重编译。请勿引用、请勿删除。
        #[doc(hidden)]
        #[allow(dead_code, unused, non_upper_case_globals)]
        const #name: &[&[u8]] = &[ #(#entries),* ];
    }
}

/// 回调方法的参数模式
enum CallbackParamMode {
    /// 无额外参数: async fn handler(&mut self)
    None,
    /// 接收完整 Event: async fn handler(&mut self, &Event)
    Event,
    /// 自动提取参数: async fn handler(&mut self, index: usize, item_value: ItemValue<()>, ...)
    Extracted(Vec<ExtractedParam>),
}

/// 从 Event 中提取的单个参数描述
struct ExtractedParam {
    name: Ident,
    expr: proc_macro2::TokenStream,  // 从 __event 提取该参数的表达式
}

/// 分析回调方法签名，确定参数提取模式
fn analyze_callback_params(inputs: &syn::punctuated::Punctuated<syn::FnArg, syn::Token![,]>) -> CallbackParamMode {
    // 跳过 &self 参数
    let args: Vec<_> = inputs.iter().skip(1).collect();

    if args.is_empty() {
        return CallbackParamMode::None;
    }

    // 检查是否是 (&Event) 模式
    if args.len() == 1
        && let syn::FnArg::Typed(pat_type) = &args[0] {
            let ty = &*pat_type.ty;
            if let Type::Reference(type_ref) = ty
                && let Type::Path(type_path) = &*type_ref.elem
                    && let Some(seg) = type_path.path.segments.last()
                        && seg.ident == "Event" {
                            return CallbackParamMode::Event;
                        }
        }

    // 解析每个参数，生成从 Event 提取的表达式
    let mut extracted = Vec::new();
    for arg in &args {
        if let syn::FnArg::Typed(pat_type) = arg {
            let param_name = match &*pat_type.pat {
                Pat::Ident(ident) => ident.ident.clone(),
                _ => continue,
            };
            // 直接从 AST Type 节点判断参数类型（避免字符串丢失泛型参数）
            let extract_expr = extract_callback_param_expr(&pat_type.ty);
            extracted.push(ExtractedParam { name: param_name, expr: extract_expr });
        }
    }

    if extracted.is_empty() {
        CallbackParamMode::None
    } else {
        CallbackParamMode::Extracted(extracted)
    }
}

/// 将 Type 转为字符串表示（用于匹配），保留泛型参数
fn type_to_string(ty: &Type) -> String {
    let mut s = String::new();
    fn push_type(ty: &Type, s: &mut String) {
        match ty {
            Type::Path(p) => {
                for seg in p.path.segments.iter() {
                    if !s.is_empty() { s.push_str(" :: "); }
                    s.push_str(&seg.ident.to_string());
                    // 保留泛型参数，如 ItemValue<Data> → ItemValue<Data>
                    if !seg.arguments.is_empty() {
                        let args = &seg.arguments;
                        if let syn::PathArguments::AngleBracketed(ab) = args {
                            s.push('<');
                            for (j, arg) in ab.args.iter().enumerate() {
                                if j > 0 { s.push_str(", "); }
                                match arg {
                                    syn::GenericArgument::Type(inner_ty) => {
                                        push_type(inner_ty, s);
                                    }
                                    syn::GenericArgument::Lifetime(lt) => {
                                        s.push('\'');
                                        s.push_str(&lt.ident.to_string());
                                    }
                                    _ => { s.push('_'); }
                                }
                            }
                            s.push('>');
                        }
                    }
                }
            }
            Type::Reference(r) => {
                s.push('&');
                if r.lifetime.is_some() { s.push('\''); }
                push_type(&r.elem, s);
            }
            _ => { s.push('_'); }
        }
    }
    push_type(ty, &mut s);
    s
}

/// 从回调参数的 AST Type 节点生成从 Event 提取参数值的表达式
/// 直接操作 AST，避免字符串转换丢失泛型参数
fn extract_callback_param_expr(ty: &Type) -> proc_macro2::TokenStream {
    let ty_str = type_to_string(ty);

    // 检查基础类型
    match ty_str.as_str() {
        "usize" => return quote! { __event.item_index.unwrap_or(0) },
        "u64" => return quote! { __event.item_index.unwrap_or(0) as u64 },
        "i32" => return quote! { __event.item_index.unwrap_or(0) as i32 },
        "i64" => return quote! { __event.item_index.unwrap_or(0) as i64 },
        "String" | "&str" => return quote! { __event.item_data.clone().unwrap_or_default() },
        "Option<usize>" => return quote! { __event.item_index },
        "Option<String>" => return quote! { __event.item_data.clone() },
        "Value" => return quote! {
            __event.value.clone().unwrap_or_else(|| ::huiyu_gui::common::value::Value::String(__event.item_data.clone().unwrap_or_default()))
        },
        _ => {}
    }

    // 检查 ItemValue<T> — 直接从 AST 提取泛型 T
    if let Type::Path(p) = ty
        && let Some(seg) = p.path.segments.last()
            && seg.ident == "ItemValue"
                && let syn::PathArguments::AngleBracketed(ab) = &seg.arguments
                    && let Some(syn::GenericArgument::Type(inner_ty)) = ab.args.first() {
                        let inner_str = type_to_string(inner_ty);
                        let is_primitive = matches!(
                            inner_str.as_str(),
                            "" | "()" | "usize" | "u64" | "i32" | "i64" | "u32" | "String"
                        );
                        if is_primitive {
                            return quote! {
                                ::huiyu_gui::common::value::ItemValue::Value(
                                    ::huiyu_gui::common::value::Value::String(
                                        __event.item_data.clone().unwrap_or_default()
                                    )
                                )
                            };
                        } else {
                            // 结构体类型：优先取事件携带的行结构体（List 点击/拖拽链路随事件带 any）；
                            // 组件未携带时（如 Tree 的 @click 只给显示文本）降级为 Value 变体而非
                            // expect 崩溃——否则 Tree 绑定视图只要声明了 ItemValue<Struct> 参数，
                            // 点树节点即崩 UI 线程（实机走查 designer 对象树复现，2026-11-09）。
                            return quote! {
                                match __event.item_data_any.as_ref()
                                    .and_then(|any| any.downcast_ref::<#inner_ty>())
                                    .map(|v| v.clone())
                                {
                                    Some(__v) =>
                                        ::huiyu_gui::common::value::ItemValue::Struct(__v),
                                    None => ::huiyu_gui::common::value::ItemValue::Value(
                                        ::huiyu_gui::common::value::Value::String(
                                            __event.item_data.clone().unwrap_or_default(),
                                        )
                                    ),
                                }
                            };
                        }
                    }

    // 其他类型（裸结构体）：优先从 item_data_any downcast；未携带时降级 Value 变体（同上，
    // 避免 Tree 等只给显示文本的事件源把声明了结构体参数的回调崩掉）。
    quote! {
        match __event.item_data_any.as_ref()
            .and_then(|any| any.downcast_ref::<#ty>())
            .map(|v| v.clone())
        {
            Some(__v) =>
                ::huiyu_gui::common::value::ItemValue::Struct(__v),
            None => ::huiyu_gui::common::value::ItemValue::Value(
                ::huiyu_gui::common::value::Value::String(
                    __event.item_data.clone().unwrap_or_default(),
                )
            ),
        }
    }
}

/// View macro: parses the UI file, generates struct + Default + helpers.
/// Does NOT generate CallbackHandler impl (use #[view_impl] for that).
///
/// 字段属性 `#[state]`（决策 D5）：把字段标成**纯交互态**，跳过全部 DSL 绑定臂
/// （`set_field_inner`/`get_field_inner`/select·list·tree·table 数据臂），
/// 于是 `(f32, f32)`、`Cell<…>`、坐标锚点这类既无 DSL 文本可对偶、又不必满足
/// `FromStr + Display + Clone` 的字段可以直接留在视图结构体里，不必再退到
/// 无键 `thread_local!`（那正是多实例/多窗口下状态串味的根因）。
/// 该属性在展开时被剥掉，字段本身照常存在、照常参与 `Default` 初始化。
///
/// ```ignore
/// #[view("demo.ui")]
/// pub struct Demo {
/// pub count: i32,                 // 参与绑定：.ui 里可写 {{count}}
/// #[state]
/// pub drag_anchor: (f32, f32),    // 纯交互态：不进任何绑定臂
/// }
/// ```
#[proc_macro_attribute]
pub fn view(attr: TokenStream, item: TokenStream) -> TokenStream {
    let ui_file_name = if attr.is_empty() {
        "index.ui".to_string()
    } else {
        let lit: LitStr = if let Ok(lit) = syn::parse2(attr.into()) { lit } else {
            let expanded = quote! {
                compile_error!("View attribute expects a string literal, e.g., #[view(\"login.ui\")]");
            };
            return expanded.into();
        };
        lit.value()
    };

    let (ui_content, ui_resolved_path, ui_dep_paths) = match read_ui_file(&ui_file_name) {
        Ok(res) => res,
        Err(e) => {
            let expanded = quote! {
                compile_error!(#e);
            };
            return expanded.into();
        }
    };
    // 内容/路径以字符串字面量形式烤入（Literal → TokenStream → Expr，供 quote 插值）
    let ui_content = syn::parse_str::<syn::Expr>(&proc_macro2::Literal::string(&ui_content).to_string())
        .expect("string literal parses as expr");
    let ui_path_lit = syn::parse_str::<syn::Expr>(&proc_macro2::Literal::string(&ui_resolved_path).to_string())
        .expect("string literal parses as expr");

    let input: DeriveInput = match syn::parse(item.clone()) {
        Ok(input) => input,
        Err(e) => {
            return e.to_compile_error().into();
        }
    };

    let struct_name = &input.ident;
    let vis = &input.vis;

    // 把主 .ui 与 Include 递归读进去的文件一起登记成 `include_bytes!` 锚点，
    // 使「只改 .ui」也能被 rustc 的 dep-info 看见（宏展开期读盘本身发不出 rerun-if-changed）。
    let mut dep_list: Vec<PathBuf> = Vec::new();
    dep_list.push(PathBuf::from(&ui_resolved_path));
    for p in &ui_dep_paths {
        if !dep_list.iter().any(|q| q == p) {
            dep_list.push(p.clone());
        }
    }
    let ui_dep_anchor = ui_dep_anchor(
        &format!("__HYGUI_UI_DEPS_{}", struct_name),
        &dep_list,
    );

    let (original_fields, is_unit_struct) = if let Data::Struct(data_struct) = &input.data {
        match &data_struct.fields {
            Fields::Named(fields_named) => (Some(&fields_named.named), false),
            Fields::Unit => (None, true),
            Fields::Unnamed(_) => {
                let expanded = quote! {
                    compile_error!("View attribute can only be used on structs with named fields or unit structs");
                };
                return expanded.into();
            }
        }
    } else {
        let expanded = quote! {
            compile_error!("View attribute can only be used on structs");
        };
        return expanded.into();
    };

    let ui_name_value = ui_file_name.strip_suffix(".ui").unwrap_or(&ui_file_name);

    if let Some(fields) = original_fields {
        let has_ui_name_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "ui_name").unwrap_or(false)
        });
        let has_ui_str_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "ui_str").unwrap_or(false)
        });
        // `dirty_fields` 同样是宏追加的隐藏字段，用户源码里若有同名字段会撞成
        // 「重复字段」这种极难定位的错误，故与 ui_* 同口径提前给出定向编译错误。
        let has_dirty_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "dirty_fields").unwrap_or(false)
        });
        // `throttle_enabled`（回灌节流的惰性 opt-in 开关）同上。
        let has_throttle_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "throttle_enabled").unwrap_or(false)
        });
        // `__hyui_fp_cache`（集合指纹快照缓存，自动标脏 diff 用）同上。
        let has_fp_cache_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "__hyui_fp_cache").unwrap_or(false)
        });

        if has_ui_name_field {
            let expanded = quote! {
                compile_error!("Struct already has a 'ui_name' field, View macro will add this field automatically");
            };
            return expanded.into();
        }
        if has_ui_str_field {
            let expanded = quote! {
                compile_error!("Struct already has a 'ui_str' field, View macro will add this field automatically");
            };
            return expanded.into();
        }
        if has_dirty_field {
            let expanded = quote! {
                compile_error!("Struct already has a 'dirty_fields' field, View macro will add this field automatically");
            };
            return expanded.into();
        }
        if has_throttle_field {
            let expanded = quote! {
                compile_error!("Struct already has a 'throttle_enabled' field, View macro will add this field automatically");
            };
            return expanded.into();
        }
        if has_fp_cache_field {
            let expanded = quote! {
                compile_error!("Struct already has a '__hyui_fp_cache' field, View macro will add this field automatically");
            };
            return expanded.into();
        }
    }

    let field_names: Vec<&Ident> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter_map(|f| f.ident.as_ref())
        .collect();

    // advice.md §5.2 · 字段初值声明：为每个字段生成一条初值 token——
    // 若字段带 `#[default = "字面量"]`，走 `::core::str::FromStr::from_str(lit).unwrap_or_default()`
    // （`String` 用 `Into<String>::into` 保留可读性）；否则维持 `Default::default()` 逐字回归。
    // 与 `#[state]` 独立正交：绑定臂只看 `#[state]`，初值只看 `#[default]`，两者可共存。
    let field_default_inits: Vec<proc_macro2::TokenStream> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter_map(|f| {
            let name = f.ident.as_ref()?;
            let lit = field_default_lit(&f.attrs)?;
            let ty = &f.ty;
            let ty_str = quote!(#ty).to_string();
            // String 与 &str 直接给字面量（避免 `String::from_str` 的 Err 分支冗余）；
            // 其余类型统一走 FromStr::from_str().unwrap_or_default()——与既有绑定臂的
            // `value.parse()` 口径完全一致（`Vec` 类字段本就绑不进 DSL，声明 `#[default]`
            // 也无效但不会因此红编，回落 Default）。
            // `#[state(default = "Skin::Blue")]` 这类带路径/调用的构造表达式直接落为 Rust 初值，
            // 不要求字段类型实现 `Default` 或 `FromStr`（advice §27）。
            let expr_init = syn::parse_str::<syn::Expr>(&lit).ok().filter(|e| {
                matches!(e, syn::Expr::Path(p) if p.path.segments.len() > 1)
                    || matches!(e, syn::Expr::Call(_))
            });
            let init = if let Some(expr) = expr_init {
                quote! { #expr }
            } else if ty_str.contains("String") || ty_str.contains("& str") || ty_str.contains("&str") {
                quote! { ::std::string::ToString::to_string(#lit) }
            } else if ty_str.contains("Option <") || ty_str.contains("Option<") {
                // Option<T>：把字面量视作 Some(T::from_str(...)) 尝试；解析失败退化为 None。
                quote! { ::core::str::FromStr::from_str(#lit).ok() }
            } else if ty_str == "bool" {
                // bool 的 FromStr 只吃 "true"/"false"，其它字面量退化为 Default::default()。
                quote! { ::core::str::FromStr::from_str(#lit).unwrap_or_default() }
            } else {
                quote! { ::core::str::FromStr::from_str(#lit).unwrap_or_default() }
            };
            Some(quote! { #name: #init })
        })
        .collect();
    // 字段名 → 是否已有 `#[default]` 生成：供下面 impl Default 生成时剔除对应 `Default::default()` 位。
    let default_covered: std::collections::HashSet<String> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter(|f| field_default_lit(&f.attrs).is_some())
        .filter_map(|f| f.ident.as_ref().map(|i| i.to_string()))
        .collect();
    // 未被 `#[default]` 覆盖的字段仍走 `Default::default()`，与旧行为逐字一致。
    let field_plain_inits: Vec<proc_macro2::TokenStream> = field_names
        .iter()
        .filter(|n| !default_covered.contains(&n.to_string()))
        .map(|n| quote! { #n: ::core::default::Default::default() })
        .collect();

    // advice.md §5.2 · `on_init` 生命周期钩子：`#[view]` 生成 `new()` 时同步扫源文件，
    // 若同 impl 块命中 `fn on_init(&mut self)`，`new()` 内 `Self::default()` 之后立即调一次。
    // 这是**同步 inherent method**——不参与 View trait 的 async 生命周期（`on_create` 等），
    // 供业务在字段构造完、尚未挂窗之前完成初值覆盖 / 常量拼接 / 一次性副作用。
    let has_on_init = impl_has_on_init(struct_name);
    let new_body = if has_on_init {
        // 用 `Self::default()` 而非 `::core::default::Default::default()`：后者要求
        // 变量类型能被反推，但 `.on_init()` 是 inherent method、`__hyui_v` 的类型只能靠
        // 函数返回 `-> Self` 回推——rustc 的推断图有时会在这一步报 E0282。写成 `Self::default()`
        // 直接把类型钉到当前 impl 块，无歧义。
        quote! {
            let mut __hyui_v = Self::default();
            __hyui_v.on_init();
            __hyui_v
        }
    } else {
        quote! { Self::default() }
    };

    let user_fields: Vec<_> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter_map(|f| {
            let name = f.ident.as_ref()?;
            let name_str = name.to_string();
            if name_str == "ui_name" || name_str == "ui_str" {
                return None;
            }
            Some((name, &f.ty, field_is_state(&f.attrs)))
        })
        .collect();

    // 决策 D5：`#[state]` 字段是纯交互态（坐标、锚点、瞬时标志…），既没有可对偶的 DSL
    // 文本、也常不满足 Clone/Display/FromStr，故下面所有绑定臂生成器只吃这份过滤后的清单。
    // 注意 `field_names`（Default 初始化用）**不**过滤——字段仍真实存在于结构体上。
    let binding_fields: Vec<_> = user_fields
        .iter()
        .copied()
        .filter(|(_, _, is_state)| !*is_state)
        .map(|(name, ty, _)| (name, ty))
        .collect();

    let set_field_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();
        
        if ty_str.contains("Vec <") || ty_str.contains("Vec<") {
            quote! {
                #field_name_str => {
                    // Vec types are not parsed from UI bindings
                }
            }
        } else if ty_str.contains("Option <") || ty_str.contains("Option<") {
            quote! {
                #field_name_str => {
                    self.#field_name = Some(value.to_string());
                }
            }
        } else if ty_str.contains("String") {
            quote! {
                #field_name_str => {
                    self.#field_name = value.to_string();
                }
            }
        } else {
            quote! {
                #field_name_str => {
                    if let Ok(parsed) = value.parse() {
                        self.#field_name = parsed;
                    }
                }
            }
        }
    }).collect();

    let get_field_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();
        
        if ty_str.contains("Vec <") || ty_str.contains("Vec<") {
            quote! {
                #field_name_str => None,
            }
        } else if ty_str.contains("Option <") || ty_str.contains("Option<") {
            quote! {
                #field_name_str => self.#field_name.clone(),
            }
        } else if ty_str.contains("String") {
            quote! {
                #field_name_str => Some(self.#field_name.clone()),
            }
        } else {
            quote! {
                #field_name_str => Some(self.#field_name.to_string()),
            }
        }
    }).collect();

    let _get_select_options_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();

        // 提取 Vec<T> 中的 T 类型字符串
        let inner_ty = ty_str
            .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
            .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
            .unwrap_or("")
            .trim()
            .to_string();

        // 只有明确是 Option/Sel/Select 相关的 Vec 才调用 to_select_option()（Select 组件选项）
        // 其他 Vec（如 List 数据结构体 Data/User 等）返回 None，避免编译错误
        let is_select_option_type = !inner_ty.is_empty()
            && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));

        if (ty_str.contains("Vec <") || ty_str.contains("Vec<"))
            && (ty_str.contains("Vec < String >") || ty_str.contains("Vec<String>"))
        {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui::core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .enumerate()
                        .map(|(i, item)| ::huiyu_gui::core::component::widget::select::SelectOption::new(item, &i.to_string()))
                        .collect();
                    Some(opts)
                }
            }
        } else if is_select_option_type {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui::core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .map(|item| item.to_select_option())
                        .collect();
                    Some(opts)
                }
            }
        } else {
            quote! {
                #field_name_str => None,
            }
        }
    }).collect();

    let expanded = if is_unit_struct {
        quote! {
            // `.ui` 依赖锚点（`include_bytes!` ⇒ rustc dep-info），未引用不物化。
            #ui_dep_anchor

            #vis struct #struct_name {
                pub ui_name: String,
                pub ui_str: String,
                pub ui_path: String,
                ///  框架内部脏字段集（`mark_dirty` 写入、回调收尾消费），由宏自动生成。
                #[doc(hidden)]
                pub dirty_fields: ::std::vec::Vec<String>,
                ///  回灌节流开关（**惰性 opt-in**，恒 `false` 起步）：`dirty_fields()` 只在它为
                /// `true` 时才交出脏集，否则返回 `None`（= 未知 ⇒ 框架全量回灌）。由宏自动生成。
                #[doc(hidden)]
                pub throttle_enabled: bool,
                /// 集合绑定字段的**指纹快照缓存**：`__hyui_collection_diff`
                /// 比对、`__hyui_commit_fp_snapshot` 在回灌做完后推进。由宏自动生成。
                #[doc(hidden)]
                pub __hyui_fp_cache: ::std::collections::HashMap<&'static str, (usize, ::std::string::String)>,
            }

            impl Default for #struct_name {
                fn default() -> Self {
                    Self {
                        ui_name: #ui_name_value.to_string(),
                        ui_str: #ui_content.to_string(),
                        ui_path: #ui_path_lit.to_string(),
                        dirty_fields: ::std::vec::Vec::new(),
                        throttle_enabled: false,
                        __hyui_fp_cache: ::std::collections::HashMap::new(),
                    }
                }
            }

            impl #struct_name {
                pub fn new() -> Self {
                    #new_body
                }
                
                pub fn set_field_inner(&mut self, _name: &str, _value: &str) {}
                
                pub fn get_field_inner(&self, _name: &str) -> Option<String> { None }
            }
        }
    } else {
        let original_fields = original_fields.unwrap();
        // `#[state]` 只是给宏看的标记，重发定义时必须剥掉，否则 name resolution 认不下这个属性。
        let emitted_fields = strip_state_attrs(original_fields);
        quote! {
            // `.ui` 依赖锚点（主文件 + Include 递归文件），见 [`ui_dep_anchor`]。
            #ui_dep_anchor

            #vis struct #struct_name {
                #emitted_fields
                pub ui_name: String,
                pub ui_str: String,
                pub ui_path: String,
                ///  框架内部脏字段集（`mark_dirty` 写入、回调收尾消费），由宏自动生成。
                /// 不参与任何 `{{}}` 绑定臂生成（`ui_*` 同理）——它由本宏追加，源码里不存在。
                #[doc(hidden)]
                pub dirty_fields: ::std::vec::Vec<String>,
                ///  回灌节流开关（**惰性 opt-in**，恒 `false` 起步）：`dirty_fields()` 只在它为
                /// `true` 时才交出脏集，否则返回 `None`（= 未知 ⇒ 框架全量回灌），业务从未标过脏的
                /// 视图因此与  之前逐字一致。同由本宏追加，不参与任何绑定臂生成。
                #[doc(hidden)]
                pub throttle_enabled: bool,
                /// 集合绑定字段的**指纹快照缓存**：`__hyui_collection_diff`
                /// 比对、`__hyui_commit_fp_snapshot` 在回灌做完后推进。同由本宏追加，不参与绑定臂生成。
                #[doc(hidden)]
                pub __hyui_fp_cache: ::std::collections::HashMap<&'static str, (usize, ::std::string::String)>,
            }

            impl Default for #struct_name {
                fn default() -> Self {
                    Self {
                        // 无 `#[default]` 标注的字段走 `Default::default()`（旧行为逐字回归）；
                        // 有标注的走下面 `#(#field_default_inits),*` 分支——由 `#[view]` 生成的
                        // `FromStr::from_str(lit).unwrap_or_default()` / String `to_string(lit)`。
                        #( #field_plain_inits, )*
                        #( #field_default_inits, )*
                        ui_name: #ui_name_value.to_string(),
                        ui_str: #ui_content.to_string(),
                        ui_path: #ui_path_lit.to_string(),
                        dirty_fields: ::std::vec::Vec::new(),
                        throttle_enabled: false,
                        __hyui_fp_cache: ::std::collections::HashMap::new(),
                    }
                }
            }

            impl #struct_name {
                pub fn new() -> Self {
                    #new_body
                }
                
                pub fn set_field_inner(&mut self, name: &str, value: &str) {
                    match name {
                        #(#set_field_arms)*
                        _ => {}
                    }
                }
                
                pub fn get_field_inner(&self, name: &str) -> Option<String> {
                    match name {
                        #(#get_field_arms)*
                        _ => None,
                    }
                }
            }
        }
    };

    expanded.into()
}

/// view_impl 属性宏实现
/// 
/// 用于包含回调方法的 impl 块的属性宏。
/// 扫描 UI 文件以收集 @ 前缀属性中的处理函数名称，
/// 然后与 impl 块中标记了 #`callback` 的方法进行匹配。
/// 
/// # 功能说明
/// - 标记了 #`callback` 的方法会被注册为回调处理器
/// - 如果方法签名包含 &Event 参数，事件对象会被传递给方法
/// - 如果方法签名没有额外参数，则不传递事件对象
/// - 所有标记了 #`callback` 的方法都会被分发（含 update_region 片段 .ui 中引用的回调）
/// 
/// UI 文件路径会自动从同一源文件中结构体的 #[view("...")] 属性解析，
/// 无需再次指定。
/// 
/// # 使用示例
/// ```ignore
/// #[view("index.ui")]
/// pub struct MyView { ... }
/// 
/// #[view_impl]
/// impl MyView {
/// #[callback]
/// pub async fn on_click(&mut self) { ... }  // 不接收事件
///
/// #[callback]
/// pub async fn on_change(&mut self, event: &Event) { ... }  // 接收事件
/// }
/// ```
#[proc_macro_attribute]
pub fn view_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut impl_block: syn::ItemImpl = match syn::parse(item) {
        Ok(impl_block) => impl_block,
        Err(e) => {
            return e.to_compile_error().into();
        }
    };

    // Get the struct name from the impl block
    let struct_name = match &*impl_block.self_ty {
        syn::Type::Path(type_path) => {
            type_path.path.segments.last().map(|s| s.ident.clone())
        }
        _ => None
    };

    let struct_name = if let Some(name) = struct_name { name } else {
        let expanded = quote! {
            compile_error!("view_impl can only be used on impl blocks with a named type");
        };
        return expanded.into();
    };

    // Resolve UI file path from the #[view("...")] attribute on the struct in the same source file
    let ui_file_name = resolve_view_ui_file(&struct_name);
    
    // Parse struct fields from the same source file
    let user_fields = parse_struct_fields(&struct_name);
    // 决策 D5：与 `view` 宏同口径——`#[state]` 字段不参与下面 6 处绑定臂生成。
    // 两处必须同时过滤，否则 `get_field_any`/`get_tree_items` 等仍会要求该类型 Clone + Any。
    let binding_fields: Vec<(Ident, Type)> = user_fields
        .into_iter()
        .filter(|(_, _, is_state)| !*is_state)
        .map(|(name, ty, _)| (name, ty))
        .collect();

    // **回灌节流惰性 opt-in** 的判定材料：本视图的集合类绑定字段（`Vec<T>` 型）名单。
    // `mark_dirty` 只有标到名单内的字段才打开节流；标到名单外（写错的字段名 / 纯标量属性）
    // 一律维持「未知 ⇒ 全量」。判据与下面各绑定臂用的同一句 `Vec` 识别完全一致，不另建一套；
    // `#[state]` 字段已被 `binding_fields` 排除（它们本就不进任何数据回灌通道）。
    let collection_names: Vec<String> = binding_fields
        .iter()
        .filter(|(_, ty)| {
            let ty_str = quote!(#ty).to_string();
            ty_str.contains("Vec <") || ty_str.contains("Vec<")
        })
        .map(|(name, _)| name.to_string())
        .collect();
    // 无集合字段时直接恒 `false`（`matches!` 不接受空模式列表）：这类视图本就无集合可节流。
    let is_collection_field_fn = if collection_names.is_empty() {
        quote! {
            #[doc(hidden)]
            pub fn __hyui_is_collection_field(_name: &str) -> bool { false }
        }
    } else {
        quote! {
            #[doc(hidden)]
            pub fn __hyui_is_collection_field(name: &str) -> bool {
                matches!(name, #( #collection_names )|*)
            }
        }
    };

    // **集合自动标脏**的指纹臂：对每个 `Vec<T>` 绑定字段生成
    // `(len, 首行键)` 指纹，**绝不 clone 整表**（成本远小于  砍掉的整表回灌）。
    // 首行键提取与数据回灌通道严格同源，不另立判据：
    // - Select 选项类字段（识别口径同 `get_select_options` 臂）⇒ `to_select_option()` 的
    //   `label|value`（unit 分隔符防拼接撞指纹）；
    // - 其余 `Vec<T>` ⇒ `TableItemData::key(首行)`——该 bound 今天已被
    //   `get_field_as_table_items` 臂对同批字段强制要求，指纹臂零新增约束。
    // 空表指纹 = `(0, "")`：0→N 的填充必然被 len 抓到。
    let fingerprint_arms: Vec<proc_macro2::TokenStream> = binding_fields
        .iter()
        .filter_map(|(field_name, field_type)| {
            let field_name_str = field_name.to_string();
            let ty_str = quote!(#field_type).to_string();
            if !(ty_str.contains("Vec <") || ty_str.contains("Vec<")) {
                return None;
            }
            let inner_ty = ty_str
                .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
                .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
                .unwrap_or("")
                .trim()
                .to_string();
            let is_select_option_type = !inner_ty.is_empty()
                && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));
            Some(if is_select_option_type {
                quote! {
                    #field_name_str => (
                        self.#field_name.len(),
                        self.#field_name.first().map(|item| {
                            let opt = item.to_select_option();
                            ::std::format!("{}\u{1f}{}", opt.label, opt.value)
                        }).unwrap_or_default(),
                    ),
                }
            } else {
                quote! {
                    #field_name_str => (
                        self.#field_name.len(),
                        self.#field_name.first().map(|item|
                            ::huiyu_gui::core::component::widget::table::TableItemData::key(item)
                        ).unwrap_or_default(),
                    ),
                }
            })
        })
        .collect();
    let collection_names_str: Vec<String> = collection_names.clone();
    let collection_diff_fn = if collection_names_str.is_empty() {
        quote! {
            #[doc(hidden)]
            pub fn __hyui_collection_names() -> &'static [&'static str] { &[] }

            #[doc(hidden)]
            pub fn __hyui_collection_diff(&self) -> ::std::vec::Vec<String> {
                ::std::vec::Vec::new()
            }

            #[doc(hidden)]
            pub fn __hyui_commit_fp_snapshot(&mut self) {}
        }
    } else {
        quote! {
            #[doc(hidden)]
            pub fn __hyui_collection_names() -> &'static [&'static str] {
                &[ #(#collection_names_str),* ]
            }

            /// 按**上次提交的快照**比对新指纹，返回被替换过的集合字段名；
            /// 只比较、不消费快照（回灌没做成 ⇒ 差异必须保留到下一轮，与 `clear_dirty` 同口径）。
            #[doc(hidden)]
            pub fn __hyui_collection_diff(&self) -> ::std::vec::Vec<String> {
                let mut changed = ::std::vec::Vec::new();
                for name in Self::__hyui_collection_names() {
                    let cur = self.__hyui_collection_fingerprint(name);
                    if self.__hyui_fp_cache.get(name) != Some(&cur) {
                        changed.push((*name).to_string());
                    }
                }
                changed
            }

            /// 回灌**确实做完**后把当前指纹提交为新快照（调用点与 `clear_dirty` 同一处，
            /// 见 `WidgetFactory::sync_view_data_inner`）。首轮快照为空 ⇒ 全部字段入 diff ⇒
            /// 与旧的「注册即全量」行为等价，不会丢任何东西。
            #[doc(hidden)]
            pub fn __hyui_commit_fp_snapshot(&mut self) {
                for name in Self::__hyui_collection_names() {
                    let cur = self.__hyui_collection_fingerprint(name);
                    self.__hyui_fp_cache.insert(*name, cur);
                }
            }
        }
    };
    let fingerprint_fn = quote! {
        /// 单个集合绑定字段的 `(len, 首行键)` 廉价指纹（名单外返回空指纹）。
        #[doc(hidden)]
        pub fn __hyui_collection_fingerprint(&self, name: &str) -> (usize, ::std::string::String) {
            match name {
                #(#fingerprint_arms)*
                _ => (0, ::std::string::String::new()),
            }
        }
    };

    // `rail-visible: {{rows}}` 的取值通道：宏的 `get_field` 臂对
    // `Vec<T>` 恒回 `None`（行数据不是文本），故数据驱动的显隐表达式需要一条只读**长度**的旁路。
    // 判据与上面各臂同一句 `Vec` 识别、名单与 `collection_names`/指纹臂严格同源——三处若各长一套
    // 判据，必然出现「指纹认得的字段行数查不到」这类只在运行期暴露的裂缝。
    // 只 `.len()`：不 clone、不取首行键，成本恒定。
    let collection_len_arms: Vec<proc_macro2::TokenStream> = binding_fields
        .iter()
        .filter_map(|(field_name, field_type)| {
            let field_name_str = field_name.to_string();
            let ty_str = quote!(#field_type).to_string();
            if !(ty_str.contains("Vec <") || ty_str.contains("Vec<")) {
                return None;
            }
            Some(quote! {
                #field_name_str => Some(self.#field_name.len()),
            })
        })
        .collect();
    let collection_len_fn = quote! {
        /// 单个集合绑定字段的**行数**（名单外返回 `None`）。仅供常驻层显隐绑定回退取值。
        #[doc(hidden)]
        pub fn __hyui_collection_len(&self, name: &str) -> ::std::option::Option<usize> {
            match name {
                #(#collection_len_arms)*
                _ => ::std::option::Option::None,
            }
        }
    };

    let get_select_options_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();

        // 提取 Vec<T> 中的 T 类型字符串
        let inner_ty = ty_str
            .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
            .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
            .unwrap_or("")
            .trim()
            .to_string();

        // 只有明确是 Option/Sel/Select 相关的 Vec 才调用 to_select_option()（Select 组件选项）
        // 其他 Vec（如 List 数据结构体 Data/User 等）返回 None，避免编译错误
        let is_select_option_type = !inner_ty.is_empty()
            && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));

        if (ty_str.contains("Vec <") || ty_str.contains("Vec<"))
            && (ty_str.contains("Vec < String >") || ty_str.contains("Vec<String>"))
        {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui::core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .enumerate()
                        .map(|(i, item)| ::huiyu_gui::core::component::widget::select::SelectOption::new(item, &i.to_string()))
                        .collect();
                    Some(opts)
                }
            }
        } else if is_select_option_type {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui::core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .map(|item| item.to_select_option())
                        .collect();
                    Some(opts)
                }
            }
        } else {
            quote! {
                #field_name_str => None,
            }
        }
    }).collect();

    // 为每个 Vec<T> 字段生成 get_field_as_any_vec 的 match arm
    // 跳过 Select 选项类型（OptionSel 等），它们走 get_select_options 路径
    let get_any_vec_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();

        // 提取 Vec<T> 中的 T 类型字符串
        let inner_ty = ty_str
            .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
            .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
            .unwrap_or("")
            .trim()
            .to_string();

        // Select 选项类型跳过，走 get_select_options 路径
        let is_select_option_type = !inner_ty.is_empty()
            && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));

        if is_select_option_type {
            // Select 选项类型，不生成 ListItemData 代码
            quote! {
                #field_name_str => None,
            }
        } else if ty_str.contains("Vec <") || ty_str.contains("Vec<") {
            quote! {
                #field_name_str => Some(self.#field_name.iter().cloned().map(|item| Box::new(item) as Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>).collect()),
            }
        } else {
            quote! {
                #field_name_str => None,
            }
        }
    }).collect();

    let row_fields: Vec<_> = binding_fields.iter().filter(|(_, ty)| {
        let ty = quote!(#ty).to_string();
        (ty.contains("Vec <") || ty.contains("Vec<"))
            && !["Option", "Sel", "Select"].iter().any(|token| ty.contains(token))
    }).collect();
    let row_count_arms: Vec<_> = row_fields.iter().map(|(name, _)| {
        let key = name.to_string();
        quote! { #key => Some(self.#name.len()), }
    }).collect();
    let row_range_arms: Vec<_> = row_fields.iter().map(|(name, _)| {
        let key = name.to_string();
        quote! { #key => Some(self.#name.iter().skip(range.start).take(range.end.saturating_sub(range.start)).cloned()
            .map(|item| Box::new(item) as Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>).collect()), }
    }).collect();

    // 为所有可绑定字段（跳过 `#[state]`）生成 get_field_any 的 match arm（用于 Tree 等非 List 组件的数据绑定）
    let get_field_any_arms: Vec<proc_macro2::TokenStream> = binding_fields.iter().map(|(field_name, _field_type)| {
        let field_name_str = field_name.to_string();
        quote! {
            #field_name_str => Some(Box::new(self.#field_name.clone())),
        }
    }).collect();

    // get_field_as_tree_items: 使用全局类型转换注册表
    // 通过 get_field_any 获取字段值（Box<dyn Any>），然后尝试转换为 TreeItemData 列表
    let get_tree_items_arms: Vec<proc_macro2::TokenStream> = binding_fields.iter().map(|(field_name, _field_type)| {
        let field_name_str = field_name.to_string();
        quote! {
            #field_name_str => {
                if let Some(any_val) = self.get_field_any(#field_name_str) {
                    if let Some(items) = ::huiyu_gui::core::component::widget::tree::try_any_to_tree_items(any_val) {
                        return Some(items);
                    }
                }
                None
            },
        }
    }).collect();

    // 为每个 Vec<T> 字段生成 reorder_field_items 的 match arm（同源拖拽重排回写模型）。
    // 识别口径与 get_any_vec_arms 严格一致：Select 选项字段与非 Vec 字段返回 false，不参与重排。
    let reorder_vec_arms: Vec<_> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();

        let inner_ty = ty_str
            .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
            .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
            .unwrap_or("")
            .trim()
            .to_string();
        let is_select_option_type = !inner_ty.is_empty()
            && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));

        if is_select_option_type || !(ty_str.contains("Vec <") || ty_str.contains("Vec<")) {
            return quote! {
                #field_name_str => false,
            };
        }
        quote! {
            #field_name_str => {
                if from == to || from >= self.#field_name.len() || to >= self.#field_name.len() {
                    return false;
                }
                let item = self.#field_name.remove(from);
                self.#field_name.insert(to, item);
                true
            }
        }
    }).collect();

    // get_field_as_table_items: 对 Vec<T> 字段逐元素直接映射为 TableItemData。
    // 每个 T 经 FieldAccessor 生成的 FieldGettable blanket impl 已实现 TableItemData，
    // 可按列 field 名（name/age/city…）读取字段值。
    // 旧实现统一走 get_field_any + try_any_to_table_items：对 Box<Vec<T>> 会尝试
    // downcast 成 Vec<Box<dyn Any>> 失败，进而把整个 Vec 当成"单条数据"包成一行，
    // 单元格退化到 display_value 的 `format!("{:?}", &dyn Any)`，打印出 "Any { .. }"。
    // Select 选项类型仍跳过（与 get_field_as_any_vec 一致），非 Vec 字段保留注册表回退。
    let get_table_items_arms: Vec<proc_macro2::TokenStream> = binding_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();

        let inner_ty = ty_str
            .strip_prefix("Vec <").or_else(|| ty_str.strip_prefix("Vec<"))
            .and_then(|s| s.strip_suffix('>').or_else(|| s.strip_suffix(" >")))
            .unwrap_or("")
            .trim()
            .to_string();
        let is_select_option_type = !inner_ty.is_empty()
            && (inner_ty.contains("Option") || inner_ty.contains("Sel") || inner_ty.contains("Select"));

        if is_select_option_type {
            quote! {
                #field_name_str => None,
            }
        } else if ty_str.contains("Vec <") || ty_str.contains("Vec<") {
            quote! {
                #field_name_str => Some(self.#field_name.iter().cloned()
                    .map(|item| Box::new(item) as Box<dyn ::huiyu_gui::core::component::widget::table::TableItemData>)
                    .collect()),
            }
        } else {
            quote! {
                #field_name_str => {
                    if let Some(any_val) = self.get_field_any(#field_name_str) {
                        if let Some(items) = ::huiyu_gui::core::component::widget::table::try_any_to_table_items(any_val) {
                            return Some(items);
                        }
                    }
                    None
                },
            }
        }
    }).collect();

    let ui_name_value = match ui_file_name {
        Some(ref ui_file) => ui_file.strip_suffix(".ui").unwrap_or(ui_file).to_string(),
        None => struct_name.to_string().to_lowercase(),
    };

    // Read UI file to get handler names（仅保留读取以保持增量编译依赖追踪，分发不再据此过滤）
    let _ui_handlers = match ui_file_name {
        Some(ref ui_file) => match read_ui_file(ui_file) {
            // 依赖追踪由 `#[view]` 在结构体一侧的 `include_bytes!` 锚点负责：
            // 同一个 .ui 在同源文件内只登记一次，这里无需重复生成。
            Ok((content, _, _)) => {
                let handlers = parse_callback_handlers(&content);
                handlers.into_iter().collect::<std::collections::HashSet<_>>()
            }
            Err(_) => {
                // UI file not found during view_impl - generate empty handler set
                std::collections::HashSet::new()
            }
        },
        None => std::collections::HashSet::new(),
    };

    // Collect callback methods: (method_name, takes_event)
    // Only include methods that are:
    // 1. Marked with #[callback]
    // 2. AND their name exists in the UI file's @-attributes (if UI file was readable)
    let mut callback_methods: Vec<(Ident, CallbackParamMode)> = Vec::new();
    let mut lifecycle_methods: std::collections::HashSet<String> = std::collections::HashSet::new();

    for item in &mut impl_block.items {
        if let syn::ImplItem::Fn(method) = item {
            let method_name_str = method.sig.ident.to_string();
            
            let is_lifecycle = matches!(
                method_name_str.as_str(),
                "on_create" | "on_destroy" | "on_update" | "on_render" | "on_leave"
            );
            
            if is_lifecycle {
                lifecycle_methods.insert(method_name_str);
            }

            let mut is_callback = false;

            let attrs_to_keep: Vec<syn::Attribute> = method.attrs.drain(..).filter(|attr| {
                if attr.path().is_ident("callback") {
                    is_callback = true;
                    false
                } else {
                    true
                }
            }).collect();

            method.attrs = attrs_to_keep;

            if is_callback {
                // 分发所有显式声明 #[callback] 的方法：片段 .ui（经 update_region 注入的子树）
                // 与宿主 .ui 共用宿主视图的分发表，不能只注册宿主 .ui 中出现过的名字。
                let param_mode = analyze_callback_params(&method.sig.inputs);
                callback_methods.push((method.sig.ident.clone(), param_mode));
            }
        }
    }

    // -C：为每个 #[callback] 方法生成 handler 名常量，把 `Task::done("xxx")` 等
    // 字符串字面量引用提升到编译期——方法重命名时常量自动跟随，IDE 可跳转、拼写错误即编译错误。
    // 命名规则：方法名 snake_case → 常量名 SCREAMING_SNAKE_CASE（前缀加 `HANDLER_` 避免与用户字段冲突）。
    let handler_consts: Vec<proc_macro2::TokenStream> = callback_methods.iter().map(|(method_name, _)| {
        let name_str = method_name.to_string();
        let const_name = syn::Ident::new(
            &format!("HANDLER_{}", name_str.to_uppercase()),
            method_name.span(),
        );
        quote! {
            /// 由 `#[view_impl]` 宏生成（-C）：本回调 handler 名的编译期常量。
            /// 供 `background_task::Task::done(Self::#const_name)` 等位置使用，杜绝字符串拼写错误。
            #[allow(non_upper_case_globals)]
            pub const #const_name: &'static str = #name_str;
        }
    }).collect();

    let match_arms: Vec<_> = callback_methods.iter().map(|(method_name, param_mode)| {
        let handler_str = method_name.to_string();
        match param_mode {
            CallbackParamMode::None => {
                quote! {
                    #handler_str => {
                        self.#method_name().await;
                    }
                }
            }
            CallbackParamMode::Event => {
                quote! {
                    #handler_str => {
                        self.#method_name(&__event).await;
                    }
                }
            }
            CallbackParamMode::Extracted(params) => {
                // 生成参数绑定表达式
                let bindings: Vec<_> = params.iter().map(|p| {
                    let name = &p.name;
                    let expr = &p.expr;
                    quote! { let #name = #expr; }
                }).collect();
                // 生成参数名列表
                let arg_names: Vec<_> = params.iter().map(|p| &p.name).collect();
                quote! {
                    #handler_str => {
                        #(#bindings)*
                        self.#method_name(#(#arg_names),*).await;
                    }
                }
            }
        }
    }).collect();

    let callback_handler_impl = if callback_methods.is_empty() {
        quote! {
            #[cfg_attr(target_arch = "wasm32", ::huiyu_gui::core::async_trait::async_trait(?Send))]
            #[cfg_attr(not(target_arch = "wasm32"), ::huiyu_gui::core::async_trait::async_trait)]
            impl ::huiyu_gui::core::event::callback::CallbackHandler for #struct_name {}
        }
    } else {
        // 「本视图自己实现了哪些 handler 名」必须能被问出来，
        // 否则派发侧无法区分「命中宏里的分派臂」与「走到 `_ =>` 兜底臂」，共享回调也就无从让位
        // 给宿主同名方法。名字表与上面的 `match_arms` 同源（同一批 `#[callback]` 方法），不会漂移。
        let handled_names: Vec<String> =
            callback_methods.iter().map(|(m, _)| m.to_string()).collect();
        let fallback = quote! {
            _ => {
                // -A：走到这里说明路由表里有这个 handler 名、视图侧却没有对应方法
                // （名字打错 / 方法漏标 `#[callback]`）。今天只有 debug 级一行，默认日志
                // 看不见 = 用户点了没反应且日志一片空白，正是本项目最忌讳的静默形态。
                // 本期先补 `HYGUI_PERF` 门控计数（不改默认行为）；G8-C 由宏生成 handler 名
                // 常量把配对提前到编译期后，本节点退化为编译期漏配的兜底哨。
                ::huiyu_gui::core::common::perf::unhandled_callback(handler_name);
                ::huiyu_gui::core::tracing::debug!("Unhandled callback: {}", handler_name);
            }
        };
        quote! {
            #[cfg_attr(target_arch = "wasm32", ::huiyu_gui::core::async_trait::async_trait(?Send))]
            #[cfg_attr(not(target_arch = "wasm32"), ::huiyu_gui::core::async_trait::async_trait)]
            impl ::huiyu_gui::core::event::callback::CallbackHandler for #struct_name {
                async fn handle_callback(&mut self, handler_name: &str, __event: &::huiyu_gui::core::event::Event) {
                    match handler_name {
                        #(#match_arms)*
                        #fallback
                    }
                }

                fn handles_callback(&self, handler_name: &str) -> bool {
                    matches!(handler_name, #(#handled_names)|*)
                }
            }
        }
    };

    let on_create_impl = if lifecycle_methods.contains("on_create") {
        quote! { async fn on_create(&mut self) { self.on_create().await; } }
    } else {
        quote! {}
    };
    let on_destroy_impl = if lifecycle_methods.contains("on_destroy") {
        quote! { async fn on_destroy(&mut self) { self.on_destroy().await; } }
    } else {
        quote! {}
    };
    let on_update_impl = if lifecycle_methods.contains("on_update") {
        quote! { async fn on_update(&mut self) { self.on_update().await; } }
    } else {
        quote! {}
    };
    let on_render_impl = if lifecycle_methods.contains("on_render") {
        quote! { async fn on_render(&mut self) { self.on_render().await; } }
    } else {
        quote! {}
    };
    let on_leave_impl = if lifecycle_methods.contains("on_leave") {
        quote! { async fn on_leave(&mut self) { self.on_leave().await; } }
    } else {
        quote! {}
    };

    let view_impl = quote! {
        #[::huiyu_gui::core::async_trait::async_trait]
        impl ::huiyu_gui::core::ui::view::View for #struct_name {
            fn get_ui_content(&self) -> &str {
                &self.ui_str
            }
            fn get_ui_name(&self) -> &str {
                &self.ui_name
            }
            
            fn get_ui_path(&self) -> Option<&str> {
                Some(&self.ui_path)
            }
            
            fn reload_ui(&mut self) -> bool {
                if let Ok(content) = std::fs::read_to_string(&self.ui_path) {
                    // 热重载同样需展开 `Include` 标签，否则丢失引用内容。
                    // 相对路径以当前 .ui 文件所在目录为基准解析。
                    let base = ::std::path::Path::new(&self.ui_path)
                        .parent()
                        .unwrap_or(::std::path::Path::new("."))
                        .to_path_buf();
                    self.ui_str = ::huiyu_gui::core::ui::expand_ui_includes(&content, &base)
                        .unwrap_or(content);
                    true
                } else {
                    false
                }
            }
            
            fn set_field(&mut self, name: &str, value: &str) {
                self.set_field_inner(name, value);
                // widget→model 的回写同样登记脏字段（「谁改了模型」不该只算用户代码，
                // 输入框回写也是）。去重后再 push——本方法会在每轮回写被调用，不去重则脏集只增
                // 不减，B4 的节流会退化成永远全量。
                // 回写**不**打开节流开关——`set_field` 按定义只服务标量属性双向绑定
                // （`Vec<T>` 字段的 set 臂是空块），把它当成「业务声明改了集合」会让一个从未调过
                // `mark_dirty` 的视图仅因用户敲了一次输入框就转入静默 Skip，正是本项要消除的形态。
                if !self.dirty_fields.iter().any(|f| f == name) {
                    self.dirty_fields.push(name.to_string());
                }
            }

            /// 宏生成的视图**默认不参与**脏集节流——`throttle_enabled` 恒 `false` ⇒ 返回 `None`
            /// （三态里的「未知」⇒ 框架走全量回灌，与  之前逐字一致）。只有业务显式
            /// `mark_dirty("<集合类绑定字段>")` 之后才转入 `Some(&self.dirty_fields)`。
            ///
            /// 为什么必须由标脏动作打开、而不是像  那样无条件 `Some(..)`：`Some(&[])` 的语义
            /// 是「本轮无字段变 ⇒ 整轮回灌跳过」，而绝大多数视图根本不调 `mark_dirty`（此前也没有
            /// 这个 API），无条件 `Some(..)` 等于把「忘标」的默认结局定成静默陈旧——正是 trait 文档
            /// 自陈「绝不能发生」的那条回归（本仓 9 个分页视图此前全中）。
            ///
            /// 手写 `impl View` 的类型（测试替身、设计器 `ContentView`）走 trait 默认实现 ⇒ 同样全量。
            fn dirty_fields(&self) -> Option<&[String]> {
                if self.throttle_enabled {
                    Some(&self.dirty_fields)
                } else {
                    None
                }
            }

            /// 只清脏集、**不**回退 `throttle_enabled`——opt-in 一旦打开就粘住：本视图已按
            /// 「靠脏集说话」的口径写过代码，再自动退回全量会让它自己声明的节流语义时灵时不灵。
            fn clear_dirty(&mut self) {
                self.dirty_fields.clear();
            }

            /// 指纹名单 = 本视图全部 `Vec<T>` 绑定字段（与 `mark_dirty`
            /// 的集合名单同源），供框架裁决「是否存在指纹判不了的绑定字段」。
            fn collection_field_names(&self) -> &'static [&'static str] {
                Self::__hyui_collection_names()
            }

            /// 赋值即自动标脏的比较半边——`(len, 首行键)` 指纹与上次提交快照的差集。
            /// 业务改完 `self.xxx_rows = 新切片` 后无需再手打 `mark_dirty`；框架收尾把本结果
            /// 并进脏集（并档规则见 `callback_pump::merge_collection_diff`，只增不减、永不产生跳过）。
            fn collection_diff(&self) -> Vec<String> {
                self.__hyui_collection_diff()
            }

            /// 回灌确实做完后提交指纹快照（与 `clear_dirty` 同一调用点、同一口径）。
            fn commit_collection_snapshot(&mut self) {
                self.__hyui_commit_fp_snapshot();
            }

            /// `Vec<T>` 绑定字段的行数旁路——供
            /// `rail-visible: {{rows}}` 这类数据驱动的显隐表达式回退取值。
            /// 属性/布局绑定通道不走这里（`get_field` 对 `Vec<T>` 仍恒 `None`）。
            fn collection_row_count(&self, name: &str) -> ::std::option::Option<usize> {
                self.__hyui_collection_len(name)
            }

            // 类型识别口**一律代生**，业务零代码——这正是
            // 跨视图写模型只能靠 downcast、而手写 `as_any` 每个页面都得
            // 抄一遍、漏抄就静默失效）。缺省实现返回 `None` 的语义见 trait 文档；宏视图
            // 必然是 `'static` 具体类型（要装进 `Box<dyn View>`），故 `Some(self)` 恒可写。
            fn as_any(&self) -> ::std::option::Option<&dyn ::std::any::Any> {
                ::std::option::Option::Some(self)
            }

            /// `as_any` 的可变版，跨视图改集合字段（`set_field` 到不了的地方）的落点。
            fn as_any_mut(&mut self) -> ::std::option::Option<&mut dyn ::std::any::Any> {
                ::std::option::Option::Some(self)
            }
            
            fn get_field(&self, name: &str) -> Option<String> {
                self.get_field_inner(name)
            }
            
            fn get_select_options(&self, name: &str) -> Option<Vec<::huiyu_gui::core::component::widget::select::SelectOption>> {
                match name {
                    #(#get_select_options_arms)*
                    _ => None,
                }
            }

            fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>>> {
                match name {
                    #(#get_any_vec_arms)*
                    _ => None,
                }
            }

            fn list_row_count(&self, name: &str) -> Option<usize> {
                match name { #(#row_count_arms)* _ => None }
            }
            fn list_rows(&self, name: &str, range: std::ops::Range<usize>) -> Option<Vec<Box<dyn ::huiyu_gui::core::component::widget::list::ListItemData>>> {
                match name { #(#row_range_arms)* _ => None }
            }

            fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
                match name {
                    #(#get_field_any_arms)*
                    _ => None,
                }
            }

            fn get_field_as_tree_items(&self, name: &str) -> Option<Vec<Box<dyn ::huiyu_gui::core::component::widget::tree::TreeItemData>>> {
                match name {
                    #(#get_tree_items_arms)*
                    _ => None,
                }
            }

            fn get_field_as_table_items(&self, name: &str) -> Option<Vec<Box<dyn ::huiyu_gui::core::component::widget::table::TableItemData>>> {
                match name {
                    #(#get_table_items_arms)*
                    _ => None,
                }
            }

            // 同源拖拽重排回写模型：把 Vec<T> 字段的 from 行移到 to 行。
            fn reorder_field_items(&mut self, name: &str, from: usize, to: usize) -> bool {
                match name {
                    #(#reorder_vec_arms)*
                    _ => false,
                }
            }

            #on_create_impl
            #on_destroy_impl
            #on_update_impl
            #on_render_impl
            #on_leave_impl
        }
    };

    let register_fn_name = syn::Ident::new(
        &format!("__register_view_{}", struct_name.to_string().to_lowercase()),
        struct_name.span()
    );

    // advice #32：`#[view]` 生成了 `new()` 并在其中调用同步 `on_init()`，启动路径的
    // 视图工厂必须走 `new()` 才能让钩子真正执行；无 `on_init()` 时仍走 `default()`
    // 零回归（也不要求业务类型一定有 `new()`）。
    // 注意：`has_on_init` 是另一个宏函数 `view()` 里的局部变量，本函数需独立扫描源文件。
    let factory_new_expr = if impl_has_on_init(&struct_name) {
        quote! { #struct_name::new() }
    } else {
        quote! { #struct_name::default() }
    };
    let register_block = quote! {
        #[::huiyu_gui::core::ctor::ctor(unsafe, crate_path = ::huiyu_gui::core::ctor)]
        fn #register_fn_name() {
            ::huiyu_gui::core::common::global_api::register_view_factory(
                &#ui_name_value,
                || Box::new(#factory_new_expr)
            );
        }
    };

    let expanded = quote! {
        #impl_block

        // -C：回调 handler 名常量（编译期配对，`Task::done` 等处可直接引用）。
        impl #struct_name {
            #(#handler_consts)*

            #is_collection_field_fn

            #fingerprint_fn

            #collection_len_fn

            #collection_diff_fn

            ///  **回灌节流**声明：改完集合类绑定字段（`data:` / `options` 的行 Vec）后调它，
            /// 告诉框架「这个字段变了」，下一轮低频回调收尾就只回灌这些字段。
            ///
            /// ⚠ 它是**节流工具，不是响应式属性系统**：不调用只会退化为「这一轮按脏集回灌」
            /// （或让下一次全量路径补上），不会导致属性绑定（`{{}}`）失效——标量属性的最小重放
            /// 由框架按字段快照自动判定，无需用户登记。反向也不成立：在这里多标
            /// 一个字段只会多回灌一条，不会算错值。
            ///
            /// 标到集合类字段会把视图的 `throttle_enabled` 置真（此后每轮都按脏集回灌，
            /// 含空脏集 ⇒ 整轮跳过）；标到名单外的字段名只进脏集、不打开开关。
            /// 换言之「忘标」的代价从「静默陈旧」改成「多回灌一次」。
            ///
            ///  订正：本方法**不再是节流的唯一入口**——集合类绑定字段的改动会被框架按
            /// `(len, 首行键)` 指纹自动并入脏集（`__hyui_collection_diff`），赋值即自动标脏；
            /// 本方法因此退化为**可选**的强制节流 / 补漏手段（显式标脏恒取并集，且能打开
            /// `throttle_enabled` 使「无脏字段 ⇒ 整轮跳过」这一档成为可能）。
            ///
            /// 用法：`self.items.push(x); self.mark_dirty("items");`
            pub fn mark_dirty(&mut self, field: &str) {
                if !self.dirty_fields.iter().any(|f| f == field) {
                    self.dirty_fields.push(field.to_string());
                }
                if Self::__hyui_is_collection_field(field) {
                    self.throttle_enabled = true;
                }
            }
        }

        #callback_handler_impl

        #view_impl

        #register_block
    };

    expanded.into()
}

/// BindableWidget 派生宏：为组件结构体自动生成 `set_bound_attr(&mut self, name, value) -> bool`。
///
/// 目标：让组件「所有可解析类型的字段」默认支持 `{{}}` 属性绑定，消除逐组件手写的
/// `set_attr` 白名单。宏按字段类型生成字符串解析分支，支持：
/// - 数值：`f32/f64` 及整数 `i8..i64/isize/u8..u64/usize`（经 attr_parse 剥离 px/dp/pt 单位）
/// - `bool` / `String`
/// - 颜色：`Color` / `ColorStyle`（复用 builder / gradient_util 的唯一解析实现）
/// - 以上类型的 `Option<..>`
///
/// 其它类型（`Vec` / `Cell` / `RefCell` / 闭包 / `Radius` / `Font` / 自定义结构等）自动跳过，
/// 不参与绑定，避免编译失败。
///
/// 字段名与 DSL 属性名默认按 snake_case 原样 + kebab-case 两种形式匹配（`font_size` →
/// `"font_size" | "font-size"`）。命名不一致时用 `#[bind("...")]` 追加 DSL 别名（可多个），
/// 例如 `#[bind("color")] pub foreground_color`、`#[bind("value")] pub text`。
/// 用 `#[bind(skip)]` 显式排除某字段（如内部状态位）。
#[proc_macro_derive(BindableWidget, attributes(bind))]
pub fn bindable_widget_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return quote! {
                    compile_error!("BindableWidget 只能用于带具名字段的结构体");
                }
                .into();
            }
        },
        _ => {
            return quote! {
                compile_error!("BindableWidget 只能用于结构体");
            }
            .into();
        }
    };

    let mut arms: Vec<proc_macro2::TokenStream> = Vec::new();
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();

    for field in fields {
        let field_ident = match &field.ident {
            Some(id) => id,
            None => continue,
        };
        let field_name = field_ident.to_string();
        let field_ty = &field.ty;
        let ty_str = quote!(#field_ty).to_string().replace(' ', "");

        // 几何字段 x/y/width/height 自动跳过：其绑定属阶段 2（Component 级布局解析），
        // 阶段 1 仍由 widget_common_attr 经 set_size/set_position 兜底，避免直接改字段绕过布局契约。
        if matches!(field_name.as_str(), "x" | "y" | "width" | "height") {
            continue;
        }

        // 解析 #[bind(...)]：skip 排除 / 字符串别名追加
        let mut skip = false;
        let mut aliases: Vec<String> = Vec::new();
        for attr in &field.attrs {
            if !attr.path().is_ident("bind") {
                continue;
            }
            let parsed = attr.parse_args_with(
                <syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>>::parse_terminated,
            );
            if let Ok(exprs) = parsed {
                for expr in exprs {
                    match expr {
                        syn::Expr::Path(p) if p.path.is_ident("skip") => skip = true,
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s),
                            ..
                        }) => aliases.push(s.value()),
                        _ => {}
                    }
                }
            }
        }
        if skip {
            continue;
        }

        // 依字段类型生成赋值分支（返回 bool：是否识别并应用）
        let assign: proc_macro2::TokenStream = match ty_str.as_str() {
            "f32" => quote! { if let Some(v) = ::huiyu_gui_core::ui::attr_parse::parse_f32(value) { self.#field_ident = v; true } else { false } },
            "f64" => quote! { if let Some(v) = ::huiyu_gui_core::ui::attr_parse::parse_f32(value) { self.#field_ident = v as f64; true } else { false } },
            "bool" => quote! { self.#field_ident = ::huiyu_gui_core::ui::attr_parse::parse_bool(value); true },
            "String" => quote! { self.#field_ident = value.to_string(); true },
            "Color" => quote! { if let Some(c) = ::huiyu_gui_core::ui::builder::parse_color(value) { self.#field_ident = c; true } else { false } },
            "ColorStyle" => quote! { if let Some(c) = ::huiyu_gui_core::ui::gradient_util::parse_color_style(value) { self.#field_ident = c; true } else { false } },
            "Option<String>" => quote! { self.#field_ident = Some(value.to_string()); true },
            "Option<f32>" => quote! { self.#field_ident = ::huiyu_gui_core::ui::attr_parse::parse_f32(value); true },
            "Option<bool>" => quote! { self.#field_ident = Some(::huiyu_gui_core::ui::attr_parse::parse_bool(value)); true },
            "Option<Color>" => quote! { self.#field_ident = ::huiyu_gui_core::ui::builder::parse_color(value); true },
            "Option<ColorStyle>" => quote! { self.#field_ident = ::huiyu_gui_core::ui::gradient_util::parse_color_style(value); true },
            "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                quote! { if let Some(v) = ::huiyu_gui_core::ui::attr_parse::parse_i64(value) { self.#field_ident = v as #field_ty; true } else { false } }
            }
            "Option<i8>" | "Option<i16>" | "Option<i32>" | "Option<i64>" | "Option<isize>"
            | "Option<u8>" | "Option<u16>" | "Option<u32>" | "Option<u64>" | "Option<usize>" => {
                // 取 Option 内层整数类型用于 as 转换
                let inner = ty_str
                    .trim_start_matches("Option<")
                    .trim_end_matches('>')
                    .to_string();
                let inner_ty: proc_macro2::TokenStream = inner.parse().unwrap();
                quote! { self.#field_ident = ::huiyu_gui_core::ui::attr_parse::parse_i64(value).map(|v| v as #inner_ty); true }
            }
            _ => continue, // 不支持的类型：跳过，不生成绑定分支
        };

        // 收集匹配名：字段原名 + kebab-case 变体 + 显式别名（去重）
        let mut names: Vec<String> = vec![field_name.clone()];
        let kebab = field_name.replace('_', "-");
        if kebab != field_name {
            names.push(kebab);
        }
        names.extend(aliases);

        for nm in names {
            if !used_names.insert(nm.clone()) {
                continue; // 同名只登记一次，避免重复 match 分支
            }
            arms.push(quote! { #nm => { #assign } });
        }
    }

    let expanded = quote! {
        impl #struct_name {
            /// 由 BindableWidget 派生宏自动生成：按属性名把绑定字符串解析并回填到对应字段。
            /// 返回 true 表示该属性被本组件识别并已应用；false 表示不识别，交回调用方兜底。
            #[doc(hidden)]
            pub fn set_bound_attr(&mut self, name: &str, value: &str) -> bool {
                match name {
                    #(#arms)*
                    _ => false,
                }
            }
        }
    };

    expanded.into()
}

// ============================================================================
// advice.md §29 · 类型安全弹窗 / 菜单服务 `#[overlay_names(ui = "...")]`
// ----------------------------------------------------------------------------
// 在枚举变体上以 `#[dialog("name_dialog")]` / `#[menu("tree_menu")]` 声明 UI 浮层名称，
// 宏生成强类型句柄方法（dialog_name / menu_name / show / hide / toggle / popup）；
// 给定 `ui = "..."` 时在编译期 `include_str!` 该 .ui 并逐名断言 `name:` 确实存在，
// 让「名称字符串与 .ui 声明失配」从运行期静默失效变成 `cargo check` 硬错误。
// ============================================================================

/// 为枚举生成类型安全的 Dialog / ContextMenu 名称句柄与编译期名称校验。
///
/// ```ignore
/// #[overlay_names(ui = "assets/ui/main.ui")]
/// pub enum AppOverlay {
///     #[dialog("name_dialog")] NameDialog,
///     #[menu("tree_menu")] TreeMenu,
/// }
/// AppOverlay::NameDialog.show();
/// AppOverlay::TreeMenu.popup(x, y);
/// ```
#[proc_macro_attribute]
pub fn overlay_names(attr: TokenStream, item: TokenStream) -> TokenStream {
    let ui_path: Option<LitStr> = if attr.is_empty() {
        None
    } else {
        match syn::parse::<syn::Meta>(attr) {
            Ok(syn::Meta::NameValue(nv)) if nv.path.is_ident("ui") => match nv.value {
                syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s),
                _ => return syn::Error::new_spanned(nv.value, "expected `ui = \"path/to/file.ui\"`")
                    .to_compile_error().into(),
            },
            Ok(m) => return syn::Error::new_spanned(m, "expected `ui = \"path/to/file.ui\"`")
                .to_compile_error().into(),
            Err(e) => return e.to_compile_error().into(),
        }
    };

    let mut input = parse_macro_input!(item as DeriveInput);
    let Data::Enum(ref mut data) = input.data else {
        return syn::Error::new_spanned(&input.ident, "#[overlay_names] 只能标注 enum")
            .to_compile_error().into();
    };

    struct VariantSpec {
        ident: syn::Ident,
        name: LitStr,
        is_dialog: bool,
    }
    let mut specs: Vec<VariantSpec> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for variant in &mut data.variants {
        let mut found: Option<(bool, LitStr)> = None;
        let mut keep = Vec::new();
        for a in std::mem::take(&mut variant.attrs) {
            if a.path().is_ident("dialog") || a.path().is_ident("menu") {
                if found.is_some() {
                    return syn::Error::new_spanned(&a, "同一变体只能标注一次 #[dialog] 或 #[menu]")
                        .to_compile_error().into();
                }
                match a.parse_args::<LitStr>() {
                    Ok(lit) => found = Some((a.path().is_ident("dialog"), lit)),
                    Err(e) => return e.to_compile_error().into(),
                }
            } else {
                keep.push(a);
            }
        }
        variant.attrs = keep;
        if let Some((is_dialog, name)) = found {
            if !seen.insert(name.value()) {
                return syn::Error::new_spanned(&name, format!("重复的浮层名称: {}", name.value()))
                    .to_compile_error().into();
            }
            specs.push(VariantSpec { ident: variant.ident.clone(), name, is_dialog });
        }
    }

    let enum_ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let as_str_arms = specs.iter().map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        quote! { Self::#ident => #name }
    });
    let dialog_arms = specs.iter().map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        if s.is_dialog {
            quote! { Self::#ident => Some(::huiyu_gui::core::common::named_overlay::DialogName::new(#name)) }
        } else {
            quote! { Self::#ident => None }
        }
    });
    let menu_arms = specs.iter().map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        if !s.is_dialog {
            quote! { Self::#ident => Some(::huiyu_gui::core::common::named_overlay::MenuName::new(#name)) }
        } else {
            quote! { Self::#ident => None }
        }
    });
    let show_arms = specs.iter().filter(|s| s.is_dialog).map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        quote! { Self::#ident => ::huiyu_gui::core::common::named_overlay::show_dialog(
            ::huiyu_gui::core::common::named_overlay::DialogName::new(#name)) }
    });
    let hide_arms = specs.iter().filter(|s| s.is_dialog).map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        quote! { Self::#ident => ::huiyu_gui::core::common::named_overlay::hide_dialog(
            ::huiyu_gui::core::common::named_overlay::DialogName::new(#name)) }
    });
    let toggle_arms = specs.iter().filter(|s| s.is_dialog).map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        quote! { Self::#ident => ::huiyu_gui::core::common::named_overlay::toggle_dialog(
            ::huiyu_gui::core::common::named_overlay::DialogName::new(#name)) }
    });
    let popup_arms = specs.iter().filter(|s| !s.is_dialog).map(|s| {
        let ident = &s.ident;
        let name = &s.name;
        quote! { Self::#ident => ::huiyu_gui::core::common::named_overlay::popup_menu(
            ::huiyu_gui::core::common::named_overlay::MenuName::new(#name), x, y) }
    });
    let all_variants = specs.iter().map(|s| {
        let ident = &s.ident;
        quote! { Self::#ident }
    });

    let compile_assert = ui_path.map(|path| {
        let checks = specs.iter().map(|s| {
            let name = &s.name;
            quote! {
                ::huiyu_gui::core::common::named_overlay::assert_overlay_name_in_ui(
                    ::std::include_str!(#path), #name);
            }
        });
        quote! {
            // 所有 overlay 名的编译期断言共享一个 const 块，扫描是
            // O(名字数 × .ui 源码长度) 的合法长循环，非死循环。
            #[allow(long_running_const_eval)]
            const _: () = {
                #(#checks)*
            };
        }
    });

    let expanded = quote! {
        #input

        impl #impl_generics #enum_ident #ty_generics #where_clause {
            /// 该浮层在 `.ui` 中声明的 `name`（只读，供日志/诊断）。
            pub const fn as_str(self) -> &'static str {
                match self { #(#as_str_arms,)* }
            }
            /// Dialog 强类型句柄；菜单变体返回 `None`。
            pub const fn dialog_name(self)
                -> Option<::huiyu_gui::core::common::named_overlay::DialogName> {
                match self { #(#dialog_arms,)* }
            }
            /// ContextMenu 强类型句柄；Dialog 变体返回 `None`。
            pub const fn menu_name(self)
                -> Option<::huiyu_gui::core::common::named_overlay::MenuName> {
                match self { #(#menu_arms,)* }
            }
            /// 显示 Dialog 变体（菜单变体为 no-op）。
            pub fn show(self) {
                match self { #(#show_arms,)* _ => {} }
            }
            /// 隐藏 Dialog 变体（菜单变体为 no-op）。
            pub fn hide(self) {
                match self { #(#hide_arms,)* _ => {} }
            }
            /// 切换 Dialog 显隐（菜单变体为 no-op）。
            pub fn toggle(self) {
                match self { #(#toggle_arms,)* _ => {} }
            }
            /// 在窗口坐标弹出菜单变体，返回是否命中；Dialog 变体返回 `false`。
            pub fn popup(self, x: f32, y: f32) -> bool {
                match self { #(#popup_arms,)* _ => false }
            }
            /// 全部声明的浮层句柄。
            pub const ALL: &'static [Self] = &[#(#all_variants,)*];
        }

        #compile_assert
    };
    expanded.into()
}

// ============================================================================
// advice.md §5.2 · `#[view]` 宏扩展的纯函数单测
// ----------------------------------------------------------------------------
// 本 crate 是 proc-macro crate，无法在测试里直接展开 `#[view]`——展开侧的行为由下游
// huiyu-gui-example / huiyu-gui-designer 编译时消费（workspace check 已锁定契约不红）。
// 这里覆盖 `#[view]` 依赖的两条**解析臂**：`field_default_lit`（读 `#[default = "字面量"]`）
// 与 `parse_file_has_on_init`（扫 impl 块有无同步 `fn on_init(&mut self)`）——二者共同决定
// 生成的 `impl Default` 初值 token 与 `new()` 体是否插入 `v.on_init()` 调用。
// ============================================================================
#[cfg(test)]
mod view_default_and_init_tests {
    use super::*;

    /// 把一段结构体源码喂进 `syn::parse_file`，取出命名字段列表；单测里高频复用。
    fn named_fields(src: &str) -> syn::punctuated::Punctuated<syn::Field, syn::Token![,]> {
        let file = syn::parse_file(src).expect("syn 应能解析测试源码");
        for item in file.items {
            if let syn::Item::Struct(s) = item
                && let syn::Fields::Named(n) = s.fields {
                    return n.named;
                }
        }
        panic!("测试源码里未找到命名结构体");
    }

    /// **§5.2-1 · `#[default = "字面量"]` 抽取 String 类型字段的默认值**：
    /// 属性形态为 `MetaNameValue` + `ExprLit(LitStr)`，本函数返回去引号后的字符串。
    #[test]
    fn field_default_lit_reads_string_field() {
        let fields = named_fields(
            r#"
            pub struct V {
                #[state]
                #[default = "hi"]
                pub name: String,
            }
            "#,
        );
        let f = fields.iter().next().unwrap();
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("hi"));
    }

    /// **§5.2-2 · `#[default = "42"]` 数字字段**：本函数只管抽字符串字面量，
    /// 具体解析（`i32::from_str("42")` = Ok(42)）在下游 `impl Default` 生成处走
    /// `FromStr::from_str().unwrap_or_default()`——这里锁定抽取契约不遗漏数字串。
    #[test]
    fn field_default_lit_reads_numeric_string() {
        let fields = named_fields(
            r#"
            pub struct V {
                #[default = "42"]
                pub count: i32,
            }
            "#,
        );
        let f = fields.iter().next().unwrap();
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("42"));
    }

    /// **§5.2-3 · 无效字面量原样透出**（业务侧写错字符串时，`unwrap_or_default()` 兜底
    /// 到 `0`/`false`/`String::new()`；本函数不做校验、不返回 `None`——校验留给 FromStr 本身）。
    #[test]
    fn field_default_lit_returns_raw_invalid_string() {
        let fields = named_fields(
            r#"
            pub struct V {
                #[default = "not_a_number"]
                pub n: i32,
            }
            "#,
        );
        let f = fields.iter().next().unwrap();
        // 抽出的是原样字符串，`i32::from_str` 由 `impl Default` 生成处调用，
        // 解析失败即 `unwrap_or_default() ⇒ 0`。
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("not_a_number"));
    }

    /// **§5.2-4 · `#[state]` 与 `#[default]` 可共存**：`field_default_lit` 只看 `#[default]`
    /// 是否出现，不检查 `#[state]`；`#[state]` 由 `field_is_state` 单独判定，两属性正交。
    #[test]
    fn field_default_and_state_coexist() {
        let fields = named_fields(
            r#"
            pub struct V {
                #[state]
                #[default = "hi"]
                pub name: String,
            }
            "#,
        );
        let f = fields.iter().next().unwrap();
        assert!(field_is_state(&f.attrs), "#[state] 应被识别");
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("hi"), "#[default] 应被抽出");
    }

    /// **§5.2-5 · impl 块含 `fn on_init(&mut self)`**：`parse_file_has_on_init` 应命中，
    /// 让 `#[view]` 生成的 `new()` 在 `Self::default()` 之后追加 `v.on_init()` 调用。
    #[test]
    fn parse_file_detects_on_init_in_inherent_impl() {
        let src = r#"
            pub struct V { pub status: String }
            impl V {
                pub fn on_init(&mut self) { self.status = "ready".to_string(); }
            }
        "#;
        assert!(parse_file_has_on_init(src, "V"), "命中的 inherent impl 块应检出 on_init");
    }

    /// **§5.2-6 · impl 块无 `on_init`**（或有 `on_create` 之类的 async 生命周期钩子）：
    /// `parse_file_has_on_init` 返回 `false`，`#[view]` 生成的 `new()` 维持 `Self::default()` 原样。
    #[test]
    fn parse_file_no_on_init_falls_back_to_default_new() {
        let src = r#"
            pub struct V { pub status: String }
            impl V {
                pub async fn on_create(&mut self) {}
                pub fn helper(&self) {}
            }
        "#;
        assert!(!parse_file_has_on_init(src, "V"), "无 on_init 时不得命中");
    }

    /// **负向：签名不匹配不算数**——`fn on_init(&self)` / `fn on_init(&mut self, x: i32)` /
    /// `fn on_init(&mut self) -> i32` 都不该被识别为钩子（业务想传参或想返回值的写法，
    /// 视为普通方法而非 `#[view]` 生成的 `new()` 自动调用点）。
    #[test]
    fn parse_file_rejects_invalid_on_init_signatures() {
        // &self（非 mut）
        assert!(!parse_file_has_on_init(
            "pub struct V; impl V { fn on_init(&self) {} }",
            "V",
        ), "&self 版 on_init 不应命中");
        // 多参数
        assert!(!parse_file_has_on_init(
            "pub struct V; impl V { fn on_init(&mut self, _x: i32) {} }",
            "V",
        ), "带额外参数的 on_init 不应命中");
        // 非 unit 返回
        assert!(!parse_file_has_on_init(
            "pub struct V; impl V { fn on_init(&mut self) -> i32 { 0 } }",
            "V",
        ), "非 () 返回的 on_init 不应命中");
    }

    /// **负向：trait impl 块里的 on_init 不算**（`impl FooTrait for V { fn on_init(&mut self) {} }`
    /// 只是恰好同名的 trait 方法，不是 `#[view]` 约定的 inherent 生命周期钩子）。
    #[test]
    fn parse_file_skips_trait_impl_on_init() {
        let src = r#"
            pub struct V;
            trait T { fn on_init(&mut self); }
            impl T for V { fn on_init(&mut self) {} }
        "#;
        assert!(!parse_file_has_on_init(src, "V"), "trait impl 里的同名 on_init 不应命中");
    }

    /// **端到端小样：`#[default]` 抽取 + `#[state]` 判定 + on_init 检测三者互不干扰**。
    /// 覆盖 plan §5.2 最后一条：字段有 `#[default]`，同时 impl 有 `on_init`（覆盖 default）
    /// → 生成的 `impl Default` 里字段用 `#[default]` 的 FromStr 值；`new()` 里 `Default::default()`
    /// 之后调 `v.on_init()` 覆盖，最终值来自 on_init。这里断三个检测臂都各自为政、互不误伤。
    #[test]
    fn default_and_on_init_independent_signals() {
        let struct_src = r#"
            pub struct V {
                #[state]
                #[default = "hi"]
                pub status: String,
            }
        "#;
        let fields = named_fields(struct_src);
        let f = fields.iter().next().unwrap();
        assert!(field_is_state(&f.attrs));
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("hi"));

        let impl_src = r#"
            pub struct V { pub status: String }
            impl V {
                pub fn on_init(&mut self) { self.status = "ready".to_string(); }
            }
        "#;
        assert!(parse_file_has_on_init(impl_src, "V"));
    }

    /// **advice §27 · `#[state(default = "字面量")]`**：无需为 `#[state]` 字段另派生 `Default`。
    #[test]
    fn field_default_lit_reads_state_default_alias() {
        let fields = named_fields(
            r#"
            pub struct V {
                #[state(default = "Skin::Blue")]
                pub active: Skin,
            }
            "#,
        );
        let f = fields.iter().next().unwrap();
        assert_eq!(field_default_lit(&f.attrs).as_deref(), Some("Skin::Blue"));
        assert!(syn::parse_str::<syn::Expr>("Skin::Blue").is_ok());
        assert!(field_is_state(&f.attrs));
    }
}
