//! @explain 要素の領域: メッシュの要素の3つの種類。属性はこの領域ごとに持つ。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 要素の領域とは、メッシュの要素の種類(頂点・辺・面)のことである。属性は領域ごとに、その領域の要素の列と同じ長さの値の列で持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 要素の領域 {
    頂点,
    辺,
    面,
}

impl M不変Data for 要素の領域 {}
impl MValueObject for 要素の領域 {}

impl 要素の領域 {
    /// @explain 全部の領域。頂点・辺・面の順である。領域を順に調べる処理が、領域の列を手書きせずに使う。
    pub const 全部: [Self; 3] = [Self::頂点, Self::辺, Self::面];
}
