//! 有界要求キューで実行時シーンをワーカースレッドへ読み込む。

mod error;
mod result;
mod worker;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::JoinHandle;

pub use error::チャンクの読み込みError;
pub use result::{チャンク読込完了, チャンク読込成果};
use worker::読込ジョブ;

use super::loader_settings::チャンク読込設定;
use super::reset_generation::リセット世代;

pub struct チャンク読込器 {
    要求送信: SyncSender<読込ジョブ>,
    完了受信: Option<Receiver<チャンク読込完了>>,
    停止: Arc<AtomicBool>,
    スレッド一覧: Vec<JoinHandle<()>>,
}

impl チャンク読込器 {
    pub fn try_起動する(設定: チャンク読込設定) -> Result<Self, チャンクの読み込みError> {
        worker::try_起動する(設定)
    }

    /// `世代`は投入した時点のリセット世代であり、完了通知がそのまま持ち帰る。
    pub fn try_読込を要求する(&self, チャンク: crate::チャンク座標, アセット: &crate::アセットID, カタログ: &crate::カタログ, 世代: リセット世代) -> Result<(), チャンクの読み込みError> {
        let ファイル = crate::asset::実行時シーンのファイル::fromカタログの安定id(カタログ, アセット).ok_or_else(|| チャンクの読み込みError::カタログ未登録(アセット.clone()))?;
        match self.要求送信.try_send(読込ジョブ { チャンク, ファイル, 世代 }) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(チャンクの読み込みError::要求キュー満杯),
            Err(TrySendError::Disconnected(_)) => Err(チャンクの読み込みError::ワーカー停止),
        }
    }

    pub fn try_完了を取り出す(&self) -> Result<Option<チャンク読込完了>, チャンクの読み込みError> {
        let 受信 = self.完了受信.as_ref().ok_or(チャンクの読み込みError::ワーカー停止)?;
        match 受信.try_recv() {
            Ok(完了) => Ok(Some(完了)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(チャンクの読み込みError::ワーカー停止),
        }
    }
}

impl Drop for チャンク読込器 {
    fn drop(&mut self) {
        self.完了受信.take();
        self.停止.store(true, std::sync::atomic::Ordering::Release);
        for スレッド in self.スレッド一覧.drain(..) {
            let _終了結果 = スレッド.join();
        }
    }
}
