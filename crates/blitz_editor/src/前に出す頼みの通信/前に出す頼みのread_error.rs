//! @explain 前に出す頼みの1行を読み取れなかった理由。

use blitz_editor_core::{プロジェクトの識別子の生成Error, 保存の形のバージョンの確認Error};
use blitz_form_version_json::JSONのparseError;

/// @proof 前に出す頼みのreadErrorとは、前に出す頼みの1行を、読み取れなかった理由のことである。内容が壊れている・保存の形のバージョンで断った・頼む相手の識別子の表記が使えない、を分ける。
#[derive(Debug, thiserror::Error)]
pub(super) enum 前に出す頼みのreadError {
    #[error("内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error("保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    #[error("識別子が使えない: {0}")]
    識別子が使えない(#[from] プロジェクトの識別子の生成Error),
}
