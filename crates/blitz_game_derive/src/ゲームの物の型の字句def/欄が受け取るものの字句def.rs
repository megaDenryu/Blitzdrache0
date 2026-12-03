//! 欄が受け取るものの字句: ゲームの物の型の欄1つの型と属性から見分けた、欄の種類(判断11の4種類)と相手の型と、任意の欄か。
//! 見分け方: `Option<…>` で包めば任意の欄であり、中を見分ける。`ゲームの物のハンドル<型>` は、属性 `#[入れ子]` なら欄の種類3、`#[エディターで結ぶ]` なら欄の種類4である。`部分木から集めた物のハンドル<コンポーネント>` は欄の種類2である。ほかの型はゲームのコンポーネントの型とみなし、欄の種類1である。
//! 見分けは型の名前の最後の段で行う。手続きマクロは型の中身を知れないためである。名前だけが同じ別の型であれば、展開した実装の型の確かめでコンパイルの誤りになる。

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Attribute, GenericArgument, PathArguments, Type, TypePath};

// 欄が受け取るものの字句とは、ゲームの物の型の欄1つが受け取るものの種類と相手の型と、任意の欄かの組のことである。
pub(crate) struct 欄が受け取るものの字句 {
    種類: 欄の種類,
    任意か: bool, // Option で包んだ欄なら真
}

// 欄の種類とは、判断11の欄の4種類のどれかと、その相手の型のことである。
enum 欄の種類 {
    自分の値(Type),             // ゲームのコンポーネントの型
    部分木から集めた物(Type),   // 集めるゲームのコンポーネントの型
    入れ子のゲームの物(Type),   // 相手のゲームの物の型
    エディターで結ぶ参照(Type), // 相手のゲームの物の型
}

// 欄に書いた結び方の属性と、その属性の字句の位置。
enum 結び方の属性 {
    入れ子(Span),
    エディターで結ぶ(Span),
}

impl 欄が受け取るものの字句 {
    // 欄の型と属性から見分ける。Option を重ねるか、ハンドルに結び方が無いか、結び方が要らない欄に結び方を書くか、パスでない型なら断る。
    pub(super) fn try_from欄の型と属性(型: &Type, 属性list: &[Attribute]) -> syn::Result<Self> {
        let 結び方 = try_parse結び方の属性(属性list)?;
        let (中身, 任意か) = match try_find型の引数(型, "Option")? {
            Some(中身) => (中身, true),
            None => (型, false),
        };
        if try_find型の引数(中身, "Option")?.is_some() {
            return Err(syn::Error::new_spanned(中身, "Option を2つ重ねない"));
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
                return Err(syn::Error::new_spanned(中身, "対応しない欄の型。ゲームのコンポーネントの型か、ゲームの物のハンドルか、部分木から集めた物のハンドルを書く"));
            }
            欄の種類::自分の値(中身.clone())
        };
        Ok(Self { 種類, 任意か })
    }

    // 任意の欄か。
    pub(super) fn 任意か(&self) -> bool {
        self.任意か
    }

    // 見分けた種類なら欄の型がこうなる、という型。振る舞いのクレートのハンドルと core の Option を、根からのパスで書く。
    pub(super) fn to見分けた型(&self) -> TokenStream {
        let 中身 = match &self.種類 {
            欄の種類::自分の値(型) => quote!(#型),
            欄の種類::部分木から集めた物(型) => quote!(::blitz_component_behavior::部分木から集めた物のハンドル<#型>),
            欄の種類::入れ子のゲームの物(型) | 欄の種類::エディターで結ぶ参照(型) => quote!(::blitz_component_behavior::ゲームの物のハンドル<#型>),
        };
        if self.任意か { quote!(::core::option::Option<#中身>) } else { 中身 }
    }

    // 目録のクレートの欄が受け取るものの宣言を作る式。相手の識別子は、相手の型の基本的な振る舞いの定数から読む。相手の型がその trait を実装していなければ、相手の型を指すコンパイルの誤りになる。
    pub(super) fn to宣言(&self) -> TokenStream {
        match &self.種類 {
            欄の種類::自分の値(型) => {
                let 識別子 = コンポーネントの識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::自分の値(#識別子))
            }
            欄の種類::部分木から集めた物(型) => {
                let 識別子 = コンポーネントの識別子の式(型);
                quote!(::blitz_game_catalog::欄が受け取るものの宣言::部分木から集めたゲームのコンポーネント(#識別子))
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

// ゲームのコンポーネントの型の不変の識別子の文字列を読む式。
fn コンポーネントの識別子の式(型: &Type) -> TokenStream {
    quote_spanned! {型.span()=> <#型 as ::blitz_component_behavior::コンポーネントの基本的な振る舞い>::不変の識別子.as文字列() }
}

// ゲームの物の型の不変の識別子の文字列を読む式。
fn ゲームの物の型の識別子の式(型: &Type) -> TokenStream {
    quote_spanned! {型.span()=> <#型 as ::blitz_component_behavior::ゲームの物の型の基本的な振る舞い>::不変の識別子.as文字列() }
}

// 欄の属性から結び方を読む。中身を持つ書き方か、2つ書けば断る。
fn try_parse結び方の属性(属性list: &[Attribute]) -> syn::Result<Option<結び方の属性>> {
    let mut 結び方 = None;
    for 属性 in 属性list {
        let 読んだ結び方 = if 属性.path().is_ident("入れ子") {
            結び方の属性::入れ子(属性.span())
        } else if 属性.path().is_ident("エディターで結ぶ") {
            結び方の属性::エディターで結ぶ(属性.span())
        } else {
            continue;
        };
        属性.meta.require_path_only()?;
        if 結び方.is_some() {
            return Err(syn::Error::new_spanned(属性, "#[入れ子] と #[エディターで結ぶ] は、どちらか1つを1回だけ書く"));
        }
        結び方 = Some(読んだ結び方);
    }
    Ok(結び方)
}

// ハンドルでない欄に結び方を書いていないことを確かめる。書いていれば、その属性を指して断る。
fn check結び方が無い(結び方: Option<&結び方の属性>) -> syn::Result<()> {
    match 結び方 {
        None => Ok(()),
        Some(結び方の属性::入れ子(位置) | 結び方の属性::エディターで結ぶ(位置)) => Err(syn::Error::new(*位置, "#[入れ子] と #[エディターで結ぶ] は、ゲームの物のハンドルの欄にだけ書く")),
    }
}

// 型の名前の最後の段が名前と同じなら、その段の型の引数(ちょうど1つでなければ断る)。同じでなければ無い。
fn try_find型の引数<'a>(型: &'a Type, 名前: &str) -> syn::Result<Option<&'a Type>> {
    let Type::Path(TypePath { qself: None, path, .. }) = 括弧を外した型(型) else { return Ok(None) };
    let Some(最後の段) = path.segments.last() else { return Ok(None) };
    if 最後の段.ident != 名前 {
        return Ok(None);
    }
    let 引数をちょうど1つ書いていない = || syn::Error::new_spanned(最後の段, format!("{名前} には型の引数をちょうど1つ書く"));
    let PathArguments::AngleBracketed(引数) = &最後の段.arguments else {
        return Err(引数をちょうど1つ書いていない());
    };
    match (引数.args.len(), 引数.args.first()) {
        (1, Some(GenericArgument::Type(引数の型))) => Ok(Some(引数の型)),
        _ => Err(引数をちょうど1つ書いていない()),
    }
}

// マクロの展開が包んだ見えない括弧と、書いた丸括弧を外した型。
fn 括弧を外した型(型: &Type) -> &Type {
    match 型 {
        Type::Group(包んだ型) => 括弧を外した型(&包んだ型.elem),
        Type::Paren(包んだ型) => 括弧を外した型(&包んだ型.elem),
        ほかの型 => ほかの型,
    }
}
