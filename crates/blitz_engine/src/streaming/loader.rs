//! @explain 有界要求キューで実行時シーンをワーカースレッドへ読み込む。

mod error;
mod result;
mod worker;
#[path = "loader/チャンクの中身の読込result.rs"]
mod チャンクの中身の読込result;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::JoinHandle;

pub use error::チャンクのreadError;
pub use result::{チャンク読込完了, チャンク読込成果};
use worker::読込ジョブ;
pub use チャンクの中身の読込result::チャンクの中身の読込Result;

use super::チャンクの中身のファイルdef::チャンクの中身のファイル;
use super::チャンク目録の項目def::チャンク目録の項目;
use super::チャンク読込設定def::チャンク読込設定;
use super::リセット世代def::リセット世代;
use crate::asset::実行時シーンのファイル;
use crate::{カタログ, チャンク座標};

pub struct チャンク読込器 {
    要求送信: SyncSender<読込ジョブ>,
    完了受信: Option<Receiver<チャンク読込完了>>,
    停止: Arc<AtomicBool>,
    スレッド一覧: Vec<JoinHandle<()>>,
}

impl チャンク読込器 {
    pub fn try_起動する(設定: チャンク読込設定) -> Result<Self, チャンクのreadError> {
        worker::try_起動する(設定)
    }

    /// @explain @contract 目録の項目が指す地形と、あれば中身のファイルを1つの読込ジョブにして投入する。`世代`は投入した時点のリセット世代であり、完了通知がそのまま持ち帰る。
    /// 項目が指すアセットIDのどれかがカタログに無ければ、何も投入せずに型付きエラーを返す。
    pub fn try_読込を要求する(&self, チャンク: チャンク座標, 目録の項目: &チャンク目録の項目, カタログ: &カタログ, 世代: リセット世代) -> Result<(), チャンクのreadError> {
        let 地形 = 実行時シーンのファイル::fromカタログの安定id(カタログ, 目録の項目.地形()).ok_or_else(|| チャンクのreadError::カタログ未登録(目録の項目.地形().clone()))?;
        let 中身 = 目録の項目
            .中身()
            .map(|id| チャンクの中身のファイル::fromカタログの安定id(カタログ, id).ok_or_else(|| チャンクのreadError::カタログ未登録(id.clone())))
            .transpose()?;
        match self.要求送信.try_send(読込ジョブ { チャンク, 地形, 中身, 世代 }) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(チャンクのreadError::要求キュー満杯),
            Err(TrySendError::Disconnected(_)) => Err(チャンクのreadError::ワーカー停止),
        }
    }

    pub fn try_takeチャンク読込完了(&self) -> Result<Option<チャンク読込完了>, チャンクのreadError> {
        let 受信 = self.完了受信.as_ref().ok_or(チャンクのreadError::ワーカー停止)?;
        match 受信.try_recv() {
            Ok(完了) => Ok(Some(完了)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(チャンクのreadError::ワーカー停止),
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
