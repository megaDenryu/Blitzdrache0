//! @proof プレハブの型を決められない理由: 型を求める計算が、根の子のインスタンスの参照先をたどれずに止まった所。

use blitz_design::{MValueObject, M不変Data};

use crate::アセットの識別子;

/// @proof プレハブの型を決められない理由とは、型を求める計算が参照先をたどれずに止まったときの、止まったアセットの識別子と、止まった訳の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum プレハブの型を決められない理由 {
    /// @proof アセットの識別子に当たる材料が無い(見つからないか、読めない)。
    材料が無い(アセットの識別子),
    /// @proof たどっている道の上のアセットの識別子へ戻った。
    閉路(アセットの識別子),
}

impl M不変Data for プレハブの型を決められない理由 {}
impl MValueObject for プレハブの型を決められない理由 {}
