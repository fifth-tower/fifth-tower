use proc_macro2::TokenStream;
use quote::quote;

pub fn expand_derive_signable(input: &mut syn::DeriveInput) -> syn::Result<TokenStream> {
    let ident = input.ident;
    quote!(
        impl Signable for #ident {
            fn signature<F>(&mut self, sign: F)
            where
                F: Fn(String) -> String,
            {
                // Implement the signature logic here
                // For example, if the struct has a field `password`:
                if let Some(password) = self.password.as_mut() {
                    *password = sign(password.clone());
                }
            }

            fn unsignature<F>(&mut self, unsign: F)
            where
                F: Fn(String) -> String,
            {
                // Implement the unsignature logic here
                // For example, if the struct has a field `password`:
                if let Some(password) = self.password.as_mut() {
                    *password = unsign(password.clone());
                }
            }
        }
    )
    .into()
}
