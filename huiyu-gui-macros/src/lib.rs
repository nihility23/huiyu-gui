use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input, DeriveInput, Data, Fields, Ident, LitStr, Type,
    ItemImpl, ImplItem, FnArg, Attribute,
};
use std::fs;
use std::path::Path;
use regex::Regex;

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

    // Match @attr_name: "handler_name" patterns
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

    let ui_path = Path::new("assets").join(&ui_file_name);
    
    let ui_content = match fs::read_to_string(&ui_path) {
        Ok(content) => content,
        Err(e) => {
            let error_msg = format!("Failed to read UI file '{}': {}", ui_path.display(), e);
            let expanded = quote! {
                compile_error!(#error_msg);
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

    let original_fields = match &input.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields_named) => &fields_named.named,
                _ => {
                    let expanded = quote! {
                        compile_error!("View attribute can only be used on structs with named fields");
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

    let has_ui_name_field = original_fields.iter().any(|field| {
        field.ident.as_ref().map(|ident| ident == "ui_name").unwrap_or(false)
    });

    if has_ui_name_field {
        let expanded = quote! {
            compile_error!("Struct already has a 'ui_name' field, View macro will add this field automatically");
        };
        return expanded.into();
    }

    let field_names: Vec<&Ident> = original_fields.iter()
        .filter_map(|f| f.ident.as_ref())
        .collect();

    // Parse @-prefixed attributes from UI content to get handler names
    // These are stored for reference but CallbackHandler is generated by #[view_impl]
    let _callback_handlers = parse_callback_handlers(&ui_content);

    let expanded = quote! {
        #vis struct #struct_name {
            #original_fields
            pub ui_name: String,
        }

        impl Default for #struct_name {
            fn default() -> Self {
                Self {
                    #( #field_names: Default::default(), )*
                    ui_name: #ui_content.to_string(),
                }
            }
        }

        impl #struct_name {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn get_ui_content(&self) -> &str {
                &self.ui_name
            }
        }
    };

    expanded.into()
}

/// Check if a method's parameters include an `&Event` argument.
/// Returns true if the method has a parameter of type `&Event` or `&huiyu_gui_core::event::Event`.
fn method_takes_event(inputs: &syn::punctuated::Punctuated<FnArg, syn::Token![,]>) -> bool {
    // Skip self parameter
    for arg in inputs.iter().skip(1) {
        if let FnArg::Typed(pat_type) = arg {
            let ty = &*pat_type.ty;
            if let Type::Reference(type_ref) = ty {
                if let Type::Path(type_path) = &*type_ref.elem {
                    let last = type_path.path.segments.last();
                    if let Some(seg) = last {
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

/// Attribute macro for impl blocks that contain callback methods.
/// 
/// Scans methods in the impl block:
/// - Methods marked with `#[callback]` are registered as callbacks without &Event
/// - Methods marked with `#[callback(event)]` are registered as callbacks with &Event
/// - Methods with a parameter of type `&Event` are also detected automatically
/// - Unmarked methods are left as-is
/// 
/// Generates a `CallbackHandler` impl that dispatches to these methods
/// based on handler name → method name matching.
#[proc_macro_attribute]
pub fn view_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut impl_block: ItemImpl = match syn::parse(item.clone()) {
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

    // Collect callback methods: (method_name, takes_event)
    let mut callback_methods: Vec<(Ident, bool)> = Vec::new();

    // Process impl items, remove #[callback] attributes
    for item in &mut impl_block.items {
        if let ImplItem::Fn(method) = item {
            // Check for #[callback] or #[callback(event)] attribute
            let mut is_callback = false;
            let mut attr_takes_event = false;

            let attrs_to_keep: Vec<Attribute> = method.attrs.drain(..).filter(|attr| {
                if attr.path().is_ident("callback") {
                    is_callback = true;
                    // Check for #[callback(event)] via parsing nested meta
                    let _ = attr.parse_nested_meta(|meta| {
                        if meta.path.is_ident("event") {
                            attr_takes_event = true;
                        }
                        Ok(())
                    });
                    false // Remove the attribute from output
                } else {
                    true // Keep other attributes
                }
            }).collect();

            method.attrs = attrs_to_keep;

            if is_callback {
                // Determine if method takes &Event:
                // 1. If #[callback(event)] is used → takes event
                // 2. If method signature has &Event parameter → takes event
                // 3. Otherwise → no event
                let signature_has_event = method_takes_event(&method.sig.inputs);
                let final_takes_event = attr_takes_event || signature_has_event;
                callback_methods.push((method.sig.ident.clone(), final_takes_event));
            }
        }
    }

    // Generate CallbackHandler impl with match dispatch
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
            #[async_trait::async_trait]
            impl huiyu_gui_core::event::callback::CallbackHandler for #struct_name {}
        }
    } else {
        let fallback = quote! {
            _ => {
                tracing::info!("Unhandled callback: {}", handler_name);
            }
        };
        quote! {
            #[async_trait::async_trait]
            impl huiyu_gui_core::event::callback::CallbackHandler for #struct_name {
                async fn handle_callback(&mut self, handler_name: &str, __event: &huiyu_gui_core::event::Event) {
                    match handler_name {
                        #(#match_arms)*
                        #fallback
                    }
                }
            }
        }
    };

    let expanded = quote! {
        #impl_block

        #callback_handler_impl
    };

    expanded.into()
}
