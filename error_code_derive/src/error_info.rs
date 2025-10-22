use darling::{
    FromDeriveInput, FromVariant,
    ast::{Data, Fields, Style},
    util::{self},
};
use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(error_info))]
struct ErrorData {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<EnumVariant, ()>,
    app_type: syn::Type,
    prefix: String,
}
#[allow(unused)]
#[derive(Debug, FromVariant)]
#[darling(attributes(error_info))]
struct EnumVariant {
    ident: syn::Ident,
    fields: Fields<util::Ignored>,
    code: String,
    #[darling(default)]
    app_code: String,
    #[darling(default)]
    client_msg: String,
}

pub(crate) fn process_error_info(input: DeriveInput) -> TokenStream {
    let ErrorData {
        ident: name,
        generics,
        data: Data::Enum(data),
        app_type,
        prefix,
    } = ErrorData::from_derive_input(&input).unwrap()
    else {
        panic!()
    };
    let code = data
        .iter()
        .map(|e| {
            let EnumVariant {
                ident,
                fields,
                code,
                app_code,
                client_msg,
            } = e;
            let code = format!("{}{}", prefix, code);
            let variant_code = match fields.style {
                Style::Struct => quote! {
                    #name::ident{..}
                },

                Style::Unit => quote! {
                    #name::#ident
                },

                Style::Tuple => quote! {
                    #name::#ident(_)
                },
            };

            quote! {
                #variant_code =>{
                    ErrorInfo::try_new(
                        #app_code,
                        #code,
                        #client_msg,
                        self,
                    )
                }
            }
        })
        .collect::<Vec<_>>();
    quote! {
        use error_code::{ErrorInfo ,ToErrorInfo as _};
        impl #generics ToErrorInfo for #name #generics {
            type T = #app_type;
            fn to_error_info(&self) ->Result<ErrorInfo<Self::T>, <Self::T as std::str::FromStr>::Err> {
                match self {
                    #(#code),*
                }
            }
        }
    }
}
