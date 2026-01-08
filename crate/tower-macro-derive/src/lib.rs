// use proc_macro::TokenStream;
// use quote::quote;
// use syn::{parse_macro_input, DeriveInput};

// mod signable;

// #[proc_macro_derive(Signable, attributes(serde))]
// pub fn derive_signable(input: TokenStream) -> TokenStream {
//     let mut input = parse_macro_input!(input as DeriveInput);
//     signable::expand_derive_signable(&mut input)
//         .unwrap_or_else(syn::Error::into_compile_error)
//         .into()
// }
