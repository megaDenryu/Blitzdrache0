//! @explain @see 像の側の値を捨てる確認の答えKind: 層の並べ替えで像の側の値が失われるとき、像の側の値を捨てる確認の行の2つのボタン(「捨てて動かす」「動かさない」)が表す、利用者の答えの区別。
//! 参照: `_doc/設計/鏡像の縛りの残りと健康診断の読みやすさ/任務M2の設計.md` の 3.5。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 像の側の値を捨てる確認の答えKind {
    捨てて動かす,
    動かさない,
}

impl M不変Data for 像の側の値を捨てる確認の答えKind {}
impl MValueObject for 像の側の値を捨てる確認の答えKind {}

impl 像の側の値を捨てる確認の答えKind {
    /// @explain @contract 2つの答え。確認の行のボタンを、この順に並べる。
    pub(crate) const 全部: [Self; 2] = [Self::捨てて動かす, Self::動かさない];

    pub(crate) fn 名前(self) -> &'static str {
        match self {
            Self::捨てて動かす => "捨てて動かす",
            Self::動かさない => "動かさない",
        }
    }
}
