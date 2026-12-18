//! 線の端。

use blitz_design::{MValueObject, M不変Data};

/// @proof @external @contract 線の端とは、線を引くときの、開いた部分経路の両端の形のことである。Canvas の `lineCap` に当たる。モックが使う2つだけを持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 線の端 {
    /// @explain @external 端点で平らに切る(Canvas の `butt`。既定)。
    #[default]
    平ら,
    /// @explain @external 端点を中心に、線の太さを直径とする半円を足す(Canvas の `round`)。
    丸,
}

impl M不変Data for 線の端 {}
impl MValueObject for 線の端 {}
