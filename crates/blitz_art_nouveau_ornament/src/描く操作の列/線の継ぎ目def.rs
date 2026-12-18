//! 線の継ぎ目。

use blitz_design::{MValueObject, M不変Data};

/// @proof @external @contract 線の継ぎ目とは、線を引くときの、区間と区間がつながる角の形のことである。Canvas の `lineJoin` に当たる。モックが使う2つだけを持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 線の継ぎ目 {
    /// @explain @external @contract 2本の線の外側の縁を延ばして尖らせる(Canvas の `miter`。既定)。尖りが長すぎる角は面取りにする。
    #[default]
    マイター,
    /// @explain @external 継ぎ目を中心に、線の太さを直径とする円で丸める(Canvas の `round`)。
    丸,
}

impl M不変Data for 線の継ぎ目 {}
impl MValueObject for 線の継ぎ目 {}

impl 線の継ぎ目 {
    /// @proof @external @contract マイターの尖りの長さの上限を、線の太さに対する比で表した数。Canvas の `miterLimit` の既定の10。これを超える角は面取りにする。
    pub const マイターの限界: f64 = 10.0;
}
