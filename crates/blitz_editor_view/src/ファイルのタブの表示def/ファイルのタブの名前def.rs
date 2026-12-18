//! @proof ファイルのタブの名前: タブに出す、保存先のファイルの名前の表記。
use blitz_design::{MValueObject, M不変Data};

/// @proof ファイルのタブの名前とは、開いているファイルの保存先のファイルの名前を、タブへ出す表記にしたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ファイルのタブの名前(String);
impl M不変Data for ファイルのタブの名前 {}
impl MValueObject for ファイルのタブの名前 {}
impl ファイルのタブの名前 {
    /// @explain 層6が保存先から読んだ、ファイルの名前の表記から作る。
    pub fn from表記(表記: String) -> Self {
        Self(表記)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
