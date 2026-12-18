//! @explain ゲートウェイの入口が共有する状態。起動の印・つながった先のプロジェクト・要求の届け先・変更の通知の broadcast を入口へ配り、要求をイベントループへ届けて返事を待つ。Web の画面フォルダーは、画面を配るルーターへ渡す。

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::middleware;
use axum::routing::{get, post};
use blitz_editor_web_core::{Webの要求, Webの返事, 変更の通知, 接続先のプロジェクト, 起動の印};
use tokio::sync::{broadcast, oneshot};

use crate::{
    Webの画面フォルダー, webの要求の入口,
    プロジェクトの検査の層::プロジェクトを検査する,
    入口の処理error::入口の処理Error,
    変更の通知の入口::{変更の通知の経路, 変更の通知を送り続ける},
    届ける要求,
    接続の検査の層::接続を検査する,
    経路の符号を解く層::経路の符号を解く,
    要求の届け先,
};

// @explain @purpose @contract イベントループの返事を待つ時間。OS 標準の画面(ファイルを選ぶ画面など)がイベントループを止めている間、ブラウザを固めずに 503 を返すためである。時間切れの 503 は結果が分からないことを表し、要求はイベントループの列に残って後で適用されうる。ブラウザは送り直す前に取得し直し、版で確認する。人がその画面を閉じるまでの時間は待たない。
const 返事を待つ時間: Duration = Duration::from_secs(5);

/// @explain ゲートウェイの状態とは、入口が共有する起動の印・つながった先のプロジェクト・要求の届け先・変更の通知の broadcast と、Web の画面フォルダーの組のことである。入口の数だけ複製される。
#[derive(Clone)]
pub(crate) struct ゲートウェイの状態 {
    起動の印: 起動の印,
    プロジェクト: Arc<接続先のプロジェクト>, // 要求ごとに複製されるため、文字列を複製しないよう共有する
    届け先: Arc<dyn 要求の届け先>,
    通知: broadcast::Sender<変更の通知>,
    画面フォルダー: Arc<Webの画面フォルダー>, // 要求ごとに複製されるため、パスを複製しないよう共有する
}

impl ゲートウェイの状態 {
    pub(crate) fn new(起動の印: 起動の印, プロジェクト: 接続先のプロジェクト, 届け先: Arc<dyn 要求の届け先>, 通知: broadcast::Sender<変更の通知>, 画面フォルダー: Webの画面フォルダー) -> Self {
        Self {
            起動の印,
            プロジェクト: Arc::new(プロジェクト),
            届け先,
            通知,
            画面フォルダー: Arc::new(画面フォルダー),
        }
    }

    pub(crate) fn 起動の印(&self) -> &起動の印 {
        &self.起動の印
    }

    pub(crate) fn プロジェクト(&self) -> &接続先のプロジェクト {
        &self.プロジェクト
    }

    /// @explain @contract 変更の通知の broadcast の購読を1つ始める。購読を始めた後に送られた通知だけを受ける。
    pub(crate) fn 通知を購読する(&self) -> broadcast::Receiver<変更の通知> {
        self.通知.subscribe()
    }

    /// @explain 要求をイベントループへ届け、返事を決まった時間だけ待つ。
    pub(crate) async fn try_届けて返事を待つ(&self, 要求: Webの要求) -> Result<Webの返事, 入口の処理Error> {
        let (返事の送信側, 返事の受信側) = oneshot::channel();
        self.届け先.try_届ける(届ける要求::new(要求, 返事の送信側)).map_err(入口の処理Error::届け先が閉じた)?;
        match tokio::time::timeout(返事を待つ時間, 返事の受信側).await {
            Ok(Ok(返事)) => 返事.map_err(入口の処理Error::要求を処理できない),
            Ok(Err(_)) => Err(入口の処理Error::返事が捨てられた),
            Err(_) => Err(入口の処理Error::返事を待つ時間を過ぎた),
        }
    }

    /// @explain @purpose @contract @external 入口を並べたルーターと、Web の画面を配るルーター(`/` と `/api/` の外の経路)を合わせ、その外側で、プロジェクトの検査と接続の検査と経路の符号を解く層を全部の要求へ適用する。経路は日本語のまま登録する。
    ///
    /// 外側のルーターは経路を持たず、入口を並べた内側のルーターを fallback に置くだけである。axum の `Router::layer` は呼んだ時点で登録済みの経路と fallback にだけ掛かるため、層を内側に掛けると、後に足した入口が検査を受けない。外側に掛けると、入口をどこへ足しても検査を受ける。
    /// 外側の層は経路の照合より前に走るため、内側のルーターは符号を解いた経路で照合する。最も外側の層(最後の `.layer`)が最初に走る。
    pub(crate) fn into_ルーター(self) -> Router {
        let 画面のルーター = Arc::clone(&self.画面フォルダー).into画面のルーター();
        let 接続先のプロジェクト = Arc::clone(&self.プロジェクト);
        let 入口を並べたルーター = Router::new()
            .route("/api/プロジェクトの中身", get(webの要求の入口::プロジェクトの中身を読む))
            .route("/api/開く", post(webの要求の入口::開く))
            .route("/api/新しく作る", post(webの要求の入口::新しく作る))
            .route("/api/編集ファイルの一覧", get(webの要求の入口::編集ファイルを一覧する))
            .route("/api/編集ファイル/{識別子}", get(webの要求の入口::編集ファイルを取得する))
            .route("/api/編集ファイル/{識別子}/表示", post(webの要求の入口::指定した表示を取得する))
            .route("/api/コマンド", post(webの要求の入口::コマンドを送信する))
            .route("/api/取り消す", post(webの要求の入口::取り消す))
            .route("/api/やり直す", post(webの要求の入口::やり直す))
            .route("/api/保存する", post(webの要求の入口::保存する))
            .route("/api/読み直す", post(webの要求の入口::読み直す))
            .route("/api/閉じる", post(webの要求の入口::閉じる))
            .route("/api/名前を付けて保存する", post(webの要求の入口::名前を付けて保存する))
            .route(変更の通知の経路, get(変更の通知を送り続ける))
            .with_state(self)
            .merge(画面のルーター);
        Router::new()
            .fallback_service(入口を並べたルーター)
            .layer(middleware::from_fn_with_state(接続先のプロジェクト, プロジェクトを検査する))
            .layer(middleware::from_fn(接続を検査する))
            .layer(middleware::from_fn(経路の符号を解く))
    }
}
