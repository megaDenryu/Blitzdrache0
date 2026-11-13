//! 前に出す頼みへの返事の1行を読み取れなかった理由。

use blitz_editor_core::保存の形の版の確認Error;

/// 前に出す返事のreadErrorとは、前に出す頼みへの返事の1行を、読み取れなかった理由のことである。内容が壊れている・版で断った、を分ける。返事は識別子を持たないので、識別子が使えない理由は持たない。
#[derive(Debug, thiserror::Error)]
pub(super) enum 前に出す返事のreadError {
    #[error("内容が壊れている: {0}")]
    内容が壊れている(#[from] serde_json::Error),
    #[error("版を読めない: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
}
