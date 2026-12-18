//! @explain @purpose @coupled 材質を読む描画族(シーン・シャドウ・深度プリパス)のパイプライン本体を作る係。確保係と1組のシェーダーを
//! コンストラクタ注入で保持し、描画先の形式とレイアウトだけを受け取ってVkPipelineを1本返す。
//!
//! レイアウトを返さないのは、この族ではレイアウトを台帳が族ごとに1つ持ち、パイプラインはそれを借りるだけだからである
//! (参照: `vulkan::パイプライン台帳::layouts`)。布や粒子のように自分のレイアウトを持つパイプラインは、この係を通らない。
//!
//! シェーダーを借りて持つのは、シェーダーの差し替えが「新しいシェーダーで作った係から表を作り直す」形になるためであり、
//! この係の寿命は1回の構築の間だけである。

use ash::vk;

use super::色パスの描画先def::{色パスの描画先, 色パスの添付};
use super::色パスの深度状態def::色パスの深度状態;
use super::{create, depth_prepass_pipeline, グラフィックスパイプライン, シャドウパイプラインdef};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::シェーダーの組::シェーダー;

pub(crate) struct 材質描画族のパイプラインの生成係<'借用> {
    確保係: &'借用 GPU資源の確保係<'借用>,
    シェーダー: &'借用 シェーダー,
}

impl<'借用> 材質描画族のパイプラインの生成係<'借用> {
    pub(crate) const fn new(確保係: &'借用 GPU資源の確保係<'借用>, シェーダー: &'借用 シェーダー) -> Self {
        Self { 確保係, シェーダー }
    }

    pub(crate) fn try_シーンのパイプラインを生成する(
        &self,
        カラー形式: vk::Format,
        深度形式: vk::Format,
        標本数: vk::SampleCountFlags,
        layout: vk::PipelineLayout,
        深度状態: 色パスの深度状態,
    ) -> Result<vk::Pipeline, レンダラーError> {
        let 描画先 = 色パスの描画先::new(色パスの添付::色と動きベクトル, カラー形式, 深度形式, 標本数);
        create::try_グラフィックスパイプラインを生成する(self.確保係, 描画先, layout, self.シェーダー, グラフィックスパイプライン::頂点属性選択::全属性, 深度状態)
    }

    /// @explain @coupled 深度プリパスのパイプライン。色パスと同じレイアウトと同じ`シェーダー`を使い、頂点段だけを使う。
    pub(crate) fn try_深度プリパスのパイプラインを生成する(&self, 深度形式: vk::Format, 標本数: vk::SampleCountFlags, layout: vk::PipelineLayout) -> Result<vk::Pipeline, レンダラーError> {
        depth_prepass_pipeline::try_深度プリパスのパイプラインを生成する(self.確保係, 深度形式, 標本数, layout, self.シェーダー)
    }

    pub(crate) fn try_シャドウのパイプラインを生成する(&self, 深度形式: vk::Format, 標本数: vk::SampleCountFlags, layout: vk::PipelineLayout) -> Result<vk::Pipeline, レンダラーError> {
        シャドウパイプラインdef::try_シャドウパイプラインを生成する(self.確保係, 深度形式, 標本数, layout, self.シェーダー)
    }
}
