//! 点あたり画素数。eguiの1論理点が何物理画素にあたるかであり、eguiが1回の実行で図形を分割するときに使った倍率である。
//! ウィンドウの倍率(OSの表示倍率)と別の値として扱うのは、eguiの拡大(zoom)を掛けた値がUIの描画データの物理画素を決めるためである。

use blitz_design::{MValueObject, M不変Data};

use super::{物理画素の実数, 論理座標の実数};

/// eguiの1論理点あたりの物理画素の数。正の有限の値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 点あたり画素数 {
    倍率: f32,
}

impl M不変Data for 点あたり画素数 {}
impl MValueObject for 点あたり画素数 {}

impl 点あたり画素数 {
    /// eguiの実行の出力が持つ`pixels_per_point`から作る。
    ///
    /// 前提: eguiは正の有限の倍率だけを出力する。外れた値はeguiの側の不変条件が破れたことを表す。
    pub(crate) fn eguiの実行の倍率から作る(倍率: f32) -> Self {
        assert!(倍率.is_finite() && 倍率 > 0.0, "eguiの点あたり画素数が正の有限の値でない(eguiの不変条件が破れている): {倍率}");
        Self { 倍率 }
    }

    /// 論理点で測った座標を、丸める前の物理画素の実数へ写す。
    pub(crate) fn 論理座標を物理画素の実数へ写す(self, 論理座標: 論理座標の実数) -> 物理画素の実数 {
        物理画素の実数::倍率を掛けた値から作る(論理座標.論理点の値() * self.倍率)
    }
}
