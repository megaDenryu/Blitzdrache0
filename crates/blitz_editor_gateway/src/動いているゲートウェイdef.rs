//! 動いているゲートウェイ。tokio の実行時を自分のスレッドで持って待ち受ける Web ゲートウェイを起動し、配信の URL を答え、止める。
//! 起動の印は、起動のたびにコンポジションルートが1回作った値であり、止めて起動し直しても同じものを渡す。
//! 参照: `_doc/設計/エディターのWeb配信基盤の段1の実装の設計.md`「ゲートウェイの起動と停止」。

#[cfg(test)]
#[path = "動いているゲートウェイdef/動いているゲートウェイ足場tests.rs"]
mod 動いているゲートウェイ足場tests;
#[path = "動いているゲートウェイdef/実行時のスレッド.rs"]
mod 実行時のスレッド;

use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;

use blitz_editor_web_core::{変更の通知, 起動の印};
use tokio::sync::{broadcast, oneshot};

use crate::ゲートウェイの状態def::ゲートウェイの状態;
use crate::{ゲートウェイの起動Error, 待ち受けの設定, 要求の届け先, 配信のURL};

/// 動いているゲートウェイとは、待ち受けを始めたWebゲートウェイのことである。止めるか捨てると、待ち受けを閉じ、実行時のスレッドが終わるまで待つ。
#[derive(Debug)]
pub struct 動いているゲートウェイ {
    配信のurl: 配信のURL,
    停止の送信側: Option<oneshot::Sender<()>>,
    実行時のスレッド: Option<JoinHandle<()>>,
}

impl 動いているゲートウェイ {
    /// 待ち受けを始めた後に、動いているゲートウェイを返す。固定の番号が使用中などで待ち受けを始められなければ、型付きの誤りを返す。
    pub fn try_起動(設定: 待ち受けの設定, 起動の印: 起動の印, 届け先: Arc<dyn 要求の届け先>, 通知: broadcast::Sender<変更の通知>) -> Result<Self, ゲートウェイの起動Error> {
        let 配信のアドレス = 設定.範囲().try_配信のアドレス().map_err(ゲートウェイの起動Error::配信のIPアドレスを求められない)?;
        let 状態 = ゲートウェイの状態::new(起動の印, 届け先, 通知);
        let (停止の送信側, 停止の受信側) = oneshot::channel();
        let (結果の送信側, 結果の受信側) = mpsc::channel();
        let スレッド = 実行時のスレッド::始める(設定, 状態, 結果の送信側, 停止の受信側).map_err(ゲートウェイの起動Error::スレッドを始められない)?;
        match 結果の受信側.recv() {
            Ok(Ok(番号)) => Ok(Self {
                配信のurl: 配信のURL::new(配信のアドレス, 番号),
                停止の送信側: Some(停止の送信側),
                実行時のスレッド: Some(スレッド),
            }),
            Ok(Err(失敗)) => {
                let _ = スレッド.join();
                Err(失敗)
            }
            Err(_) => {
                let _ = スレッド.join();
                Err(ゲートウェイの起動Error::スレッドが先に終わった)
            }
        }
    }

    /// 配信の URL。
    pub fn 配信のurl(&self) -> 配信のURL {
        self.配信のurl
    }

    /// 待ち受けを閉じ、実行時のスレッドが終わるまで待つ。
    pub fn 止める(mut self) {
        self.停止する();
    }

    fn 停止する(&mut self) {
        if let Some(送信側) = self.停止の送信側.take() {
            let _ = 送信側.send(());
        }
        let Some(スレッド) = self.実行時のスレッド.take() else {
            return;
        };
        if スレッド.join().is_err() {
            eprintln!("Web ゲートウェイの実行時のスレッドが異常終了した");
        }
    }
}

impl Drop for 動いているゲートウェイ {
    fn drop(&mut self) {
        self.停止する();
    }
}
