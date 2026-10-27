//! WebSocket `/api/変更の通知` の入口。接続した直後に、変更の通知の「接続した」(起動の印)を1回送る。
//! 編集ファイルの変更の通知を broadcast から配り続けるのは、入口の全部を作る次の単位が足す。

use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use blitz_editor_web_core::{変更の通知, 起動の印};

use crate::ゲートウェイの状態def::ゲートウェイの状態;

/// 変更の通知の入口の経路。日本語のまま登録する(ブラウザが送るパーセント符号は、照合の前に解かれる)。
pub(crate) const 変更の通知の経路: &str = "/api/変更の通知";

/// WebSocket へ切り替え、接続した直後の通知を送る。
pub(crate) async fn 変更の通知を送り続ける(接続の切り替え: WebSocketUpgrade, State(状態): State<ゲートウェイの状態>) -> Response {
    let 起動の印 = 状態.起動の印().clone();
    接続の切り替え.on_upgrade(move |接続| 接続した直後の通知を送って待つ(接続, 起動の印))
}

async fn 接続した直後の通知を送って待つ(mut 接続: WebSocket, 起動の印: 起動の印) {
    let Ok(本文) = serde_json::to_string(&変更の通知::接続した { 起動の印 }) else {
        return;
    };
    if 接続.send(Message::Text(本文.into())).await.is_err() {
        return;
    }
    // 利用者が閉じるか、ゲートウェイが止まって実行時が終わるまで開けておく。
    while let Some(Ok(受けた)) = 接続.recv().await {
        if matches!(受けた, Message::Close(_)) {
            break;
        }
    }
}
