//! @explain 声の有無の素データKind: 台詞の声のファイルが有るか無いか分からないかを、ブラウザへ送る通信の形。

use blitz_person_editing_core::声の有無Kind;
use serde::Serialize;

/// @explain 声の有無の素データKindとは、台詞の声のファイルが、声のフォルダーに有るか、無いか、有るか無いかを調べられなかったかを、ブラウザへ送る通信の形のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 声の有無の素データKind {
    有る,
    /// @explain 台詞の声のファイルが無い。声のフォルダーが無いときも、これである。
    無い,
    /// @explain 声のフォルダーの中身を並べられなかったので、有るか無いか分からない。
    分からない,
}

impl 声の有無の素データKind {
    pub(crate) fn from声の有無kind(有無: 声の有無Kind) -> Self {
        match 有無 {
            声の有無Kind::有る => Self::有る,
            声の有無Kind::無い => Self::無い,
            声の有無Kind::分からない => Self::分からない,
        }
    }
}
