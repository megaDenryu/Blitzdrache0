//! @explain @coupled 編集中のタブのファイルの名前: 層6が編集中のタブのファイルから読んだ、行とボタンの名前と説明に添える、ファイルの名前の表記。
use blitz_design::{MValueObject, M不変Data};

/// @explain 編集中のタブのファイルの名前とは、編集中のタブのファイルの保存先のファイルの名前を、利用者へ見せる表記にしたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 編集中のタブのファイルの名前(String);
impl M不変Data for 編集中のタブのファイルの名前 {}
impl MValueObject for 編集中のタブのファイルの名前 {}
impl 編集中のタブのファイルの名前 {
    /// @explain 名前は層6が編集中のタブのファイルから読んだ表記を受ける。
    pub fn new(表記: String) -> Self {
        Self(表記)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
