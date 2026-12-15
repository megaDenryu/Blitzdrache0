//! 編集ファイルを保存先へ書くバイト列。バイト列の形は道具が決め、層3は中身を読まずに保存先へ運ぶ。

use blitz_design::{MValueObject, M不変Data};

/// 保存の内容とは、道具が編集ファイルから写した、保存先へそのまま書くバイト列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 保存の内容(Vec<u8>);

impl M不変Data for 保存の内容 {}
impl MValueObject for 保存の内容 {}

impl 保存の内容 {
    /// バイト列を保存の内容として包む。
    pub fn new(バイト列: Vec<u8>) -> Self {
        Self(バイト列)
    }

    /// 保存先へ書くバイト列。
    pub fn バイト列(&self) -> &[u8] {
        &self.0
    }

    /// 包んだバイト列を、コピーせずに取り出す。
    pub fn intoバイト列(self) -> Vec<u8> {
        self.0
    }
}
