//! @explain ゲームの物の型の欄の字句: ゲームの物の型の欄1つの、名前と旧名と、欄の型と属性から見分けた受け取るもの。目録のクレートの `ゲームの物の型の欄の宣言` を作る式と、欄の型を見分けた型と比べる文を生成する。

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Field, Ident, LitStr};

use super::欄が受け取るものの字句def::欄が受け取るものの字句;
use crate::字句の読み取り::try_parse旧名の属性list;

// @proof ゲームの物の型の欄の字句とは、ゲームの物の型の欄1つの、名前と旧名と受け取るものの字句の組のことである。
pub(crate) struct ゲームの物の型の欄の字句 {
    名前: Ident,
    名前の文字列: LitStr, // 名前の字句の位置を持つ
    旧名list: Vec<LitStr>,
    受け取るもの: 欄が受け取るものの字句,
}

impl ゲームの物の型の欄の字句 {
    // @explain @contract 名前の付いた欄1つを読む。欄の型が対応しないか、結び方か旧名の属性が誤っていればエラーを返す。
    pub(super) fn try_from欄(欄: &Field) -> syn::Result<Self> {
        let Some(名前) = &欄.ident else {
            return Err(syn::Error::new(欄.span(), "ゲームの物の型の欄には名前を付ける"));
        };
        Ok(Self {
            名前: 名前.clone(),
            名前の文字列: LitStr::new(&名前.unraw().to_string(), 名前.span()),
            旧名list: try_parse旧名の属性list(&欄.attrs)?,
            受け取るもの: 欄が受け取るものの字句::try_from欄の型と属性(&欄.ty, &欄.attrs)?,
        })
    }

    // @explain 欄の名前と旧名を、欄の名前から順に並べた列。
    pub(super) fn iter名前と旧名(&self) -> impl Iterator<Item = LitStr> + '_ {
        std::iter::once(self.名前の文字列.clone()).chain(self.旧名list.iter().cloned())
    }

    // @explain @contract 欄の型を、見分けた種類の型とコンパイラに比べさせる文。違う型なら、展開した実装がコンパイルエラーになる。
    pub(super) fn to欄の型を見分けた型と比べる文(&self) -> TokenStream {
        let 名前 = &self.名前;
        let 見分けた型 = self.受け取るもの.to見分けた型();
        quote!(let _: fn(&Self) -> &#見分けた型 = |値| &値.#名前;)
    }

    // @explain ゲームの物の型の欄の宣言を作る式。
    pub(super) fn to欄の宣言(&self) -> TokenStream {
        let Self {
            名前の文字列, 旧名list, 受け取るもの,
        ..
        } = self;
        let 受け取るものの宣言 = 受け取るもの.to宣言();
        let 任意か = 受け取るもの.任意か();
        quote!(::blitz_game_catalog::ゲームの物の型の欄の宣言::from名前と受け取るもの(#名前の文字列, #受け取るものの宣言) #(.with旧名(#旧名list))* .with任意か(#任意か))
    }
}
