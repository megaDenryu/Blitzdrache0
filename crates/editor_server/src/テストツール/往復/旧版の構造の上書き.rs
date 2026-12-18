//! @contract @purpose 最新の形へ移行できない旧版の正本が残っているチャンクへの上書きを、保管庫が拒むことを確認する。
//! 読めないまま上書きすると、旧版だけが持っていた建物(塔・宝箱)の位置が復元不能に消える。

use crate::チャンク座標;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::テストツール::一時プロジェクト;

/// @explain @coupled 一時プロジェクトを起点にルーターを組み立てる。リポジトリルートも同じ一時ディレクトリを
/// 使うため、静的配信ディレクトリ(editor_web/dist)は存在せず代替応答になるが、API経路には影響しない。
fn ルーターを作る(一時プロジェクト: &一時プロジェクト) -> crate::経路正規化アプリ {
    crate::経路正規化アプリ::fromサーバー状態の経路一覧(crate::サーバー状態::new(&一時プロジェクト.リポジトリルート(), &一時プロジェクト.プロジェクトフォルダー()))
}

fn 塔を持つ旧版のチャンク構造の保存の文字列() -> serde_json::Value {
    serde_json::json!({
        "道路一覧": [],
        "建物一覧": [{
            "識別子": "old-tower-1",
            "種別": "塔",
            "位置": { "x": 1.0, "y": 2.0, "z": 3.0 },
            "向きラジアン": 0.5,
            "基礎半径メートル": 4.0,
            "なじみ半径メートル": 8.0
        }],
        "散布": { "最小間隔メートル": 5.5, "乱数の種": 42 }
    })
}

fn 最新のチャンク構造の保存の文字列() -> serde_json::Value {
    serde_json::json!({
        "散布": { "最小間隔メートル": 5.5, "乱数の種": 7 },
        "散布の個体一覧": [],
        "見下ろし図の下書き": { "等高線一覧": [], "粗マスの一辺の升目数": 8, "粗マスの塗り一覧": [] }
    })
}

// @see 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断10」
#[tokio::test]
async fn 移行できない旧版が残るチャンクへの保存は拒まれ正本は残る() {
    let 一時 = 一時プロジェクト::new("legacy_overwrite_guard");
    let 構造パス = 一時.チャンクのパス(チャンク座標::new(0, 0)).構造().clone();
    let 旧バージョンのバイト列 = serde_json::to_vec_pretty(&塔を持つ旧版のチャンク構造の保存の文字列()).unwrap();
    構造パス.try_親のディレクトリを作って一時ファイル経由で書き込む(&旧バージョンのバイト列).unwrap();

    let 応答 = ルーターを作る(&一時)
        .oneshot(
            Request::put("/api/チャンク/0/0/構造")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&最新のチャンク構造の保存の文字列()).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(応答.status(), StatusCode::CONFLICT);
    assert_eq!(構造パス.try_readバイト列().unwrap(), 旧バージョンのバイト列, "拒んだ保存が旧版の正本を書き換えている");
}
