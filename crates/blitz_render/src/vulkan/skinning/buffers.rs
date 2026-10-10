//! スキニングの4種バッファ(判断44): レスト頂点(読み)・スキン属性(読み)・
//! スキン行列(進行中フレーム2重、ホスト可視で毎フレーム書く)・スキン済み頂点(書き)。
//! 生成手順は`create`にある。

#[path = "buffers/create.rs"]
mod create;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{フレームスロットごとのバッファ, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::フレームスロット添字;

pub(super) struct スキニングバッファ {
    レスト頂点: 専用メモリ付きバッファ,
    属性: 専用メモリ付きバッファ,
    行列一覧: フレームスロットごとのバッファ,
    pub(super) 出力: 専用メモリ付きバッファ,
}

impl スキニングバッファ {
    pub(super) fn レスト頂点のバッファ(&self) -> vk::Buffer {
        self.レスト頂点.バッファのハンドル()
    }

    pub(super) fn 属性のバッファ(&self) -> vk::Buffer {
        self.属性.バッファのハンドル()
    }

    pub(super) fn 行列のバッファ(&self, フレーム添字: フレームスロット添字) -> vk::Buffer {
        self.行列一覧.スロットのバッファ(フレーム添字)
    }

    /// 前提: 呼び出しはフェンス待ち後(このスロットの前回GPU使用の完了後。判断24と同じ規律)。
    pub(super) fn try_行列を書き込む(&self, device: &ash::Device, フレーム添字: フレームスロット添字, 行列一覧: &[[f32; 16]]) -> Result<(), レンダラーError> {
        self.行列一覧.try_スロットのバッファへ32ビット実数列を書き込む(device, フレーム添字, 行列一覧)
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        for バッファ in [&self.レスト頂点, &self.属性, &self.出力] {
            バッファ.破棄する(device);
        }
        self.行列一覧.破棄する(device);
    }
}
