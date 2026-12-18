//! @explain @contract ブラシの強さ: ブラシで塗る対象の値の範囲に対する、1回の塗りの割合。スライダーで選べる範囲の定数も、この型と同じファイルに置く。
//! 工程の外: 道具の設定。利用者が変えて道具の働きを決める値である。
//! 何に足す量かは、塗る対象のデータの型が決める。チャンク編集のブラシの強さ(メートルの高さ)とは別の型であり、載せ替えない。

use std::ops::RangeInclusive;

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract ブラシの強さとは、ブラシが塗る対象の値(スキンウェイトのように、0から1の範囲を持つ頂点ごとの実数など)へ、中心で1回に足す量の、その範囲に対する割合のことであり、0より大きく1以下の単精度の割合である。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct ブラシの強さ(f32);

impl M不変Data for ブラシの強さ {}
impl MValueObject for ブラシの強さ {}

impl ブラシの強さ {
    /// @contract スライダーで選べる強さの範囲。範囲の端の値は、どちらも `ブラシの強さ::from割合` の検査を通る。
    pub const スライダーの範囲: RangeInclusive<f32> = 0.01..=1.0;

    /// @purpose @contract テクスチャを塗るブラシの初めの強さ(0.5)。`スライダーの範囲` の中にあり、検査を通る。
    pub const 初めの値: Self = Self(0.5);

    /// @contract 割合が0より大きく1以下であることを確認して作る。満たさなければ(非数を含む) None を返す。
    pub fn from割合(割合: f32) -> Option<Self> {
        (0.0 < 割合 && 割合 <= 1.0).then_some(Self(割合))
    }

    pub fn 割合(&self) -> f32 {
        self.0
    }
}
