//! @explain @contract ゲームの物の型の字句: ゲームの物の型の derive が struct から読んだ、型の名前と不変の識別子と欄の列。読むときに記述ミスをコンパイルエラーにし、展開する実装のトークン列を生成する。
//! 生成する実装は2つである。振る舞いのクレートの `ゲームの物の型の基本的な振る舞い`(配布するゲームにも入る)と、展開先で feature editor が有効なときだけの目録のクレートの `目録に載せる型` である。
//! 目録の側の実装には、欄の型を derive が見分けた種類の型と比べる文も書く。名前だけで見分けた型が、振る舞いのクレートのハンドルや `Option` と別の型であれば、そこでコンパイルエラーになる。

#[path = "ゲームの物の型の字句def/ゲームの物の型の欄の字句def.rs"]
mod ゲームの物の型の欄の字句def;
#[path = "ゲームの物の型の字句def/欄が受け取るものの字句def.rs"]
mod 欄が受け取るものの字句def;

#[path = "ゲームの物の型の字句def/実装するtraitの字句def.rs"]
mod 実装するtraitの字句def;

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{DeriveInput, Ident, LitStr};

use crate::字句の読み取り::{check欄の名前が重ならない, try_parse不変の識別子の属性, try_名前の付いた欄list};
use ゲームの物の型の欄の字句def::ゲームの物の型の欄の字句;
use 実装するtraitの字句def::実装するtraitの字句;

// @proof ゲームの物の型の字句とは、ゲームの物の型の derive を付けた struct の、型の名前と不変の識別子と欄の字句の列の組のことである。
pub(crate) struct ゲームの物の型の字句 {
    型: Ident,
    不変の識別子: LitStr,
    欄list: Vec<ゲームの物の型の欄の字句>, // struct に書いた順
    実装するtraitlist: Vec<実装するtraitの字句>,
}

impl ゲームの物の型の字句 {
    // @explain @contract derive の入力を読む。識別子の属性が無いか、名前の付いた欄を持つ struct でないか、欄の型か属性が誤っているか、欄の名前と旧名が重なればエラーを返す。
    pub(crate) fn try_from入力(入力: &DeriveInput) -> syn::Result<Self> {
        let 不変の識別子 = try_parse不変の識別子の属性(&入力.attrs, &入力.ident)?;
        let 欄list = try_名前の付いた欄list(入力, "ゲームの物の型")?.into_iter().map(ゲームの物の型の欄の字句::try_from欄).collect::<syn::Result<Vec<_>>>()?;
        check欄の名前が重ならない(欄list.iter().flat_map(ゲームの物の型の欄の字句::iter名前と旧名))?;
        Ok(Self {
            型: 入力.ident.clone(),
            不変の識別子,
            欄list,
            実装するtraitlist: 実装するtraitの字句::try_from型の属性list(&入力.attrs)?,
        })
    }

    // @explain 展開する2つの実装のトークン列を生成する。
    pub(crate) fn toトークン列(&self) -> TokenStream {
        let Self {
            型, 不変の識別子, 欄list, 実装するtraitlist
        } = self;
        let 名前 = LitStr::new(&型.unraw().to_string(), 型.span());
        let 欄の型を比べる文list = 欄list.iter().map(ゲームの物の型の欄の字句::to欄の型を見分けた型と比べる文);
        let 欄の宣言list = 欄list.iter().map(ゲームの物の型の欄の字句::to欄の宣言);
        let traitの実装を検査する文list = 実装するtraitlist.iter().map(|字句| 字句.to実装を検査する文(型));
        let traitの識別子list = 実装するtraitlist.iter().map(実装するtraitの字句::to不変の識別子の式);
        quote! {
            #(#traitの実装を検査する文list)*

            impl ::blitz_component_behavior::ゲームの物の型の基本的な振る舞い for #型 {
                const 不変の識別子: ::blitz_component_behavior::コードに書いたゲームの物の型の不変の識別子 = ::blitz_component_behavior::コードに書いたゲームの物の型の不変の識別子::from文字列(#不変の識別子);
            }

            #[cfg(feature = "editor")]
            impl ::blitz_game_catalog::目録に載せる型 for #型 {
                fn 目録に載せる型の宣言() -> ::blitz_game_catalog::目録に載せる型の宣言 {
                    #(#欄の型を比べる文list)*
                    ::blitz_game_catalog::目録に載せる型の宣言::ゲームの物の型(
                        ::blitz_game_catalog::ゲームの物の型の宣言::from不変の識別子(#不変の識別子).with名前(#名前) #(.with欄(#欄の宣言list))* #(.with実装するtrait(#traitの識別子list))*
                    )
                }
            }
        }
    }
}
