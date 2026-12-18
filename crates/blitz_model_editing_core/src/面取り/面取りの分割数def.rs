//! @explain @contract 面取りの分割数: 面取りの面を辺に沿って分ける数。1以上32以下である。

use std::num::NonZeroU8;

use blitz_design::{MValueObject, M不変Data};

const 分割数の上限: u8 = 32;

/// @explain @contract @purpose 面取りの分割数とは、面取りする辺1本について、面取りの面を辺に沿って何枚に分けるか(弧を何等分するか)を表す数のことである。1以上32以下であり、面取りの設定を作るときに範囲を確認する。
/// 1は分けない(今までの1枚の面)である。上限は、分けた弧の点と面の数が増えて、頂点数の上限を超えないために置く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 面取りの分割数(NonZeroU8);

impl M不変Data for 面取りの分割数 {}
impl MValueObject for 面取りの分割数 {}

impl 面取りの分割数 {
    // @explain @contract 数が1以上32以下なら、面取りの分割数を作る。範囲の外なら無しを返す。面取りの設定を作る関数が、範囲の外を理由つきの失敗にする。
    pub(super) fn from範囲内の数(数: u32) -> Option<Self> {
        u8::try_from(数).ok().filter(|値| *値 <= 分割数の上限).and_then(NonZeroU8::new).map(Self)
    }

    /// @explain @contract 分ける数。1以上32以下である。
    pub fn 数(&self) -> u8 {
        self.0.get()
    }

    // @explain @contract 弧の上の位置の分数 k/N の分母 N にする、0でない数。面取りの弧の点と面取りの面の区間の分数が、この分母で決まる。
    pub(crate) fn to分母(&self) -> NonZeroU8 {
        self.0
    }
}
