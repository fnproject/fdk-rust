use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Error, FnArg, ItemFn};

#[proc_macro_attribute]
pub fn fdk_fn(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    if input.sig.asyncness.is_some() {
        return Error::new_spanned(
            &input.sig.asyncness,
            "fdk_fn handlers must be synchronous functions",
        )
        .to_compile_error()
        .into();
    }

    if input.sig.generics.params.len() != 0 {
        return Error::new_spanned(
            &input.sig.generics,
            "fdk_fn handlers cannot have generic parameters",
        )
        .to_compile_error()
        .into();
    }

    if input.sig.inputs.len() != 2
        || input
            .sig
            .inputs
            .iter()
            .any(|arg| matches!(arg, FnArg::Receiver(_)))
    {
        return Error::new_spanned(
            &input.sig.inputs,
            "fdk_fn handlers must accept &mut RuntimeContext and one input value",
        )
        .to_compile_error()
        .into();
    }

    let fn_name = &input.sig.ident;

    quote! {
        #input

        #[::tokio::main]
        async fn main() -> ::fdk::Result<()> {
            if let Err(error) = ::fdk::Function::run(#fn_name).await {
                eprintln!("{}", error);
            }
            Ok(())
        }
    }
    .into()
}
