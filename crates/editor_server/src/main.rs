//! @explain @contract 編集サーバーのエントリポイント。コンポジションルート:
//! リポジトリルートの解決 → サーバー状態の生成 → ルーターの組み立て → 待受。
//! `127.0.0.1`だけへ結び付け、外部からの接続を受けない。

use editor_server::{try_プロジェクトフォルダーを解決する, サーバー状態, リポジトリルート, 経路正規化アプリ};

#[tokio::main]
async fn main() {
    let リポジトリルート = リポジトリルート::解決する();
    let 引数一覧: Vec<String> = std::env::args().collect();
    let プロジェクトフォルダー = match try_プロジェクトフォルダーを解決する(&引数一覧, &リポジトリルート) {
        Ok(ルート) => ルート,
        Err(原因) => {
            eprintln!("プロジェクトルートを決められないため、編集サーバーを起動しない: {原因}");
            return;
        }
    };
    let 状態 = サーバー状態::new(&リポジトリルート, &プロジェクトフォルダー);
    let ルーター = 経路正規化アプリ::fromサーバー状態の経路一覧(状態);

    let アドレス = std::net::SocketAddr::from(([127, 0, 0, 1], 7901));
    match tokio::net::TcpListener::bind(アドレス).await {
        Ok(リスナー) => {
            println!("編集サーバーを起動した: http://{アドレス}");
            if let Err(原因) = axum::serve(リスナー, ルーター).await {
                eprintln!("編集サーバーが異常終了した: {原因}");
            }
        }
        Err(原因) => {
            eprintln!("ポート{}への待受に失敗した: {原因}", アドレス.port());
        }
    }
}
