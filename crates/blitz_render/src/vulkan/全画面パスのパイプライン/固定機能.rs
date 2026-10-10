//! 全画面三角形パイプラインの固定機能ステート・パイプラインレイアウト・VkPipelineの構築。
//! 前提: シェーダーモジュールの生存期間は呼び出し元(`全画面パスのパイプライン`)が持ち、ここでは受け取ったモジュールを参照するだけで破棄しない。

use ash::vk;

use super::全画面パスのパイプライン;
use crate::error::レンダラーError;

impl 全画面パスのパイプライン {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn try_fromシェーダーモジュール(
        device: &ash::Device,
        カラー形式: vk::Format,
        ディスクリプタlayout: vk::DescriptorSetLayout,
        頂点モジュール: vk::ShaderModule,
        頂点エントリ名: &std::ffi::CStr,
        画素段モジュール: vk::ShaderModule,
        画素段エントリ名: &std::ffi::CStr,
        プッシュ定数バイト数: u32,
    ) -> Result<Self, レンダラーError> {
        let ステージ一覧 = [
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(頂点モジュール).name(頂点エントリ名),
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(画素段モジュール).name(画素段エントリ名),
        ];
        let 頂点入力state = vk::PipelineVertexInputStateCreateInfo::default();
        let 入力アセンブリstate = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let ビューポートstate = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let ラスタライズstate = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).cull_mode(vk::CullModeFlags::NONE).line_width(1.0);
        let マルチサンプルstate = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let カラーブレンドアタッチメント一覧 = [vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA)];
        let カラーブレンドstate = vk::PipelineColorBlendStateCreateInfo::default().attachments(&カラーブレンドアタッチメント一覧);
        let 動的state一覧 = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let 動的state = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&動的state一覧);

        // プッシュ定数0バイトの範囲は無効のため、使わないパス(光のにじみ抽出)では範囲自体を空にする。
        let プッシュ定数範囲一覧 = if プッシュ定数バイト数 > 0 {
            vec![vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::FRAGMENT).offset(0).size(プッシュ定数バイト数)]
        } else {
            Vec::new()
        };
        let layout一覧 = [ディスクリプタlayout];
        let layout_info = vk::PipelineLayoutCreateInfo::default().set_layouts(&layout一覧).push_constant_ranges(&プッシュ定数範囲一覧);
        // 安全性: deviceは生成済みで有効。layout_infoは本関数内で構築した値のみを参照する。
        let layout = unsafe { device.create_pipeline_layout(&layout_info, None)? };

        let カラー形式一覧 = [カラー形式];
        let mut rendering情報 = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&カラー形式一覧);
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
        // 安全性: 各stateは本関数内で構築した値のみを参照し、deviceは生成済みで有効。
        let 生成結果 = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[create_info], None) };
        Self::try_生成結果から取り出す(device, layout, 生成結果)
    }
}
