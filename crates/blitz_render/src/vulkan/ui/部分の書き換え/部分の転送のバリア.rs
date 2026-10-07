//! UIテクスチャの部分の転送が自分で積むバリア3つ。グラフの外で使うのは、即時の転送(画像の配置切り替えの2つ)と、1回の転送のパスの中で同じ画像へ2度書くときの書き込みの順序付けである。グラフはパスの単位でしかバリアを導かないため、パスの中の2つのコピーの間の書き込みどうしの順序は、このファイルのバリアで表す。
//!
//! 注意: 画像の配置をUNDEFINEDから切り替えない。部分の書き換えは画像の残りの画素を保たなければならず、UNDEFINEDからの切り替えは中身を捨てることを許すためである。

use ash::vk;

use crate::vulkan::command_sink::GPU命令の積み先;

// 画像が今どのパイプラインの段階で、どの読み書きに、どの配置で使われているかの組。`画素段で読む`はUIの描画パスが標本を取って読む使われ方であり、登録の転送と前のフレームのUIの描画パスがこの使われ方で画像を休ませる。`コピーで書く`はバッファから画像へのコピーが書き込む使われ方である。
struct 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2,
    読み書き: vk::AccessFlags2,
    配置: vk::ImageLayout,
}

const 画素段で読む: 画像の使われ方 = 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::FRAGMENT_SHADER,
    読み書き: vk::AccessFlags2::SHADER_SAMPLED_READ,
    配置: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
};

const コピーで書く: 画像の使われ方 = 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::COPY,
    読み書き: vk::AccessFlags2::TRANSFER_WRITE,
    配置: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
};

pub(super) fn 読み取り専用から転送先へ配置を切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    バリアを積む(積み先, 画像, &画素段で読む, &コピーで書く);
}

pub(super) fn 転送先から読み取り専用へ配置を切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    バリアを積む(積み先, 画像, &コピーで書く, &画素段で読む);
}

/// 同じ画像への前のコピーの書き込みが終わってから次のコピーが書くようにする。2つの領域が重なっても後に受けた書き換えが残る。
pub(super) fn 同じ画像への書き込みを順に並べる(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    バリアを積む(積み先, 画像, &コピーで書く, &コピーで書く);
}

fn バリアを積む(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 前: &画像の使われ方, 後: &画像の使われ方) {
    let 部分範囲 = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(0).level_count(1).base_array_layer(0).layer_count(1);
    let バリア = vk::ImageMemoryBarrier2::default()
        .src_stage_mask(前.パイプラインの段階)
        .src_access_mask(前.読み書き)
        .dst_stage_mask(後.パイプラインの段階)
        .dst_access_mask(後.読み書き)
        .old_layout(前.配置)
        .new_layout(後.配置)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(画像)
        .subresource_range(部分範囲);
    let バリア一覧 = [バリア];
    let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&バリア一覧);
    // 安全性: command_bufferは積み込み中である。画像は縮小段を持たない原寸1段のUIテクスチャであり、`前`の配置にあることを呼び出し元の手順(即時の転送の並びか、グラフが導いた転送先のバリア)が保証する。
    unsafe { 積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報) };
}
