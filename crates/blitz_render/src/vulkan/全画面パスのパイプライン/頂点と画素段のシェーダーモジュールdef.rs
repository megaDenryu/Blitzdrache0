//! @explain @purpose @contract 全画面パスのパイプラインを作る間だけ生きる、頂点と画素段の2つのシェーダーモジュール。
//! 2つ目の生成に失敗したら1つ目をその場で破棄し、作れた組はパイプラインの生成の後に呼び出し元が`破棄する`で手放す。
//! 組にするのは、生成と失敗時の後始末と破棄の手順を、パイプラインの組み立て方ごとに書き直さないためである。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(super) struct 頂点と画素段のシェーダーモジュール {
    頂点: vk::ShaderModule,
    画素段: vk::ShaderModule,
}

impl 頂点と画素段のシェーダーモジュール {
    pub(super) fn try_fromシェーダー(確保係: &GPU資源の確保係<'_>, シェーダー: &シェーダー) -> Result<Self, レンダラーError> {
        let 頂点 = 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード())?;
        match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
            Ok(画素段) => Ok(Self { 頂点, 画素段 }),
            Err(エラー) => {
                // @safety 安全性: 頂点モジュールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { 確保係.論理デバイス().destroy_shader_module(頂点, None) };
                Err(エラー)
            }
        }
    }

    pub(super) const fn 頂点(&self) -> vk::ShaderModule {
        self.頂点
    }

    pub(super) const fn 画素段(&self) -> vk::ShaderModule {
        self.画素段
    }

    /// @contract 前提: モジュールはパイプラインの生成の呼び出しの間だけ要り、生成の後(成否によらず)に呼ばれる。
    pub(super) fn 破棄する(self, device: &ash::Device) {
        // @safety 安全性: 2つのモジュールはSelfが唯一の所有者であり、パイプラインの生成は前提のとおり済んでいる。
        unsafe {
            device.destroy_shader_module(self.頂点, None);
            device.destroy_shader_module(self.画素段, None);
        }
    }
}
