//! フレームごとに多重化する描画完了フェンス。
//! スワップチェーン再構築では作り直さない（レンダラー生成時の1回だけ生成する）。
//! 取得セマフォはウインドウごとに要るため、ここに置かずウインドウの描画先の`取得同期`が持つ。

use ash::vk;

use super::{フレームスロット添字, 進行中フレーム数};
use crate::error::レンダラーError;

pub(crate) struct フレーム同期 {
    描画完了フェンス一覧: [vk::Fence; 進行中フレーム数],
}

impl フレーム同期 {
    pub(crate) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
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
