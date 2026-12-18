//! @explain ファイルのタブの位置の表記: タブのファイルの位置か、同じ名前のタブを見分けるフォルダーの位置を、斜線で区切って利用者へ見せる表記。
use blitz_design::{MValueObject, M不変Data};

/// @explain ファイルのタブの位置の表記とは、タブのファイルかそのフォルダーの、プロジェクトの中の位置を斜線で区切った表記のことである。プロジェクトフォルダーの外にあるシーンのファイルは、層6が外の場所の表記を入れる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ファイルのタブの位置の表記(String);
impl M不変Data for ファイルのタブの位置の表記 {}
impl MValueObject for ファイルのタブの位置の表記 {}
impl ファイルのタブの位置の表記 {
    /// @explain 層6が保存先から作った、斜線で区切った表記から作る。
    pub fn from表記(表記: String) -> Self {
        Self(表記)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
