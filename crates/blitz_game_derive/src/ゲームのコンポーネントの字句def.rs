//! @explain @contract ゲームのコンポーネントの字句: ゲームのコンポーネントの derive が struct から読んだ、型の名前と不変の識別子と欄の列。読むときに記述ミスをコンパイルエラーにし、展開する実装のトークン列を生成する。
//! 生成する実装は2つである。振る舞いのクレートの `コンポーネントの基本的な振る舞い`(配布するゲームにも入る)と、展開先で feature editor が有効なときだけの目録のクレートの `目録に載せる型` である。

#[path = "ゲームのコンポーネントの字句def/コンポーネントの欄の字句def.rs"]
mod コンポーネントの欄の字句def;

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{DeriveInput, Ident, LitStr};

use crate::字句の読み取り::{check欄の名前が重ならない, try_parse不変の識別子の属性, try_名前の付いた欄list};
use コンポーネントの欄の字句def::コンポーネントの欄の字句;

// @proof ゲームのコンポーネントの字句とは、ゲームのコンポーネントの derive を付けた struct の、型の名前と不変の識別子と欄の字句の列の組のことである。
pub(crate) struct ゲームのコンポーネントの字句 {
    型: Ident,
    不変の識別子: LitStr,
    欄list: Vec<コンポーネントの欄の字句>, // struct に書いた順
}

impl ゲームのコンポーネントの字句 {
    // @explain @contract derive の入力を読む。識別子の属性が無いか、名前の付いた欄を持つ struct でないか、欄の属性が誤っているか、欄の名前と旧名が重なればエラーを返す。
    pub(crate) fn try_from入力(入力: &DeriveInput) -> syn::Result<Self> {
        let 不変の識別子 = try_parse不変の識別子の属性(&入力.attrs, &入力.ident)?;
        let 欄list = try_名前の付いた欄list(入力, "ゲームのコンポーネント")?.into_iter().map(コンポーネントの欄の字句::try_from欄).collect::<syn::Result<Vec<_>>>()?;
        check欄の名前が重ならない(欄list.iter().flat_map(コンポーネントの欄の字句::iter名前と旧名))?;
        Ok(Self {
            型: 入力.ident.clone(), 不変の識別子, 欄list
        })
    }

    // @explain 展開する2つの実装のトークン列を生成する。
    pub(crate) fn toトークン列(&self) -> TokenStream {
        let Self { 型, 不変の識別子, 欄list } = self;
        let 名前 = LitStr::new(&型.unraw().to_string(), 型.span());
        let 欄の宣言list = 欄list.iter().map(コンポーネントの欄の字句::to欄の宣言);
        quote! {
            impl ::blitz_component_behavior::コンポーネントの基本的な振る舞い for #型 {
                const 不変の識別子: ::blitz_component_behavior::コンポーネントの不変の識別子 = ::blitz_component_behavior::コンポーネントの不変の識別子::from文字列(#不変の識別子);
            }

            #[cfg(feature = "editor")]
            impl ::blitz_game_catalog::目録に載せる型 for #型 {
                fn 目録に載せる型の宣言() -> ::blitz_game_catalog::目録に載せる型の宣言 {
                    ::blitz_game_catalog::目録に載せる型の宣言::ゲームのコンポーネント(
                        ::blitz_game_catalog::ゲームのコンポーネントの宣言::from不変の識別子(#不変の識別子).with名前(#名前) #(.with欄(#欄の宣言list))*
                    )
                }
            }
        }
    }
}
