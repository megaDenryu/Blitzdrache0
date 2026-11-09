//! 一覧の入出力と操作の失敗、および書き戻さなかった結果。

use blitz_editor_core::{ルートの生成Error, 保存の形の版の確認Error, 書き戻しの可否};

/// 一覧のreadErrorとは、一覧のファイルを読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 一覧のreadError {
    #[error("一覧のファイルを読めない: {0}")]
    ファイルを読めない(#[from] std::io::Error),
    #[error("一覧の内容が壊れている: {0}")]
    内容が壊れている(#[from] serde_json::Error),
    #[error("一覧の版を読めない: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
    #[error("一覧のフォルダーが絶対パスでない: {0}")]
    絶対パスでない(String),
    #[error("一覧のフォルダーをパスにできない: {0}")]
    パスにできない(#[from] ルートの生成Error),
}

impl 一覧のreadError {
    pub(super) fn 書き戻しの可否(&self) -> 書き戻しの可否 {
        match self {
            Self::版が読める範囲外(理由) => 理由.書き戻しの可否(),
            Self::ファイルを読めない(_) | Self::内容が壊れている(_) | Self::絶対パスでない(_) | Self::パスにできない(_) => 書き戻しの可否::書き戻してよい,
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

/// 一覧の操作Errorとは、フォルダーの実体または現在の時刻を読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 一覧の操作Error {
    #[error("フォルダーの実体を読めない: {0}")]
    実体を読めない(#[from] std::io::Error),
    #[error("現在の時刻を協定世界時の経過秒にできない: {0}")]
    時刻を読めない(#[from] std::time::SystemTimeError),
}

/// 一覧を書いた結果とは、保存したか、版の理由で書き戻さなかったかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 一覧を書いた結果 {
    書いた,
    書き戻さなかった,
}
