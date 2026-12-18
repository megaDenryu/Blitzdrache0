//! @explain @purpose `create_graphics_pipelines`の生成結果から粒子描画パイプラインを取り出す。
//! 失敗時はlayoutの後始末(破棄)まで行う(グラフィックスパイプラインの
//! 既存`finish`と同じ様式)。

use ash::vk;

use super::粒子描画パイプライン;
use crate::error::レンダラーError;

impl 粒子描画パイプライン {
    pub(super) fn try_from生成結果(device: &ash::Device, layout: vk::PipelineLayout, 生成結果: Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>) -> Result<Self, レンダラーError> {
        match 生成結果 {
            Ok(一覧) => {
                let Some(&handle) = 一覧.first() else {
                    panic!("create_graphics_pipelinesが成功したのにパイプラインが0本だった");
                };
                Ok(Self { handle, layout })
            }
            Err((_, エラー)) => {
                // @safety 安全性: パイプライン生成に失敗したため、layoutを参照するパイプラインは存在しない。
                unsafe { device.destroy_pipeline_layout(layout, None) };
                Err(エラー.into())
            }
        }
    }
}
