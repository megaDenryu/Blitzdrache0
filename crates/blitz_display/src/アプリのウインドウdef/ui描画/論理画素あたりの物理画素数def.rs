//! @explain @purpose @external 論理画素あたりの物理画素数。eguiの1論理画素が何物理画素にあたるかであり、eguiが1回の実行で図形を分割するときに使った倍率である。
//! ウインドウの倍率(OSの表示倍率)と別の値として扱うのは、eguiの拡大(zoom)を掛けた値がUIの描画データの物理画素を決めるためである。
//! キーとしての同一性とハッシュは、egui と同じ OrderedFloat<f32> で表し、倍率を丸めない。

use blitz_design::{MValueObject, M不変Data};

use super::{物理画素の実数, 論理座標の実数};

/// @contract eguiの1論理画素あたりの物理画素の数。正の有限の値である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 論理画素あたりの物理画素数 {
    倍率: egui::emath::OrderedFloat<f32>,
}

impl M不変Data for 論理画素あたりの物理画素数 {}
impl MValueObject for 論理画素あたりの物理画素数 {}

impl 論理画素あたりの物理画素数 {
    // @explain egui のテッセレーションへ、その実行の倍率を戻す境界。
    pub(super) fn eguiへ渡す値(self) -> f32 {
        self.倍率.into_inner()
    }

    // @explain @external egui のキー(OrderedFloat<f32>)と同じ同一性を持つビット列。描画用の ID の符号化に使う。
    pub(super) fn toビット列(self) -> u32 {
        self.倍率.into_inner().to_bits()
    }

    /// @explain @contract @external eguiの実行の出力が持つ`pixels_per_point`から作る。
    ///
    /// 前提: eguiは正の有限の倍率だけを出力する。外れた値はeguiの側の不変条件が破れたことを表す。
    pub fn from_eguiの実行の倍率(倍率: f32) -> Self {
        assert!(倍率.is_finite() && 倍率 > 0.0, "eguiの論理画素あたりの物理画素数が正の有限の値でない(eguiの不変条件が破れている): {倍率}");
        Self { 倍率: 倍率.into() }
    }

    pub(crate) fn to物理画素の実数(self, 論理座標: 論理座標の実数) -> 物理画素の実数 {
        物理画素の実数::from倍率を掛けた値(論理座標.論理画素の値() * self.倍率.into_inner())
    }

    /// @explain 論理画素の数で測った長さを、物理画素の実数へ写す。論理画素で大きさを決め、物理画素で測る投影と当たり判定へ渡す画面上の長さ(ギズモの取っ手の長さなど)に使う。積が有限でなければ `None` を返す。
    pub fn calc論理画素の長さの物理画素(self, 論理画素の長さ: f32) -> Option<物理画素の実数> {
        物理画素の実数::new(論理画素の長さ * self.倍率.into_inner())
    }
}
