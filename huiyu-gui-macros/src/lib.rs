use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields, Ident, LitStr};
use std::fs;
use std::path::Path;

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

    let field_types: Vec<&syn::Type> = fields.iter()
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
