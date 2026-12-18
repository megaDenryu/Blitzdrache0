//! @contract 編集ファイルを保存先へ書くバイト列。バイト列の形は道具が決め、層3は中身を読まずに保存先へ運ぶ。

use blitz_design::{MValueObject, M不変Data};

/// @proof 保存の内容とは、道具が編集ファイルからコピーした、保存先へそのまま書くバイト列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 保存の内容(Vec<u8>);

impl M不変Data for 保存の内容 {}
impl MValueObject for 保存の内容 {}

impl 保存の内容 {
    pub fn new(バイト列: Vec<u8>) -> Self {
        Self(バイト列)
    }

    pub fn バイト列(&self) -> &[u8] {
        &self.0
    }

    pub fn intoバイト列(self) -> Vec<u8> {
        self.0
    }
}
