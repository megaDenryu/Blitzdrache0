//! @explain @purpose 開発用UIテクスチャ1枚(image・view)。縮小段無し(判断33)。読むサンプラーはテクスチャごとに持たず、登録のときに受けた補間に合うものをディスクリプタ資源が結ぶ。

#[path = "texture/image.rs"]
mod image;
#[path = "texture/upload.rs"]
mod upload;
#[path = "texture/view.rs"]
mod view;

use ash::vk;

use crate::error::レンダラーError;
use crate::uiテクスチャ素材::UIテクスチャ素材;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;

pub(crate) struct UIテクスチャ {
    image: vk::Image,
    memory: vk::DeviceMemory,
    pub(crate) image_view: vk::ImageView,
}

impl UIテクスチャ {
    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, 素材: &UIテクスチャ素材) -> Result<Self, レンダラーError> {
        let 確保係 = 転送係.確保係();
        let device = 確保係.論理デバイス();
        let (image, memory) = image::try_uiテクスチャの画像を生成する(確保係, 素材.幅(), 素材.高さ())?;

        if let Err(エラー) = upload::try_ホストの画素列を画像へ転送する(転送係, image, 素材.幅(), 素材.高さ(), 素材.rgba8()) {
            画像を破棄する(device, image, memory);
            return Err(エラー);
        }

        let image_view = match view::try_画像ビューを作る(確保係, image) {
            Ok(view) => view,
            Err(エラー) => {
                画像を破棄する(device, image, memory);
                return Err(エラー);
            }
        };

        Ok(Self { image, memory, image_view })
    }

    /// @explain 部分の書き換えの転送が書き込む先として、グラフへ登録する画像を貸す。
    pub(crate) fn 画像(&self) -> vk::Image {
        self.image
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        // @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用が完了していることを呼び出し元(進行中フレーム数ぶんの破棄待ちを経た台帳か、GPUの全作業の完了を待った破棄)が保証する。
        unsafe {
            device.destroy_image_view(self.image_view, None);
        }
        画像を破棄する(device, self.image, self.memory);
    }
}

fn 画像を破棄する(device: &GPUデバイス, image: vk::Image, memory: vk::DeviceMemory) {
    // @safety 安全性: image・memoryはこのスコープの唯一の所有者で、以降使用しない。
    unsafe {
        device.destroy_image(image, None);
    }
    device.メモリを解放する(memory);
}
