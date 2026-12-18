//! @explain @purpose 1つのウインドウのスワップチェーンから画像を取得したことを、その画像へ描く送信へ知らせる取得セマフォ。フレームごとに多重化する。
//! 取得したウインドウの描画先が持つ。ウインドウが複数あると1回の送信が複数の画像の取得を待つため、取得セマフォはウインドウごとに要る。
//! スワップチェーン再構築では作り直さない。スワップチェーン画像の枚数に依らず、進行中フレームのスロットの数だけ要るためである。

use ash::vk;

use super::{フレームスロット添字, 進行中フレーム数};
use crate::error::レンダラーError;

pub(crate) struct 取得同期 {
    取得セマフォ一覧: [vk::Semaphore; 進行中フレーム数],
}

impl 取得同期 {
    /// @explain 途中で失敗したら、それまでに作ったセマフォを破棄してから返す。
    pub(crate) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        let セマフォ生成情報 = vk::SemaphoreCreateInfo::default();
        let mut 取得同期 = Self {
            取得セマフォ一覧: [vk::Semaphore::null(); 進行中フレーム数],
        };
        for 添字 in 0..進行中フレーム数 {
            // @safety 安全性: deviceは生成済みで有効。
            match unsafe { device.create_semaphore(&セマフォ生成情報, None) } {
                Ok(セマフォ) => 取得同期.取得セマフォ一覧[添字] = セマフォ,
                Err(エラー) => {
                    取得同期.破棄する(device);
                    return Err(エラー.into());
                }
            }
        }
        Ok(取得同期)
    }

    pub(crate) fn 取得セマフォ(&self, フレーム添字: フレームスロット添字) -> vk::Semaphore {
        self.取得セマフォ一覧[フレーム添字.配列添字()]
    }

    /// @explain まだ作っていない枠の空のハンドルは破棄しない。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 各セマフォはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            for &セマフォ in self.取得セマフォ一覧.iter().filter(|セマフォ| **セマフォ != vk::Semaphore::null()) {
                device.destroy_semaphore(セマフォ, None);
            }
        }
    }
}
