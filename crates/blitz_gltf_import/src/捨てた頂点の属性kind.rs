//! 捨てた頂点の属性Kind: 取り込みが読まずに捨てる頂点の属性の種類。取り込みが読む頂点の属性は、位置と TEXCOORD_0 だけである。

use blitz_design::{MValueObject, M不変Data};

/// 捨てた頂点の属性Kindとは、取り込みが読まずに捨てる頂点の属性の種類のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 捨てた頂点の属性Kind {
    /// 法線(NORMAL)。
    法線,
    /// 接線(TANGENT)。
    接線,
    /// 頂点の色(COLOR_n)。
    頂点色,
    /// 2つ目以降の UV(TEXCOORD_1 以降)。
    追加のUV,
    /// スキンの関節の番号(JOINTS_n)。
    関節の番号,
    /// スキンの関節の重み(WEIGHTS_n)。
    関節の重み,
}

impl M不変Data for 捨てた頂点の属性Kind {}
impl MValueObject for 捨てた頂点の属性Kind {}

impl 捨てた頂点の属性Kind {
    /// 利用者に見せる属性の名前。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::法線 => "法線(今は面ごとの法線で描くので、なめらかに作った物は角ばって見える)",
            Self::接線 => "接線",
            Self::頂点色 => "頂点の色",
            Self::追加のUV => "2つ目以降の UV",
            Self::関節の番号 => "スキンの関節の番号",
            Self::関節の重み => "スキンの関節の重み",
        }
    }
}
