//! @purpose @explain シェーダーの一時コピーが返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。
//!
//! 写し元と写し先の両方を持つのは、作れない・読めない・写せないのどれであっても、直す側が両方の場所を見て確かめるためである。

use blitz_file::絶対ディレクトリパス;

#[derive(Debug)]
pub enum シェーダーの一時コピーの生成Error {
    コピーできなかった {
        元のディレクトリ: 絶対ディレクトリパス,
        コピー先: 絶対ディレクトリパス,
        誤り: std::io::Error,
    },
}

impl std::error::Error for シェーダーの一時コピーの生成Error {}

impl std::fmt::Display for シェーダーの一時コピーの生成Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::コピーできなかった {
                元のディレクトリ, コピー先, 誤り
            } => {
                write!(書き手, "{元のディレクトリ}のシェーダーを{コピー先}へコピーできなかった: {誤り}")
            }
        }
    }
}
