//! @explain @contract 開いている編集ファイルを1つずつ見分ける識別子。開くたびに発行元が新しい値を発行し、同じ発行元から出た2つの識別子は等しくない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @purpose @explain 開いている編集ファイルの識別子とは、開いている編集ファイルを開くたびに発行元が発行する、開いている編集ファイルを1つずつ見分ける番号のことである。
/// 履歴の位置は1つの開いている編集ファイルの中でしか比べられないため、別の開いている編集ファイルの位置と取り違えないようにこの識別子と組で比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 開いている編集ファイルの識別子(u64);

impl M不変Data for 開いている編集ファイルの識別子 {}
impl MValueObject for 開いている編集ファイルの識別子 {}
impl MEntityIdentifier for 開いている編集ファイルの識別子 {}

impl 開いている編集ファイルの識別子 {
    pub(crate) const fn from番号(番号: u64) -> Self {
        Self(番号)
    }

    /// @purpose @contract 識別子の番号。通信で受けた番号と今の識別子を比べるために読む。層3は番号から識別子を作るメソッドを外へ出さない。
    pub fn 番号(&self) -> u64 {
        self.0
    }
}
