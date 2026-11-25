//! 塗る割合: 画素の色を、元の色から筆の色へどれだけ寄せるか。筆の強さと、一筆が画素ごとに塗る強さ(覆いの割合)の両方をこの型で表す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::減衰の割合;

use super::塗る割合の生成Error;

/// 塗る割合とは、画素の色を、元の色から筆の色へどれだけ寄せるかを表す、0以上1以下の倍精度の割合のことである。0なら元の色のまま、1なら筆の色になる。
/// 筆の強さ(軌跡の上の画素を塗る割合)と、覆いの割合(一筆がその画素を塗る割合。筆の強さに、軌跡からの距離による減衰の割合を掛けたもの)の両方をこの型で表す。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 塗る割合(f64);

impl M不変Data for 塗る割合 {}
impl MValueObject for 塗る割合 {}

impl 塗る割合 {
    /// 割合から作る。0以上1以下でなければ(非数を含む)断る。
    pub fn try_from割合(割合: f64) -> Result<Self, 塗る割合の生成Error> {
        if !(0.0..=1.0).contains(&割合) {
            return Err(塗る割合の生成Error::範囲の外 { 割合 });
        }
        Ok(Self(割合))
    }

    /// 割合の値。
    pub fn 割合(&self) -> f64 {
        self.0
    }

    // 減衰の割合を掛けた塗る割合。0以上1以下の2つの積なので、0以上1以下に収まる。
    #[must_use]
    pub(super) fn calc減衰を掛けた割合(self, 減衰: 減衰の割合) -> Self {
        Self(self.0 * 減衰.値())
    }
}
