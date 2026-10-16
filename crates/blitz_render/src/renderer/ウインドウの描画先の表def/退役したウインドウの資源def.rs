//! 退役したウインドウの資源。呼び出し側が消したメインでないウインドウの描画先と、スワップチェーンを作り直したときの古いスワップチェーンと提示同期の2種類であり、
//! どちらも、それを使った送信と提示がGPUで終わった後に破棄待ちの列から破棄する。
//! スワップチェーンの破棄にはスワップチェーンのローダーが要り、破棄待ちの列はGPUデバイスだけを渡すため、ローダーの複製を一緒に持つ。複製を持つのは退役した資源だけであり、毎フレームの描画は持たない。

use crate::renderer::ウインドウの描画先def::ウインドウの描画先;
use crate::renderer::提示資源::退役した提示資源;
use crate::renderer::視点ごとの描画資源の表def::破棄を待つ資源;
use crate::vulkan::gpuデバイス::GPUデバイス;

/// 退役したウインドウの資源の中身。
pub(in crate::renderer) enum 退役したウインドウの資源の中身 {
    ウインドウの描画先(Box<ウインドウの描画先>), // 呼び出し側が消したメインでないウインドウの描画先。退役した提示資源より大きいため箱に入れ、列の1件の大きさを揃える
    提示資源(退役した提示資源),                  // スワップチェーンを作り直して退役させた古いスワップチェーンと提示同期
}

/// 破棄待ちの列へ預ける、退役したウインドウの資源と、それを破棄するスワップチェーンのローダー。
pub(in crate::renderer) struct 退役したウインドウの資源 {
    中身: 退役したウインドウの資源の中身,
    swapchain_loader: ash::khr::swapchain::Device,
}

impl 退役したウインドウの資源 {
    pub(in crate::renderer) fn new(中身: 退役したウインドウの資源の中身, swapchain_loader: &ash::khr::swapchain::Device) -> Self {
        Self {
            中身,
            swapchain_loader: swapchain_loader.clone(),
        }
    }
}

impl 破棄を待つ資源 for 退役したウインドウの資源 {
    fn 破棄する(&self, device: &GPUデバイス) {
        match &self.中身 {
            退役したウインドウの資源の中身::ウインドウの描画先(描画先) => 描画先.破棄する(device, &self.swapchain_loader),
            退役したウインドウの資源の中身::提示資源(提示資源) => 提示資源.破棄する(device, &self.swapchain_loader),
        }
    }
}
