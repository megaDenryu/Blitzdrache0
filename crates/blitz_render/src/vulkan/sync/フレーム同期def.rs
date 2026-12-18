//! @explain @purpose @contract フレームごとに多重化する描画完了フェンス。
//! スワップチェーン再構築では作り直さない（レンダラー生成時の1回だけ生成する）。
//! 取得セマフォはウインドウごとに要るため、ここに置かずウインドウの描画先の`取得同期`が持つ。
//! GPUがスロットの資源を参照していないことを示す値`描画完了を待ち終えたスロット`は子のモジュールに置く。値を作る経路は、このモジュールのフェンス待ちと、ウインドウなしの環境の証しから作る経路の2つだけである(子のモジュールの冒頭)。
//! フレーム同期を作るのは`スロットごとのコマンドバッファと描画完了フェンス::try_確保する`だけであり、`try_new`は`vulkan`の外から呼べない。このため、レンダラーが`フレーム同期::try_new`を直に呼ぶ経路は無い。
//! ただし、レンダラーは`スロットごとのコマンドバッファと描画完了フェンス::try_確保する`で2つ目を作り、そのフェンスを待って`描画完了を待ち終えたスロット`を得られる。この経路は残っており、型では閉じていない。

#[path = "フレーム同期def/描画完了を待ち終えたスロットdef.rs"]
mod 描画完了を待ち終えたスロットdef;

use ash::vk;

use super::{フレームスロット添字, 進行中フレーム数};
use crate::error::レンダラーError;

pub(crate) use 描画完了を待ち終えたスロットdef::描画完了を待ち終えたスロット;

pub(crate) struct フレーム同期 {
    描画完了フェンスlist: [vk::Fence; 進行中フレーム数],
}

impl フレーム同期 {
    /// @explain 途中で失敗したら、それまでに作ったフェンスを破棄してから返す。
    pub(in crate::vulkan) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        let フェンス生成情報 = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let mut フレーム同期 = Self {
            描画完了フェンスlist: [vk::Fence::null(); 進行中フレーム数],
        };
        for 添字 in 0..進行中フレーム数 {
            // @safety 安全性: deviceは生成済みで有効。
            match unsafe { device.create_fence(&フェンス生成情報, None) } {
                Ok(フェンス) => フレーム同期.描画完了フェンスlist[添字] = フェンス,
                Err(エラー) => {
                    フレーム同期.破棄する(device);
                    return Err(エラー.into());
                }
            }
        }
        Ok(フレーム同期)
    }

    pub(crate) fn フェンス(&self, フレーム添字: フレームスロット添字) -> vk::Fence {
        self.描画完了フェンスlist[フレーム添字.配列添字()]
    }

    /// @explain @purpose そのスロットの描画完了フェンスを待ち、待ち終えたことを示す値を返す。`描画完了を待ち終えたスロット`を作る関連関数は2つある。フェンス待ちから作る`from待ち終えたスロットの添字`はこのモジュールの外から呼べず、このモジュールの中で呼ぶのはこのメソッドだけである。もう1つはウインドウなしの環境の値から作る。
    pub(crate) fn try_スロットの描画完了を待つ(&self, device: &ash::Device, スロット: フレームスロット添字) -> Result<描画完了を待ち終えたスロット, レンダラーError> {
        // @safety 安全性: フェンスは前フレームまたは初期シグナル状態のGPU完了を表す。
        unsafe { device.wait_for_fences(&[self.フェンス(スロット)], true, u64::MAX)? };
        Ok(描画完了を待ち終えたスロット::from待ち終えたスロットの添字(スロット))
    }

    /// @explain まだ作っていない枠の空のハンドルは破棄しない。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            for &フェンス in self.描画完了フェンスlist.iter().filter(|フェンス| **フェンス != vk::Fence::null()) {
                device.destroy_fence(フェンス, None);
            }
        }
    }
}
