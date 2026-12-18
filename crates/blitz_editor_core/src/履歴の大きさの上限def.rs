//! @explain @see 操作の履歴が持てる項目の大きさの和の上限。道具のコアが `編集できるファイル::履歴に持てる大きさ` で種類ごとに決める。件数の上限(`履歴の上限の件数`)とは別に効く。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断8」。

use blitz_design::{MValueObject, M不変Data};

use crate::履歴の項目の大きさ;

/// @explain 履歴の大きさの上限とは、操作の履歴が持つ項目の大きさの和を、何バイトまでに抑えるか(抑えないか)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 履歴の大きさの上限 {
    無制限,
    /// @explain 項目の大きさの和がこの大きさを超えるあいだ、古い項目から捨てる。
    大きさ(履歴の項目の大きさ),
}

impl M不変Data for 履歴の大きさの上限 {}
impl MValueObject for 履歴の大きさの上限 {}

impl 履歴の大きさの上限 {
    pub(crate) fn 超えているか(&self, 和: 履歴の項目の大きさ) -> bool {
        match self {
            Self::無制限 => false,
            Self::大きさ(上限) => 和 > *上限,
        }
    }
}
