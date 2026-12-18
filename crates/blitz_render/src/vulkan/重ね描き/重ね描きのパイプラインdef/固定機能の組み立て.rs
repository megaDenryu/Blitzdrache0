//! @explain @coupled 重ね描きのパイプライン1本の固定機能の組み立てと生成。受け取るのは色の形式・パイプラインレイアウト・2つのシェーダーモジュール・描き方(線か三角形か)、
//! 返すのは生成したパイプラインである。頂点形式は`重ね描きの頂点List`の16バイト(位置の実数3つと色の8ビット4つ)に合わせる。

use ash::vk;

use super::super::重ね描きの頂点list::頂点1つのバイト長;
use crate::error::レンダラーError;

const 頂点エントリ名: &std::ffi::CStr = c"vertexMain";
const 画素段エントリ名: &std::ffi::CStr = c"fragmentMain";

pub(super) fn try_描き方を決めて作る(device: &ash::Device, 色形式: vk::Format, layout: vk::PipelineLayout, モジュール: [vk::ShaderModule; 2], 描き方: vk::PrimitiveTopology) -> Result<vk::Pipeline, レンダラーError> {
    let ステージ一覧 = [
        vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(モジュール[0]).name(頂点エントリ名),
        vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(モジュール[1]).name(画素段エントリ名),
    ];
    let 刻み = u32::try_from(頂点1つのバイト長).unwrap_or_else(|_| panic!("重ね描きの頂点のバイト長がu32に収まらない"));
    let バインド記述一覧 = [vk::VertexInputBindingDescription::default().binding(0).stride(刻み).input_rate(vk::VertexInputRate::VERTEX)];
    let 属性記述一覧 = [
        vk::VertexInputAttributeDescription::default().location(0).binding(0).format(vk::Format::R32G32B32_SFLOAT).offset(0),
        vk::VertexInputAttributeDescription::default().location(1).binding(0).format(vk::Format::R8G8B8A8_UNORM).offset(12),
    ];
    let 頂点入力 = vk::PipelineVertexInputStateCreateInfo::default().vertex_binding_descriptions(&バインド記述一覧).vertex_attribute_descriptions(&属性記述一覧);
    let 入力アセンブリ = vk::PipelineInputAssemblyStateCreateInfo::default().topology(描き方);
    let ビューポート = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let ラスタライズ = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).cull_mode(vk::CullModeFlags::NONE).line_width(1.0);
    let マルチサンプル = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let ブレンド一覧 = [透過で重ねるブレンド()];
    let カラーブレンド = vk::PipelineColorBlendStateCreateInfo::default().attachments(&ブレンド一覧);
    let 深度 = vk::PipelineDepthStencilStateCreateInfo::default().depth_test_enable(false).depth_write_enable(false);
    let 動的state一覧 = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let 動的 = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&動的state一覧);
    let 色形式一覧 = [色形式];
    let mut rendering情報 = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&色形式一覧);
    let 作り方 = vk::GraphicsPipelineCreateInfo::default()
        .stages(&ステージ一覧)
        .vertex_input_state(&頂点入力)
        .input_assembly_state(&入力アセンブリ)
        .viewport_state(&ビューポート)
        .rasterization_state(&ラスタライズ)
        .multisample_state(&マルチサンプル)
        .color_blend_state(&カラーブレンド)
        .depth_stencil_state(&深度)
        .dynamic_state(&動的)
        .layout(layout)
        .push_next(&mut rendering情報);
    // @safety 安全性: 各stateは本関数内で構築した値のみを参照し、deviceとlayoutとモジュールは生成済みで有効。
    let 生成結果 = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[作り方], None) };
    match 生成結果 {
        Ok(一覧) => match 一覧.first() {
            Some(&pipeline) => Ok(pipeline),
            None => panic!("create_graphics_pipelinesが成功したのにパイプラインが0本だった"),
        },
        Err((_, エラー)) => Err(エラー.into()),
    }
}

fn 透過で重ねるブレンド() -> vk::PipelineColorBlendAttachmentState {
    vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)
}
