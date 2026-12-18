//! @explain @purpose 履歴の2組の画像(色と奥行きの2枚と、覆いの割合つきの組だけ覆いの割合の2枚)を零で埋め、フレームの境で休むレイアウト(GENERAL)へ移す局面。呼ばれるのは画像を確保した直後だけであり、
//! 生成のときと画面寸法へ追従したときの両方が同じこの工程を通る。
//!
//! 埋めるのは、確保したばかりの画像の中身が不定だからである。半精度の不定ビット列は非数にもなりうるため、
//! 最初のフレームがそれを混ぜると以後どれだけ混ぜても非数が消えない。履歴の覆いの割合も同じ理由で埋める。
//!
//! 動きベクトル画像と今のフレームの色の画像を埋めないのは、シーン描画のパスが毎フレーム消去してから書くためである。
//! 前のフレームの内容を1画素も引き継がないため、確保直後の中身が結果へ現れる経路が無い。

use ash::vk;

use super::images::時間再構成の画像組;
use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::transfer::転送実行環境;

fn 部分範囲() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(0).level_count(1).base_array_layer(0).layer_count(1)
}

/// @contract 前提: どの画像も確保直後でレイアウトはUNDEFINEDであり、GPUはまだどれも使っていない。
pub(super) fn try_履歴を零で埋める(転送環境: &転送実行環境, 画像組: &時間再構成の画像組) -> Result<(), レンダラーError> {
    let 色 = vk::ClearColorValue { float32: [0.0; 4] };
    let 画像一覧 = 画像組.履歴.画像の並び();
    let 一時 = 転送環境.try_転送コマンドを積み始める()?;
    let 積み先 = 一時.積み先();
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    for 画像 in &画像一覧 {
        画像を汎用レイアウトへ切り替える(積み先, *画像);
    }
    for 画像 in &画像一覧 {
        // @safety 安全性: command_bufferは積み込み中で、画像は直前のバリアでGENERALへ移っている。
        unsafe {
            device.cmd_clear_color_image(command_buffer, *画像, vk::ImageLayout::GENERAL, &色, &[部分範囲()]);
        }
    }
    一時.try_送信して完了を待つ()
}

/// @explain @contract @purpose 消去の書き込み先にもカラー添付の書き込みにも標本にも使えるGENERALへ移す。以降このレイアウトから二度と動かさない。
/// フレームをまたいで中身を保つ画像であるため、レイアウトを毎フレーム往復させると保つべき内容の根拠が1箇所に無くなる。
fn 画像を汎用レイアウトへ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let バリア = vk::ImageMemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::TOP_OF_PIPE)
        .dst_stage_mask(vk::PipelineStageFlags2::CLEAR)
        .dst_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::GENERAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(画像)
        .subresource_range(部分範囲());
    let バリア一覧 = [バリア];
    let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&バリア一覧);
    // @safety 安全性: command_bufferは転送実行環境が命令を積むために開始済みで、画像は生成直後のUNDEFINEDレイアウト。このバリアが唯一の書き手。
    unsafe { device.cmd_pipeline_barrier2(command_buffer, &依存情報) };
}
