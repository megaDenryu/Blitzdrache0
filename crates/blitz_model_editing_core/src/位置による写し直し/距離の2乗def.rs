//! @explain @purpose 距離の2乗: ローカルの2点の距離を、大小比較と比による縮小のために倍精度の2乗で保持する値。
//! blitz_mathの変位の長さは単精度で2乗するため、薄い面の間隔でのアンダーフローと大きい座標でのオーバーフローを避ける演算をここに閉じる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, ローカル, 位置};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(super) struct 距離の2乗 {
    メートルの2乗: f64,
}

impl M不変Data for 距離の2乗 {}
impl MValueObject for 距離の2乗 {}

impl 距離の2乗 {
    pub(super) fn from2点(始点: 位置<ローカル>, 終点: 位置<ローカル>) -> Self {
        let 横の差 = f64::from(終点.x().値()) - f64::from(始点.x().値());
        let 縦の差 = f64::from(終点.y().値()) - f64::from(始点.y().値());
        let 奥行きの差 = f64::from(終点.z().値()) - f64::from(始点.z().値());
        Self {
            メートルの2乗: 横の差 * 横の差 + 縦の差 * 縦の差 + 奥行きの差 * 奥行きの差,
        }
    }

    pub(super) fn zero() -> Self {
        Self { メートルの2乗: 0.0 }
    }

    pub(super) fn from箱の外の隔たり(対象: 位置<ローカル>, 最小: 位置<ローカル>, 最大: 位置<ローカル>) -> Self {
        let 横の差 = calc箱の外の差(対象.x(), 最小.x(), 最大.x());
        let 縦の差 = calc箱の外の差(対象.y(), 最小.y(), 最大.y());
        let 奥行きの差 = calc箱の外の差(対象.z(), 最小.z(), 最大.z());
        Self {
            メートルの2乗: 横の差 * 横の差 + 縦の差 * 縦の差 + 奥行きの差 * 奥行きの差,
        }
    }

    #[must_use]
    pub(super) fn calc比で伸ばした距離の2乗(self, 比: f64) -> Self {
        Self {
            メートルの2乗: self.メートルの2乗 * 比 * 比
        }
    }
}

fn calc箱の外の差(対象: メートル, 最小: メートル, 最大: メートル) -> f64 {
    let 対象 = f64::from(対象.値());
    let 最小 = f64::from(最小.値());
    let 最大 = f64::from(最大.値());
    let 差 = (最小 - 対象).max(対象 - 最大).max(0.0);
    // @explain @purpose 辺の差、重みの和、2つの積と和、位置への加算における単精度の丸め誤差を見込む。最終の最近点の距離判定にはこの余裕を使わない。
    let 丸め誤差の余裕 = 16.0 * f64::from(f32::EPSILON) * 最小.abs().max(最大.abs()).max(f64::from(f32::MIN_POSITIVE));
    (差 - 丸め誤差の余裕).max(0.0)
}
