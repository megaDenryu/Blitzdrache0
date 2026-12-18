//! @explain @contract `GET /api/楽曲/{楽曲ID}`: 保存済みの楽曲を返す。未保存なら200番でJSONの`null`を返す。

use axum::{Json, extract::Path, extract::State, http::StatusCode, response::IntoResponse, response::Response};

use crate::{resource::楽曲ID, storage::プロジェクト保管庫, サーバー状態def::サーバー状態, 失敗の応答::失敗応答を組み立てる};

pub async fn 楽曲を返す(State(状態): State<サーバー状態>, Path(名乗りの文字列): Path<String>) -> Response {
    let 名乗り = match 楽曲ID::try_new(名乗りの文字列) {
        Ok(名乗り) => 名乗り,
        Err(エラー) => return 失敗応答を組み立てる(StatusCode::BAD_REQUEST, "識別子エラー", エラー.to_string()),
    };
    match 状態.保管庫().try_楽曲を読む(&名乗り) {
        Ok(データ) => Json(データ).into_response(),
        Err(エラー) => エラー.into_response(),
    }
}
