//! @explain @purpose GPU上のストレージバッファ1本と、そのために専用に確保したメモリの組。
//! 担当するのは「確保・初期値の書き込み・破棄」だけであり、中身が何を表すかを1つも知らない。
//!
//! 組で持つのは、バッファとメモリを別々に持ち回ると片方だけを破棄する経路が作れてしまうためである。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::transfer::{ステージング経由の転送係, 転送実行環境};

/// @explain @purpose 記憶と転送の両方に使う用途。検収がGPUの中身を読み戻せるように転送元フラグも有効にする。
fn 記憶と転送の用途() -> vk::BufferUsageFlags {
    vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::TRANSFER_SRC
}

pub(crate) struct 記憶バッファ {
    バッファ: 専用メモリ付きバッファ,
}

impl 記憶バッファ {
    /// @explain @contract 中身を書かずに確保する。呼び出し側が最初の書き込みを行うまで中身は未定義である。
    pub(crate) fn try_確保する(確保係: &GPU資源の確保係<'_>, バイト数: u64) -> Result<Self, レンダラーError> {
        let バッファ = 確保係.try_デバイスローカルバッファを確保する(バイト数, 記憶と転送の用途())?;
        Ok(Self { バッファ })
    }

    /// @explain 与えたバイト列でデバイスローカルに作る。起動時に1度だけ書いて以降変えない列が使う。
    pub(crate) fn try_書き込んで確保する(転送係: ステージング経由の転送係<'_>, バイト列: &[u8]) -> Result<Self, レンダラーError> {
        let バッファ = 転送係.try_データからデバイスローカルバッファを確保する(バイト列, 記憶と転送の用途())?;
        Ok(Self { バッファ })
    }

    pub(crate) fn バッファのハンドル(&self) -> vk::Buffer {
        self.バッファ.バッファのハンドル()
    }

    /// @explain @contract 全体を0で埋める。生成直後の1回だけ呼ぶ。
    pub(crate) fn try_零で埋める(&self, 転送環境: &転送実行環境, バイト数: u64) -> Result<(), レンダラーError> {
        let 一時 = 転送環境.try_転送コマンドを積み始める()?;
        // @safety 安全性: command_bufferは積み込み開始済みで、埋める長さは確保長ぴったりである。
        let 積み先 = 一時.積み先();
        unsafe { 積み先.論理デバイス().cmd_fill_buffer(積み先.コマンドバッファ(), self.バッファ.バッファのハンドル(), 0, バイト数, 0) };
        一時.try_送信して完了を待つ()
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.バッファ.破棄する(device);
    }
}
