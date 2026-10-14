//! 明るさの圧縮パス一式(判断38・39): 全画面三角形パイプライン、HDR画像と光のにじみ結果を
//! 読むディスクリプタとサンプラー。ポストプロセス有効時のみ生成する。
//! パイプラインの固定機能は`全画面パスのパイプライン`、ビューの束縛は`rebind`にある。

#[path = "tonemap/descriptor.rs"]
mod descriptor;
#[path = "tonemap/rebind.rs"]
mod rebind;
#[path = "tonemap/明るさの圧縮の即時定数def.rs"]
pub(crate) mod 明るさの圧縮の即時定数def;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::全画面パスのパイプライン::全画面パスのパイプライン;
use crate::シェーダーの組::シェーダー一式;

pub(crate) struct 明るさの圧縮の資源 {
    pub(crate) パイプライン: 全画面パスのパイプライン,
    sampler: vk::Sampler,
    ディスクリプタ: descriptor::明るさの圧縮ディスクリプタ,
}

impl 明るさの圧縮の資源 {
    pub(crate) fn try_new(
        確保係: &GPU資源の確保係<'_>, スワップチェーン形式: vk::Format, シェーダー: &シェーダー一式, hdrビュー: vk::ImageView, 光のにじみビュー: vk::ImageView
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let sampler = 確保係.try_線形サンプラーを作る()?;
        let ディスクリプタ = match descriptor::明るさの圧縮ディスクリプタ::try_new(device) {
            Ok(ディスクリプタ) => ディスクリプタ,
            Err(誤り) => {
                // 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_sampler(sampler, None) };
                return Err(誤り);
            }
        };
        let パイプライン = match 全画面パスのパイプライン::try_組み立てる(
            確保係,
            スワップチェーン形式,
            ディスクリプタ.layout.レイアウトのハンドル(),
            シェーダー,
            c"fragmentMain",
            明るさの圧縮の即時定数def::明るさの圧縮の即時定数::バイト長のu32(),
        ) {
            Ok(パイプライン) => パイプライン,
            Err(誤り) => {
                ディスクリプタ.破棄する(device);
                // 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_sampler(sampler, None) };
                return Err(誤り);
            }
        };
        let 一式 = Self {
            パイプライン, sampler, ディスクリプタ
        };
        一式.ビューを再束縛する(device, hdrビュー, 光のにじみビュー);
        Ok(一式)
    }

    /// パイプラインへの束縛へ渡す境界。
    pub(crate) fn 束縛するセットのハンドル(&self) -> vk::DescriptorSet {
        self.ディスクリプタ.set.セットのハンドル()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: samplerはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        self.パイプライン.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        unsafe { device.destroy_sampler(self.sampler, None) };
    }
}
