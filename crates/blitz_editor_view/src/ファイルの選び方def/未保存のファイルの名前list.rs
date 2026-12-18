//! @explain 未保存のファイルの名前List: 未保存のファイルを手放す前の確認の画面と、異常終了からの復旧の確認の画面が、説明に並べる名前。
//!
//! 確認の画面は、開いているネイティブのファイル1つのときも、層6が問う Web の編集ファイルの保存先を並べるときも、同じ画面を使う。異常終了からの復旧の確認の画面は、戻す編集ファイルの保存先を並べる。名前は1つ以上あるため、先頭と残りに分けて持つ。

use blitz_design::{MValueObject, M不変Data};

/// @proof 未保存のファイルの名前Listとは、確認の画面の説明に並べる、保存していない変更があるファイルの名前の、並べる順の1つ以上の並びのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 未保存のファイルの名前List {
    先頭: String,
    残り: Vec<String>,
}

impl M不変Data for 未保存のファイルの名前List {}
impl MValueObject for 未保存のファイルの名前List {}

impl 未保存のファイルの名前List {
    /// @explain 先頭の名前と、残りの名前から作る。名前は、画面に並べる順に渡す。
    pub fn new(先頭: String, 残り: Vec<String>) -> Self {
        Self { 先頭, 残り }
    }

    /// @explain 名前の並びから作る。名前は、画面に並べる順に渡す。並びが空なら無い。
    pub fn from名前list(名前list: impl IntoIterator<Item = String>) -> Option<Self> {
        let mut 名前list = 名前list.into_iter();
        let 先頭 = 名前list.next()?;
        Some(Self::new(先頭, 名前list.collect()))
    }

    // @explain 名前を1つずつ「」で囲み、続けて並べた文。確認の画面の説明の頭に置く。
    pub(super) fn 並べた文(&self) -> String {
        std::iter::once(&self.先頭).chain(&self.残り).map(|名前| format!("「{名前}」")).collect()
    }
}
