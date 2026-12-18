//! @explain @see 接続の検査を、全部の入口と WebSocket の接続の要求に当てる axum の層。断る状態の番号は 403 である。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「接続の検査」。

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::接続元の申告def::接続元の申告;

/// @explain 要求の Host と Origin を検査し、断る理由があれば 403 を返し、無ければ次の処理へ渡す。
pub(crate) async fn 接続を検査する(要求: Request, 次: Next) -> Response {
    match 接続元の申告::fromヘッダーとuri(要求.headers(), 要求.uri()).try_検査する() {
        Ok(()) => 次.run(要求).await,
        Err(理由) => (StatusCode::FORBIDDEN, format!("接続を断った: {理由}")).into_response(),
    }
}
