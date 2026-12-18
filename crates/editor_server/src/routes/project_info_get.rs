//! @explain `GET /api/プロジェクト情報`: 開いているプロジェクトのルートパスと名前を返す。

use axum::{Json, extract::State};

use crate::{サーバー状態def::サーバー状態, プロジェクト情報の契約::プロジェクト情報応答};

pub async fn プロジェクト情報を返す(State(状態): State<サーバー状態>) -> Json<プロジェクト情報応答> {
    Json(状態.プロジェクト情報().clone())
}
