//! @explain @external 取り込んだ頂点の番号: 取り込んだメッシュの頂点の列の中の添字。元の形の頂点の位置として、取り込んだ頂点の識別子の中身にもなる。

use blitz_design::{MValueObject, M不変Data};

/// @explain @external @contract 取り込んだ頂点の番号とは、取り込んだメッシュの頂点の列の中の、0から数えた添字のことである。取り込んだメッシュは継ぎ目の頂点をまとめた後の列を持つので、glTF の頂点の番号とは違う。
/// 取り込んだメッシュが作る頂点の識別子の位置(`元の形の頂点の位置::取り込んだ頂点`)にもなり、保存する。取り込んだ要素は細かく分けた関係を持たないので、線分の上にあるのは、自分が線分の一方の端に等しいときだけである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 取り込んだ頂点の番号(u32);

impl M不変Data for 取り込んだ頂点の番号 {}
impl MValueObject for 取り込んだ頂点の番号 {}

impl 取り込んだ頂点の番号 {
    /// @explain 番号から作る。範囲は、取り込んだメッシュを作るときに確認する。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // @contract 頂点の列の添字。u32 は usize に収まる環境だけを対象にするので、収まらなければプログラムの前提の誤りとして panic する。
    pub(super) fn 添字(&self) -> usize {
        match usize::try_from(self.0) {
            Ok(添字) => 添字,
            Err(_) => panic!("u32 の番号が usize に収まらない環境は対象にしない"),
        }
    }

    // @explain 自分が、一方と他方を結ぶ線分の上(端を含む)にあるか。取り込んだ頂点は辺を細かく分けた点を持たないので、どちらかの端に等しいときだけ真である。
    pub(crate) fn 線分の上にあるか(&self, 一方: &Self, 他方: &Self) -> bool {
        self == 一方 || self == 他方
    }
}
