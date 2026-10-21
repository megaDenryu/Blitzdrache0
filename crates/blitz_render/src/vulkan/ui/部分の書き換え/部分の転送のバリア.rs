//! UIテクスチャの部分の転送が自分で積むバリア3つ。グラフの外で使うのは、即時の転送(画像の配置切り替えの2つ)と、1回の転送のパスの中で同じ画像へ2度書くときの書き込みの順序付けである。グラフはパスの単位でしかバリアを導かないため、パスの中の2つのコピーの間の書き込みどうしの順序は、このファイルのバリアで表す。
//!
//! 注意: 画像の配置をUNDEFINEDから切り替えない。部分の書き換えは画像の残りの画素を保たなければならず、UNDEFINEDからの切り替えは中身を捨てることを許すためである。

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

// 画像が今どのパイプラインの段階で、どの読み書きに、どの配置で使われているかの組。`画素段での読み取り`はUIの描画パスが標本を取って読む使われ方であり、登録の転送と前のフレームのUIの描画パスがこの使われ方で画像を休ませる。`コピーでの書き込み`はバッファから画像へのコピーが書き込む使われ方である。
struct 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2,
    読み書き: vk::AccessFlags2,
    配置: vk::ImageLayout,
}

const 画素段での読み取り: 画像の使われ方 = 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::FRAGMENT_SHADER,
    読み書き: vk::AccessFlags2::SHADER_SAMPLED_READ,
    配置: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
};

const コピーでの書き込み: 画像の使われ方 = 画像の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::COPY,
    読み書き: vk::AccessFlags2::TRANSFER_WRITE,
    配置: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
};

pub(super) fn 読み取り専用から転送先へ配置を切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    画素段での読み取り.次の使われ方へ移すバリアを積む(&コピーでの書き込み, 積み先, 画像);
}

pub(super) fn 転送先から読み取り専用へ配置を切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    コピーでの書き込み.次の使われ方へ移すバリアを積む(&画素段での読み取り, 積み先, 画像);
}

/// 同じ画像への前のコピーの書き込みが終わってから次のコピーが書くようにする。2つの領域が重なっても後に受けた書き換えが残る。
pub(super) fn 同じ画像への書き込みを順に並べる(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    コピーでの書き込み.次の使われ方へ移すバリアを積む(&コピーでの書き込み, 積み先, 画像);
}

impl 画像の使われ方 {
    // この使われ方の書き込みと読み取りが終わってから、次の使われ方で画像を使うようにするバリアを積む。
    fn 次の使われ方へ移すバリアを積む(&self, 次の使われ方: &Self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
        let 部分範囲 = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(0).level_count(1).base_array_layer(0).layer_count(1);
        let バリア = vk::ImageMemoryBarrier2::default()
            .src_stage_mask(self.パイプラインの段階)
            .src_access_mask(self.読み書き)
            .dst_stage_mask(次の使われ方.パイプラインの段階)
            .dst_access_mask(次の使われ方.読み書き)
            .old_layout(self.配置)
            .new_layout(次の使われ方.配置)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(画像)
            .subresource_range(部分範囲);
        let バリア一覧 = [バリア];
        let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&バリア一覧);
        // 安全性: command_bufferは積み込み中である。画像は縮小段を持たない原寸1段のUIテクスチャであり、この使われ方の配置にあることを呼び出し元の手順(即時の転送の並びか、グラフが導いた転送先のバリア)が保証する。
        unsafe { 積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報) };
    }
}
