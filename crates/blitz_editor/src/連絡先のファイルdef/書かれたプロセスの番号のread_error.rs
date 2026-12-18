//! @explain 連絡先のファイルに書かれたプロセスの番号を読めなかった理由。

use blitz_editor_core::保存の形のバージョンの確認Error;
use blitz_form_version_json::JSONのparseError;

use super::連絡先のファイルのreadError;

/// @explain @purpose 書かれたプロセスの番号のreadErrorとは、連絡先のファイルに書かれていたプロセスの番号を読めなかった理由のことである。ファイルを読めない・内容が壊れている・保存の形のバージョンで断った、を分ける。
#[derive(Debug, thiserror::Error)]
pub(super) enum 書かれたプロセスの番号のreadError {
    #[error(transparent)]
    ファイルを読めない(#[from] 連絡先のファイルのreadError),
    #[error("連絡先のファイルの内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error("連絡先のファイルの保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}
