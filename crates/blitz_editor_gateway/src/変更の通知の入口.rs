//! @explain @purpose @contract @see WebSocket `/api/変更の通知` の入口。接続した直後に変更の通知の「接続した」(起動の印とつながった先のプロジェクト)を1回送り、その後は broadcast から受けた変更の通知を送り続ける。
//! 遅れて broadcast の通知を取りこぼしたら、「接続した」を送り直す。ブラウザは「接続した」を受けたら編集ファイルを取得し直すため、取りこぼした変更の版を知らないまま古い版を持ち続けない。
//! 利用者が閉じるか、ゲートウェイが止まって実行時が終わると、接続は切れる。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断6」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「基準と入口」。

use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use blitz_editor_web_core::{変更の通知, 接続先のプロジェクト, 起動の印};
use tokio::sync::broadcast::{self, error::RecvError};

use crate::ゲートウェイの状態def::ゲートウェイの状態;

/// @explain @contract 変更の通知の入口の経路。日本語のまま登録する(ブラウザが送るパーセント符号は、照合の前に解かれる)。
pub(crate) const 変更の通知の経路: &str = "/api/変更の通知";

/// @explain @purpose @contract WebSocket へ切り替え、変更の通知を送り続ける。購読は切り替える前に始める。「接続した」を送るまでの間に来た通知を取りこぼさないためである。
pub(crate) async fn 変更の通知を送り続ける(接続の切り替え: WebSocketUpgrade, State(状態): State<ゲートウェイの状態>) -> Response {
    let 起動の印 = 状態.起動の印().clone();
    let プロジェクト = 状態.プロジェクト().clone();
    let 購読 = 状態.通知を購読する();
    接続の切り替え.on_upgrade(move |接続| {
        変更の通知の接続 {
            接続, 起動の印, プロジェクト, 購読
        }
        .送り続ける()
    })
}

// @explain 変更の通知の接続とは、WebSocket の接続1つと、その接続へ送る起動の印とつながった先のプロジェクトと、変更の通知の broadcast の購読の組のことである。
struct 変更の通知の接続 {
    接続: WebSocket,
    起動の印: 起動の印,
    プロジェクト: 接続先のプロジェクト,
    購読: broadcast::Receiver<変更の通知>,
}

// @explain 次に起きたこと。broadcast から通知を受けたか、利用者から枠を受けたか(切れたなら無し)。
enum 次の出来事 {
    通知を受けた(Result<変更の通知, RecvError>),
    利用者の枠を受けた(Option<Result<Message, axum::Error>>),
}

impl 変更の通知の接続 {
    async fn 送り続ける(mut self) {
        let mut 続けるか = self.try_接続したを送る().await.is_ok();
        while 続けるか {
            続けるか = match self.次の出来事を待つ().await {
                次の出来事::通知を受けた(Ok(通知)) => self.try_送る(&通知).await.is_ok(),
                次の出来事::通知を受けた(Err(RecvError::Lagged(_))) => self.try_接続したを送る().await.is_ok(),
                次の出来事::通知を受けた(Err(RecvError::Closed)) => false,
                次の出来事::利用者の枠を受けた(Some(Ok(Message::Close(_))) | Some(Err(_)) | None) => false,
                次の出来事::利用者の枠を受けた(Some(Ok(_))) => true,
            };
        }
    }

    async fn 次の出来事を待つ(&mut self) -> 次の出来事 {
        tokio::select! {
            受けた = self.購読.recv() => 次の出来事::通知を受けた(受けた),
            受けた = self.接続.recv() => 次の出来事::利用者の枠を受けた(受けた),
        }
    }

    async fn try_接続したを送る(&mut self) -> Result<(), axum::Error> {
        let 接続した = 変更の通知::接続した {
            起動の印: self.起動の印.clone(),
            プロジェクト: self.プロジェクト.clone(),
        };
        self.try_送る(&接続した).await
    }

    async fn try_送る(&mut self, 通知: &変更の通知) -> Result<(), axum::Error> {
        let 本文 = serde_json::to_string(通知).map_err(axum::Error::new)?;
        self.接続.send(Message::Text(本文.into())).await
    }
}
