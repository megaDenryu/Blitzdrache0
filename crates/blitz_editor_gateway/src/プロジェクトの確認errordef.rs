//! プロジェクトの確認Error。プロジェクトの検査が、別のプロジェクトのエディター宛ての要求を断るときに返す文になる。

use axum::http::StatusCode;

/// プロジェクトの確認Errorとは、プロジェクトの検査が要求を断った理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum プロジェクトの確認Error {
    #[error("別のプロジェクトのエディターである(要求の見出しの識別子「{要求の識別子}」、このエディターの識別子「{このエディターの識別子}」)")]
    別のプロジェクトのエディター { 要求の識別子: String, このエディターの識別子: String },
    #[error("プロジェクトの見出しが複数あるか、文字として読めない")]
    見出しを読めない,
}

impl プロジェクトの確認Error {
    /// この理由で要求を断るときの状態の番号。別のプロジェクト宛ては 421(宛先違い)、見出しの形が読めないのは 400 である。
    pub(crate) fn 状態の番号(&self) -> StatusCode {
        match self {
            Self::別のプロジェクトのエディター { .. } => StatusCode::MISDIRECTED_REQUEST,
            Self::見出しを読めない => StatusCode::BAD_REQUEST,
        }
    }
}
