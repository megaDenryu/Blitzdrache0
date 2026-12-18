//! @explain @purpose スワップチェーン画像ごとの提示セマフォ。画像数が変わりうるため
//! スワップチェーン再構築のたびに作り直す。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::swapchain::スワップチェーン画像添字;

pub(crate) struct 提示同期 {
    提示セマフォlist: Vec<vk::Semaphore>,
}

impl 提示同期 {
    /// @explain 途中で失敗したら、それまでに作ったセマフォを破棄してから返す。
    pub(crate) fn try_new(device: &ash::Device, 画像数: usize) -> Result<Self, レンダラーError> {
        let セマフォ生成情報 = vk::SemaphoreCreateInfo::default();
        let mut 提示同期 = Self {
            提示セマフォlist: Vec::with_capacity(画像数)
        };
        for _ in 0..画像数 {
            // @safety 安全性: deviceは生成済みで有効。
            match unsafe { device.create_semaphore(&セマフォ生成情報, None) } {
                Ok(セマフォ) => 提示同期.提示セマフォlist.push(セマフォ),
                Err(エラー) => {
                    提示同期.破棄する(device);
                    return Err(エラー.into());
                }
            }
        }
        Ok(提示同期)
    }

    pub(crate) fn 提示セマフォ(&self, 画像添字: スワップチェーン画像添字) -> vk::Semaphore {
        self.提示セマフォlist[画像添字.配列添字()]
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 各セマフォはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            for &セマフォ in &self.提示セマフォlist {
                device.destroy_semaphore(セマフォ, None);
            }
        }
    }
}
