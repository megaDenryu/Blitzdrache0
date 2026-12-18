//! @explain @contract 不変の識別子の属性: struct に書く `#[不変の識別子("…")]` を読む工程。受け取るのは struct の属性の列と struct の名前、返すのは識別子の文字列のリテラルである。
//! 属性が無い・2つある・空の文字列であるときは、コンパイルエラーにする。

use syn::{Attribute, Ident, LitStr};

// @explain @contract 不変の識別子の属性をちょうど1つ読む。無ければ struct の名前を指して、何を書けばよいかを示す。
pub(crate) fn try_parse不変の識別子の属性(属性list: &[Attribute], 型: &Ident) -> syn::Result<LitStr> {
    let mut 見つけた識別子: Option<LitStr> = None;
    for 属性 in 属性list.iter().filter(|属性| 属性.path().is_ident("不変の識別子")) {
        let 識別子: LitStr = 属性.parse_args()?;
        if 識別子.value().is_empty() {
            return Err(syn::Error::new(識別子.span(), "不変の識別子は1文字以上の文字列で書く"));
        }
        if 見つけた識別子.is_some() {
            return Err(syn::Error::new_spanned(属性, "#[不変の識別子(\"…\")] は1つだけ書く"));
        }
        見つけた識別子 = Some(識別子);
    }
    見つけた識別子.ok_or_else(|| syn::Error::new(型.span(), "この型に #[不変の識別子(\"…\")] を書く。型名を変更しても変えない固定の識別子である"))
}
