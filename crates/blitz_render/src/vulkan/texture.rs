//! テクスチャ: OPTIMALタイリングの画像1枚と、それを指す画像ビューの資源型。
//! 生成の局面は`create`が持ち、そこが縮小段の積み方の2系統(GPUのblitで作る / ファイルの全段を転送する)を選ぶ。
//!
//! サンプラーを画像ごとに持たないのは、材質テクスチャ表の全画像を1つの固定サンプラーで読むためである
//! (参照: `table_sampler`)。

#[path = "texture/create.rs"]
mod create;
#[path = "texture/image.rs"]
mod image;
#[path = "texture/upload.rs"]
mod upload;
#[path = "texture/view.rs"]
mod view;
#[path = "texture/形式の対応.rs"]
mod 形式の対応;
#[cfg(test)]
#[path = "texture/形式の対応tests.rs"]
mod 形式の対応tests;
#[path = "texture/材質テクスチャ表のサンプラー.rs"]
pub(crate) mod 材質テクスチャ表のサンプラー;
#[path = "texture/縮小段の有無def.rs"]
mod 縮小段の有無def;
#[path = "texture/縮小段の連鎖.rs"]
mod 縮小段の連鎖;

pub(crate) use 縮小段の有無def::縮小段の有無;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::gpu環境::物理デバイス問い合わせ;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::テクスチャ素材def::テクスチャ素材;

pub(crate) struct テクスチャ {
    image: vk::Image,
    memory: vk::DeviceMemory,
    pub(crate) image_view: vk::ImageView,
}

impl テクスチャ {
    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, 問い合わせ: 物理デバイス問い合わせ<'_>, 素材: &テクスチャ素材, 縮小段の有無: 縮小段の有無) -> Result<Self, レンダラーError> {
        create::try_テクスチャを生成する(転送係, 問い合わせ, 素材, 縮小段の有無)
    }

    fn from部品(image: vk::Image, memory: vk::DeviceMemory, image_view: vk::ImageView) -> Self {
        Self { image, memory, image_view }
    }

    /// 毎フレームの転送パスが書き込み先として名指す画像。
    pub(crate) fn 画像のハンドル(&self) -> vk::Image {
        self.image
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        // 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            device.destroy_image_view(self.image_view, None);
            device.destroy_image(self.image, None);
        }
        device.メモリを解放する(self.memory);
    }
}

fn 画像を破棄する(device: &GPUデバイス, image: vk::Image, memory: vk::DeviceMemory) {
    // 安全性: image・memoryはこのスコープの唯一の所有者で、以降使用しない。
    unsafe {
        device.destroy_image(image, None);
    }
    device.メモリを解放する(memory);
}
