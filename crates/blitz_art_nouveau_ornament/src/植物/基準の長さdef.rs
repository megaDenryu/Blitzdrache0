//! @explain 基準の長さ。

use blitz_design::{MValueObject, M不変Data};

/// @explain 基準の長さとは、場面の茎の長さ・器官の大きさ・柄の長さを決める、場面ごとの長さ(キャンバスの座標の大きさ)のことである。パネルの大きさに場面の決め方を当てはめて求める。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 基準の長さ {
    値: f64,
}

impl M不変Data for 基準の長さ {}
impl MValueObject for 基準の長さ {}

impl 基準の長さ {
    pub const fn from値(値: f64) -> Self {
        Self { 値 }
    }

    /// @contract 正の有限の数か。0以下や無限大や NaN の基準の長さでは、茎の伸びる時間が有限にならない。
    pub fn 正の有限か(&self) -> bool {
        self.値 > 0.0 && self.値.is_finite()
    }

    /// @explain キャンバスの座標の大きさの数。JS の `基準` に当たる。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}
