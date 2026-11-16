//! 連絡先のファイルに書かれたプロセスの番号を読めなかった理由。

use blitz_editor_core::保存の形のバージョンの確認Error;

use super::連絡先のファイルのreadError;

/// 書かれたプロセスの番号のreadErrorとは、連絡先のファイルに書かれていたプロセスの番号を読めなかった理由のことである。ファイルを読めない・内容が壊れている・バージョンで断った、を分ける。
#[derive(Debug, thiserror::Error)]
pub(super) enum 書かれたプロセスの番号のreadError {
    #[error(transparent)]
    ファイルを読めない(#[from] 連絡先のファイルのreadError),
    #[error("連絡先のファイルの内容が壊れている: {0}")]
    内容が壊れている(#[from] serde_json::Error),
    #[error("連絡先のファイルのバージョンを読めない: {0}")]
    バージョンが違う(#[from] 保存の形のバージョンの確認Error),
}
