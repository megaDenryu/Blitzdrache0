//! 茎の名前。

use blitz_design::{MValueObject, M不変Data};

/// 茎の名前とは、場面の根の茎に付ける名前のことである。後から付ける部品が、付け先の根の茎を名前で指す。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 茎の名前 {
    文字列: String,
}

impl M不変Data for 茎の名前 {}
impl MValueObject for 茎の名前 {}

impl 茎の名前 {
    /// 文字列から作る。
    pub fn from文字列(文字列: impl Into<String>) -> Self {
        Self { 文字列: 文字列.into() }
    }

    /// 名前の文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}

impl From<&str> for 茎の名前 {
    /// 文字列から茎の名前を作る。
    fn from(文字列: &str) -> Self {
        Self::from文字列(文字列)
    }
}
