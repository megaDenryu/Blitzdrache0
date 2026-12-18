//! @explain @purpose @contract 欄の名前の重なりの確認: 1つの型の欄の名前と旧名の全部に、同じ名前が2つあれば断る工程。重なると、プレハブに保存した名前がどの欄に当たるかが決まらない。
//! 目録のクレートも記述を作るときに同じことを見るが、ここで先に見て、重なった旧名の字句を指すコンパイルエラーにする。

use std::collections::BTreeSet;

use syn::LitStr;

// @explain @contract 名前の列に同じ名前が2つあれば、2つ目に出てきた名前の字句を指して拒む。名前の列は欄ごとに、欄の名前、その旧名の順に並べる。
pub(crate) fn check欄の名前が重ならない(名前list: impl Iterator<Item = LitStr>) -> syn::Result<()> {
    let mut 見た名前set = BTreeSet::new();
    for 名前 in 名前list {
        if !見た名前set.insert(名前.value()) {
            return Err(syn::Error::new(名前.span(), format!("欄の名前か旧名 {} が、同じ型の中で重なる", 名前.value())));
        }
    }
    Ok(())
}
