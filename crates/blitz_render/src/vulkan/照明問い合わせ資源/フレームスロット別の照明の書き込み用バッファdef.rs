//! @purpose @contract @explain CPUがフレームのスロットごとに書く照明問い合わせの3本(ヘッダの定数バッファ・方向光レコード列・局所光レコード列)。
//! 3本はどれも`フレームスロットごとのバッファ`で持ち、書くスロットを`描画完了を待ち終えたスロット`で受ける。GPUが読んでいる最中のスロットを書かせないためである。
//! スロット資源から分けるのは、こちらがCPUの書き込みとその3本の確保と破棄を所有し、あちらがGPUだけが書くクラスタ格子とディスクリプタセットを所有するためである。読み書きする資源が重ならない。
//! 3本とクラスタ格子の2本を合わせた5本の組は、両方を持つ`照明問い合わせ資源束`が組む。

use ash::vk;

use super::pack::{局所光列のバイト長, 方向光列のバイト長, 照明問い合わせのバイト列};
use super::ヘッダのバイト列;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, フレームスロットごとのバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::{フレームスロット添字, 描画完了を待ち終えたスロット};

pub(super) struct フレームスロット別の照明の書き込み用バッファ {
    ヘッダ: フレームスロットごとのバッファ,
    方向光列: フレームスロットごとのバッファ,
    局所光列: フレームスロットごとのバッファ,
}

impl フレームスロット別の照明の書き込み用バッファ {
    /// @explain 3本を順に零で埋めて確保する。途中で失敗したら、そこまでに確保したぶんをその場で逆順に破棄する。
    pub(super) fn try_from確保係(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let ヘッダ = フレームスロットごとのバッファ::try_確保して書き込む(確保係, &[0u8; ヘッダのバイト列::バイト長], vk::BufferUsageFlags::UNIFORM_BUFFER)?;
        let 方向光列 = match フレームスロットごとのバッファ::try_確保して書き込む(確保係, &[0u8; 方向光列のバイト長], vk::BufferUsageFlags::STORAGE_BUFFER) {
            Ok(値) => 値,
            Err(エラー) => {
                ヘッダ.破棄する(device);
                return Err(エラー);
            }
        };
        let 局所光列 = match フレームスロットごとのバッファ::try_確保して書き込む(確保係, &[0u8; 局所光列のバイト長], vk::BufferUsageFlags::STORAGE_BUFFER) {
            Ok(値) => 値,
            Err(エラー) => {
                方向光列.破棄する(device);
                ヘッダ.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self { ヘッダ, 方向光列, 局所光列 })
    }

    pub(super) fn try_書き込む(&self, device: &ash::Device, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, バイト列: &照明問い合わせのバイト列) -> Result<(), レンダラーError> {
        self.ヘッダ.try_スロットの中身を書き換える(device, 描画完了を待ち終えたスロット, &バイト列.ヘッダ)?;
        self.方向光列.try_スロットの中身を書き換える(device, 描画完了を待ち終えたスロット, &バイト列.方向光列)?;
        self.局所光列.try_スロットの中身を書き換える(device, 描画完了を待ち終えたスロット, &バイト列.局所光列)
    }

    pub(super) fn ヘッダのバッファ(&self, スロット: フレームスロット添字) -> vk::Buffer {
        self.ヘッダ.スロットのバッファ(スロット)
    }

    pub(super) fn 方向光列のバッファ(&self, スロット: フレームスロット添字) -> vk::Buffer {
        self.方向光列.スロットのバッファ(スロット)
    }

    pub(super) fn 局所光列のバッファ(&self, スロット: フレームスロット添字) -> vk::Buffer {
        self.局所光列.スロットのバッファ(スロット)
    }

    /// @contract 前提: 破棄時点でGPU側の使用完了を呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.局所光列.破棄する(device);
        self.方向光列.破棄する(device);
        self.ヘッダ.破棄する(device);
    }
}
