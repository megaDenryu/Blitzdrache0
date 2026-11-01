//! 材料のソースルートのwriteError: 材料のソースルートを置き場のファイルへ書けなかった理由。

use std::fmt;

use blitz_file::絶対ファイルパス;

/// 材料のソースルートのファイルを書けなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 材料のソースルートのwriteError {
    ファイル: 絶対ファイルパス, // 材料のソースルートのファイル
    事由: String,               // 失敗の説明
}

impl 材料のソースルートのwriteError {
    // 書き込みに失敗したファイルと、失敗の説明から作る。材料のソースルートのファイルだけが呼ぶ。
    pub(crate) fn fromファイルと事由(ファイル: 絶対ファイルパス, 事由: String) -> Self {
        Self { ファイル, 事由 }
    }
}

impl fmt::Display for 材料のソースルートのwriteError {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "材料のソースルートを {} に書けない: {}", self.ファイル, self.事由)
    }
}

impl std::error::Error for 材料のソースルートのwriteError {}
