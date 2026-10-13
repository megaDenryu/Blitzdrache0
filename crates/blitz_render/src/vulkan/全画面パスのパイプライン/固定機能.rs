//! 全画面三角形パイプラインの固定機能ステート・パイプラインレイアウト・VkPipelineの構築。
//! 前提: シェーダーモジュールの生存期間は呼び出し元(`全画面パスのパイプライン`)が持ち、ここでは受け取ったモジュールを参照するだけで破棄しない。
//!
//! 注意: 深度が一番遠い画素だけへ書くパスは、深度を比べるだけで書かず、比べ方をEQUALにする。全画面三角形はクリップ座標のz=0、w=1、すなわち深度0ちょうどを出すため、
//! 逆向き深度の消去の値0を残した画素だけが比較を通り、ジオメトリが1つでも深度を書いた画素(必ず0より大きい)は通らない。完全な描き方の空のパイプライン(`vulkan::pipeline::空パイプライン`)と同じ画素の選び方である。

use ash::vk;

use super::頂点と画素段のシェーダーモジュールdef::頂点と画素段のシェーダーモジュール;
use super::{全画面パスのパイプライン, 頂点エントリ名};
use crate::error::レンダラーError;
use crate::vulkan::depth::深度形式;

/// 全画面パスが深度の添付をどう扱うか。
#[derive(Clone, Copy)]
pub(super) enum 全画面パスの深度 {
    持たない,
    一番遠い画素だけへ書く, // 深度形式の添付と比べ、逆向き深度の消去の値0のままの画素だけへ書く。深度は書かない
}

impl 全画面パスの深度 {
    const fn 深度の添付を持つか(self) -> bool {
        match self {
            Self::持たない => false,
            Self::一番遠い画素だけへ書く => true,
        }
    }
}

impl 全画面パスのパイプライン {
    pub(super) fn try_fromシェーダーモジュール(
        device: &ash::Device,
        カラー形式: vk::Format,
        深度: 全画面パスの深度,
        セットレイアウト一覧: &[vk::DescriptorSetLayout],
        モジュール: &頂点と画素段のシェーダーモジュール,
        画素段エントリ名: &std::ffi::CStr,
        プッシュ定数バイト数: u32,
    ) -> Result<Self, レンダラーError> {
        let ステージ一覧 = [
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(モジュール.頂点()).name(頂点エントリ名),
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(モジュール.画素段()).name(画素段エントリ名),
        ];
        let 頂点入力state = vk::PipelineVertexInputStateCreateInfo::default();
        let 入力アセンブリstate = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let ビューポートstate = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let ラスタライズstate = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).cull_mode(vk::CullModeFlags::NONE).line_width(1.0);
        let マルチサンプルstate = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let カラーブレンドアタッチメント一覧 = [vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA)];
        let カラーブレンドstate = vk::PipelineColorBlendStateCreateInfo::default().attachments(&カラーブレンドアタッチメント一覧);
        let 深度state = vk::PipelineDepthStencilStateCreateInfo::default().depth_test_enable(true).depth_write_enable(false).depth_compare_op(vk::CompareOp::EQUAL);
        let 動的state一覧 = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let 動的state = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&動的state一覧);

        let layout = try_パイプラインレイアウトを作る(device, セットレイアウト一覧, プッシュ定数バイト数)?;
        let カラー形式一覧 = [カラー形式];
        let mut 添付の形式の作成情報 = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&カラー形式一覧);
        if 深度.深度の添付を持つか() {
            添付の形式の作成情報 = 添付の形式の作成情報.depth_attachment_format(深度形式);
        }
        let mut パイプライン作成情報 = vk::GraphicsPipelineCreateInfo::default()
            .stages(&ステージ一覧)
            .vertex_input_state(&頂点入力state)
            .input_assembly_state(&入力アセンブリstate)
            .viewport_state(&ビューポートstate)
            .rasterization_state(&ラスタライズstate)
            .multisample_state(&マルチサンプルstate)
            .color_blend_state(&カラーブレンドstate)
            .dynamic_state(&動的state)
            .layout(layout);
        if 深度.深度の添付を持つか() {
            パイプライン作成情報 = パイプライン作成情報.depth_stencil_state(&深度state);
        }
        let パイプライン作成情報 = パイプライン作成情報.push_next(&mut 添付の形式の作成情報);
        // 安全性: 各stateは本関数内で構築した値のみを参照し、deviceは生成済みで有効。
        let 生成結果 = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[パイプライン作成情報], None) };
        Self::try_生成結果から取り出す(device, layout, 生成結果)
    }
}

fn try_パイプラインレイアウトを作る(device: &ash::Device, セットレイアウト一覧: &[vk::DescriptorSetLayout], プッシュ定数バイト数: u32) -> Result<vk::PipelineLayout, レンダラーError> {
    // プッシュ定数0バイトの範囲は無効のため、使わないパス(光のにじみ抽出)では範囲自体を空にする。
    let プッシュ定数範囲一覧 = if プッシュ定数バイト数 > 0 {
        vec![vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::FRAGMENT).offset(0).size(プッシュ定数バイト数)]
    } else {
        Vec::new()
    };
    let レイアウト作成情報 = vk::PipelineLayoutCreateInfo::default().set_layouts(セットレイアウト一覧).push_constant_ranges(&プッシュ定数範囲一覧);
    // 安全性: deviceは生成済みで有効。レイアウト作成情報は本関数内で構築した値と、呼び出し元が生きている間だけ借りたセットレイアウトのみを参照する。
    Ok(unsafe { device.create_pipeline_layout(&レイアウト作成情報, None)? })
}
