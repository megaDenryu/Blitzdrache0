//! @explain @contract 状態の行: 台本の「状態を書き出す」が標準出力へ出す、編集の状態を1行にした文字列。
//! 行の形は、エディターの側が `編集の状態を観測する` で決める。読む側(台本)は、文字列をそのまま出し、中身を解釈しない。

use blitz_design::{MValueObject, M不変Data};

/// @explain 状態の行とは、編集モード・選んでいるゲームオブジェクト・そのローカル変換・編集中のタブのファイル・編集中のタブの取り消せる件数・題名の未保存の印を、1行の文字列にしたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 状態の行 {
    表記: String,
}

impl M不変Data for 状態の行 {}
impl MValueObject for 状態の行 {}

impl 状態の行 {
    pub fn from表記(表記: String) -> Self {
        Self { 表記 }
    }

    /// @explain 標準出力へ出す1行の文字列。
    pub fn 表記(&self) -> &str {
        &self.表記
    }
}
