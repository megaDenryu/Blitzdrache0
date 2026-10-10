//! `読み込みエラー`・`保存要求Error`のIntoResponse実装。参照: `failure_response`。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use super::{保存要求Error, 読み込みError};
use crate::failure_response::失敗応答を組み立てる;

impl IntoResponse for 読み込みError {
    fn into_response(self) -> Response {
        let 種別 = match &self {
            読み込みError::ファイル読み込みに失敗(_) => "読み込みエラー",
            読み込みError::Json解釈に失敗(_) => "JSON解析エラー",
            読み込みError::旧版移行に失敗(_) => "旧版移行エラー",
            読み込みError::楽曲の版を移行できない(_) => "楽曲の版エラー",
            読み込みError::ファイル名を名乗りとして読めない { .. } => "置き場の名前エラー",
            読み込みError::名乗りとファイル名が食い違う { .. } => "名乗り不一致エラー",
            読み込みError::名乗りからファイル名を作れない(_) => "置き場の名前エラー",
        };
        失敗応答を組み立てる(StatusCode::INTERNAL_SERVER_ERROR, 種別, self.to_string())
    }
}

impl IntoResponse for 保存要求Error {
    fn into_response(self) -> Response {
        let (状態, 種別) = 状態と種別を判定する(&self);
        失敗応答を組み立てる(状態, 種別, self.to_string())
    }
}

fn 状態と種別を判定する(エラー: &保存要求Error) -> (StatusCode, &'static str) {
    match エラー {
        保存要求Error::既存正本を読めない(_) => (StatusCode::CONFLICT, "既存正本エラー"),
        保存要求Error::検証に失敗(_) => (StatusCode::UNPROCESSABLE_ENTITY, "構造検証エラー"),
        保存要求Error::Json処理に失敗(_) => (StatusCode::BAD_REQUEST, "JSON解析エラー"),
        保存要求Error::書き込みに失敗(_) => (StatusCode::INTERNAL_SERVER_ERROR, "保存エラー"),
        保存要求Error::名乗りからファイル名を作れない(_) => (StatusCode::UNPROCESSABLE_ENTITY, "置き場の名前エラー"),
    }
}
