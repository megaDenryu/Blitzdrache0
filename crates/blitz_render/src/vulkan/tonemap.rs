//! @explain @contract @purpose @see 明るさの圧縮パスの視点ごとの資源(判断38・39): HDR画像と光のにじみ結果を読むディスクリプタとサンプラー。ポストプロセス有効時のみ生成する。
//! 全画面三角形パイプラインの空の描き方ごとの変種は全視点で共有するため、レンダラーが`空の描き方ごとのパイプラインdef`の型で持ち、ここは持たない。
//! パイプラインの固定機能は`全画面パスのパイプライン`、ビューの束縛は`rebind`にある。

#[path = "tonemap/descriptor.rs"]
mod descriptor;
#[path = "tonemap/rebind.rs"]
mod rebind;
#[path = "tonemap/明るさの圧縮の即時定数def.rs"]
pub(crate) mod 明るさの圧縮の即時定数def;
#[path = "tonemap/空の描き方ごとのパイプラインdef.rs"]
pub(crate) mod 空の描き方ごとのパイプラインdef;

pub(crate) use 空の描き方ごとのパイプラインdef::明るさの圧縮の空の描き方ごとのパイプライン;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;

pub(crate) struct 明るさの圧縮の資源 {
    sampler: vk::Sampler,
    ディスクリプタ: descriptor::明るさの圧縮ディスクリプタ,
}

impl 明るさの圧縮の資源 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, hdrビュー: vk::ImageView, 光のにじみビュー: vk::ImageView) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let sampler = 確保係.try_線形サンプラーを作る()?;
        let ディスクリプタ = match descriptor::明るさの圧縮ディスクリプタ::try_new(device) {
            Ok(ディスクリプタ) => ディスクリプタ,
            Err(エラー) => {
                // @safety 安全性: samplerはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_sampler(sampler, None) };
                return Err(エラー);
            }
        };
        let 資源 = Self { sampler, ディスクリプタ };
        資源.ビューを再束縛する(device, hdrビュー, 光のにじみビュー);
        Ok(資源)
    }

    /// @explain パイプラインへの束縛へ渡す境界。
    pub(crate) fn 束縛するセットのハンドル(&self) -> vk::DescriptorSet {
        self.ディスクリプタ.set.セットのハンドル()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: samplerはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        self.ディスクリプタ.破棄する(device);
        unsafe { device.destroy_sampler(self.sampler, None) };
    }
}
