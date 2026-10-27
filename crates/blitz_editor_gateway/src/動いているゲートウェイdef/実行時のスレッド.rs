//! ゲートウェイの実行時のスレッド。tokio の実行時を作り、ポートの方式どおりに待ち受けを始め、結果を起動した側へ知らせ、止める合図まで入口を動かす。
//! 呼び出し連鎖の中の独立した工程であり、受け取るものは待ち受けの設定・ゲートウェイの状態・結果の送信側・停止の受信側、返すものはスレッドの結果である。

use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::ゲートウェイの状態def::ゲートウェイの状態;
use crate::{ゲートウェイの起動Error, ポートの方式, ポート番号, 待ち受けの設定};

/// 待ち受けを始めた結果。待ち受けているポート番号か、始められなかった理由。
pub(super) type 起動の結果 = Result<ポート番号, ゲートウェイの起動Error>;

/// 実行時のスレッドを始める。待ち受けを始めた結果(成功も失敗も)は結果の送信側へ1回だけ送る。
pub(super) fn 始める(設定: 待ち受けの設定, 状態: ゲートウェイの状態, 結果の送信側: mpsc::Sender<起動の結果>, 停止の受信側: oneshot::Receiver<()>) -> io::Result<JoinHandle<()>> {
    thread::Builder::new().name("blitz_editor_gateway".to_string()).spawn(move || 実行時で動かす(設定, 状態, 結果の送信側, 停止の受信側))
}

fn 実行時で動かす(設定: 待ち受けの設定, 状態: ゲートウェイの状態, 結果の送信側: mpsc::Sender<起動の結果>, 停止の受信側: oneshot::Receiver<()>) {
    match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(実行時) => 実行時.block_on(待ち受けて動かす(設定, 状態, 結果の送信側, 停止の受信側)),
        Err(失敗) => {
            let _ = 結果の送信側.send(Err(ゲートウェイの起動Error::実行時を作れない(失敗)));
        }
    }
}

async fn 待ち受けて動かす(設定: 待ち受けの設定, 状態: ゲートウェイの状態, 結果の送信側: mpsc::Sender<起動の結果>, 停止の受信側: oneshot::Receiver<()>) {
    let (リスナー, 番号) = match try_待ち受けを始める(&設定).await {
        Ok(始めた) => 始めた,
        Err(失敗) => {
            let _ = 結果の送信側.send(Err(失敗));
            return;
        }
    };
    if 結果の送信側.send(Ok(番号)).is_err() {
        return;
    }
    let 停止の合図 = async move {
        let _ = 停止の受信側.await;
    };
    if let Err(失敗) = axum::serve(リスナー, 状態.into_ルーター()).with_graceful_shutdown(停止の合図).await {
        eprintln!("Web ゲートウェイの待ち受けが異常終了した: {失敗}");
    }
}

async fn try_待ち受けを始める(設定: &待ち受けの設定) -> Result<(TcpListener, ポート番号), ゲートウェイの起動Error> {
    let アドレス = 設定.範囲().待ち受けるアドレス();
    let リスナー = match 設定.ポートの方式() {
        ポートの方式::ランダム => TcpListener::bind((アドレス, 0)).await.map_err(ゲートウェイの起動Error::待ち受けを始められない)?,
        ポートの方式::固定(番号) => TcpListener::bind((アドレス, 番号.番号())).await.map_err(|失敗| match 失敗.kind() {
            io::ErrorKind::AddrInUse => ゲートウェイの起動Error::固定の番号が使用中 { 番号 },
            _ => ゲートウェイの起動Error::待ち受けを始められない(失敗),
        })?,
        ポートの方式::優先(番号) => match TcpListener::bind((アドレス, 番号.番号())).await {
            Ok(リスナー) => リスナー,
            Err(失敗) if 失敗.kind() == io::ErrorKind::AddrInUse => TcpListener::bind((アドレス, 0)).await.map_err(ゲートウェイの起動Error::待ち受けを始められない)?,
            Err(失敗) => return Err(ゲートウェイの起動Error::待ち受けを始められない(失敗)),
        },
    };
    let 待ち受け先 = リスナー.local_addr().map_err(ゲートウェイの起動Error::待ち受けを始められない)?;
    let 番号 = ポート番号::try_new(待ち受け先.port()).map_err(|失敗| ゲートウェイの起動Error::待ち受けを始められない(io::Error::other(失敗)))?;
    Ok((リスナー, 番号))
}
