//! 並べ方の見本: エディターが前もって用意した、名前の付いたパネルの並べ方の区別(説明書「2.7 並べ方の見本」)。並べ方そのものは `エディターのパネルの並べ方` が見本から組む。

use blitz_design::{MValueObject, M不変Data};

/// 並べ方の見本とは、エディターが前もって用意した、名前の付いたパネルの並べ方の区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 並べ方の見本 {
    /// 初めて起動したときの並べ方。
    既定,
    /// 初めて起動したときの並べ方のうち、シーンビューの枠を4つに分けた並べ方。
    シーンビュー4つ,
}

impl M不変Data for 並べ方の見本 {}
impl MValueObject for 並べ方の見本 {}

impl 並べ方の見本 {
    /// 「表示」の「並べ方の見本」に並べる順の全部の見本。
    pub const 全部: [Self; 2] = [Self::既定, Self::シーンビュー4つ];

    /// メニューの行に出す名前。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::既定 => "既定",
            Self::シーンビュー4つ => "シーンビュー4つ",
        }
    }
}
