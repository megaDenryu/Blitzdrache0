//! @explain @purpose @contract 結び方の属性: ゲームの物の型の欄に書く `#[入れ子]` か `#[エディターで結ぶ]` を読んだもの。ゲームの物のハンドルの欄が、欄の種類3と4のどちらかを決める。
//! 範囲の属性と旧名の属性と同じく、欄の属性の読み方をここに置く。どの欄に書いてよいかは、欄の型を見分ける側(`欄が受け取るものの字句`)が決める。

use proc_macro2::Span;
use syn::Attribute;
use syn::spanned::Spanned;

// @explain 結び方の属性とは、欄に書いた入れ子かエディターで結ぶかと、その属性の字句の位置のことである。
pub(crate) enum 結び方の属性 {
    入れ子(Span),
    エディターで結ぶ(Span),
}

impl 結び方の属性 {
    // @explain 欄の属性の列から結び方を読む。付いていなければ None を返す。中身を持つ書き方か、2つ以上書かれていればエラーを返す。
    pub(crate) fn try_parse欄の属性list(属性list: &[Attribute]) -> syn::Result<Option<Self>> {
        let mut 結び方 = None;
        for 属性 in 属性list {
            let 読んだ結び方 = if 属性.path().is_ident("入れ子") {
                Self::入れ子(属性.span())
            } else if 属性.path().is_ident("エディターで結ぶ") {
                Self::エディターで結ぶ(属性.span())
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
}

// @explain ハンドルでない欄に結び方を書いていないかを見る。書いていれば、その属性を指してエラーを返す。
pub(crate) fn check結び方が無い(結び方: Option<&結び方の属性>) -> syn::Result<()> {
    match 結び方 {
        None => Ok(()),
        Some(結び方の属性::入れ子(位置) | 結び方の属性::エディターで結ぶ(位置)) => Err(syn::Error::new(*位置, "#[入れ子] と #[エディターで結ぶ] は、ゲームの物のハンドルの欄にだけ書く")),
    }
}
