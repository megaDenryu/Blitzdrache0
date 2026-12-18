//! @explain 面の由来の種類: 含む関係が成り立ちうる面どうしを、同じ組へ集める鍵。

use blitz_design::{MValueObject, M不変Data};

use super::面の役の種類;
use crate::{要素の生成操作, 面の識別子};

/// @explain @purpose 面の由来の種類とは、面の生成操作と、役の種類と、元の要素の数の組のことである。面の含む関係は、由来の種類が同じ面どうしにしか成り立たない。今のメッシュの面を由来の種類ごとに集めると、比べる相手を絞れる。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct 面の由来の種類 {
    生成操作: 要素の生成操作, // 面を作った操作
    役の種類: 面の役の種類,   // 役から元の形の面の位置の区間などの値を除いたもの
    元の要素の数: usize,      // 由来の元の要素の列の長さ
}

impl M不変Data for 面の由来の種類 {}
impl MValueObject for 面の由来の種類 {}

impl 面の由来の種類 {
    // @explain 面の識別子の由来の種類。
    pub(super) fn from識別子(識別子: &面の識別子) -> Self {
        let 由来 = 識別子.由来();
        Self {
            生成操作: 由来.生成操作(),
            役の種類: 面の役の種類::from役(*由来.役()),
            元の要素の数: 由来.元の要素list().len(),
        }
    }
}
