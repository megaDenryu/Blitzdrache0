//! @purpose 履歴の操作の名前: 道具の型を知らない層4へ渡す、履歴の表示用の名前。
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 履歴の操作の名前とは、層4が取り消す操作とやり直す操作を表示するための、操作の名前のことである。ファイルの名前は含まない。どのファイルが戻るかを押す前に見せるためのファイルの名前は、層4が `編集中のタブのファイルの情報` から添える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 履歴の操作の名前(String);
impl M不変Data for 履歴の操作の名前 {}
impl MValueObject for 履歴の操作の名前 {}
impl 履歴の操作の名前 {
    /// @contract 名前は道具が決めた表示用の文字列を受ける。
    pub fn new(名前: String) -> Self {
        Self(名前)
    }
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
