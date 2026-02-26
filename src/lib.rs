#![doc = include_str!("../README.md")]

mod deref;
mod deref_mut;
mod strip;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemImpl};

/// Automatically implements [`Deref`](core::ops::Deref) / [`DerefMut`](core::ops::DerefMut) / [`AsRef`] / [`AsMut`] from the given [`deref`](core::ops::Deref::deref) / [`deref_mut`](core::ops::DerefMut::deref_mut).
///
/// See [the crate level documentation](crate) for more details.
#[proc_macro_attribute]
pub fn reflica(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemImpl);
    let strip_gen = strip::generate(&input);
    let deref_gen = deref::generate(&input);
    let deref_mut_gen = deref_mut::generate(&input);

    quote! {
        #strip_gen
        #deref_gen
        #deref_mut_gen
    }
    .into()
}
