//! 基準の長さ。

use blitz_design::{MValueObject, M不変Data};

/// 基準の長さとは、場面の茎の長さ・器官の大きさ・柄の長さを決める、場面ごとの長さ(キャンバスの座標の大きさ)のことである。パネルの大きさに場面の決め方を当てて求める。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 基準の長さ {
    値: f64,
}

impl M不変Data for 基準の長さ {}
impl MValueObject for 基準の長さ {}

impl 基準の長さ {
    /// キャンバスの座標の大きさの数から作る。
    pub const fn new(値: f64) -> Self {
        Self { 値 }
    }

    /// キャンバスの座標の大きさの数。JS の `基準` に当たる。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}
