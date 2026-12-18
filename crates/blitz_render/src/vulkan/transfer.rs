//! @explain @purpose セットアップ時専用の転送実行環境: 一時コマンドバッファをグラフィックスキューへ
//! submitしてfence待ちで完了させるヘルパー(判断2)。頂点/インデックス/テクスチャの
//! ステージング転送、および `try_setシーン` の再アップロードが共通で使う。
//!
//! 論理デバイスを操作のたびに引数で受け取らず複製して保持するのは、転送を頼む側にデバイスを運ばせないためである。
//! 依存を保持しないと、転送を頼む側から見える署名にまでデバイスが漏れる。
//! `完了を待った回数`は、毎フレームの経路がこの環境の完了待ちを起こしていないことを外から確認する計器であり、常に数える。

#[path = "transfer/pool.rs"]
mod pool;
#[path = "transfer/session.rs"]
mod session;
#[path = "transfer/staging.rs"]
mod staging;

use std::sync::atomic::{AtomicU64, Ordering};

use ash::vk;

pub(crate) use session::転送コマンドを積む一時コマンドバッファ;
pub(crate) use staging::ステージング経由の転送係;

use crate::error::レンダラーError;
use crate::vulkan::未送信のコマンドバッファ数::未送信のコマンドバッファ数;

pub(crate) struct 転送実行環境 {
    device: ash::Device,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    未送信のコマンドバッファ数: 未送信のコマンドバッファ数,
    完了を待った回数: AtomicU64, // 一時コマンドバッファを送信して完了を待った累計
}

impl 転送実行環境 {
    pub(crate) fn try_new(device: &ash::Device, queue: vk::Queue, キューファミリ添字: u32) -> Result<Self, レンダラーError> {
        let command_pool = pool::try_生成する(device, キューファミリ添字)?;
        Ok(Self {
            device: device.clone(),
            queue,
            command_pool,
            未送信のコマンドバッファ数: 未送信のコマンドバッファ数::default(),
            完了を待った回数: AtomicU64::new(0),
        })
    }

    /// @explain @contract 一時コマンドバッファを1本確保して積み込みを開始する。
    /// 返る値は`try_送信して完了を待つ`で必ず閉じる。閉じないまま捨てると`破棄する`が止める。
    pub(crate) fn try_転送コマンドを積み始める(&self) -> Result<session::転送コマンドを積む一時コマンドバッファ<'_>, レンダラーError> {
        session::転送コマンドを積む一時コマンドバッファ::try_積み始める(self)
    }

    /// @explain 生成してから、一時コマンドバッファを送信して完了を待った回数の累計。待ちが失敗した回も数える。
    pub(crate) fn 完了を待った回数(&self) -> u64 {
        self.完了を待った回数.load(Ordering::Relaxed)
    }

    pub(super) fn 完了を待った回数を1つ加える(&self) {
        self.完了を待った回数.fetch_add(1, Ordering::Relaxed);
    }

    /// @contract 前提: 呼び出し元はGPUの全作業の完了を待っており、この環境から取った一時コマンドバッファをすべて送信済みである。
    pub(crate) fn 破棄する(&self) {
        self.未送信のコマンドバッファ数.未送信が1本も残っていないことを確かめる();
        // @safety 安全性: command_poolはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe { self.device.destroy_command_pool(self.command_pool, None) };
    }
}
