//! @explain @contract 型の属性に並ぶ trait のパスを読み、実装の検査と、対応する印から目録へ識別子を渡す式を作る。

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Ident, Path, PathArguments, Token};

use crate::ゲームの物のtraitの属性def::to目録の印の名前;

pub(super) struct 実装するtraitの字句 {
    traitのパス: Path,
    印のパス: Path,
}

impl 実装するtraitの字句 {
    pub(super) fn try_from型の属性list(属性list: &[Attribute]) -> syn::Result<Vec<Self>> {
        let mut traitlist = Vec::new();
        for 属性 in 属性list.iter().filter(|属性| 属性.path().is_ident("実装するtrait")) {
            let パスlist = 属性.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)?;
            if パスlist.is_empty() {
                return Err(syn::Error::new_spanned(属性, "#[実装するtrait(…)] に trait のパスを書く"));
            }
            for traitのパス in パスlist {
                let mut 印のパス = traitのパス.clone();
                let Some(末尾) = 印のパス.segments.last_mut() else {
                    return Err(syn::Error::new_spanned(&traitのパス, "trait の名前が必要である"));
                };
                末尾.ident = to目録の印の名前(&末尾.ident);
                末尾.arguments = PathArguments::None;
                traitlist.push(Self { traitのパス, 印のパス });
            }
        }
        Ok(traitlist)
    }

    pub(super) fn to実装を検査する文(&self, 型: &Ident) -> TokenStream {
        let Self { traitのパス, 印のパス } = self;
        let 位置 = traitのパス.span();
        let mut 型 = 型.clone();
        型.set_span(位置);
        quote_spanned! {位置=>
            const _: fn() = || {
                fn check実装<対象の型: #traitのパス>() {}
                check実装::<#型>();
                let _: ::core::marker::PhantomData<#印のパス>;
            };
        }
    }

    pub(super) fn to不変の識別子の式(&self) -> TokenStream {
        let 印のパス = &self.印のパス;
        quote!(#印のパス::不変の識別子)
    }
}
