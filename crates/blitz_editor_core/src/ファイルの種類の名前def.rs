//! @explain ファイルの種類の名前。ファイルの種類の登録簿の中で、種類を1つずつ見分ける。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};

/// @explain ファイルの種類の名前とは、ファイルの種類が名乗り、ファイルの種類の登録簿の中で種類を1つずつ見分ける鍵のことである。画面の表記を持たない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ファイルの種類の名前(Cow<'static, str>);

impl M不変Data for ファイルの種類の名前 {}
impl MValueObject for ファイルの種類の名前 {}

impl ファイルの種類の名前 {
    pub const fn from定数(名前: &'static str) -> Self {
        Self(Cow::Borrowed(名前))
    }

    /// @explain 実行時に決まる名前から作る。外の層(Web の契約)が、通信の型の名前から層3の名前を作るときに使う。
    pub fn from文字列(名前: &str) -> Self {
        Self(Cow::Owned(名前.to_owned()))
    }

    /// @explain @contract 鍵の文字列。ログ・開発者向けの誤りの文・Web の契約の表記のために明示して取り出す。画面の文には使わない(画面の呼び名は層6の種類の画面での扱いの表が持つ)。
    pub fn 鍵の表記(&self) -> &str {
        &self.0
    }
}
