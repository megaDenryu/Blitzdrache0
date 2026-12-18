//! @explain ビルドの記録のwriteError: ビルドの記録を出力先のファイルへ書けなかった理由。

use std::fmt;

use blitz_file::絶対ファイルパス;

/// @explain @contract ビルドの記録のファイルを書けなかった理由。書き込みは一時ファイル経由であり、失敗したとき前のビルドの記録は残る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ビルドの記録のwriteError {
    ファイル: 絶対ファイルパス, // ビルドの記録のファイル
    事由: String,               // 標準ライブラリが返した失敗の説明
}

impl ビルドの記録のwriteError {
    // @explain @contract 書き込みに失敗したファイルと、標準ライブラリが返した失敗の説明から作る。ビルドの記録のファイルだけが呼ぶ。
    pub(crate) fn new(ファイル: 絶対ファイルパス, 事由: String) -> Self {
        Self { ファイル, 事由 }
    }
}

impl fmt::Display for ビルドの記録のwriteError {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "ビルドの記録 {} を書けない: {}", self.ファイル, self.事由)
    }
}

impl std::error::Error for ビルドの記録のwriteError {}
