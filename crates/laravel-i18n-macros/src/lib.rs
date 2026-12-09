mod embed;
mod reference;
mod translate;

use proc_macro::TokenStream;

#[proc_macro]
pub fn t(input: TokenStream) -> TokenStream {
    translate::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn embed(input: TokenStream) -> TokenStream {
    syn::parse::<syn::LitStr>(input)
        .and_then(embed::expand)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
