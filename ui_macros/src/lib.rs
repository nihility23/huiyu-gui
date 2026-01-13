
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_attribute]
pub fn ui_extend_macro(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let struct_name = &input.ident;

    let expanded = quote! {
        #[derive(Debug)]
        struct #struct_name {
            original_field: String,
            new_field: i32,
            another_field: bool,
        }
    };

    expanded.into()
}

// widget宏，扩展WidgetBase的接口，内置一个Widget对象，用于存储相关配置