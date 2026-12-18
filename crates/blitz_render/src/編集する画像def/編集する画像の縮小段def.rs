//! @purpose @explain 編集する画像の縮小段の番号。0が原寸で、1つ下るごとに幅と高さがおよそ半分になる。縮小段の数は画像の寸法から決まる(`編集する画像の寸法::縮小段数`)。
//! 裸の`u32`で運ばないのは、縮小段の番号と縮小段の数と画素の位置がどれも`u32`であり、取り違えても型が通るためである。Vulkanへ渡すときだけ番号へ戻す。

use blitz_design::{MValueObject, M不変Data};

/// @explain 編集する画像の縮小段の番号。画像の寸法の縮小段は`編集する画像の寸法::iter縮小段`で得る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 編集する画像の縮小段 {
    番号: u32,
}

impl M不変Data for 編集する画像の縮小段 {}
impl MValueObject for 編集する画像の縮小段 {}

impl 編集する画像の縮小段 {
    pub const 原寸: Self = Self { 番号: 0 };

    /// @contract 範囲の検査は、画像の寸法を持つ側が名指された時点で行う(`編集する画像の寸法::縮小段を持つか`)。
    pub(crate) const fn from番号(番号: u32) -> Self {
        Self { 番号 }
    }

    /// @explain 原寸を0として数えた番号。Vulkanの縮小段の番号へ渡す境目でだけ使う。
    pub const fn 番号(self) -> u32 {
        self.番号
    }

    /// @contract 1つ上(原寸の側)の縮小段。前提: 原寸ではない(原寸から1つ上を求めるのは呼び出し元の誤り)。
    pub(crate) fn to1つ上の縮小段(self) -> Self {
        let Some(番号) = self.番号.checked_sub(1) else {
            panic!("原寸の縮小段から1つ上の縮小段を求めた(呼び出し元は縮小段1から下だけを渡す)");
        };
        Self { 番号 }
    }
}
