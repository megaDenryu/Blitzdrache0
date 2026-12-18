//! @explain @purpose @contract @external 退役した提示資源。スワップチェーンを作り直したときの古いスワップチェーンと、その画像ごとの提示セマフォの組であり、それを使った送信と提示がGPUで終わった後に破棄する。
//! 古いスワップチェーンと提示同期を揃えて持つのは、どちらも同じ最後の提示まで使われ、同じ時点で破棄してよくなるためである。
//!
//! 前提: 退役した後は、このスワップチェーンから画像を取得せず、提示もしない。VulkanのoldSwapchainへ渡した時点でスワップチェーンは退役し、取得できなくなる。

use crate::vulkan::sync::提示同期;

pub(in crate::renderer) struct 退役した提示資源 {
    swapchain: crate::vulkan::swapchain::スワップチェーン,
    提示同期: 提示同期,
}

impl 退役した提示資源 {
    pub(super) fn new(swapchain: crate::vulkan::swapchain::スワップチェーン, 提示同期: 提示同期) -> Self {
        Self { swapchain, 提示同期 }
    }

    /// @contract 前提: 呼び出し元は、このスワップチェーンへの最後の提示と、その提示が待つ提示セマフォを使った送信が、GPUで終わったことを保証する。
    pub(in crate::renderer) fn 破棄する(&self, device: &ash::Device, swapchain_loader: &ash::khr::swapchain::Device) {
        self.提示同期.破棄する(device);
        self.swapchain.破棄する(device, swapchain_loader);
    }
}
