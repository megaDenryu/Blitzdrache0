//! @explain @contract コンポーネントの欄の字句: ゲームのコンポーネントの欄1つの、名前と型と旧名と範囲の字句。目録のクレートの `コンポーネントの欄の宣言` を作る式を生成する。
//! 値の種類と既定値は、欄の型が実装する目録のクレートの `目録に書く欄の型` のメソッドで返させる。欄の型がそれを実装していなければ、欄の型を指すコンパイルエラーになる。

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Field, LitStr, Type};

use crate::字句の読み取り::{try_parse旧名の属性list, 範囲の属性};

// @proof コンポーネントの欄の字句とは、ゲームのコンポーネントの欄1つの、名前と型と旧名と範囲の字句の組のことである。
pub(crate) struct コンポーネントの欄の字句 {
    名前: LitStr, // 欄の名前の字句の位置を持つ
    型: Type,
    旧名list: Vec<LitStr>,
    範囲: 範囲の属性,
}

impl コンポーネントの欄の字句 {
    // @explain @contract 名前の付いた欄1つを読む。旧名か範囲の属性が誤っていればエラーを返す。
    pub(super) fn try_from欄(欄: &Field) -> syn::Result<Self> {
        let Some(名前) = &欄.ident else {
            return Err(syn::Error::new(欄.span(), "ゲームのコンポーネントの欄には名前を付ける"));
        };
        Ok(Self {
            名前: LitStr::new(&名前.unraw().to_string(), 名前.span()),
            型: 欄.ty.clone(),
            旧名list: try_parse旧名の属性list(&欄.attrs)?,
            範囲: 範囲の属性::try_parse欄の属性list(&欄.attrs)?,
        })
    }

    // @explain 欄の名前と旧名を、欄の名前から順に並べた列。
    pub(super) fn iter名前と旧名(&self) -> impl Iterator<Item = LitStr> + '_ {
        std::iter::once(self.名前.clone()).chain(self.旧名list.iter().cloned())
    }

    // @explain コンポーネントの欄の宣言を作る式。
    pub(super) fn to欄の宣言(&self) -> TokenStream {
        let Self { 名前, 型, 旧名list, 範囲 } = self;
        let 値の宣言 = quote_spanned! {型.span()=> <#型 as ::blitz_game_catalog::目録に書く欄の型>::欄の値の宣言() };
        let 範囲を置き換える呼び出し = 範囲.to範囲を置き換える呼び出し();
        quote!(::blitz_game_catalog::コンポーネントの欄の宣言::from名前と値の宣言(#名前, #値の宣言) #(.with旧名(#旧名list))* #範囲を置き換える呼び出し)
    }
}
