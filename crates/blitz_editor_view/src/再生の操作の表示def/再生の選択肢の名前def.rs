//! @explain @purpose 再生の選択肢の名前: ゲームが宣言した再生の選択肢の名前。層4はゲームの型を知らないため、文字列の値型で受ける。
use blitz_design::{MValueObject, M不変Data};

/// @proof 再生の選択肢の名前とは、ゲームが宣言した再生の選択肢を見分ける、選択肢のメニューに出す名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の名前(String);
impl M不変Data for 再生の選択肢の名前 {}
impl MValueObject for 再生の選択肢の名前 {}
impl 再生の選択肢の名前 {
    /// @explain 名前はゲームが答えた文字列を受ける。
    pub fn from表記(名前: String) -> Self {
        Self(名前)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
