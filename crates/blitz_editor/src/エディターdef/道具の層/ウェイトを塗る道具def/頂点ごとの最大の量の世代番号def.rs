//! @explain @contract @see 頂点ごとの最大の量の世代番号: 頂点ごとの最大の量が替わるたびに1つ進める数の値。
//! ストロークの仮の形が、前に作ろうとしたときと量が替わったかを、番号の比べだけで答えるために使う。同じ番号の量は同じ量である。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務2bの設計.md` の決め4。前例は `モデルの仮の形の世代番号` と `試しの姿勢の世代番号` である。

use blitz_design::{MValueObject, M不変Data};

/// @explain 頂点ごとの最大の量の世代番号とは、頂点ごとの最大の量が替わった回数に当たる番号のことである。同じストロークの同じ番号の量は同じ量である。既定(`Default`)は、最初の番号である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct 頂点ごとの最大の量の世代番号(u64);

impl M不変Data for 頂点ごとの最大の量の世代番号 {}
impl MValueObject for 頂点ごとの最大の量の世代番号 {}

impl 頂点ごとの最大の量の世代番号 {
    /// @explain 量が替わったときの、1つ進めた世代番号。数え切れないほど進めると最初の番号へ戻るが、直前の番号と違うことは変わらない。
    #[must_use]
    pub(super) fn 次(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}
