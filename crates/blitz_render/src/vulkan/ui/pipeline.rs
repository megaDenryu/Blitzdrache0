//! @explain @purpose 開発用UIのグラフィックスパイプライン(判断33)。深度なし・premultiplied alpha
//! ブレンド・動的ビューポート/シザー。シェーダーモジュールの生成・破棄はここで行い、
//! 固定機能ステートの組み立ては`assemble`に委ねる(既存パイプライン様式と対にする)。

#[path = "pipeline/assemble.rs"]
mod assemble;
#[path = "pipeline/finish.rs"]
mod finish;
#[path = "pipeline/頂点入力.rs"]
mod 頂点入力;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(crate) struct UIパイプライン {
    pub(crate) handle: vk::Pipeline,
    pub(crate) layout: vk::PipelineLayout,
}

impl UIパイプライン {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, ディスクリプタlayout: vk::DescriptorSetLayout, シェーダー: &シェーダー) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 頂点モジュール = 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード())?;
        let 画素段モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
            Ok(モジュール) => モジュール,
            Err(エラー) => {
                // @safety 安全性: 頂点モジュールはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_shader_module(頂点モジュール, None) };
                return Err(エラー);
            }
        };

        let 結果 = Self::try_fromシェーダーモジュール(device, カラー形式, ディスクリプタlayout, 頂点モジュール, 画素段モジュール);

        // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
        unsafe {
            device.destroy_shader_module(頂点モジュール, None);
            device.destroy_shader_module(画素段モジュール, None);
        }
        結果
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: handle・layoutはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            device.destroy_pipeline(self.handle, None);
            device.destroy_pipeline_layout(self.layout, None);
        }
    }
}
