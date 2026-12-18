//! 添える線。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::三次曲線;
use crate::飾りの形::二重線の組み立て::折れ線;

/// @explain @contract 添える線とは、飾りの輪郭が二重線のほかに描く線のことである。形ごとに、仕切りの線・首の線・チェックの線のうち1種類だけが立つので、1種類だけを持つ。
#[derive(Debug, Clone, PartialEq)]
pub enum 添える線 {
    なし,
    /// @explain 群の項目の境目に引く仕切りの線(切り替えの群)。
    仕切りの線list(Vec<三次曲線>),
    /// @explain 選択の欄の、矢印の部屋の手前に引く首の線。
    首の線(折れ線),
    /// @explain チェックの箱の中に引くチェックの線。
    チェックの線(折れ線),
}

impl M不変Data for 添える線 {}
impl MValueObject for 添える線 {}
