//! ゲートウェイの入口が共有する状態。起動の印・要求の届け先・変更の通知の broadcast を、入口へ配る。

use std::sync::Arc;

use axum::Router;
use axum::middleware;
use axum::routing::get;
use blitz_editor_web_core::{変更の通知, 起動の印};
use tokio::sync::broadcast;

use crate::{
    変更の通知の入口::{変更の通知の経路, 変更の通知を送り続ける},
    接続の検査の層::接続を検査する,
    最初のページ::最初のページを返す,
    経路の符号を解く層::経路の符号を解く,
    要求の届け先,
};

/// ゲートウェイの状態とは、入口が共有する起動の印・要求の届け先・変更の通知の broadcast の組のことである。入口の数だけ複製される。
#[derive(Clone)]
pub(crate) struct ゲートウェイの状態 {
    起動の印: 起動の印,
    届け先: Arc<dyn 要求の届け先>,
    通知: broadcast::Sender<変更の通知>,
}

impl ゲートウェイの状態 {
    pub(crate) fn new(起動の印: 起動の印, 届け先: Arc<dyn 要求の届け先>, 通知: broadcast::Sender<変更の通知>) -> Self {
        Self { 起動の印, 届け先, 通知 }
    }

    pub(crate) fn 起動の印(&self) -> &起動の印 {
        &self.起動の印
    }

    /// 入口を並べ、全部の入口に接続の検査を当て、その外側で経路の符号を解くルーターにする。経路は日本語のまま登録する。
    ///
    /// 入口を足すときは、`.layer(接続を検査する)` より前に `.route` を足す。axum の `Router::layer` は、呼んだ時点で登録済みの経路にだけ掛かるため、後に足した入口は接続の検査を受けない。
    /// 外側のルーターは、経路を持たず、内側のルーターを fallback に置くだけである。外側の層は経路の照合より前に走るため、内側のルーターは符号を解いた経路で照合する。
    pub(crate) fn into_ルーター(self) -> Router {
        let 内側 = Router::new()
            .route("/", get(最初のページを返す))
            .route(変更の通知の経路, get(変更の通知を送り続ける))
            .with_state(self)
            .layer(middleware::from_fn(接続を検査する));
        Router::new().fallback_service(内側).layer(middleware::from_fn(経路の符号を解く))
    }
}
