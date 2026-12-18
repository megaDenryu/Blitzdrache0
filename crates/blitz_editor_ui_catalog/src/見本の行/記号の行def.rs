//! @explain @see 記号の行: 記号の節のうち、記号の一覧と、ツールバーの見え方の2つの行。
//! 記号の一覧の行は、`blitz_editor_view` の `記号::全部` の全部を、記号のボタンと意味の名前の組にして格子に並べる。ツールバーの見え方の行は、控えめの記号のボタンを、ツールバーの初めの構成の順に横に並べる。どちらもふだんの列にだけ置く。
//! 参照: `_doc/設計/画面の部品の体系の実装の設計.md` の判断9。

use blitz_design::{MValueObject, M不変Data};

use super::選択肢の一覧を宣言するマクロ::選択肢の一覧を宣言する;

/// @explain 記号の行とは、カタログが並べる、記号の節の行のうち、全部の記号を並べた行と、ツールバーに並べたときの見え方を見せる行のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 記号の行 {
    記号の一覧,
    ツールバーの見え方,
}
impl M不変Data for 記号の行 {}
impl MValueObject for 記号の行 {}

選択肢の一覧を宣言する! {
    記号の行 {
        記号の一覧, ツールバーの見え方
    }
}
