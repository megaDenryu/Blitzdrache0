//! @explain 再生の選択肢の説明: ゲームが宣言した再生の選択肢の説明。選択肢のメニューの項目にカーソルを乗せたときに出す。
use blitz_design::{MValueObject, M不変Data};

/// @proof 再生の選択肢の説明とは、ゲームが宣言した再生の選択肢が何をするかを述べる、項目にカーソルを乗せたときに出す文のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の説明(String);
impl M不変Data for 再生の選択肢の説明 {}
impl MValueObject for 再生の選択肢の説明 {}
impl 再生の選択肢の説明 {
    /// @explain 説明はゲームが答えた文字列を受ける。
    pub fn from表記(説明: String) -> Self {
        Self(説明)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
