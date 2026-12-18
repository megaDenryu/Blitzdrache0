//! @explain @contract `GET /api/建物/{建物定義ID}/格子`: 保存済みの建物の格子を返す。未保存なら200番でJSONの`null`を返す。

use axum::{Json, extract::Path, extract::State, response::IntoResponse, response::Response};

use crate::{サーバー状態def::サーバー状態, 失敗の応答::失敗応答を組み立てる};

pub async fn 建物の格子を返す(State(状態): State<サーバー状態>, Path(識別子の文字列): Path<String>) -> Response {
    let 識別子 = match crate::resource::建物定義ID::try_new(識別子の文字列) {
        Ok(識別子) => 識別子,
        Err(エラー) => {
            return 失敗応答を組み立てる(axum::http::StatusCode::BAD_REQUEST, "識別子エラー", エラー.to_string());
        }
    };
    let 保存係 = match 状態.try_建物の格子の保存係を借りる() {
        Ok(保存係) => 保存係,
        Err(応答) => return *応答,
    };
    match 保存係.try_格子を読む(&識別子) {
        Ok(格子) => Json(格子).into_response(),
        Err(エラー) => エラー.into_response(),
    }
}
