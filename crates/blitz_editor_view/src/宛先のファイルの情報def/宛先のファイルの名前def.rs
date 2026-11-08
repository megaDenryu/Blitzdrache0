//! 宛先のファイルの名前: 層6が宛先のファイルから読んだ、行とボタンの名前と説明に添える、ファイルの名前の表記。
use blitz_design::{MValueObject, M不変Data};

/// 宛先のファイルの名前とは、宛先のファイルの保存先のファイルの名前を、利用者へ見せる表記にしたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 宛先のファイルの名前(String);
impl M不変Data for 宛先のファイルの名前 {}
impl MValueObject for 宛先のファイルの名前 {}
impl 宛先のファイルの名前 {
    /// 名前は層6が宛先のファイルから読んだ表記を受ける。
    pub fn new(表記: String) -> Self {
        Self(表記)
    }
    /// 名前は画面へ出す表記を返す。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
