//! @explain スキニング用ディスクリプタ: ストレージバッファ4本(binding0=レスト頂点・1=スキン属性・
//! 2=スキン行列・3=スキン済み頂点)のlayoutと、行列バッファだけが異なる2セット(進行中フレーム分)。
//! セットへのバッファ書き込みは`write`にある。

#[path = "descriptor/write.rs"]
mod write;

use ash::vk;

use super::buffers::スキニングバッファ;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};

const 束縛数: u32 = 4;
const 計算段: vk::ShaderStageFlags = vk::ShaderStageFlags::COMPUTE;
const 記憶: vk::DescriptorType = vk::DescriptorType::STORAGE_BUFFER;

/// @contract 束縛の列。レスト頂点・スキン属性・スキン行列・スキン済み頂点の順である。
pub(super) const 束縛の宣言: 宣言した束縛List<4> = 宣言した束縛List::new([(束縛番号::new(0), 記憶, 計算段), (束縛番号::new(1), 記憶, 計算段), (束縛番号::new(2), 記憶, 計算段), (束縛番号::new(3), 記憶, 計算段)]);

pub(super) struct スキニングディスクリプタ {
    layout: 宣言から作ったセットレイアウト<4>,
    pool: vk::DescriptorPool,
    set一覧: [宣言から割り当てたセット<4>; 進行中フレーム数],
}

impl スキニングディスクリプタ {
    /// @explain パイプラインレイアウトの宣言へ渡す境界。
    pub(super) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    /// @explain パイプラインへの束縛へ渡す境界。
    pub(super) fn セットのハンドル(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.set一覧[フレーム添字.配列添字()].セットのハンドル()
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: poolはこの構造体が唯一の所有者であり、その破棄がsetの解放を暗黙に行う。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
        self.layout.破棄する(device);
    }
}

impl スキニングディスクリプタ {
    pub(super) fn try_new(device: &ash::Device, バッファ: &スキニングバッファ) -> Result<Self, レンダラーError> {
        let layout = 束縛の宣言.try_セットレイアウトを確保する(device)?;

        let セット数 = u32::try_from(進行中フレーム数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"));
        let pool_size = vk::DescriptorPoolSize::default().ty(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(束縛数 * セット数);
        let pool_size一覧 = [pool_size];
        let pool_info = vk::DescriptorPoolCreateInfo::default().max_sets(セット数).pool_sizes(&pool_size一覧);
        // @safety 安全性: deviceは生成済みで有効。失敗時はlayoutを片付ける。
        let pool = match unsafe { device.create_descriptor_pool(&pool_info, None) } {
            Ok(pool) => pool,
            Err(エラー) => {
                layout.破棄する(device);
                return Err(エラー.into());
            }
        };

        let set一覧 = match layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                layout.破棄する(device);
                return Err(エラー);
            }
        };

        let ディスクリプタ = Self { layout, pool, set一覧 };
        for フレーム添字 in フレームスロット添字::全スロット() {
            write::書く(device, &ディスクリプタ.set一覧[フレーム添字.配列添字()], バッファ, フレーム添字);
        }
        Ok(ディスクリプタ)
    }
}
