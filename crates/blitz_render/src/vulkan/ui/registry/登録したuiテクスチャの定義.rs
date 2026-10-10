//! 台帳へ登録したUIテクスチャ1枚の、画像とビュー(`UIテクスチャ`)と、それを登録のときに受けた補間で読むディスクリプタセットと、画像の寸法の組。
//! 3つを1つの値にするのは、作るのも捨てるのも必ず一緒であり、片方だけが残った状態に意味が無いためである。
//! 寸法を持つのは、部分の書き換えの領域がテクスチャに収まるかを確かめるときと、書き換えの転送をグラフへ登録するときに要るためである。
//!
//! 注意: `Drop`を持たない。破棄するのは台帳であり、進行中のフレームが使い終えてから`破棄する`を呼ぶ。

use ash::vk;

use crate::error::レンダラーError;
use crate::ui_texture_material::UIテクスチャ素材;
use crate::uiテクスチャの補間の定義::UIテクスチャの補間;
use crate::vulkan::tracked_device::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::vulkan::ui::descriptor::UIテクスチャのディスクリプタ資源;
use crate::vulkan::ui::texture::UIテクスチャ;

pub(crate) struct 登録したUIテクスチャ {
    テクスチャ: UIテクスチャ,
    セット: vk::DescriptorSet,
    寸法: [u32; 2], // 幅と高さの画素数。作った後は変えない
}

impl 登録したUIテクスチャ {
    /// 素材の画像を作って中身を転送し、それを補間に合うサンプラーで読むセットを割り当てる。途中で失敗したら、それまでに作ったものを捨ててからエラーを返す。
    pub(crate) fn try_from素材(
        転送係: ステージング経由の転送係<'_>, ディスクリプタ資源: &UIテクスチャのディスクリプタ資源, 素材: &UIテクスチャ素材, 補間: UIテクスチャの補間
    ) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let テクスチャ = UIテクスチャ::try_new(転送係, 素材)?;
        match ディスクリプタ資源.try_テクスチャのセットを割り当てて書き込む(device, &テクスチャ, 補間) {
            Ok(セット) => Ok(Self {
                テクスチャ,
                セット,
                寸法: [素材.幅(), 素材.高さ()],
            }),
            Err(誤り) => {
                テクスチャ.破棄する(device);
                Err(誤り)
            }
        }
    }

    pub(crate) fn セット(&self) -> vk::DescriptorSet {
        self.セット
    }

    pub(crate) fn 寸法(&self) -> [u32; 2] {
        self.寸法
    }

    pub(crate) fn 画像(&self) -> vk::Image {
        self.テクスチャ.画像()
    }

    pub(crate) fn ビュー(&self) -> vk::ImageView {
        self.テクスチャ.image_view
    }

    /// 前提: このテクスチャを読む発行済みの描画がGPUで完了している。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス, ディスクリプタ資源: &UIテクスチャのディスクリプタ資源) {
        self.テクスチャ.破棄する(device);
        ディスクリプタ資源.セットを解放する(device, self.セット);
    }
}
