//! @explain @see 読んだ塊の識別子から塊の識別子の発行元を作れなかった理由。読んだ識別子が番号の範囲の上半分にあり、正しく書いたファイルの識別子でないときに返す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「容れ物の形式」。

use blitz_design::{MValueObject, M不変Data};

use crate::塊の識別子;

/// @explain 塊の識別子の発行元の生成Errorとは、読んだ塊の識別子が番号の範囲の上半分(2 の 63 乗以上)にあり、正しく書いたファイルの識別子でない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("読んだ塊の識別子の番号{}が大きすぎる(2 の 63 乗以上)。正しく書いたファイルの識別子でない", .読んだ識別子.番号())]
pub struct 塊の識別子の発行元の生成Error {
    読んだ識別子: 塊の識別子,
}

impl M不変Data for 塊の識別子の発行元の生成Error {}
impl MValueObject for 塊の識別子の発行元の生成Error {}

impl 塊の識別子の発行元の生成Error {
    // @contract 発行元が断った、読んだ塊の識別子から作る。発行元だけが呼ぶ。
    pub(crate) const fn from読んだ識別子(読んだ識別子: 塊の識別子) -> Self {
        Self { 読んだ識別子 }
    }
}
