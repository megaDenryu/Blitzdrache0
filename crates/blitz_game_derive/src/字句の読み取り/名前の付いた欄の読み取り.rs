//! @explain @purpose 名前の付いた欄の読み取り: derive の入力が、型引数を持たず、名前の付いた欄を持つ struct であるかを見て、そうでなければ断り、その欄の列を返す工程。ゲームのコンポーネントとゲームの物の型の derive が使う。
//! 型引数を持つ型をエラーにするのは、目録の宣言が型1つにつき1つであり、型引数ごとに別の型の宣言を書けないためである。

use syn::{Data, DeriveInput, Field, Fields};

// @explain @contract 型引数と where を持たないかを見る。持てば型引数を指すコンパイルエラーにする。
pub(crate) fn check型引数を持たない(入力: &DeriveInput, deriveの名前: &str) -> syn::Result<()> {
    if 入力.generics.params.is_empty() && 入力.generics.where_clause.is_none() {
        return Ok(());
    }
    Err(syn::Error::new_spanned(&入力.generics, format!("{deriveの名前} の derive は型引数を持つ型に付けられない")))
}

// @explain @contract 名前の付いた欄を、struct に書いた順に並べた列。struct でないか、欄に名前が無いか、型引数を持てば、コンパイルエラーにする。
pub(crate) fn try_名前の付いた欄list<'a>(入力: &'a DeriveInput, deriveの名前: &str) -> syn::Result<Vec<&'a Field>> {
    check型引数を持たない(入力, deriveの名前)?;
    match &入力.data {
        Data::Struct(中身) => match &中身.fields {
            Fields::Named(欄list) => Ok(欄list.named.iter().collect()),
            Fields::Unnamed(_) | Fields::Unit => Err(syn::Error::new(入力.ident.span(), format!("{deriveの名前} の derive は、名前の付いた欄を持つ struct に付ける"))),
        },
        Data::Enum(_) | Data::Union(_) => Err(syn::Error::new(入力.ident.span(), format!("{deriveの名前} の derive は struct に付ける"))),
    }
}
