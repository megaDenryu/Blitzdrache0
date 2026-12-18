//! @explain @purpose @see ステージの入力の複製が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。

use blitz_file::絶対ディレクトリパス;

use crate::smoke::コピーの準備::スモークのアセットの一時コピーの生成Error;
use crate::シェーダーのコピー::シェーダーの一時コピーの生成Error;

#[derive(Debug)]
pub(in crate::smoke) enum ステージの入力の複製Error {
    前回の複製を消せなかった { フォルダー: 絶対ディレクトリパス, 誤り: std::io::Error },
    シェーダーをコピーできなかった(シェーダーの一時コピーの生成Error),
    実行時形式をコピーできなかった(スモークのアセットの一時コピーの生成Error),
}

impl std::error::Error for ステージの入力の複製Error {}

impl std::fmt::Display for ステージの入力の複製Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::前回の複製を消せなかった { フォルダー, 誤り } => {
                write!(書き手, "前回のステージの入力({フォルダー})を消せなかった: {誤り}")
            }
            Self::シェーダーをコピーできなかった(破れ) => write!(書き手, "ステージのシェーダーをコピーできなかった: {破れ}"),
            Self::実行時形式をコピーできなかった(破れ) => write!(書き手, "ステージの実行時形式をコピーできなかった: {破れ}"),
        }
    }
}
