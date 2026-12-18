//! @explain @contract `GET /api/楽曲一覧`: 保存済みの楽曲の名乗りを昇順で返す。1件も無ければ空の一覧を返す。

use axum::{Json, extract::State, response::IntoResponse, response::Response};

use crate::{storage::プロジェクト保管庫, サーバー状態def::サーバー状態};

pub async fn 楽曲一覧を返す(State(状態): State<サーバー状態>) -> Response {
    match 状態.保管庫().try_楽曲の一覧を読む() {
        Ok(名乗り一覧) => Json(名乗り一覧).into_response(),
        Err(エラー) => エラー.into_response(),
    }
}
