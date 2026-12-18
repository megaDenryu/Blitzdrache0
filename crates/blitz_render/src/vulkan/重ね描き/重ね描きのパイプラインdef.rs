//! @explain 重ね描きの線と三角形の2本のグラフィックスパイプラインと、2本が共有するパイプラインレイアウト。
//! 2本は描き方(線か三角形か)だけが違い、シェーダー・頂点形式・プッシュ定数・ディスクリプタは同じである。
//! 深度の比較は画素段が行うため、深度の添付を持たず、深度の検査もしない。色は透過で重ね、不透明度255で下の絵を完全に覆う。
//! 呼ばれるのはレンダラー生成時の1回だけであり、途中で失敗したら作ったものをその場で片付ける。1本ぶんの固定機能の組み立ては`固定機能の組み立て`にある。

#[path = "重ね描きのパイプラインdef/固定機能の組み立て.rs"]
mod 固定機能の組み立て;

use ash::vk;

use super::重ね描きのプッシュ定数def::プッシュ定数のバイト長;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(super) struct 重ね描きのパイプライン {
    pub(super) 線: vk::Pipeline,
    pub(super) 三角形: vk::Pipeline,
    pub(super) layout: vk::PipelineLayout,
}

impl 重ね描きのパイプライン {
    pub(super) fn try_new(確保係: &GPU資源の確保係<'_>, 色形式: vk::Format, 深度のレイアウト: vk::DescriptorSetLayout, シェーダー: &シェーダー) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let layout = try_レイアウトを作る(device, 深度のレイアウト)?;
        let 頂点モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード()) {
            Ok(値) => 値,
            Err(エラー) => {
                // @safety 安全性: layoutはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_pipeline_layout(layout, None) };
                return Err(エラー);
            }
        };
        let 画素段モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
            Ok(値) => 値,
            Err(エラー) => {
                // @safety 安全性: 頂点モジュールとlayoutはこのスコープの唯一の所有者で、以降使用しない。
                unsafe {
                    device.destroy_shader_module(頂点モジュール, None);
                    device.destroy_pipeline_layout(layout, None);
                }
                return Err(エラー);
            }
        };
        let モジュール = [頂点モジュール, 画素段モジュール];
        let 結果 = try_パイプラインの組を作る(device, 色形式, layout, モジュール);
        // @safety 安全性: モジュールはパイプライン生成呼び出しの間だけ必要で、生成後は破棄してよい。
        unsafe {
            device.destroy_shader_module(頂点モジュール, None);
            device.destroy_shader_module(画素段モジュール, None);
        }
        match 結果 {
            Ok([線, 三角形]) => Ok(Self { 線, 三角形, layout }),
            Err(エラー) => {
                // @safety 安全性: パイプラインの生成に失敗したため、layoutを参照するパイプラインは存在しない。
                unsafe { device.destroy_pipeline_layout(layout, None) };
                Err(エラー)
            }
        }
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 3つのハンドルはSelfが唯一の所有者であり、GPU側の使用は完了している。
        unsafe {
            device.destroy_pipeline(self.線, None);
            device.destroy_pipeline(self.三角形, None);
            device.destroy_pipeline_layout(self.layout, None);
        }
    }
}

fn try_レイアウトを作る(device: &ash::Device, 深度のレイアウト: vk::DescriptorSetLayout) -> Result<vk::PipelineLayout, レンダラーError> {
    let バイト長 = u32::try_from(プッシュ定数のバイト長).unwrap_or_else(|_| panic!("重ね描きのプッシュ定数のバイト長がu32に収まらない"));
    let 範囲一覧 = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT).offset(0).size(バイト長)];
    let セットのレイアウト一覧 = [深度のレイアウト];
    let 情報 = vk::PipelineLayoutCreateInfo::default().set_layouts(&セットのレイアウト一覧).push_constant_ranges(&範囲一覧);
    // @safety 安全性: deviceは生成済みで有効。情報は本関数内で構築した値のみを参照する。
    Ok(unsafe { device.create_pipeline_layout(&情報, None)? })
}

/// @explain @contract 線と三角形の順に2本を作る。どちらかが失敗したら、作れた方を片付けてからエラーを返す。
fn try_パイプラインの組を作る(device: &ash::Device, 色形式: vk::Format, layout: vk::PipelineLayout, モジュール: [vk::ShaderModule; 2]) -> Result<[vk::Pipeline; 2], レンダラーError> {
    let 線 = 固定機能の組み立て::try_描き方を決めて作る(device, 色形式, layout, モジュール, vk::PrimitiveTopology::LINE_LIST)?;
    match 固定機能の組み立て::try_描き方を決めて作る(device, 色形式, layout, モジュール, vk::PrimitiveTopology::TRIANGLE_LIST) {
        Ok(三角形) => Ok([線, 三角形]),
        Err(エラー) => {
            // @safety 安全性: 線のパイプラインはこのスコープの唯一の所有者で、以降使用しない。
            unsafe { device.destroy_pipeline(線, None) };
            Err(エラー)
        }
    }
}
