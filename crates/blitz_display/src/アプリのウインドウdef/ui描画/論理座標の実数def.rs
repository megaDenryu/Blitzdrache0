//! 論理座標の実数。eguiの論理画素で測った、座標の1つの軸の値である。
//! 論理画素あたりの物理画素数を掛けた後の物理画素の実数と別の型にするのは、掛ける前と後の値を取り違えて渡しても署名が通らないようにするためである。

use blitz_design::{MValueObject, M不変Data};

/// eguiの論理画素で測った座標の1つの軸の値。eguiが出力した値をそのまま持ち、非数も無限大も取りうる。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 論理座標の実数 {
    値: f32,
}

impl M不変Data for 論理座標の実数 {}
impl MValueObject for 論理座標の実数 {}

impl 論理座標の実数 {
    /// eguiの頂点の位置や矩形の角が持つ、論理画素で測った座標の1つの軸から作る。
    pub(crate) fn from_eguiの座標(値: f32) -> Self {
        Self { 値 }
    }

    // 論理画素あたりの物理画素数が物理画素の実数へ写すときだけ、論理画素の値を読む。
    pub(super) fn 論理画素の値(self) -> f32 {
        self.値
    }
}
