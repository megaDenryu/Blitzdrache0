//! ゲームオブジェクトの識別子: プレハブの木の中で、ゲームオブジェクト1つを指す整数。番号を発行するのは木であり、消した番号を使い回さない。この型は値と順序だけを持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// ゲームオブジェクトの識別子とは、プレハブの木の中でゲームオブジェクト1つを指す整数のことである。根は0である。木が次に発行する番号を持ち、消した番号を使い回さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ゲームオブジェクトの識別子(u32);

impl M不変Data for ゲームオブジェクトの識別子 {}
impl MValueObject for ゲームオブジェクトの識別子 {}
impl MEntityIdentifier for ゲームオブジェクトの識別子 {}

impl ゲームオブジェクトの識別子 {
    /// 根のゲームオブジェクトの識別子。根はどのプレハブにも1つだけあり、消せない。
    pub const 根: Self = Self(0);

    /// 番号からゲームオブジェクトの識別子を作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    /// ゲームオブジェクトの識別子の番号。
    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // この識別子から数えて個数だけ先の識別子。番号が u32 を超えるなら None を返す。
    pub(crate) fn find先の識別子(&self, 個数: u32) -> Option<Self> {
        self.0.checked_add(個数).map(Self)
    }
}
