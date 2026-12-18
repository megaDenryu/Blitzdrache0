//! @explain @contract 動いている実行スレッド。実行時のスレッドと、そのスレッドへ止める合図を送る送信側を、同時に生まれて同時に消える1つの値として持つ。

use std::thread::JoinHandle;

use tokio::sync::oneshot;

/// @explain 動いている実行スレッドとは、tokio の実行時を動かすスレッドと、そのスレッドへ止める合図を送る送信側の組のことである。
#[derive(Debug)]
pub(super) struct 動いている実行スレッド {
    停止の送信側: oneshot::Sender<()>,
    スレッド: JoinHandle<()>,
}

impl 動いている実行スレッド {
    pub(super) fn new(停止の送信側: oneshot::Sender<()>, スレッド: JoinHandle<()>) -> Self {
        Self { 停止の送信側, スレッド }
    }

    /// @explain @contract 止める合図を送り、スレッドが終わるまで待つ。スレッドが先に終わっていても、合図の失敗は無視する。
    pub(super) fn 止めて終わりを待つ(self) {
        let _ = self.停止の送信側.send(());
        if self.スレッド.join().is_err() {
            eprintln!("Web ゲートウェイの実行時のスレッドが異常終了した");
        }
    }
}
