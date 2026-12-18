//! @explain @contract @external カラー添付を2枚か3枚持つ全画面三角形パイプラインの固定機能ステートとパイプラインレイアウトの構築。
//! 受け取るのはセットレイアウトと2つのシェーダーモジュールと履歴の組の種類、返すのはパイプラインとそのレイアウトの組である。
//!
//! 前提: シェーダーモジュールの生存期間は呼び出し元(`pipeline`)が持ち、ここでは受け取ったモジュールを参照するだけで破棄しない。
//!
//! 注意: どの添付の混合状態も同一にする。`independentBlend`機能を有効にしていないため、Vulkanが同一を要求する。
//! どれも混合なしの全成分書き込みであるため、同じ1つの状態を添付の枚数ぶん並べる。
//!
//! 注意: 添付の形式の並び(`時間再構成の履歴の組Kind::カラー添付の形式list`)は、パスが束ねる並び(第0が高ダイナミックレンジの中間画像・第1が履歴の書き込み側の色と奥行き・覆いの割合つきの組だけ第2が履歴の書き込み側の覆いの割合)と一致させる。
//! 食い違うとdynamic renderingの互換性検査がパスの命令を積む工程で落ちる。

use ash::vk;

use super::super::setting::即時定数バイト数;
use super::super::履歴の組def::時間再構成の履歴の組Kind;
use crate::error::レンダラーError;
use crate::vulkan::全画面パスのパイプライン::全画面パスのパイプライン;

impl 全画面パスのパイプライン {
    /// @explain 時間再構成が高ダイナミックレンジの中間画像と履歴の書き側の組(色と奥行き・覆いの割合つきの組だけ覆いの割合)へ同時に書くための全画面パスのパイプラインを組み立てる。
    pub(super) fn try_from履歴の組とシェーダーモジュール(
        device: &ash::Device,
        セットレイアウト: vk::DescriptorSetLayout,
        頂点モジュール: vk::ShaderModule,
        画素段モジュール: vk::ShaderModule,
        履歴の組: 時間再構成の履歴の組Kind,
    ) -> Result<Self, レンダラーError> {
        let layout = try_時間再構成のパイプラインレイアウトを作る(device, セットレイアウト)?;
        let ステージ一覧 = [
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(頂点モジュール).name(c"vertexMain"),
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(画素段モジュール).name(c"fragmentMain"),
        ];
        let 頂点入力state = vk::PipelineVertexInputStateCreateInfo::default();
        let 入力アセンブリstate = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let ビューポートstate = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let ラスタライズstate = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).cull_mode(vk::CullModeFlags::NONE).line_width(1.0);
        let マルチサンプルstate = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let 添付の混合 = vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA);
        let カラー形式一覧 = 履歴の組.カラー添付の形式list();
        let 混合の並び = vec![添付の混合; カラー形式一覧.len()];
        let カラーブレンドstate = vk::PipelineColorBlendStateCreateInfo::default().attachments(&混合の並び);
        let 動的state一覧 = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let 動的state = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&動的state一覧);
        let mut rendering情報 = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(カラー形式一覧);
        let create_info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&ステージ一覧)
            .vertex_input_state(&頂点入力state)
            .input_assembly_state(&入力アセンブリstate)
            .viewport_state(&ビューポートstate)
            .rasterization_state(&ラスタライズstate)
            .multisample_state(&マルチサンプルstate)
            .color_blend_state(&カラーブレンドstate)
            .dynamic_state(&動的state)
            .layout(layout)
            .push_next(&mut rendering情報);
        // @safety 安全性: 各stateは本関数内で構築した値のみを参照し、deviceは生成済みで有効。
        let 生成結果 = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[create_info], None) };
        Self::try_生成結果から取り出す(device, layout, 生成結果)
    }
}

fn try_時間再構成のパイプラインレイアウトを作る(device: &ash::Device, セットレイアウト: vk::DescriptorSetLayout) -> Result<vk::PipelineLayout, レンダラーError> {
    let 範囲一覧 = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::FRAGMENT).offset(0).size(即時定数バイト数)];
    let セット一覧 = [セットレイアウト];
    let 生成情報 = vk::PipelineLayoutCreateInfo::default().set_layouts(&セット一覧).push_constant_ranges(&範囲一覧);
    // @safety 安全性: deviceは生成済みで有効。生成情報は本関数内で構築した値のみを参照する。
    Ok(unsafe { device.create_pipeline_layout(&生成情報, None)? })
}
