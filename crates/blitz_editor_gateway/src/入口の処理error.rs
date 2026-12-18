//! @explain @see 入口が要求に答えられなかった理由と、HTTP の状態の番号への変換。本文は理由の文を1つ持つ JSON(`{"理由": "…"}`)である。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「基準と入口」の返事の失敗。

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use blitz_editor_web_core::{要求の処理Error, 要求の処理ErrorKind};
use serde_json::json;

use crate::要求の届け先が閉じたError;

/// @explain 入口の処理Errorとは、HTTP の入口が要求に返事を返せなかった理由のことである。要求の受け手が断った理由と、ゲートウェイだけが知る理由(本文を読めない・イベントループが答えない)を持つ。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 入口の処理Error {
    #[error("{0}")]
    要求を処理できない(要求の処理Error),
    #[error("要求の本文を JSON として読めない: {0}")]
    本文を読めない(serde_json::Error),
    #[error("識別子「{0}」の開いている編集ファイルは無い")]
    識別子を読めない(String),
    #[error("{0}")]
    届け先が閉じた(要求の届け先が閉じたError),
    #[error("イベントループが決まった時間のうちに答えなかった")]
    返事を待つ時間を過ぎた,
    #[error("イベントループが返事を返さずに要求を捨てた")]
    返事が捨てられた,
}

impl 入口の処理Error {
    fn 状態の番号(&self) -> StatusCode {
        match self {
            Self::要求を処理できない(失敗) => match 失敗.分類() {
                要求の処理ErrorKind::今の状態と食い違う => StatusCode::CONFLICT,
                要求の処理ErrorKind::見つからない => StatusCode::NOT_FOUND,
                要求の処理ErrorKind::外で書き換えられていた => StatusCode::PRECONDITION_FAILED,
                要求の処理ErrorKind::受け付けられない => StatusCode::UNPROCESSABLE_ENTITY,
                要求の処理ErrorKind::内部で失敗した => StatusCode::INTERNAL_SERVER_ERROR,
            },
            Self::本文を読めない(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::識別子を読めない(_) => StatusCode::NOT_FOUND,
            Self::届け先が閉じた(_) | Self::返事を待つ時間を過ぎた | Self::返事が捨てられた => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl IntoResponse for 入口の処理Error {
    fn into_response(self) -> Response {
        (self.状態の番号(), Json(json!({ "理由": self.to_string() }))).into_response()
    }
}
