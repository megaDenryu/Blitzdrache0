//! @explain @contract @purpose `PUT /api/チャンク/{x}/{z}/構造`: 受け取ったJSONを検証して保存する。
//! 見下ろし図の下書きの粗マスの一辺が格子解像度を割り切るかは、区画割りを知るここで検査する。区画割りがまだ無い間は
//! この検査だけを飛ばし、区画割りを要求しない(高さ格子と違い、構造は区画割りより先に保存できる)。

use axum::{body::Bytes, extract::Path, extract::State, http::StatusCode, response::IntoResponse, response::Response};

use crate::{
    resource::{チャンク座標, チャンク構造, 建物外形カタログ, 見下ろし図の下書き, 資源の確認Error},
    storage::プロジェクト保管庫,
    storage::保存要求Error,
    サーバー状態def::サーバー状態,
};

pub async fn チャンク構造を保存する(State(状態): State<サーバー状態>, Path((x, z)): Path<(i32, i32)>, 本文: Bytes) -> Response {
    let カタログ = match 状態.try_建物外形カタログの写しを取る() {
        Ok(カタログ) => カタログ,
        Err(応答) => return *応答,
    };
    match try_データを検証して保存する(&状態, &カタログ, チャンク座標::new(x, z), &本文) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(エラー) => エラー.into_response(),
    }
}

fn try_データを検証して保存する(状態: &サーバー状態, カタログ: &建物外形カタログ, 座標: チャンク座標, 本文: &[u8]) -> Result<(), 保存要求Error> {
    let データ: チャンク構造 = serde_json::from_slice(本文)?;
    for 建物 in &データ.建物一覧 {
        if !カタログ.建物定義を含む(&建物.建物定義ID) {
            return Err(資源の確認Error::参照先が存在しない {
                フィールド名: "建物の配置.建物定義ID",
                値: 建物.建物定義ID.to_string(),
            }
            .into());
        }
    }
    try_粗マスの一辺を区画割りと突き合わせる(状態, &データ)?;
    状態.保管庫().try_チャンクの構造を検証して保存する(座標, データ)
}

fn try_粗マスの一辺を区画割りと突き合わせる(状態: &サーバー状態, データ: &チャンク構造) -> Result<(), 保存要求Error> {
    let Some(大域構造) = 状態.保管庫().try_大域世界の構造を読む()? else {
        return Ok(());
    };
    見下ろし図の下書き::check粗マスの一辺が格子解像度を割り切ること(データ.見下ろし図の下書き.粗マスの一辺の升目数, 大域構造.区画割り.チャンクあたり格子解像度)?;
    Ok(())
}
