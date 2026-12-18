//! @explain @contract ゲートウェイの実行時のスレッド。tokio の実行時を作り、ポートの方式どおりに待ち受けを始め、結果を起動した側へ知らせ、止める合図まで入口を動かす。
//! 止める合図を受けたら、走っている要求や黙ったままの接続を待たずに抜け、実行時を捨てて待ち受けと全部の接続を閉じる。
//! 呼び出し連鎖の中の独立した工程であり、受け取るものは待ち受けの設定・ゲートウェイの状態・結果の送信側、返すものは動いている実行スレッドである。

use std::io;
use std::net::IpAddr;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::動いている実行スレッドdef::動いている実行スレッド;
use crate::ゲートウェイの状態def::ゲートウェイの状態;
use crate::{ゲートウェイの起動Error, ポートの方式, ポート番号, 待ち受けの設定};

pub(super) type 起動の結果 = Result<ポート番号, ゲートウェイの起動Error>;

/// @explain @contract 実行時のスレッドを始める。待ち受けを始めた結果(成功も失敗も)は結果の送信側へ1回だけ送る。
pub(super) fn 始める(設定: 待ち受けの設定, 状態: ゲートウェイの状態, 結果の送信側: mpsc::Sender<起動の結果>) -> io::Result<動いている実行スレッド> {
    let (停止の送信側, 停止の受信側) = oneshot::channel();
    let スレッド: JoinHandle<()> = thread::Builder::new().name("blitz_editor_gateway".to_string()).spawn(move || 実行時で動かす(設定, 状態, 結果の送信側, 停止の受信側))?;
    Ok(動いている実行スレッド::new(停止の送信側, スレッド))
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
    // @rejected @purpose 穏やかな停止(接続が終わるまで待つ)は使わない。黙ったままの接続が止める側を固めるため、合図が来たら抜ける。
    tokio::select! {
        結果 = axum::serve(リスナー, 状態.into_ルーター()) => {
            if let Err(失敗) = 結果 {
                eprintln!("Web ゲートウェイの待ち受けが異常終了した: {失敗}");
            }
        }
        _ = 停止の受信側 => {}
    }
}

async fn try_待ち受けを始める(設定: &待ち受けの設定) -> Result<(TcpListener, ポート番号), ゲートウェイの起動Error> {
    let アドレス = 設定.範囲().待ち受けるアドレス();
    let リスナー = match 設定.ポートの方式() {
        ポートの方式::ランダム => try_ランダムで待ち受ける(アドレス).await?,
        ポートの方式::固定(番号) => TcpListener::bind((アドレス, 番号.番号())).await.map_err(|理由| match 理由.kind() {
            io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied => ゲートウェイの起動Error::固定の番号を使えない { 番号, 理由 },
            _ => ゲートウェイの起動Error::待ち受けを始められない(理由),
        })?,
        // @explain @external Windows は、除外範囲や排他で使えない番号に AddrInUse でなく PermissionDenied を返す。どの理由でもランダムを試す。
        ポートの方式::優先(番号) => match TcpListener::bind((アドレス, 番号.番号())).await {
            Ok(リスナー) => リスナー,
            Err(_) => try_ランダムで待ち受ける(アドレス).await?,
        },
    };
    let 待ち受け先 = リスナー.local_addr().map_err(ゲートウェイの起動Error::待ち受けを始められない)?;
    let 番号 = ポート番号::try_new(待ち受け先.port()).map_err(|失敗| ゲートウェイの起動Error::待ち受けを始められない(io::Error::other(失敗)))?;
    Ok((リスナー, 番号))
}

async fn try_ランダムで待ち受ける(アドレス: IpAddr) -> Result<TcpListener, ゲートウェイの起動Error> {
    TcpListener::bind((アドレス, 0)).await.map_err(ゲートウェイの起動Error::待ち受けを始められない)
}
