//! @explain スワップチェーンとその画像・画像ビューをまとめて保持する内部構造体。

#[path = "swapchain/create.rs"]
mod create;
#[path = "swapchain/select.rs"]
mod select;
#[path = "swapchain/スワップチェーン画像添字def.rs"]
mod スワップチェーン画像添字def;

use ash::vk;

pub(crate) use スワップチェーン画像添字def::スワップチェーン画像添字;

pub(crate) struct スワップチェーン {
    pub(crate) handle: vk::SwapchainKHR,
    pub(crate) 寸法: vk::Extent2D,
    pub(crate) 画像形式: vk::Format,
    pub(crate) 読み戻し対応: bool,
    pub(crate) 残しておいた絵の複写に対応: bool, // 提示画像を転送の読み取り元と書き込み先の両方に使える。残しておく3Dの絵との行き来に要る
    pub(crate) 画像一覧: Vec<vk::Image>,
    pub(crate) 画像ビュー一覧: Vec<vk::ImageView>,
}

impl スワップチェーン {
    pub(crate) fn 画像数(&self) -> usize {
        self.画像一覧.len()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device, swapchain_loader: &ash::khr::swapchain::Device) {
        // @safety 安全性: 画像ビュー・スワップチェーンはSelfが唯一の所有者であり、
        // 破棄時点でこのスワップチェーンを使った送信と提示がGPUで終わっていることを呼び出し元が保証する(全作業の完了待ちか、破棄待ちの列の提示の回数による)。
        unsafe {
            for ビュー in &self.画像ビュー一覧 {
                device.destroy_image_view(*ビュー, None);
            }
            swapchain_loader.destroy_swapchain(self.handle, None);
        }
    }
}
