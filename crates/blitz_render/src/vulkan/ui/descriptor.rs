//! UIテクスチャを読むディスクリプタセットのレイアウトと、そのセットを配るプールと、セットへ結ぶ補間ごとのサンプラーを所有する資源型。
//! レイアウトの宣言はbinding0=combined image sampler(FRAGMENT)の1本だけである。
//!
//! 3つを1つの型にするのは、プールがこのレイアウトのセットだけを配り、サンプラーがこのセットへだけ結ばれるためであり、寿命も所有者も同じだからである。
//! セット1枚ぶんの割り当てと書き込みと解放は`set`にある。呼ばれるのが台帳への登録と削除のたびであり、
//! レイアウトとプールを確保する局面(生成時の1回)と呼び出し頻度が違うためである。
//!
//! 注意: プールの容量上限は開発用UI専用の実用的な仮定(フォントアトラス+少数のアイコン)であり、超過時は割り当てがVulkanのエラーとして表面化する(型付きエラーで伝播、無言の破綻はしない)。
//! 作り直しと削除で外したテクスチャのセットは、破棄待ちを終えるまで解放しないため、その間はこの上限の枠を使い続ける。
//!
//! 注意: `Drop`を持たない。破棄の順番はUIテクスチャ台帳が決める。

#[path = "descriptor/set.rs"]
mod set;
#[path = "descriptor/補間ごとのサンプラーdef.rs"]
mod 補間ごとのサンプラーdef;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言した束縛List, 束縛番号};
use 補間ごとのサンプラーdef::補間ごとのサンプラー;

/// 束縛の列。UIテクスチャ1枚を読むcombined image samplerが1本だけである。
pub(super) const 束縛の宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(束縛番号::new(0), vk::DescriptorType::COMBINED_IMAGE_SAMPLER, vk::ShaderStageFlags::FRAGMENT)]);

/// 同時に保持できるUIテクスチャ数の上限。
pub(crate) const 最大テクスチャ数: u32 = 32;

pub(crate) struct UIテクスチャのディスクリプタ資源 {
    layout: 宣言から作ったセットレイアウト<1>,
    pool: vk::DescriptorPool,
    サンプラー: 補間ごとのサンプラー,
}

impl UIテクスチャのディスクリプタ資源 {
    pub(crate) fn try_確保する(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let サンプラー = 補間ごとのサンプラー::try_確保する(確保係)?;
        let layout = match 束縛の宣言.try_セットレイアウトを確保する(device) {
            Ok(layout) => layout,
            Err(エラー) => {
                サンプラー.破棄する(device);
                return Err(エラー);
            }
        };
        match try_uiテクスチャのディスクリプタプールを作る(device) {
            Ok(pool) => Ok(Self { layout, pool, サンプラー }),
            Err(エラー) => {
                layout.破棄する(device);
                サンプラー.破棄する(device);
                Err(エラー)
            }
        }
    }

    /// UIパイプラインの宣言へ渡す境界。
    pub(crate) fn レイアウトのハンドル(&self) -> vk::DescriptorSetLayout {
        self.layout.レイアウトのハンドル()
    }

    /// セットの割り当てと解放へ渡す境界。プールのハンドルはこの型の外へ出さない。
    const fn プールのハンドル(&self) -> vk::DescriptorPool {
        self.pool
    }

    /// セットの割り当ての起点。割り当てはこのレイアウトからしか始められない。
    const fn セットレイアウト(&self) -> &宣言から作ったセットレイアウト<1> {
        &self.layout
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    /// 注意: プールの破棄が残存セットの解放を暗黙に行う。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: poolはSelfが唯一の所有者である。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
        self.layout.破棄する(device);
        self.サンプラー.破棄する(device);
    }
}

fn try_uiテクスチャのディスクリプタプールを作る(device: &ash::Device) -> Result<vk::DescriptorPool, レンダラーError> {
    let プールサイズ一覧 = 束縛の宣言.プールの内訳(最大テクスチャ数);
    let create_info = vk::DescriptorPoolCreateInfo::default()
        .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
        .max_sets(最大テクスチャ数)
        .pool_sizes(&プールサイズ一覧);
    // 安全性: deviceは生成済みで有効。
    Ok(unsafe { device.create_descriptor_pool(&create_info, None)? })
}
