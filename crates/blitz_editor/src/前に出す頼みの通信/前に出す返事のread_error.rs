//! @explain 前に出す頼みへの返事の1行を読み取れなかった理由。

use blitz_editor_core::保存の形のバージョンの確認Error;
use blitz_form_version_json::JSONのparseError;

/// @proof 前に出す返事のreadErrorとは、前に出す頼みへの返事の1行を、読み取れなかった理由のことである。内容が壊れている・保存の形のバージョンで断った、を分ける。返事は識別子を持たないので、識別子が使えない理由は持たない。
#[derive(Debug, thiserror::Error)]
pub(super) enum 前に出す返事のreadError {
    #[error("内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error("保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}
