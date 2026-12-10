//! 球の項目: 元の形の層の欄に並べる、球の寸法の項目1つ。

use blitz_design::{MValueObject, M不変Data};

/// 球の項目とは、元の形の層の欄に並べる、球の寸法の項目1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 球の項目 {
    /// 半径。
    半径,
    /// 経度の分割数。
    経度の分割数,
    /// 緯度の分割数。
    緯度の分割数,
}

impl M不変Data for 球の項目 {}
impl MValueObject for 球の項目 {}

impl 球の項目 {
    /// 欄に並べる順の、3つの項目。
    pub const 全部: [Self; 3] = [Self::半径, Self::経度の分割数, Self::緯度の分割数];

    /// 項目の名前。利用者に見せる文に使う。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::半径 => "半径",
            Self::経度の分割数 => "経度の分割数",
            Self::緯度の分割数 => "緯度の分割数",
        }
    }
}
