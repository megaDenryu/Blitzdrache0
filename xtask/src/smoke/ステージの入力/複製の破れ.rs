//! ステージの入力の複製が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。

use std::path::PathBuf;

use crate::shader_copy::シェーダーの一時コピーの破れ;
use crate::smoke::copy_setup::スモークのアセットの一時コピーの破れ;

#[derive(Debug)]
pub(in crate::smoke) enum ステージの入力の複製の破れ {
    前回の複製を消せなかった { 置き場: PathBuf, 誤り: std::io::Error },
    シェーダーを写せなかった(シェーダーの一時コピーの破れ),
    実行時形式を写せなかった(スモークのアセットの一時コピーの破れ),
}

impl std::error::Error for ステージの入力の複製の破れ {}

impl std::fmt::Display for ステージの入力の複製の破れ {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::前回の複製を消せなかった { 置き場, 誤り } => {
                write!(書き手, "前回のステージの入力({})を消せなかった: {誤り}", 置き場.display())
            }
            Self::シェーダーを写せなかった(破れ) => write!(書き手, "ステージのシェーダーを写せなかった: {破れ}"),
            Self::実行時形式を写せなかった(破れ) => write!(書き手, "ステージの実行時形式を写せなかった: {破れ}"),
        }
    }
}
