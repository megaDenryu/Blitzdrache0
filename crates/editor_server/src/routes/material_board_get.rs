//! @explain @contract `GET /api/マテリアル台帳`: 保存済みのマテリアル台帳を返す。未保存なら200番でJSONの`null`を返す。

use axum::{Json, extract::State, response::IntoResponse, response::Response};

use crate::{storage::プロジェクト保管庫, サーバー状態def::サーバー状態};

pub async fn マテリアル台帳を返す(State(状態): State<サーバー状態>) -> Response {
    match 状態.保管庫().try_マテリアル台帳を読む() {
        Ok(データ) => Json(データ).into_response(),
        Err(エラー) => エラー.into_response(),
    }
}
