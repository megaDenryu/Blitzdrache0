//! @explain @purpose @contract @external 欄が受け取るものの字句: ゲームの物の型の欄1つの型と属性から見分けた、欄の種類(判断11の4種類)と相手の型と、任意の欄かどうかの組。
//! 見分け方: `Option<…>` で包まれていれば任意の欄として扱い、内側の型を見分ける。`ゲームの物のハンドル<型>` は、属性 `#[入れ子]` なら欄の種類3、`#[エディターで結ぶ]` なら欄の種類4である。`部分木から集めた物のハンドル<コンポーネント>` は欄の種類2である。ほかの型はゲームのコンポーネントの型とみなし、欄の種類1である。
//! 見分けは型のパスの最後の要素で行う。手続きマクロは型の中身を知ることができないためである。名前だけが同じ別の型であれば、展開した実装の中で欄の型を見分けた型と比べる文がコンパイルエラーになる。

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Attribute, Type};

use crate::字句の読み取り::{check結び方が無い, try_find型の引数, 括弧を外した型, 結び方の属性};

// @proof 欄が受け取るものの字句とは、ゲームの物の型の欄1つが受け取るものの種類と相手の型と、任意の欄かの組のことである。
pub(crate) struct 欄が受け取るものの字句 {
    種類: 欄の種類,
    任意か: bool, // Option で包んだ欄なら真
}

// @proof 欄の種類とは、判断11の欄の4種類のどれかと、その相手の型のことである。
enum 欄の種類 {
    自分の値(Type),             // ゲームのコンポーネントの型
    部分木から集めた物(Type),   // 集めるゲームのコンポーネントの型
    入れ子のゲームの物(Type),   // 相手のゲームの物の型
    エディターで結ぶ参照(Type), // 相手のゲームの物の型
}

impl 欄が受け取るものの字句 {
    // @explain @contract 欄の型と属性から見分ける。Option を重ねるか、ハンドルに結び方が無いか、結び方が要らない欄に結び方を書くか、パスでない型ならエラーを返す。
    pub(super) fn try_from欄の型と属性(型: &Type, 属性list: &[Attribute]) -> syn::Result<Self> {
        let 結び方 = 結び方の属性::try_parse欄の属性list(属性list)?;
        let (中身, 任意か) = match try_find型の引数(型, "Option")? {
            Some(中身) => (中身, true),
            None => (型, false),
        };
        if try_find型の引数(中身, "Option")?.is_some() {
            return Err(syn::Error::new_spanned(中身, "Option を二重にできない"));
        }
        let 種類 = if let Some(相手) = try_find型の引数(中身, "ゲームの物のハンドル")? {
            match 結び方 {
                Some(結び方の属性::入れ子(_)) => 欄の種類::入れ子のゲームの物(相手.clone()),
                Some(結び方の属性::エディターで結ぶ(_)) => 欄の種類::エディターで結ぶ参照(相手.clone()),
                None => return Err(syn::Error::new_spanned(中身, "ゲームの物のハンドルの欄には、#[入れ子] か #[エディターで結ぶ] を書く")),
            }
        } else if let Some(集める物) = try_find型の引数(中身, "部分木から集めた物のハンドル")? {
            check結び方が無い(結び方.as_ref())?;
            欄の種類::部分木から集めた物(集める物.clone())
        } else {
            check結び方が無い(結び方.as_ref())?;
            if !matches!(括弧を外した型(中身), Type::Path(_)) {
                return Err(syn::Error::new_spanned(中身, "未対応の欄の型。ゲームのコンポーネントの型か、ゲームの物のハンドルか、部分木から集めた物のハンドルを書く"));
            }
            欄の種類::自分の値(中身.clone())
        };
        Ok(Self { 種類, 任意か })
    }

    // @explain 任意の欄か。
    pub(super) fn 任意か(&self) -> bool {
        self.任意か
    }

    // @explain 判別した種類から見込む欄の型。振る舞いのクレートのハンドルと core の Option を、クレートの名前から始まる絶対パスで書く。
    pub(super) fn to見分けた型(&self) -> TokenStream {
        let 中身 = match &self.種類 {
            欄の種類::自分の値(型) => quote!(#型),
            欄の種類::部分木から集めた物(型) => quote!(::blitz_component_behavior::部分木から集めた物のハンドル<#型>),
            欄の種類::入れ子のゲームの物(型) | 欄の種類::エディターで結ぶ参照(型) => quote!(::blitz_component_behavior::ゲームの物のハンドル<#型>),
        };
        if self.任意か { quote!(::core::option::Option<#中身>) } else { 中身 }
    }

    // @explain @contract 目録のクレートの欄が受け取るものの宣言を作る式。相手の識別子は、相手の型の基本的な振る舞いの関連定数から参照する。相手の型がその trait を実装していなければ、相手の型を指すコンパイルエラーになる。
    pub(super) fn to宣言(&self) -> TokenStream {
        match &self.種類 {
            欄の種類::自分の値(型) => {
                let 識別子 = コンポーネントの識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::自分の値(#識別子))
            }
            欄の種類::部分木から集めた物(型) => {
                let 識別子 = コンポーネントの識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::部分木から集めた物(#識別子))
            }
            欄の種類::入れ子のゲームの物(型) => {
                let 識別子 = ゲームの物の型の識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::入れ子のゲームの物(#識別子))
            }
            欄の種類::エディターで結ぶ参照(型) => {
                let 識別子 = ゲームの物の型の識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::エディターで結ぶ参照(#識別子))
            }
        }
    }
}

// @explain ゲームのコンポーネントの型の不変の識別子の文字列を読む式。
fn コンポーネントの識別子の式(型: &Type) -> TokenStream {
    quote_spanned! {型.span()=> <#型 as ::blitz_component_behavior::コンポーネントの基本的な振る舞い>::不変の識別子.as文字列() }
}

// @explain ゲームの物の型の不変の識別子の文字列を読む式。
fn ゲームの物の型の識別子の式(型: &Type) -> TokenStream {
    quote_spanned! {型.span()=> <#型 as ::blitz_component_behavior::ゲームの物の型の基本的な振る舞い>::不変の識別子.as文字列() }
}
