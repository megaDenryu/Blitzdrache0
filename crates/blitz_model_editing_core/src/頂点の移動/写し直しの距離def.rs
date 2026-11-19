//! 写し直しの距離: ローカルの2点の距離を、大小比較と比による縮小のために倍精度の2乗で保持する値。
//! blitz_mathの変位の長さは単精度で2乗するため、薄い面の間隔でのアンダーフローと大きい座標でのオーバーフローを避ける演算をここに閉じる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(super) struct 写し直しの距離 {
    メートルの2乗: f64,
}

impl M不変Data for 写し直しの距離 {}
impl MValueObject for 写し直しの距離 {}

impl 写し直しの距離 {
    pub(super) fn from2点(始点: 位置<ローカル>, 終点: 位置<ローカル>) -> Self {
        let 横の差 = f64::from(終点.x().値()) - f64::from(始点.x().値());
        let 縦の差 = f64::from(終点.y().値()) - f64::from(始点.y().値());
        let 奥行きの差 = f64::from(終点.z().値()) - f64::from(始点.z().値());
        Self { メートルの2乗: 横の差 * 横の差 + 縦の差 * 縦の差 + 奥行きの差 * 奥行きの差 }
    }

    pub(super) fn zero() -> Self {
        Self { メートルの2乗: 0.0 }
    }

    #[must_use]
    pub(super) fn calc比で伸ばした距離(self, 比: f64) -> Self {
        Self { メートルの2乗: self.メートルの2乗 * 比 * 比 }
    }
}
