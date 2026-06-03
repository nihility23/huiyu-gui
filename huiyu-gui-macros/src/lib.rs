use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input, DeriveInput, Data, Fields, Ident, LitStr, Type,
};
use std::fs;
use std::path::Path;
use regex::Regex;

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

#[proc_macro_derive(SelectOption, attributes(label, value))]
pub fn select_option(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;
    
    let mut label_field: Option<Ident> = None;
    let mut key_field: Option<Ident> = None;
    
    if let Data::Struct(data_struct) = &input.data {
        if let Fields::Named(fields_named) = &data_struct.fields {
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
                    }
                }
            }
        }
    }
    
    let label_field = match label_field {
        Some(f) => f,
        None => {
            let expanded = quote! {
                compile_error!("SelectOption requires a field marked with #[label]");
            };
            return expanded.into();
        }
    };
    
    let key_field = match key_field {
        Some(f) => f,
        None => {
            let expanded = quote! {
                compile_error!("SelectOption requires a field marked with #[value]");
            };
            return expanded.into();
        }
    };
    
    let expanded = quote! {
        impl #struct_name {
            pub fn to_select_option(&self) -> ::huiyu_gui_core::component::widget::select::SelectOption {
                ::huiyu_gui_core::component::widget::select::SelectOption::new(
                    &::std::format!("{}", self.#label_field),
                    &::std::format!("{}", self.#key_field)
                )
            }
            
            pub fn to_select_options(items: &[Self]) -> Vec<::huiyu_gui_core::component::widget::select::SelectOption> {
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

#[proc_macro_derive(FieldAccessor)]
pub fn field_accessor_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    let fields = match &input.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => {
                    let expanded = quote! {
                        compile_error!("FieldAccessor can only be used on structs with named fields");
                    };
                    return expanded.into();
                }
            }
        }
        _ => {
            let expanded = quote! {
                compile_error!("FieldAccessor can only be used on structs");
            };
            return expanded.into();
        }
    };

    let mut set_arms = Vec::new();
    let mut get_arms = Vec::new();

    for field in fields.iter() {
        let field_ident = match &field.ident {
            Some(ident) => ident,
            None => continue,
        };
        let field_name_str = field_ident.to_string();
        let field_type = &field.ty;
        let ty_str = quote!(#field_type).to_string().replace(" ", "");

        let (variant, extract_expr, wrap_expr) = match ty_str.as_str() {
            "bool" => ("Bool", quote! { if let ::huiyu_gui_common::Value::Bool(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::Bool(self.#field_ident) }),
            "i8" => ("I8", quote! { if let ::huiyu_gui_common::Value::I8(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::I8(self.#field_ident) }),
            "i16" => ("I16", quote! { if let ::huiyu_gui_common::Value::I16(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::I16(self.#field_ident) }),
            "i32" => ("I32", quote! { if let ::huiyu_gui_common::Value::I32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::I32(self.#field_ident) }),
            "i64" => ("I64", quote! { if let ::huiyu_gui_common::Value::I64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::I64(self.#field_ident) }),
            "i128" => ("I128", quote! { if let ::huiyu_gui_common::Value::I128(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::I128(self.#field_ident) }),
            "isize" => ("ISize", quote! { if let ::huiyu_gui_common::Value::ISize(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::ISize(self.#field_ident) }),
            "u8" => ("U8", quote! { if let ::huiyu_gui_common::Value::U8(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::U8(self.#field_ident) }),
            "u16" => ("U16", quote! { if let ::huiyu_gui_common::Value::U16(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::U16(self.#field_ident) }),
            "u32" => ("U32", quote! { if let ::huiyu_gui_common::Value::U32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::U32(self.#field_ident) }),
            "u64" => ("U64", quote! { if let ::huiyu_gui_common::Value::U64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::U64(self.#field_ident) }),
            "u128" => ("U128", quote! { if let ::huiyu_gui_common::Value::U128(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::U128(self.#field_ident) }),
            "usize" => ("USize", quote! { if let ::huiyu_gui_common::Value::USize(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::USize(self.#field_ident) }),
            "f32" => ("F32", quote! { if let ::huiyu_gui_common::Value::F32(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::F32(self.#field_ident) }),
            "f64" => ("F64", quote! { if let ::huiyu_gui_common::Value::F64(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::F64(self.#field_ident) }),
            "char" => ("Char", quote! { if let ::huiyu_gui_common::Value::Char(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::Char(self.#field_ident) }),
            "String" => ("String", quote! { if let ::huiyu_gui_common::Value::String(v) = value { self.#field_ident = v; } }, quote! { ::huiyu_gui_common::Value::String(self.#field_ident.clone()) }),
            _ => continue,
        };

        set_arms.push(quote! {
            #field_name_str => { #extract_expr }
        });
        get_arms.push(quote! {
            #field_name_str => Some(#wrap_expr),
        });
    }

    let expanded = quote! {
        impl #struct_name {
            pub fn set_field(&mut self, name: &str, value: ::huiyu_gui_common::Value) {
                match name {
                    #(#set_arms)*
                    _ => {}
                }
            }

            pub fn get_field(&self, name: &str) -> Option<::huiyu_gui_common::Value> {
                match name {
                    #(#get_arms)*
                    _ => None,
                }
            }
        }
    };

    expanded.into()
}

#[proc_macro_attribute]
pub fn widget(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;

    let fields = match &input.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => {
                    let expanded = quote! {
                        compile_error!("Widget attribute can only be used on structs with named fields");
                    };
                    return expanded.into();
                }
            }
        }
        _ => {
            let expanded = quote! {
                compile_error!("Widget attribute can only be used on structs");
            };
            return expanded.into();
        }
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
        } else if path.extension().map_or(false, |ext| ext == "rs") {
            let content = fs::read_to_string(&path).ok()?;
            if let Some(found) = parse_view_attr_from_source(&content, target_struct) {
                return Some(found);
            }
        }
    }
    None
}

/// Parse source content to find `#[view("...")]` on a struct with the given name.
fn parse_view_attr_from_source(source: &str, target_struct: &str) -> Option<String> {
    let file = syn::parse_file(source).ok()?;

    for item in &file.items {
        if let syn::Item::Struct(item_struct) = item {
            if item_struct.ident != target_struct {
                continue;
            }
            for attr in &item_struct.attrs {
                if attr.path().is_ident("view") {
                    if let Ok(lit) = attr.parse_args::<LitStr>() {
                        return Some(lit.value());
                    }
                }
            }
        }
    }
    None
}

/// Parse struct fields from the same source file
fn parse_struct_fields(struct_name: &Ident) -> Vec<(Ident, Type)> {
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => dir,
        Err(_) => return Vec::new(),
    };
    let src_dir = Path::new(&manifest_dir).join("src");
    
    find_struct_fields_in_dir(&src_dir, &struct_name.to_string())
}

fn find_struct_fields_in_dir(dir: &Path, target_struct: &str) -> Vec<(Ident, Type)> {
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
        } else if path.extension().map_or(false, |ext| ext == "rs") {
            if let Ok(content) = fs::read_to_string(&path) {
                let result = parse_struct_fields_from_source(&content, target_struct);
                if !result.is_empty() {
                    return result;
                }
            }
        }
    }
    Vec::new()
}

fn parse_struct_fields_from_source(source: &str, target_struct: &str) -> Vec<(Ident, Type)> {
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
                        fields.push((ident.clone(), field.ty.clone()));
                    }
                }
            }
            return fields;
        }
    }
    Vec::new()
}

/// Read and parse UI file, returning the content.
fn read_ui_file(ui_file_name: &str) -> Result<String, String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|e| format!("Failed to get CARGO_MANIFEST_DIR: {}", e))?;
    let ui_path = Path::new(&manifest_dir)
        .parent()
        .ok_or_else(|| "Failed to get parent directory".to_string())?
        .join("assets")
        .join(ui_file_name);
    fs::read_to_string(&ui_path).map_err(|e| format!("Failed to read UI file '{}': {}", ui_path.display(), e))
}

/// Check if a method's parameters include an `&Event` argument.
fn method_takes_event(inputs: &syn::punctuated::Punctuated<syn::FnArg, syn::Token![,]>) -> bool {
    for arg in inputs.iter().skip(1) {
        if let syn::FnArg::Typed(pat_type) = arg {
            let ty = &*pat_type.ty;
            if let Type::Reference(type_ref) = ty {
                if let Type::Path(type_path) = &*type_ref.elem {
                    if let Some(seg) = type_path.path.segments.last() {
                        if seg.ident == "Event" {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// View macro: parses the UI file, generates struct + Default + helpers.
/// Does NOT generate CallbackHandler impl (use #[view_impl] for that).
#[proc_macro_attribute]
pub fn view(attr: TokenStream, item: TokenStream) -> TokenStream {
    let ui_file_name = if attr.is_empty() {
        "index.ui".to_string()
    } else {
        let lit: LitStr = match syn::parse2(attr.into()) {
            Ok(lit) => lit,
            Err(_) => {
                let expanded = quote! {
                    compile_error!("View attribute expects a string literal, e.g., #[view(\"login.ui\")]");
                };
                return expanded.into();
            }
        };
        lit.value()
    };

    let ui_content = match read_ui_file(&ui_file_name) {
        Ok(content) => content,
        Err(e) => {
            let expanded = quote! {
                compile_error!(#e);
            };
            return expanded.into();
        }
    };

    let input: DeriveInput = match syn::parse(item.clone()) {
        Ok(input) => input,
        Err(e) => {
            return e.to_compile_error().into();
        }
    };

    let struct_name = &input.ident;
    let vis = &input.vis;

    let (original_fields, is_unit_struct) = match &input.data {
        Data::Struct(data_struct) => {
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
        }
        _ => {
            let expanded = quote! {
                compile_error!("View attribute can only be used on structs");
            };
            return expanded.into();
        }
    };

    let ui_name_value = ui_file_name.strip_suffix(".ui").unwrap_or(&ui_file_name);

    if let Some(fields) = original_fields {
        let has_ui_name_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "ui_name").unwrap_or(false)
        });
        let has_ui_str_field = fields.iter().any(|field| {
            field.ident.as_ref().map(|ident| ident == "ui_str").unwrap_or(false)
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
    }

    let field_names: Vec<&Ident> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter_map(|f| f.ident.as_ref())
        .collect();

    let user_fields: Vec<_> = original_fields
        .iter()
        .flat_map(|fields| fields.iter())
        .filter_map(|f| {
            let name = f.ident.as_ref()?;
            let name_str = name.to_string();
            if name_str == "ui_name" || name_str == "ui_str" {
                return None;
            }
            Some((name, &f.ty))
        })
        .collect();

    let set_field_arms: Vec<_> = user_fields.iter().map(|(field_name, field_type)| {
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

    let get_field_arms: Vec<_> = user_fields.iter().map(|(field_name, field_type)| {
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

    let get_select_options_arms: Vec<_> = user_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();
        
        if (ty_str.contains("Vec <") || ty_str.contains("Vec<"))
            && !ty_str.contains("Vec < String >") && !ty_str.contains("Vec<String>")
        {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui_core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .map(|item| item.to_select_option())
                        .collect();
                    Some(opts)
                }
            }
        } else if ty_str.contains("Vec < String >") || ty_str.contains("Vec<String>") {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui_core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .enumerate()
                        .map(|(i, item)| ::huiyu_gui_core::component::widget::select::SelectOption::new(item, &i.to_string()))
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
            #vis struct #struct_name {
                pub ui_name: String,
                pub ui_str: String,
                pub ui_path: String,
            }

            impl Default for #struct_name {
                fn default() -> Self {
                    Self {
                        ui_name: #ui_name_value.to_string(),
                        ui_str: #ui_content.to_string(),
                        ui_path: #ui_file_name.to_string(),
                    }
                }
            }

            impl #struct_name {
                pub fn new() -> Self {
                    Self::default()
                }
                
                pub fn set_field_inner(&mut self, _name: &str, _value: &str) {}
                
                pub fn get_field_inner(&self, _name: &str) -> Option<String> { None }
            }
        }
    } else {
        let original_fields = original_fields.unwrap();
        quote! {
            #vis struct #struct_name {
                #original_fields
                pub ui_name: String,
                pub ui_str: String,
                pub ui_path: String,
            }

            impl Default for #struct_name {
                fn default() -> Self {
                    Self {
                        #( #field_names: Default::default(), )*
                        ui_name: #ui_name_value.to_string(),
                        ui_str: #ui_content.to_string(),
                        ui_path: #ui_file_name.to_string(),
                    }
                }
            }

            impl #struct_name {
                pub fn new() -> Self {
                    Self::default()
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

/// Attribute macro for impl blocks that contain callback methods.
/// 
/// Scans the UI file for @-prefixed attributes to collect handler names,
/// then matches them against `#[callback]`-annotated methods in the impl block.
/// 
/// - Methods marked with `#[callback]` are registered as callbacks
/// - If the method signature has a `&Event` parameter, the event is passed
/// - If the method signature has no extra parameters, no event is passed
/// - Only handlers that exist in the UI file AND are marked with `#[callback]` are dispatched
/// 
/// The UI file path is automatically resolved from the `#[view("...")]` attribute
/// on the struct definition in the same source file. No need to specify it again.
/// 
/// Usage:
/// ```ignore
/// #[view("index.ui")]
/// pub struct MyView { ... }
/// 
/// #[view_impl]
/// impl MyView {
///     #[callback]
///     pub async fn on_click(&mut self) { ... }  // no event
///     
///     #[callback]
///     pub async fn on_change(&mut self, event: &Event) { ... }  // with event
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

    let struct_name = match struct_name {
        Some(name) => name,
        None => {
            let expanded = quote! {
                compile_error!("view_impl can only be used on impl blocks with a named type");
            };
            return expanded.into();
        }
    };

    // Resolve UI file path from the #[view("...")] attribute on the struct in the same source file
    let ui_file_name = resolve_view_ui_file(&struct_name);
    
    // Parse struct fields from the same source file
    let user_fields = parse_struct_fields(&struct_name);
    
    let get_select_options_arms: Vec<_> = user_fields.iter().map(|(field_name, field_type)| {
        let field_name_str = field_name.to_string();
        let ty_str = quote!(#field_type).to_string();
        
        if (ty_str.contains("Vec <") || ty_str.contains("Vec<"))
            && !ty_str.contains("Vec < String >") && !ty_str.contains("Vec<String>")
        {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui_core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .map(|item| item.to_select_option())
                        .collect();
                    Some(opts)
                }
            }
        } else if ty_str.contains("Vec < String >") || ty_str.contains("Vec<String>") {
            quote! {
                #field_name_str => {
                    let opts: Vec<::huiyu_gui_core::component::widget::select::SelectOption> = self.#field_name.iter()
                        .enumerate()
                        .map(|(i, item)| ::huiyu_gui_core::component::widget::select::SelectOption::new(item, &i.to_string()))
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
    
    let ui_name_value = match ui_file_name {
        Some(ref ui_file) => ui_file.strip_suffix(".ui").unwrap_or(ui_file).to_string(),
        None => struct_name.to_string().to_lowercase(),
    };

    // Read UI file to get handler names
    let ui_handlers = match ui_file_name {
        Some(ref ui_file) => match read_ui_file(ui_file) {
            Ok(content) => {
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
    let mut callback_methods: Vec<(Ident, bool)> = Vec::new();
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
                let method_name_str = method.sig.ident.to_string();
                
                let in_ui = ui_handlers.is_empty() || ui_handlers.contains(&method_name_str);
                
                if in_ui {
                    let takes_event = method_takes_event(&method.sig.inputs);
                    callback_methods.push((method.sig.ident.clone(), takes_event));
                }
            }
        }
    }

    let match_arms: Vec<_> = callback_methods.iter().map(|(method_name, takes_event)| {
        let handler_str = method_name.to_string();
        if *takes_event {
            quote! {
                #handler_str => {
                    self.#method_name(&__event).await;
                }
            }
        } else {
            quote! {
                #handler_str => {
                    self.#method_name().await;
                }
            }
        }
    }).collect();

    let callback_handler_impl = if callback_methods.is_empty() {
        quote! {
            #[::huiyu_gui_core::async_trait::async_trait]
            impl ::huiyu_gui_core::event::callback::CallbackHandler for #struct_name {}
        }
    } else {
        let fallback = quote! {
            _ => {
                tracing::info!("Unhandled callback: {}", handler_name);
            }
        };
        quote! {
            #[::huiyu_gui_core::async_trait::async_trait]
            impl ::huiyu_gui_core::event::callback::CallbackHandler for #struct_name {
                async fn handle_callback(&mut self, handler_name: &str, __event: &::huiyu_gui_core::event::Event) {
                    match handler_name {
                        #(#match_arms)*
                        #fallback
                    }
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
        #[::huiyu_gui_core::async_trait::async_trait]
        impl ::huiyu_gui_core::ui::view::View for #struct_name {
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
                    self.ui_str = content;
                    true
                } else {
                    false
                }
            }
            
            fn set_field(&mut self, name: &str, value: &str) {
                self.set_field_inner(name, value);
            }
            
            fn get_field(&self, name: &str) -> Option<String> {
                self.get_field_inner(name)
            }
            
            fn get_select_options(&self, name: &str) -> Option<Vec<::huiyu_gui_core::component::widget::select::SelectOption>> {
                match name {
                    #(#get_select_options_arms)*
                    _ => None,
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

    let register_block = quote! {
        #[::huiyu_gui_core::ctor::ctor]
        fn #register_fn_name() {
            ::huiyu_gui_core::ui::widget_factory::WidgetFactory::register_view_factory(
                &#ui_name_value,
                || Box::new(#struct_name::default())
            );
        }
    };

    let expanded = quote! {
        #impl_block

        #callback_handler_impl

        #view_impl

        #register_block
    };

    expanded.into()
}
