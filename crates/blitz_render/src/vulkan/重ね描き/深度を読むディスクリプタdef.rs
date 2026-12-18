//! @explain @purpose @coupled @see 重ね描きの画素段がシーンの深度を読むためのディスクリプタ。束縛はシーンの深度の1本だけである。レイアウトは全視点で共有し、セットは視点ごとにフレームスロットごとに1つを持つ。
//! 視点ごとに持つのは、結ぶ深度がその視点の中間画像の深度だからである。
//! フレームスロットごとに持つのは、深度の束縛先を毎フレーム書き直すためである。深度画像はシーンの描画寸法が変わると作り直されるため、
//! 生成時に1度書いたビューは寸法の変更で無効になる。書き直しの契機を寸法の変更へ結ぶ配線を置かず、描くフレームごとに書く
//! (空中遠近合成のディスクリプタと同じ判断である。参照: `crate::vulkan::大気のベイク済み画像の資源`の`空中遠近合成ディスクリプタdef`)。
//!
//! 注意: 番号は`shaders/overlay.slang`の`sceneDepth`の`vk::binding`と一致させる(`cargo xtask conform`が突き合わせる)。
//! 注意: 深度のレイアウトはDEPTH_READ_ONLY_OPTIMALであり、レンダーグラフの画像用途`深度シェーダー読み`が導くレイアウトと一致させる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号, 結ぶ現物};
use crate::vulkan::sync::{フレームスロット添字, 描画完了を待ち終えたスロット, 進行中フレーム数};

pub(super) const 深度の束縛番号: 束縛番号 = 束縛番号::new(0);

const 宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(深度の束縛番号, vk::DescriptorType::SAMPLED_IMAGE, vk::ShaderStageFlags::FRAGMENT)]);

/// @explain 全視点のセットを割り当てる共有のレイアウトを作る。パイプラインレイアウトの宣言もこのレイアウトを使う。
pub(super) fn try_レイアウトを確保する(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<1>, レンダラーError> {
    宣言.try_セットレイアウトを確保する(device)
}

/// @explain 1つの視点の、フレームスロットごとのセットと、それを割り当てたプール。
pub(super) struct 深度を読むセット {
    pool: vk::DescriptorPool,
    セット一覧: [宣言から割り当てたセット<1>; 進行中フレーム数],
}

impl 深度を読むセット {
    pub(super) fn try_new(device: &ash::Device, レイアウト: &宣言から作ったセットレイアウト<1>) -> Result<Self, レンダラーError> {
        let セット数 = u32::try_from(進行中フレーム数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"));
        let 内訳 = 宣言.プールの内訳(セット数);
        let プール情報 = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&内訳);
        // @safety 安全性: deviceは生成済みで有効であり、プール情報の内訳は宣言から数えた値である。
        let pool = unsafe { device.create_descriptor_pool(&プール情報, None)? };
        match レイアウト.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(セット一覧) => Ok(Self { pool, セット一覧 }),
            Err(エラー) => {
                // @safety 安全性: プールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                Err(エラー)
            }
        }
    }

    pub(super) fn セット(&self, スロット: フレームスロット添字) -> vk::DescriptorSet {
        self.セット一覧[スロット.配列添字()].セットのハンドル()
    }

    /// @explain @purpose GPUが前のフレームで読んでいるセットを書き換えないよう、描画完了を待ち終えたスロットで受ける。
    pub(super) fn 深度を結び直す(&self, device: &ash::Device, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 深度ビュー: vk::ImageView) {
        self.セット一覧[描画完了を待ち終えたスロット.添字().配列添字()].書き込み先(device).並びの位置ごとに結ぶ([結ぶ現物::サンプラー無しの画像 {
            ビュー: 深度ビュー,
            レイアウト: vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL,
        }]);
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。プールの破棄がセットの解放を暗黙に行う。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: プールはSelfが唯一の所有者であり、GPU側の使用は完了している(前提)。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}
