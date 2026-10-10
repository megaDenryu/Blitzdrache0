//! 重ね描きの画素段がシーンの深度を読むためのディスクリプタ。束縛はシーンの深度の1本だけであり、フレームスロットごとに1セットを持つ。
//! フレームスロットごとに持つのは、深度の束縛先を毎フレーム書き直すためである。深度画像はシーンの描画寸法が変わると作り直されるため、
//! 生成時に1度書いたビューは寸法の変更で無効になる。書き直しの契機を寸法の変更へ結ぶ配線を置かず、描くフレームごとに書く
//! (空中遠近合成のディスクリプタと同じ判断である。参照: `crate::vulkan::atmosphere_lut`の`composite_descriptor`)。
//!
//! 注意: 番号は`shaders/overlay.slang`の`sceneDepth`の`vk::binding`と一致させる(`cargo xtask conform`が突き合わせる)。
//! 注意: 深度のレイアウトはDEPTH_READ_ONLY_OPTIMALであり、レンダーグラフの画像用途`深度シェーダー読み`が導くレイアウトと一致させる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号, 結ぶ現物};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};

pub(super) const 深度の束縛番号: 束縛番号 = 束縛番号::new(0);

const 宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(深度の束縛番号, vk::DescriptorType::SAMPLED_IMAGE, vk::ShaderStageFlags::FRAGMENT)]);

pub(super) struct 深度を読むディスクリプタ {
    レイアウト: 宣言から作ったセットレイアウト<1>,
    pool: vk::DescriptorPool,
    セット一覧: [宣言から割り当てたセット<1>; 進行中フレーム数],
}

impl 深度を読むディスクリプタ {
    /// 途中で失敗したら、それまでに作ったハンドルを逆順に片付けてからエラーを返す。
    pub(super) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        let レイアウト = 宣言.try_セットレイアウトを確保する(device)?;
        let セット数 = u32::try_from(進行中フレーム数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"));
        let 内訳 = 宣言.プールの内訳(セット数);
        let プール情報 = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&内訳);
        // 安全性: deviceは生成済みで有効。
        let pool = match unsafe { device.create_descriptor_pool(&プール情報, None) } {
            Ok(pool) => pool,
            Err(誤り) => {
                レイアウト.破棄する(device);
                return Err(誤り.into());
            }
        };
        match レイアウト.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(セット一覧) => Ok(Self { レイアウト, pool, セット一覧 }),
            Err(誤り) => {
                // 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                レイアウト.破棄する(device);
                Err(誤り)
            }
        }
    }

    pub(super) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.レイアウト.レイアウトのハンドル()
    }

    pub(super) fn セット(&self, スロット: フレームスロット添字) -> vk::DescriptorSet {
        self.セット一覧[スロット.配列添字()].セットのハンドル()
    }

    /// そのスロットのセットへ、このフレームの深度画像を結び直す。
    /// 前提: 呼び出し元はこのスロットのフェンス待機を済ませている(このセットを読むGPU作業が完了している)。
    pub(super) fn 深度を結び直す(&self, device: &ash::Device, スロット: フレームスロット添字, 深度ビュー: vk::ImageView) {
        self.セット一覧[スロット.配列添字()].書き込み先(device).並びの位置ごとに結ぶ([結ぶ現物::サンプラー無しの画像 {
            ビュー: 深度ビュー,
            レイアウト: vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL,
        }]);
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: poolの破棄がセットの解放を暗黙に行う。poolはSelfが唯一の所有者であり、破棄時点でGPU側の使用が完了している。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
        self.レイアウト.破棄する(device);
    }
}
