//! @explain @purpose @see 操作の名前。メニューの「取り消す: <ファイルの名前>: <操作の名前>」に出す、履歴の項目1つの名前である。
//! 層3はコマンドの中身を読まないため、名前はファイルの種類がコマンドから作る(`ファイルの種類::操作の名前`)。外の書き換えの読み直しの項目はコマンドを持たないので、その名前だけは層3 が持つ。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計.md`「判断8」。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @explain 操作の名前とは、ファイルの種類が履歴の項目の最初のコマンドから作る、利用者へ見せる操作の名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 操作の名前(String);

impl M不変Data for 操作の名前 {}
impl MValueObject for 操作の名前 {}

impl 操作の名前 {
    /// @explain ファイルの種類が決めた文を、操作の名前として包む。
    pub fn from文字列(名前: &str) -> Self {
        Self(名前.to_owned())
    }

    /// @explain @see 外で書き換えられた保存先を取り消せるように読み直した項目の名前。この項目は種類のコマンドを持たないので、名前は層3 が決める(説明書「6.4 取り消しとやり直し」の操作の名前の表)。
    pub fn 外の書き換えの読み直し() -> Self {
        Self::from文字列("外の書き換えを読み直す")
    }
}

impl fmt::Display for 操作の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
