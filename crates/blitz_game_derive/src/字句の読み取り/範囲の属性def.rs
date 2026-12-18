//! @explain @contract 範囲の属性: ゲームのコンポーネントの欄に書く `#[範囲(下限 = 数, 上限 = 数)]` を読んだもの。長さと角度の欄の数には単位を付ける(`#[範囲(下限 = 0度, 上限 = 120度)]`)。下限と上限は、範囲の端の数を作るトークン列で持つ。
//! 範囲は数の欄だけが持てるが、欄の種類は欄の型が決めるので、ここでは見ない。範囲を持てない種類の欄に書いた範囲は、目録を書き出すときに目録のクレートがエラーにし、書き出す実行ファイルが欄の名前と理由を示す。

use proc_macro2::TokenStream;
use quote::quote;
use syn::Attribute;

use super::範囲の端の数の字句::try_parse範囲の端の字句;

// @proof 範囲の属性とは、欄1つの属性に書いた下限と上限の、範囲の端の数を作るトークン列の組のことである。指定されなかった端は持たない。
pub(crate) struct 範囲の属性 {
    下限: Option<TokenStream>,
    上限: Option<TokenStream>,
}

impl 範囲の属性 {
    // @explain @contract 欄の属性の列から範囲の属性を読む。範囲の属性の中に下限と上限以外の項目を書くか、同じ端を2回書くか、何も書かなければエラーを返す。
    pub(crate) fn try_parse欄の属性list(属性list: &[Attribute]) -> syn::Result<Self> {
        let mut 範囲 = Self { 下限: None, 上限: None };
        for 属性 in 属性list.iter().filter(|属性| 属性.path().is_ident("範囲")) {
            let mut 書いた端の数 = 0;
            属性.parse_nested_meta(|項目| {
                let 対象の端 = if 項目.path.is_ident("下限") {
                    &mut 範囲.下限
                } else if 項目.path.is_ident("上限") {
                    &mut 範囲.上限
                } else {
                    return Err(項目.error("#[範囲(…)] には 下限 = 数 と 上限 = 数 だけを書く"));
                };
                if 対象の端.is_some() {
                    return Err(項目.error("範囲の同じ端を2回書いた"));
                }
                *対象の端 = Some(try_parse範囲の端の字句(項目.value()?)?);
                書いた端の数 += 1;
                Ok(())
            })?;
            if 書いた端の数 == 0 {
                return Err(syn::Error::new_spanned(属性, "#[範囲(…)] には 下限 = 数 か 上限 = 数 を書く"));
            }
        }
        Ok(範囲)
    }

    // @explain 欄の宣言の範囲を置き換えるメソッド呼び出しの列。指定しなかった端の呼び出しは生成しない。
    pub(crate) fn to範囲を置き換える呼び出し(&self) -> TokenStream {
        let 下限 = self.下限.iter();
        let 上限 = self.上限.iter();
        quote!(#(.with下限(#下限))* #(.with上限(#上限))*)
    }
}
