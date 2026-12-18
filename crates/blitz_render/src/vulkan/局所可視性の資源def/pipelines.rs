//! @explain @purpose 局所可視性補正の1つの変種の2本のコンピュートパイプラインとそのレイアウト。変種を映し方ごとに並べるのは`映し方ごとのパイプラインdef`である。
//!
//! セットレイアウトも即時定数の並びも2本で共有する。遮蔽の標本化とぼかしが同じ射影と同じ寸法を読むためであり、
//! 片方だけ別の並びにすると、同じ画面を別の射影で解釈した2枚が重なる。

use ash::vk;

use super::setting::即時定数バイト数;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::特殊化定数def::特殊化定数List;
use crate::コンピュートシェーダーdef::コンピュートシェーダー;
use crate::局所可視性補正::局所可視性のシェーダー;

pub(super) struct 局所可視性のパイプライン {
    pub(super) 遮蔽の標本化: vk::Pipeline,
    pub(super) 両側ぼかし: vk::Pipeline,
    pub(super) レイアウト: vk::PipelineLayout, // 2本が共有する1つのレイアウト。セットレイアウトも即時定数の範囲も同じであるため分ける理由が無い
}

impl 局所可視性のパイプライン {
    /// @explain @purpose `特殊化定数`は2本の両方へ与える。2本とも同じ変種の値で畳むためである。
    pub(super) fn try_new(確保係: &GPU資源の確保係<'_>, セットレイアウト: vk::DescriptorSetLayout, シェーダー: &局所可視性のシェーダー, 特殊化定数: &特殊化定数List) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let レイアウト = try_局所可視性のパイプラインレイアウトを作る(device, セットレイアウト)?;
        match try_両方を作る(確保係, レイアウト, シェーダー, 特殊化定数) {
            Ok((遮蔽の標本化, 両側ぼかし)) => Ok(Self {
                遮蔽の標本化, 両側ぼかし, レイアウト
            }),
            Err(エラー) => {
                // @safety 安全性: レイアウトはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_pipeline_layout(レイアウト, None) };
                Err(エラー)
            }
        }
    }

    /// @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        unsafe {
            device.destroy_pipeline(self.両側ぼかし, None);
            device.destroy_pipeline(self.遮蔽の標本化, None);
            device.destroy_pipeline_layout(self.レイアウト, None);
        }
    }
}

fn try_両方を作る(
    確保係: &GPU資源の確保係<'_>, レイアウト: vk::PipelineLayout, シェーダー: &局所可視性のシェーダー, 特殊化定数: &特殊化定数List
) -> Result<(vk::Pipeline, vk::Pipeline), レンダラーError> {
    let device = 確保係.論理デバイス();
    let 遮蔽の標本化 = try_パイプラインを作る(確保係, レイアウト, &シェーダー.遮蔽の標本化, 特殊化定数)?;
    match try_パイプラインを作る(確保係, レイアウト, &シェーダー.両側ぼかし, 特殊化定数) {
        Ok(両側ぼかし) => Ok((遮蔽の標本化, 両側ぼかし)),
        Err(エラー) => {
            // @safety 安全性: 遮蔽の標本化はこのスコープの唯一の所有者で、以降使用しない。
            unsafe { device.destroy_pipeline(遮蔽の標本化, None) };
            Err(エラー)
        }
    }
}

fn try_パイプラインを作る(確保係: &GPU資源の確保係<'_>, レイアウト: vk::PipelineLayout, シェーダー: &コンピュートシェーダー, 特殊化定数: &特殊化定数List) -> Result<vk::Pipeline, レンダラーError> {
    確保係.try_特殊化定数付きのコンピュートパイプラインを生成する(レイアウト, シェーダー.コード(), c"computeMain", 特殊化定数)
}

fn try_局所可視性のパイプラインレイアウトを作る(device: &ash::Device, セットレイアウト: vk::DescriptorSetLayout) -> Result<vk::PipelineLayout, レンダラーError> {
    let セット一覧 = [セットレイアウト];
    let 範囲一覧 = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::COMPUTE).offset(0).size(即時定数バイト数)];
    let 生成情報 = vk::PipelineLayoutCreateInfo::default().set_layouts(&セット一覧).push_constant_ranges(&範囲一覧);
    // @safety 安全性: deviceは生成済みで有効。
    Ok(unsafe { device.create_pipeline_layout(&生成情報, None)? })
}
