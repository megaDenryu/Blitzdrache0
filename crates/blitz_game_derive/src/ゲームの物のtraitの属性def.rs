//! @explain trait の属性に書いた識別子と名前を読み、目録へ宣言を渡す印の型を作る。

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::{Attribute, Ident, LitStr, Token, Visibility};

pub(crate) fn try_ゲームの物のtraitを展開する(属性: TokenStream, 入力: TokenStream) -> syn::Result<TokenStream> {
    let (属性list, 可視性, trait名) = try_parse_traitの見出し.parse2(入力.clone())?;
    let mut 不変の識別子 = None;
    let mut 名前 = None;
    syn::meta::parser(|項目| {
        let 格納先 = if 項目.path.is_ident("不変の識別子") {
            &mut 不変の識別子
        } else if 項目.path.is_ident("名前") {
            &mut 名前
        } else {
            return Err(項目.error("ゲームの物のtraitには不変の識別子と名前を書く"));
        };
        if 格納先.is_some() {
            return Err(項目.error("不変の識別子と名前はそれぞれ1回だけ書く"));
        }
        let 値: LitStr = 項目.value()?.parse()?;
        if 値.value().is_empty() {
            return Err(syn::Error::new(値.span(), "不変の識別子と名前は1文字以上で書く"));
        }
        *格納先 = Some(値);
        Ok(())
    })
    .parse2(属性)?;

    let 不変の識別子 = 不変の識別子.ok_or_else(|| syn::Error::new(trait名.span(), "属性に不変の識別子を書く"))?;
    let 名前 = 名前.ok_or_else(|| syn::Error::new(trait名.span(), "属性に名前を書く"))?;
    let 印 = to目録の印の名前(&trait名);
    let 条件list: Vec<_> = 属性list.iter().filter(|属性| 属性.path().is_ident("cfg")).collect();
    Ok(quote! {
        #入力

        #(#条件list)*
        #[doc = "差し込み口の条件に使う trait の宣言を目録へ渡す型。"]
        #可視性 struct #印;

        #(#条件list)*
        #[cfg(feature = "editor")]
        impl #印 {
            #[doc = "trait の不変の識別子。"]
            #可視性 const 不変の識別子: &'static str = #不変の識別子;
        }

        #(#条件list)*
        #[cfg(feature = "editor")]
        impl ::blitz_game_catalog::目録に載せる型 for #印 {
            fn 目録に載せる型の宣言() -> ::blitz_game_catalog::目録に載せる型の宣言 {
                ::blitz_game_catalog::目録に載せる型の宣言::ゲームの物のtrait(
                    ::blitz_game_catalog::ゲームの物のtraitの宣言::from不変の識別子と名前(Self::不変の識別子, #名前)
                )
            }
        }
    })
}

// @purpose @explain 同じ可視性の型を隣に置くため、trait 本体は Rust に渡し、名前までを読む。
fn try_parse_traitの見出し(入力: ParseStream) -> syn::Result<(Vec<Attribute>, Visibility, Ident)> {
    let 属性list = 入力.call(Attribute::parse_outer)?;
    let 可視性 = 入力.parse()?;
    if 入力.peek(Token![unsafe]) {
        入力.parse::<Token![unsafe]>()?;
    }
    入力.parse::<Token![trait]>()?;
    let trait名 = 入力.parse()?;
    入力.parse::<TokenStream>()?;
    Ok((属性list, 可視性, trait名))
}

pub(crate) fn to目録の印の名前(trait名: &Ident) -> Ident {
    Ident::new(&format!("{}の目録の印", trait名.unraw()), trait名.span())
}
