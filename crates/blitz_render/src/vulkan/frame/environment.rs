//! @explain @purpose @see フレームのGPU命令を積む実行環境: フレームスロットのコマンドバッファ1本へ、そのフレームぶんの積み込みを開始する操作サービス。
//!
//! 論理デバイスを操作のたびに引数で受け取らず複製して保持するのは、命令を積むのを頼む側にデバイスとキューを運ばせないためである。
//! 依存を保持しないと、命令を積むのを頼む側から見える署名にまでデバイスとキューが漏れる。
//!
//! 参照: _doc/計画/ユビキタス言語/開発基盤/開発思想/確定した語.md「操作サービス」「セッション型」

use ash::vk;

use super::session::フレームのGPU命令を積むコマンドバッファ;
use crate::error::レンダラーError;
use crate::vulkan::パス別gpu計測::積み始めに書く計測のクエリ;
use crate::vulkan::未送信のコマンドバッファ数::未送信のコマンドバッファ数;

pub(crate) struct フレームのGPU命令を積む実行環境 {
    device: ash::Device,
    queue: vk::Queue,
    未送信のコマンドバッファ数: 未送信のコマンドバッファ数,
}

impl フレームのGPU命令を積む実行環境 {
    pub(crate) fn new(device: &ash::Device, queue: vk::Queue) -> Self {
        Self {
            device: device.clone(),
            queue,
            未送信のコマンドバッファ数: 未送信のコマンドバッファ数::default(),
        }
    }

    /// @explain @contract そのフレームのスロットのコマンドバッファへ積み込みを開始する。計測が有効なフレームは同時にパスのクエリをリセットし、フレームのGPU時間の記録を始めた実行ではその始まりも書く。
    /// 返る値は`try_積み終えて送信し提示する`で必ず閉じる。閉じないまま捨てると`未送信が1本も残っていないことを確かめる`が止める。
    pub(crate) fn try_フレームのgpu命令を積み始める(
        &self,
        command_buffer: vk::CommandBuffer,
        計測のクエリ: Option<積み始めに書く計測のクエリ>,
    ) -> Result<フレームのGPU命令を積むコマンドバッファ<'_>, レンダラーError> {
        フレームのGPU命令を積むコマンドバッファ::try_積み始める(self, command_buffer, 計測のクエリ)
    }

    /// @contract 前提: 呼び出し元はGPUの全作業の完了を待っている。レンダラーの破棄の1段として呼ぶ。
    pub(crate) fn 未送信が1本も残っていないことを確かめる(&self) {
        self.未送信のコマンドバッファ数.未送信が1本も残っていないことを確かめる();
    }

    pub(super) fn 論理デバイス(&self) -> &ash::Device {
        &self.device
    }

    pub(super) fn 送信先のキュー(&self) -> vk::Queue {
        self.queue
    }

    pub(super) fn 積み始めた1本を数える(&self) {
        self.未送信のコマンドバッファ数.積み始めた1本を加える();
    }

    pub(super) fn 送信し終えた1本を数える(&self) {
        self.未送信のコマンドバッファ数.送信し終えた1本を差し引く();
    }
}
