//! 簡単な描き方の背景の色のパイプラインを組み立てる工程(呼び出し連鎖の中の独立した工程)。受け取るのは確保係と背景の色のシェーダー、返すのは全画面三角形のパイプラインとそのレイアウトの組である。
//! 色の画像(HDR中間画像の形式)の1枚と深度へ描き、ディスクリプタセットを宣言せず、画素段の即時定数(`背景の色の即時定数`)だけを読む。
//!
//! 注意: 深度は比べるだけで書かない。比べ方をEQUALにするのは、簡単な陰影のシーン描画が逆向き深度の消去の値0を残した画素だけを選ぶためである。
//! 全画面三角形はクリップ座標のz=0、w=1、すなわち深度0ちょうどを出すため、ジオメトリが1つでも深度を書いた画素(必ず0より大きい)ではこの比較が成り立たない。
//! 完全な描き方の空のパイプライン(`vulkan::pipeline::空パイプライン`)と同じ画素の選び方である。

use ash::vk;

use super::背景の色の即時定数def::即時定数のバイト長;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::depth::深度形式;
use crate::vulkan::hdrターゲット::HDR形式;
use crate::vulkan::全画面パスのパイプライン::全画面パスのパイプライン;
use crate::シェーダーの組::シェーダー一式;

const 頂点エントリ名: &std::ffi::CStr = c"vertexMain";
const 画素段エントリ名: &std::ffi::CStr = c"fragmentMain";

/// 背景の色のシェーダーからパイプラインとそのレイアウトを作る。シェーダーモジュールは作った後に破棄する。
pub(super) fn try_組み立てる(確保係: &GPU資源の確保係<'_>, シェーダー: &シェーダー一式) -> Result<全画面パスのパイプライン, レンダラーError> {
    let device = 確保係.論理デバイス();
    let 頂点モジュール = 確保係.try_シェーダーモジュールを生成する(シェーダー.頂点コード())?;
    let 画素段モジュール = match 確保係.try_シェーダーモジュールを生成する(シェーダー.画素段コード()) {
        Ok(モジュール) => モジュール,
        Err(誤り) => {
            // 安全性: 頂点モジュールはこのスコープの唯一の所有者で、以降使用しない。
            unsafe { device.destroy_shader_module(頂点モジュール, None) };
            return Err(誤り);
        }
    };
    let 結果 = try_fromシェーダーモジュール(device, 頂点モジュール, 画素段モジュール);
    // 安全性: モジュールはパイプライン生成の呼び出しの間だけ必要で、生成後は破棄してよい。
    unsafe {
        device.destroy_shader_module(頂点モジュール, None);
        device.destroy_shader_module(画素段モジュール, None);
    }
    結果
}

fn try_fromシェーダーモジュール(device: &ash::Device, 頂点モジュール: vk::ShaderModule, 画素段モジュール: vk::ShaderModule) -> Result<全画面パスのパイプライン, レンダラーError> {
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
    let 深度state = vk::PipelineDepthStencilStateCreateInfo::default().depth_test_enable(true).depth_write_enable(false).depth_compare_op(vk::CompareOp::EQUAL);
    let 動的state一覧 = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let 動的state = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&動的state一覧);

    let 即時定数の範囲 = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::FRAGMENT).offset(0).size(即時定数のバイト長のu32())];
    let layout_info = vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&即時定数の範囲);
    // 安全性: deviceは生成済みで有効。layout_infoは本関数内で構築した値のみを参照する。
    let layout = unsafe { device.create_pipeline_layout(&layout_info, None)? };

    let カラー形式一覧 = [HDR形式];
    let mut rendering情報 = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&カラー形式一覧).depth_attachment_format(深度形式);
    let create_info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&ステージ一覧)
        .vertex_input_state(&頂点入力state)
        .input_assembly_state(&入力アセンブリstate)
        .viewport_state(&ビューポートstate)
        .rasterization_state(&ラスタライズstate)
        .multisample_state(&マルチサンプルstate)
        .color_blend_state(&カラーブレンドstate)
        .depth_stencil_state(&深度state)
        .dynamic_state(&動的state)
        .layout(layout)
        .push_next(&mut rendering情報);
    // 安全性: 各stateは本関数内で構築した値のみを参照し、deviceは生成済みで有効。
    let 生成結果 = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[create_info], None) };
    全画面パスのパイプライン::try_生成結果から取り出す(device, layout, 生成結果)
}

fn 即時定数のバイト長のu32() -> u32 {
    u32::try_from(即時定数のバイト長).unwrap_or_else(|_| panic!("背景の色の即時定数のバイト長{即時定数のバイト長}がu32に収まらない"))
}
