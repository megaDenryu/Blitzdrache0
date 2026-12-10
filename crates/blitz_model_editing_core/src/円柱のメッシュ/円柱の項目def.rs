//! 円柱の項目: 元の形の層の欄に並べる、円柱の寸法の項目1つ。

use blitz_design::{MValueObject, M不変Data};

/// 円柱の項目とは、元の形の層の欄に並べる、円柱の寸法の項目1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 円柱の項目 {
    /// 半径。
    半径,
    /// 高さ(y の向きの長さ)。
    高さ,
    /// 周の分割数。
    周の分割数,
    /// 高さの分割数。
    高さの分割数,
}

impl M不変Data for 円柱の項目 {}
impl MValueObject for 円柱の項目 {}

impl 円柱の項目 {
    /// 欄に並べる順の、4つの項目。
    pub const 全部: [Self; 4] = [Self::半径, Self::高さ, Self::周の分割数, Self::高さの分割数];

    /// 項目の名前。利用者に見せる文に使う。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::半径 => "半径",
            Self::高さ => "高さ(Y)",
            Self::周の分割数 => "周の分割数",
            Self::高さの分割数 => "高さの分割数",
        }
    }
}
