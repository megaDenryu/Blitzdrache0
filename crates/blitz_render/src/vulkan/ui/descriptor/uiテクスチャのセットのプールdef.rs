//! @explain @purpose @external @coupled UIテクスチャのセットを配るディスクリプタプール1つと、そのプールが今配っているセットの数の組。
//! 数を持つのは、割り当てる前に空きがあるかを答え、割り当てを失敗させずに次のプールへ回すためである。
//! このプールが配るのは同じレイアウト(combined image sampler 1本)のセットだけであり、Vulkanの仕様は、
//! どのセットも同じ数の記述子を使うプールでは断片化で割り当てを失敗させないと定める。そのため、配っている数が上限より少なければ割り当ては通る。
//!
//! 注意: `Drop`を持たない。破棄の順番はUIテクスチャのディスクリプタ資源が決める。

use ash::vk;

use super::束縛の宣言;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット};

/// @explain プール1つが配れるセットの数。使い切ったら次のプールを足すため、これは全体の上限ではない。
const プール1つが配るセットの数: u32 = 128;

pub(super) struct UIテクスチャのセットのプール {
    pool: vk::DescriptorPool,
    配っているセットの数: u32, // 割り当てて、まだ返されていないセットの数。プール1つが配るセットの数を超えない
}

impl UIテクスチャのセットのプール {
    pub(super) fn try_new(device: &ash::Device) -> Result<Self, レンダラーError> {
        let プールの内訳 = 束縛の宣言.プールの内訳(プール1つが配るセットの数);
        let create_info = vk::DescriptorPoolCreateInfo::default()
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
            .max_sets(プール1つが配るセットの数)
            .pool_sizes(&プールの内訳);
        // @safety 安全性: deviceは生成済みで有効。create_infoは本メソッド内で構築した値のみを参照する。
        let pool = unsafe { device.create_descriptor_pool(&create_info, None)? };
        Ok(Self { pool, 配っているセットの数: 0 })
    }

    pub(super) fn 空きがあるか(&self) -> bool {
        self.配っているセットの数 < プール1つが配るセットの数
    }

    /// @contract 前提: `空きがあるか`が真である。
    pub(super) fn try_セットを割り当てる(&mut self, device: &ash::Device, レイアウト: &宣言から作ったセットレイアウト<1>) -> Result<宣言から割り当てたセット<1>, レンダラーError> {
        assert!(self.空きがあるか(), "空きの無いUIテクスチャのプールからセットを割り当てようとした");
        let 一覧 = レイアウト.try_プールからセットを割り当てる(device, self.pool, 1)?;
        let Some(セット) = 一覧.into_iter().next() else {
            panic!("要求した1つのUIテクスチャのセットが返らなかった");
        };
        self.配っているセットの数 += 1;
        Ok(セット)
    }

    /// @contract 前提: `セット`はこのプールから割り当てたもので、GPU側の使用が完了している。
    pub(super) fn セットを返す(&mut self, device: &ash::Device, セット: vk::DescriptorSet) {
        let Some(残り) = self.配っているセットの数.checked_sub(1) else {
            panic!("配っているセットが無いUIテクスチャのプールへセットを返した");
        };
        // @safety 安全性: セットはこのプールから割当済みで、プールはFREE_DESCRIPTOR_SETフラグ付きで生成済みである。
        unsafe {
            let _ = device.free_descriptor_sets(self.pool, &[セット]);
        }
        self.配っているセットの数 = 残り;
    }

    /// @contract 前提: このプールから割り当てたセットを読む描画がGPUで完了している。
    /// 注意: プールの破棄が残存セットの解放を暗黙に行う。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: poolはSelfが唯一の所有者である。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}
