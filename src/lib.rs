#![doc = include_str!("../README.md")]

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemImpl};

/// Automatically implements [`AsRef`] / [`AsMut`] from [`Deref`](core::ops::Deref) / [`DerefMut`](core::ops::DerefMut).
///
/// See [the crate level documentation](crate) for more details.
#[proc_macro_attribute]
pub fn reflica(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemImpl);

    let (convert_trait, from_fn, to_fn, ref_) = match input
        .trait_
        .as_ref()
        .and_then(|trait_| trait_.1.segments.last())
        .map(|segment| segment.ident.to_string())
        .as_deref()
    {
        Some("Deref") => (
            quote! { AsRef },
            quote! { deref },
            quote! { as_ref },
            quote! { & },
        ),
        Some("DerefMut") => (
            quote! { AsMut },
            quote! { deref_mut },
            quote! { as_mut },
            quote! { &mut },
        ),
        _ => panic!("reflica can only be used on Deref or DerefMut impls"),
    };

    let self_ty = &input.self_ty;
    let (impl_generics, _, where_clause) = input.generics.split_for_impl();

    quote! {
        #input

        impl #impl_generics ::core::convert::#convert_trait<<Self as ::core::ops::Deref>::Target> for #self_ty
        #where_clause {
            fn #to_fn(#ref_ self) -> #ref_<Self as ::core::ops::Deref>::Target {
                self.#from_fn()
            }
        }
    }
    .into()
}
