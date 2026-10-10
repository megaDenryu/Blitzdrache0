//! スワップチェーンとその画像・画像ビューをまとめて保持する内部構造体。

#[path = "swapchain/create.rs"]
mod create;
#[path = "swapchain/スワップチェーン画像添字def.rs"]
mod スワップチェーン画像添字def;
#[path = "swapchain/select.rs"]
mod select;

use ash::vk;

pub(crate) use スワップチェーン画像添字def::スワップチェーン画像添字;

use crate::error::レンダラーError;
use crate::extent::ウィンドウ寸法;
use crate::提示の方式def::提示の方式;

pub(crate) struct スワップチェーン {
    pub(crate) handle: vk::SwapchainKHR,
    pub(crate) 寸法: vk::Extent2D,
    pub(crate) 画像形式: vk::Format,
    pub(crate) 読み戻し対応: bool,
    pub(crate) 画像一覧: Vec<vk::Image>,
    pub(crate) 画像ビュー一覧: Vec<vk::ImageView>,
}

impl スワップチェーン {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_new(
        物理デバイス: vk::PhysicalDevice,
        device: &ash::Device,
        surface_loader: &ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
        swapchain_loader: &ash::khr::swapchain::Device,
        要求寸法: ウィンドウ寸法,
        旧スワップチェーン: vk::SwapchainKHR,
        提示の方式: 提示の方式,
    ) -> Result<Self, レンダラーError> {
        create::try_スワップチェーンを確保する(物理デバイス, device, surface_loader, surface, swapchain_loader, 要求寸法, 旧スワップチェーン, 提示の方式)
    }

    pub(crate) fn 画像数(&self) -> usize {
        self.画像一覧.len()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device, swapchain_loader: &ash::khr::swapchain::Device) {
        // 安全性: 画像ビュー・スワップチェーンはSelfが唯一の所有者であり、
        // 破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            for ビュー in &self.画像ビュー一覧 {
                device.destroy_image_view(*ビュー, None);
            }
            swapchain_loader.destroy_swapchain(self.handle, None);
        }
    }
}
