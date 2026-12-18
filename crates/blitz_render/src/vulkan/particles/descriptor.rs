//! @explain @purpose @see @contract 粒子ディスクリプタ: コンピュートパイプライン・粒子描画パイプラインの両方が
//! この1レイアウトを共有する(binding0=ビュー定数、binding3=粒子ストレージバッファ)。
//! レイアウトは全視点で共有し、セットは視点ごとに`粒子の視点ごとのセット`として持つ。セットが結ぶビュー定数が視点ごとのシェーダー定数だからである。
//! 粒子の更新は1フレームに1回だけ走り、そのフレームで先頭に描く視点のセットを束縛する。更新はビュー定数を読まないため、どの視点のセットでも結果は同じである。
//! 参照: `_doc/設計/レンダーグラフ.md`「GPU粒子トイ」。

#[path = "descriptor/layout.rs"]
mod layout;
#[path = "descriptor/pool.rs"]
mod pool;
#[path = "descriptor/set.rs"]
mod set;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット};
use crate::vulkan::sync::{フレームスロット添字, 進行中フレーム数};
use crate::vulkan::uniform::フレームシェーダー定数;

pub(crate) struct 粒子ディスクリプタ {
    layout: 宣言から作ったセットレイアウト<2>,
}

/// @explain 1つの視点の、進行中フレームスロットごとの粒子のセットと、それを割り当てたプール。
pub(crate) struct 粒子の視点ごとのセット {
    pool: vk::DescriptorPool,
    set一覧: [宣言から割り当てたセット<2>; 進行中フレーム数],
}

impl 粒子ディスクリプタ {
    pub(crate) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        Ok(Self { layout: layout::try_生成する(device)? })
    }

    /// @explain 1つの視点のセットを割り当て、粒子バッファとその視点のビュー定数を結ぶ。
    pub(crate) fn try_視点ごとのセットを作る(&self, device: &ash::Device, 粒子バッファ: vk::Buffer, シェーダー定数: &フレームシェーダー定数) -> Result<粒子の視点ごとのセット, レンダラーError> {
        let pool = pool::try_粒子のディスクリプタプールを生成する(device)?;
        let set一覧 = match self.layout.try_進行中フレームスロットごとのセットを割り当てる(device, pool) {
            Ok(set一覧) => set一覧,
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_descriptor_pool(pool, None) };
                return Err(エラー);
            }
        };
        for フレーム添字 in フレームスロット添字::全スロット() {
            set::書き込む(device, &set一覧[フレーム添字.配列添字()], 粒子バッファ, シェーダー定数.ビュー定数のバッファ(フレーム添字));
        }
        Ok(粒子の視点ごとのセット { pool, set一覧 })
    }

    pub(crate) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    /// @contract 注意: このレイアウトから割り当てた全視点のセットを先に破棄する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        self.layout.破棄する(device);
    }
}

impl 粒子の視点ごとのセット {
    pub(crate) fn set(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.set一覧[フレーム添字.配列添字()].セットのハンドル()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: poolの破棄がsetの解放を暗黙に行う。poolはSelfが唯一の所有者であり、
        // 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}
