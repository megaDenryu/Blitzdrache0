//! @explain @external 三次曲線。モックの `植物/三次曲線.js` のコピーであり、茎と柄の形を表す。

use blitz_design::{MValueObject, M不変Data};

use super::数え上げの番号::to実数;
use super::{ずれ, 曲線の上の最寄りの位置, 点, 角};

/// @proof @contract @external 三次曲線とは、始点・2つの制御点・終点で決まる3次ベジェ曲線のことである。
/// 曲線の上の位置は、始点で0・終点で1になる媒介変数(JS の `t`)で表す。式は JS と同じ順で計算し、数の結果を変えない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 三次曲線 {
    始点: 点,
    制御点1: 点,
    制御点2: 点,
    終点: 点,
}

impl M不変Data for 三次曲線 {}
impl MValueObject for 三次曲線 {}

impl 三次曲線 {
    /// @explain @external 始点・始点の側の制御点・終点の側の制御点・終点から作る。JS の `new 三次曲線(p0, p1, p2, p3)` に当たる。
    pub const fn from始点と制御点と終点(始点: 点, 制御点1: 点, 制御点2: 点, 終点: 点) -> Self {
        Self { 始点, 制御点1, 制御点2, 終点 }
    }

    /// @explain @external 始点(JS の `p0`)。
    pub const fn 始点(&self) -> 点 {
        self.始点
    }

    /// @explain @external 始点の側の制御点(JS の `p1`)。
    pub const fn 制御点1(&self) -> 点 {
        self.制御点1
    }

    /// @explain @external 終点の側の制御点(JS の `p2`)。
    pub const fn 制御点2(&self) -> 点 {
        self.制御点2
    }

    /// @explain @external 終点(JS の `p3`)。
    pub const fn 終点(&self) -> 点 {
        self.終点
    }

    /// @explain @external 曲線の上の位置にある点。JS の `点(t)` に当たる。
    pub fn calc点(&self, 曲線の上の位置: f64) -> 点 {
        let 位置 = 曲線の上の位置;
        let 残り = 1.0 - 位置;
        let 始点の重み = 残り * 残り * 残り;
        let 制御点1の重み = 3.0 * 残り * 残り * 位置;
        let 制御点2の重み = 3.0 * 残り * 位置 * 位置;
        let 終点の重み = 位置 * 位置 * 位置;
        点::from座標(
            始点の重み * self.始点.x() + 制御点1の重み * self.制御点1.x() + 制御点2の重み * self.制御点2.x() + 終点の重み * self.終点.x(),
            始点の重み * self.始点.y() + 制御点1の重み * self.制御点1.y() + 制御点2の重み * self.制御点2.y() + 終点の重み * self.終点.y(),
        )
    }

    /// @explain @external @contract 曲線の上の位置での接線の向き。JS の `向き(t)` に当たる。
    /// 注意: 端では制御点が重なると微分が0になるため、端から少し内側(0.002〜0.998)で測る。
    pub fn calc向き(&self, 曲線の上の位置: f64) -> 角 {
        let 位置 = 曲線の上の位置.clamp(0.002, 0.998);
        let 残り = 1.0 - 位置;
        let 横の微分 = 3.0 * 残り * 残り * (self.制御点1.x() - self.始点.x()) + 6.0 * 残り * 位置 * (self.制御点2.x() - self.制御点1.x()) + 3.0 * 位置 * 位置 * (self.終点.x() - self.制御点2.x());
        let 縦の微分 = 3.0 * 残り * 残り * (self.制御点1.y() - self.始点.y()) + 6.0 * 残り * 位置 * (self.制御点2.y() - self.制御点1.y()) + 3.0 * 位置 * 位置 * (self.終点.y() - self.制御点2.y());
        角::fromずれの向き(ずれ::from成分(横の微分, 縦の微分))
    }

    /// @explain @external 曲線を24に刻んだ折れ線の長さ。JS の `calc長さ()` に当たる。
    pub fn calc長さ(&self) -> f64 {
        let mut 長さ = 0.0;
        let mut 前 = self.始点;
        for 番号 in 1..=24 {
            let 今 = self.calc点(to実数(番号) / 24.0);
            長さ += (今 - 前).calc長さ();
            前 = 今;
        }
        長さ
    }

    /// @explain @external 目標の点にいちばん近い曲線の上の位置を、64に刻んで探す。JS の `find最寄りの位置(目標)` に当たる。
    pub fn find最寄りの位置(&self, 目標: 点) -> 曲線の上の最寄りの位置 {
        let mut 最良 = 曲線の上の最寄りの位置::from位置と距離(0.0, f64::INFINITY);
        for 番号 in 0..=64 {
            let 位置 = to実数(番号) / 64.0;
            let 距離 = (self.calc点(位置) - 目標).calc長さ();
            if 距離 < 最良.距離() {
                最良 = 曲線の上の最寄りの位置::from位置と距離(位置, 距離);
            }
        }
        最良
    }

    /// @explain @purpose @external @proof 全体を平行移動したうえで、先端ほど大きく先端のずれだけ動かした曲線。風の揺れに使う。JS の `with揺れを足した曲線` に当たる。
    /// 制御点に重み 0・1/3・2/3・1 を掛けて足すため、揺れた曲線の点は、元の曲線の点に「平行移動 + 先端のずれ × t」を足したものに等しい。
    #[must_use]
    pub fn with揺れを足した曲線(&self, 平行移動: ずれ, 先端のずれ: ずれ) -> Self {
        let ずらす = |元: 点, 重み: f64| 元 + 平行移動 + 先端のずれ * 重み;
        Self::from始点と制御点と終点(ずらす(self.始点, 0.0), ずらす(self.制御点1, 1.0 / 3.0), ずらす(self.制御点2, 2.0 / 3.0), ずらす(self.終点, 1.0))
    }
}
