//! @explain @external @contract 欄の選択肢の字句: 欄の選択肢の derive が enum から読んだ、型の名前と、既定値の選択肢と、選択肢の名前の列。展開する実装のトークン列を生成する。
//! 生成する実装は、展開先で feature editor が有効なときだけの、目録のクレートの `目録に書く欄の型` である。値の種類は選択肢、選べる名前は Rust の選択肢の名前である。
//! 選択肢の名前が重ならないことは Rust の仕様上保証され、空にならないことは識別子の字句から保証される。derive は、中身を持つ選択肢と、既定値が1つでない書き方をエラーにする。

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Fields, Ident, LitStr, Variant};

use crate::字句の読み取り::check型引数を持たない;

// @explain 欄の選択肢の字句とは、欄の選択肢の derive を付けた enum の、型の名前と既定値の選択肢の名前と選択肢の名前の列の組のことである。
pub(crate) struct 欄の選択肢の字句 {
    型: Ident,
    既定値: LitStr,
    選択肢list: Vec<LitStr>, // enum に書いた順
}

impl 欄の選択肢の字句 {
    // @explain derive の入力を読む。enum でないか、型引数を持つか、選択肢が無いか、中身を持つ選択肢があるか、既定値がちょうど1つでなければエラーを返す。
    pub(crate) fn try_from入力(入力: &DeriveInput) -> syn::Result<Self> {
        check型引数を持たない(入力, "欄の選択肢")?;
        let Data::Enum(中身) = &入力.data else {
            return Err(syn::Error::new(入力.ident.span(), "欄の選択肢の derive は enum に付ける"));
        };
        let mut 既定値: Option<LitStr> = None;
        let mut 選択肢list = Vec::new();
        for 選択肢 in &中身.variants {
            if !matches!(選択肢.fields, Fields::Unit) {
                return Err(syn::Error::new(選択肢.fields.span(), "欄の選択肢に指定する enum の選択肢は中身を持てない"));
            }
            let 名前 = LitStr::new(&選択肢.ident.unraw().to_string(), 選択肢.ident.span());
            if try_既定値の属性を持つか(選択肢)? {
                if 既定値.is_some() {
                    return Err(syn::Error::new(選択肢.ident.span(), "#[既定値] は選択肢1つにだけ書く"));
                }
                既定値 = Some(名前.clone());
            }
            選択肢list.push(名前);
        }
        let Some(既定値) = 既定値 else {
            return Err(syn::Error::new(入力.ident.span(), "既定値にする選択肢1つに #[既定値] を書く"));
        };
        Ok(Self {
            型: 入力.ident.clone(), 既定値, 選択肢list
        })
    }

    // @explain 展開する実装。
    pub(crate) fn toトークン列(&self) -> TokenStream {
        let Self { 型, 既定値, 選択肢list } = self;
        quote! {
            #[cfg(feature = "editor")]
            impl ::blitz_game_catalog::目録に書く欄の型 for #型 {
                fn 欄の値の宣言() -> ::blitz_game_catalog::欄の値の宣言 {
                    ::blitz_game_catalog::欄の値の宣言::選択肢 { 既定値: #既定値, 選べる名前list: ::std::vec![#(#選択肢list),*] }
                }
            }
        }
    }
}

// @explain 選択肢が `#[既定値]` を持つか。中身を持つ書き方ならエラーを返す。
fn try_既定値の属性を持つか(選択肢: &Variant) -> syn::Result<bool> {
    let mut 持つか = false;
    for 属性 in 選択肢.attrs.iter().filter(|属性| 属性.path().is_ident("既定値")) {
        属性.meta.require_path_only()?;
        持つか = true;
    }
    Ok(持つか)
}
