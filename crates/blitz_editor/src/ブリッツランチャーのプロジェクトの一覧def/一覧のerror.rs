//! 一覧の入出力と操作の失敗。

use blitz_editor_core::{ルートの生成Error, 保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_form_version_json::JSONのparseError;

/// 一覧のreadErrorとは、一覧のファイルを読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 一覧のreadError {
    #[error("一覧のファイルを読めない: {0}")]
    ファイルを読めない(#[from] std::io::Error),
    #[error("一覧の内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error("一覧の保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    #[error("一覧のフォルダーが絶対パスでない: {0}")]
    絶対パスでない(String),
    #[error("一覧のフォルダーをパスにできない: {0}")]
    パスにできない(#[from] ルートの生成Error),
}

impl 読めなかった理由の判定 for 一覧のreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::ファイルを読めない(_) => 読めなかった理由Kind::入出力失敗,
            Self::内容が壊れている(_) | Self::絶対パスでない(_) | Self::パスにできない(_) => 読めなかった理由Kind::内容破損,
        }
    }
}

/// 一覧のwriteErrorとは、一覧を保存できなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 一覧のwriteError {
    #[error("一覧のファイルを書けない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
    #[error("一覧のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("フォルダーのパスをUTF-8で書けない: {0}")]
    パスを文字列にできない(String),
}

/// 一覧の操作Errorとは、一覧の変更に使う現在の時刻を読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 一覧の操作Error {
    #[error("現在の時刻を協定世界時の経過秒にできない: {0}")]
    時刻を読めない(#[from] std::time::SystemTimeError),
}
