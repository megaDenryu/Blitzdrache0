//! フレームごとに多重化する描画完了フェンス。
//! スワップチェーン再構築では作り直さない（レンダラー生成時の1回だけ生成する）。
//! 取得セマフォはウインドウごとに要るため、ここに置かずウインドウの描画先の`取得同期`が持つ。
//! GPUがスロットの資源を読んでいないことを示す値`描画完了を待ち終えたスロット`は子のモジュールに置く。値を作る道は、このモジュールのフェンス待ちと、ウインドウなしの環境の証しから作る道の2つだけである(子のモジュールの冒頭)。
//! フレーム同期を作るのは`GPU資源の確保係::try_フレーム記録のコマンド一式を確保する`だけであり、`try_new`は`vulkan`の外から呼べない。レンダラーがフレーム同期を自分で作り、そのフェンスを待って証しを得る道を残さないためである。

#[path = "フレーム同期def/描画完了を待ち終えたスロットdef.rs"]
mod 描画完了を待ち終えたスロットdef;

use ash::vk;

use super::{フレームスロット添字, 進行中フレーム数};
use crate::error::レンダラーError;

pub(crate) use 描画完了を待ち終えたスロットdef::描画完了を待ち終えたスロット;

pub(crate) struct フレーム同期 {
    描画完了フェンス一覧: [vk::Fence; 進行中フレーム数],
}

impl フレーム同期 {
    pub(in crate::vulkan) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        let フェンス生成情報 = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let mut 描画完了フェンス一覧 = [vk::Fence::null(); 進行中フレーム数];
        for フェンス in &mut 描画完了フェンス一覧 {
            // 安全性: deviceは生成済みで有効。
            *フェンス = unsafe { device.create_fence(&フェンス生成情報, None)? };
        }
        Ok(Self { 描画完了フェンス一覧 })
    }

    pub(crate) fn フェンス(&self, フレーム添字: フレームスロット添字) -> vk::Fence {
        self.描画完了フェンス一覧[フレーム添字.配列添字()]
    }

    /// そのスロットの描画完了フェンスを待ち、待ち終えたことを示す値を返す。`描画完了を待ち終えたスロット`を作る関連関数はこのモジュールの外から呼べず、このモジュールの中で呼ぶのはこのメソッドだけである。
    pub(crate) fn try_スロットの描画完了を待つ(&self, device: &ash::Device, スロット: フレームスロット添字) -> Result<描画完了を待ち終えたスロット, レンダラーError> {
        // 安全性: フェンスは前フレームまたは初期シグナル状態のGPU完了を表す。
        unsafe { device.wait_for_fences(&[self.フェンス(スロット)], true, u64::MAX)? };
        Ok(描画完了を待ち終えたスロット::from待ち終えたスロットの添字(スロット))
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            for &フェンス in &self.描画完了フェンス一覧 {
                device.destroy_fence(フェンス, None);
            }
        }
    }
}
