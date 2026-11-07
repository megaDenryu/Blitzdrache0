//! ファイルの種類の名前。ファイルの種類の登録簿の中で、種類を1つずつ見分ける。

use std::borrow::Cow;
use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// ファイルの種類の名前とは、ファイルの種類が名乗り、ファイルの種類の登録簿の中で種類を1つずつ見分ける名前のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ファイルの種類の名前(Cow<'static, str>);

impl M不変Data for ファイルの種類の名前 {}
impl MValueObject for ファイルの種類の名前 {}

impl ファイルの種類の名前 {
    /// 種類が名乗る名前の定数を作る。
    pub const fn from定数(名前: &'static str) -> Self {
        Self(Cow::Borrowed(名前))
    }

    /// 実行時に決まる名前から作る。外の層(Web の契約)が、通信の型の名前から層3の名前を作るときに使う。
    pub fn from文字列(名前: &str) -> Self {
        Self(Cow::Owned(名前.to_owned()))
    }
}

impl fmt::Display for ファイルの種類の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
