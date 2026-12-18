//! @explain @purpose @see ブラシの線形の色: テクスチャを塗るブラシの色を、線形の RGB で持つ値。
//! 工程の外: 道具の設定。テクスチャを塗るブラシの色であり、輪の見た目の値ではない。
//! 色を選ぶ欄は sRGB で見せ、線形へ直してこの型にする。層4はコアの `線形の色` を知らないため別の型にし、層6がストロークを始めるときにコアの型へ写す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断9と、節「U9-0」。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract ブラシの線形の色とは、テクスチャを塗るブラシの色の、光の強さに比例する(sRGB で符号化する前の)赤・緑・青の3成分のことである。どの成分も0以上1以下の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ブラシの線形の色 {
    成分: [f32; 3], // 赤・緑・青の順
}

impl M不変Data for ブラシの線形の色 {}
impl MValueObject for ブラシの線形の色 {}

impl ブラシの線形の色 {
    pub const 白: Self = Self { 成分: [1.0, 1.0, 1.0] };

    /// @contract 赤・緑・青の順の3成分から作る。どれかが0以上1以下の有限値でなければ(非数を含む) None を返す。
    pub fn from成分(成分: [f32; 3]) -> Option<Self> {
        成分.iter().all(|値| (0.0..=1.0).contains(値)).then_some(Self { 成分 })
    }

    /// @explain 赤・緑・青の順の3成分。
    pub fn 成分(&self) -> [f32; 3] {
        self.成分
    }
}
