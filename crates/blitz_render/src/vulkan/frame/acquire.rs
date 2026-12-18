//! @explain @purpose @contract スワップチェーンからの次画像取得。GPUの装置が保持するスワップチェーンローダーだけを触る操作であるため、
//! この局面をGPUの装置のメソッドとしてここへ分けて置く(触れるフィールドが限定された操作の分離)。
//!
//! 呼び出し側がローダーを持参しないのは、ローダーが取得の材料ではなくGPUの装置が持ち続ける依存だからである。
//! 呼び出し側が渡すのは、そのフレームに描く相手であるスワップチェーンと、取得の完了を知らせるセマフォだけである。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::swapchain::スワップチェーン画像添字;

pub(crate) enum 取得結果 {
    取得した { 添字: スワップチェーン画像添字, 劣化: bool }, // 画像を取得できた。`劣化`はサブオプティマル(描画は可能だが再構築が望ましい)。
    再構築が必要,                                            // スワップチェーンが陳腐化しており、取得できなかった。
}

impl GPUの装置 {
    pub(crate) fn try_スワップチェーンの次の画像を取得する(&self, スワップチェーン: vk::SwapchainKHR, 取得セマフォ: vk::Semaphore) -> Result<取得結果, レンダラーError> {
        // @safety 安全性: スワップチェーン・取得セマフォはいずれも生成済みで、呼び出し元が
        // フェンス待機によりセマフォが未シグナル状態であることを保証する。
        let 結果 = unsafe { self.swapchain_loader().acquire_next_image(スワップチェーン, u64::MAX, 取得セマフォ, vk::Fence::null()) };

        match 結果 {
            Ok((添字, 劣化)) => Ok(取得結果::取得した {
                添字: スワップチェーン画像添字::from取得結果(添字),
                劣化,
            }),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(取得結果::再構築が必要),
            Err(エラー) => Err(エラー.into()),
        }
    }
}
