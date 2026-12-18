//! 描く操作。

use blitz_design::{MValueObject, M不変Data};

use super::{塗る操作, 線を引く操作};

/// @proof @external 描く操作とは、描く操作の列に記した、画面へ色を置く1回の操作のことである。egui の図形の層は、列の順にこれを読んで図形を作る。
#[derive(Debug, Clone, PartialEq)]
pub enum 描く操作 {
    /// @explain @external 経路の内側を塗る(Canvas の `fill()`)。
    塗る(塗る操作),
    /// @explain @external 経路に沿って線を引く(Canvas の `stroke()`)。
    線を引く(線を引く操作),
}

impl M不変Data for 描く操作 {}
impl MValueObject for 描く操作 {}
