//! @explain @contract 旧名の属性: 欄に書く `#[旧名("…")]` を読む工程。受け取るのは欄の属性の列、返すのは旧名の文字列のリテラルを書いた順に並べた列である。旧名はいくつ書いてもよい。

use syn::{Attribute, LitStr};

// @explain @contract 旧名の属性を全部読む。空の文字列はコンパイルエラーにする。
pub(crate) fn try_parse旧名の属性list(属性list: &[Attribute]) -> syn::Result<Vec<LitStr>> {
    let mut 旧名list = Vec::new();
    for 属性 in 属性list.iter().filter(|属性| 属性.path().is_ident("旧名")) {
        let 旧名: LitStr = 属性.parse_args()?;
        if 旧名.value().is_empty() {
            return Err(syn::Error::new(旧名.span(), "旧名は1文字以上の文字列で書く"));
        }
        旧名list.push(旧名);
    }
    Ok(旧名list)
}
