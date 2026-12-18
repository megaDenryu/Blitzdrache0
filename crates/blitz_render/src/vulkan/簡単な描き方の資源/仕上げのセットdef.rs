//! @explain @contract @purpose @rejected @coupled 簡単な描き方の仕上げが色の画像を読むためのディスクリプタ。束縛は色の画像の1本だけである。レイアウトは全視点で共有し、セットは視点ごとに1つを持つ。
//! セットを視点ごとに持つのは、結ぶ色の画像がその視点の簡単な描き方の中間画像の色の画像だからである。
//! フレームスロットごとに持たず、作るときに1度だけ結ぶのは、色の画像とこのセットを同じ中間画像が持ち、寸法を変えるときは中間画像ごと作り直して古い方を破棄待ちの列へ預けるためである。
//! 結んだ色の画像が、そのセットより先に無効になることは無い。
//!
//! 注意: 番号は`shaders/simple_finish.slang`の`simpleColor`の`vk::binding`と一致させる(`cargo xtask conform`が突き合わせる)。
//! 注意: 色の画像のレイアウトはSHADER_READ_ONLY_OPTIMALであり、仕上げのパスがこの画像を標本として読むときのレイアウトと一致させる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言した束縛List, 束縛番号, 結ぶ現物};

pub(super) const 仕上げが読む色の束縛番号: 束縛番号 = 束縛番号::new(0);

const 宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(仕上げが読む色の束縛番号, vk::DescriptorType::COMBINED_IMAGE_SAMPLER, vk::ShaderStageFlags::FRAGMENT)]);

/// @explain 全視点の仕上げのセットを割り当てる共有のレイアウトを作る。仕上げのパイプラインレイアウトの宣言もこのレイアウトを使う。
pub(super) fn try_レイアウトを確保する(device: &ash::Device) -> Result<宣言から作ったセットレイアウト<1>, レンダラーError> {
    宣言.try_セットレイアウトを確保する(device)
}

/// @explain @contract 1つの視点の、仕上げが色の画像を読むセットを割り当てたプール。セットはプールと同じ寿命であり、プールの破棄が解放する。
/// `セット`はそのプールから割り当てたセットのハンドルであり、プールと同じ寿命である。命令を積む材料が仕上げのパスへ運ぶ。
pub(crate) struct 仕上げのセット {
    pool: vk::DescriptorPool,
    セット: vk::DescriptorSet,
}

impl 仕上げのセット {
    pub(super) fn try_new(device: &ash::Device, レイアウト: &宣言から作ったセットレイアウト<1>, 色のビュー: vk::ImageView, サンプラー: vk::Sampler) -> Result<Self, レンダラーError> {
        let 内訳 = 宣言.プールの内訳(1);
        let プール情報 = vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&内訳);
        // @safety 安全性: deviceは生成済みで有効であり、プール情報の内訳は宣言から数えた値である。
        let pool = unsafe { device.create_descriptor_pool(&プール情報, None)? };
        let セット一覧 = match レイアウト.try_プールからセットを割り当てる(device, pool, 1) {
            Ok(一覧) => 一覧,
            Err(エラー) => {
                // @safety 安全性: プールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                return Err(エラー);
            }
        };
        let Some(セット) = セット一覧.into_iter().next() else {
            panic!("要求した1つの仕上げのセットが返らなかった");
        };
        セット.書き込み先(device).並びの位置ごとに結ぶ([結ぶ現物::サンプラー付きの画像 {
            ビュー: 色のビュー,
            サンプラー,
            レイアウト: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        }]);
        Ok(Self {
            pool, セット: セット.セットのハンドル()
        })
    }

    /// @explain 仕上げのパスが結ぶ、色の画像とサンプラーを結んだセットのハンドル。
    pub(crate) fn ハンドル(&self) -> vk::DescriptorSet {
        self.セット
    }

    /// @contract 前提: このセットを使った送信がGPUで終わっている。プールの破棄がセットの解放を暗黙に行う。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: プールはSelfが唯一の所有者であり、GPU側の使用は完了している(前提)。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}
