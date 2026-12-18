//! @explain 作って開ける種類の名前: 種類のメニューの行と、ファイルを選ぶ画面の絞り込みに出す、ファイルの種類の名前の表記(「シーンのファイル」「タイムライン」など)。
use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose 作って開ける種類の名前とは、新しく作れて開けるファイルの種類を、利用者へ見せる名前にしたもののことである。層6の `種類の画面の呼び名` から `to作って開ける種類の名前` で作る。呼び名の定数を層6が持つのは、層4が具体の種類を知らないためである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 作って開ける種類の名前(String);
impl M不変Data for 作って開ける種類の名前 {}
impl MValueObject for 作って開ける種類の名前 {}
impl 作って開ける種類の名前 {
    /// @explain 層6が種類から読んだ名前の表記から作る。
    pub fn from表記(表記: String) -> Self {
        Self(表記)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
