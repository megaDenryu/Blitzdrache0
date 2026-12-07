//! 型とコンポーネントの記述の生成Error: ゲームの物の型の記述かゲームのコンポーネントの記述を作れない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::欄の名前;

/// 型とコンポーネントの記述の生成Errorとは、ゲームの物の型の記述かゲームのコンポーネントの記述を、渡した欄から作れない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 型とコンポーネントの記述の生成Error {
    /// 1つの記述の欄の名前と旧名の中に、同じ名前が2つある。プレハブに保存した名前がどの欄に当たるかが決まらない。
    欄の名前が重なる(欄の名前),
}

impl M不変Data for 型とコンポーネントの記述の生成Error {}
impl MValueObject for 型とコンポーネントの記述の生成Error {}

impl fmt::Display for 型とコンポーネントの記述の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::欄の名前が重なる(名前) => write!(f, "欄の名前か旧名 {} が、同じ記述の中で重なる", 名前.as文字列()),
        }
    }
}

impl std::error::Error for 型とコンポーネントの記述の生成Error {}
