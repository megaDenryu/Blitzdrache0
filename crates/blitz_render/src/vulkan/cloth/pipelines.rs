//! @explain @coupled 布シミュのコンピュートパイプライン13本(判断54)。全本が同じディスクリプタレイアウトと、拘束の区間の3ワード(開始・本数・乗数の開始)を運ぶ
//! プッシュ定数の範囲を持つパイプラインレイアウトを共有する(プッシュ定数を読むのは拘束と曲げ拘束と目標拘束と目標の確定の工程である)。
//! 13本のパイプラインは`布の工程`ごとに持ち、作る順と破棄する順は`布の工程::全部`の並びである。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::frame::布の工程のパイプライン;
use crate::布シェーダーdef::{布の工程, 布の工程ごとの値, 布シェーダー};

/// @explain @coupled 拘束の区間(開始・本数・乗数の開始)をプッシュ定数で運ぶバイト数。距離拘束と目標拘束のシェーダーは先頭の2語だけを読む。
pub(super) const プッシュ定数のバイト数: u32 = 12;

pub(super) struct 布パイプライン群 {
    レイアウト: vk::PipelineLayout,
    工程ごと: 布の工程ごとの値<vk::Pipeline>,
}

impl 布パイプライン群 {
    /// @explain フレームの命令を積む工程が読む、ハンドルのコピー。
    pub(super) fn to描画入力(&self) -> 布の工程のパイプライン {
        布の工程のパイプライン::from生成済みのハンドル(self.レイアウト, self.工程ごと)
    }

    /// @contract 前提: 破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、以降使用しない。
        unsafe {
            for &handle in self.工程ごと.iter各工程() {
                device.destroy_pipeline(handle, None);
            }
            device.destroy_pipeline_layout(self.レイアウト, None);
        }
    }
}

pub(super) fn try_布パイプライン群を生成する(
    確保係: &GPU資源の確保係<'_>, ディスクリプタレイアウト: vk::DescriptorSetLayout, シェーダー: &布シェーダー
) -> Result<布パイプライン群, レンダラーError> {
    let device = 確保係.論理デバイス();
    let ディスクリプタレイアウト一覧 = [ディスクリプタレイアウト];
    let プッシュ定数 = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::COMPUTE).offset(0).size(プッシュ定数のバイト数)];
    let レイアウト情報 = vk::PipelineLayoutCreateInfo::default().set_layouts(&ディスクリプタレイアウト一覧).push_constant_ranges(&プッシュ定数);
    // @safety 安全性: deviceは生成済みで有効。レイアウト情報は本関数内で構築した値のみを参照する。
    let レイアウト = unsafe { device.create_pipeline_layout(&レイアウト情報, None)? };

    // @explain 生成済みは途中で失敗したときに片付けるハンドルであり、工程の並び(`布の工程::全部`)の順に積む。
    let mut 生成済み: Vec<vk::Pipeline> = Vec::with_capacity(布の工程::全部.len());
    let 結果 = 布の工程ごとの値::try_from各工程(|工程| -> Result<vk::Pipeline, レンダラーError> {
        let handle = 確保係.try_コンピュートパイプラインを生成する(レイアウト, シェーダー.工程.工程の(工程).コード(), 工程.エントリ名())?;
        生成済み.push(handle);
        Ok(handle)
    });
    match 結果 {
        Ok(工程ごと) => Ok(布パイプライン群 { レイアウト, 工程ごと }),
        Err(エラー) => {
            // @safety 安全性: 生成済みパイプラインとレイアウトはこのスコープの唯一の所有者で、以降使用しない。
            unsafe {
                for &handle in &生成済み {
                    device.destroy_pipeline(handle, None);
                }
                device.destroy_pipeline_layout(レイアウト, None);
            }
            Err(エラー)
        }
    }
}
