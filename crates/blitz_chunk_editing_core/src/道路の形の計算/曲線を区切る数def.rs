//! @proof @explain 曲線を区切る数: 道路の曲線を弧長で等しく区切るときの区間の数。区切る数が N のとき、両端を含めて N+1 個の標本を得る。

use blitz_design::{MValueObject, M不変Data};

/// @proof 曲線を区切る数とは、道路の曲線を弧長で等しく区切る区間の数のことであり、1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 曲線を区切る数(u32);

impl M不変Data for 曲線を区切る数 {}
impl MValueObject for 曲線を区切る数 {}

impl 曲線を区切る数 {
    /// @contract 1以上であることを検査して作る。0では区間の長さが決まらないため作らない。
    pub fn new(数: u32) -> Option<Self> {
        if 数 == 0 { None } else { Some(Self(数)) }
    }

    pub fn 数(&self) -> u32 {
        self.0
    }

    // @explain @coupled @purpose 道路のメッシュの標本に使う弧長の表の区切る数。区切る数の4倍か200の大きいほうであり、ブラウザ版の `道路中心線標本列.ts` と同じである。
    // 弧長の表の区切りより標本が細かいと、隣り合う標本が同じ位置に重なって道路のメッシュが崩れるためである。
    pub(crate) fn 道路メッシュの標本のための弧長の表の区切る数(&self) -> u32 {
        self.0.saturating_mul(4).max(弧長の表の既定の区切る数)
    }
}

/// @external @explain three.js の `Curve` の `arcLengthDivisions` の既定値。切土盛土・泥の焼き直し・散布の除外の標本は、この区切る数の弧長Listを使う。
pub(crate) const 弧長の表の既定の区切る数: u32 = 200;
