//! 編集する画像の区画の転送が自分で積むバリア。グラフはパスの単位で画像の全部の段を1つの状態として扱うため、パスの中での段ごとの配置の切り替え(コピーとblitの間・blitの元にする段)と、
//! 即時の転送の前後の切り替えは、このファイルのバリアで表す。
//!
//! 注意: 画像の配置をUNDEFINEDから切り替えない。区画の書き換えは画像の残りの画素を保たなければならず、UNDEFINEDからの切り替えは中身を捨てることを許すためである。
//! 注意: 段の書き手はコピー(COPY段)かblit(BLIT段)のどちらかであり、書き手を判別しないため、書き込みの側の段は`ALL_TRANSFER`にする(縮小段の連鎖のバリアと同じ)。

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

/// 画像の段の範囲が今どのパイプラインの段階で、どの読み書きに、どの配置で使われているかの組。
struct 段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2,
    読み書き: vk::AccessFlags2,
    配置: vk::ImageLayout,
}

/// コピーかblitで書いた後か、書く前の段。グラフが転送先として宣言した状態と同じ配置である。
const 転送の書き込み: 段の使われ方 = 段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::ALL_TRANSFER,
    読み書き: vk::AccessFlags2::TRANSFER_WRITE,
    配置: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
};

/// 次の段を作るblitの元として読む段。
const 縮小の元としての読み取り: 段の使われ方 = 段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::BLIT,
    読み書き: vk::AccessFlags2::TRANSFER_READ,
    配置: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
};

/// シーン描画の画素段が材質のセットの索引で読む状態。登録した後と、書き換えを写し終えた後の画像はこの状態で休む。
const 画素段での読み取り: 段の使われ方 = 段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::FRAGMENT_SHADER,
    読み書き: vk::AccessFlags2::SHADER_SAMPLED_READ,
    配置: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
};

/// 次のコピーが、同じ画像への前のコピーの書き込みを終えてから書くようにする。2つの区画が重なっても、後に受けた書き換えが残る。
pub(super) fn 同じ画像への書き込みを順に並べる(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段数: u32) {
    転送の書き込み.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 0, 縮小段数);
}

/// 書き終えた段を、次の段を作るblitの元にする。
pub(super) fn 段をblitの元へ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 段: u32) {
    転送の書き込み.次の使われ方へ移すバリアを積む(&縮小の元としての読み取り, 積み先, 画像, 段, 1);
}

/// blitの元にした段(先頭から`元にした段の数`)を転送先の配置へ戻し、残りの段の書き込みを、後に続く転送先としての使い方より前に終えさせる。
/// これで画像の全部の段が、グラフが転送先として宣言した状態(TRANSFER_DST_OPTIMAL)に揃い、グラフが立てる次のバリアが全部の書き込みを待つ。
pub(super) fn 全部の段を転送先へ揃える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 元にした段の数: u32, 縮小段数: u32) {
    if 元にした段の数 > 0 {
        縮小の元としての読み取り.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 0, 元にした段の数);
    }
    if 元にした段の数 < 縮小段数 {
        転送の書き込み.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 元にした段の数, 縮小段数 - 元にした段の数);
    }
}

/// 即時の転送の前に、画素段で読む配置の全部の段を転送先へ切り替える。前に送ったフレームの画素段の読みを待ってから書かせる。
pub(super) fn 全部の段を読み取りから転送先へ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段数: u32) {
    画素段での読み取り.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 0, 縮小段数);
}

/// 即時の転送の後に、全部の段を画素段で読む配置へ戻す。
pub(super) fn 全部の段を転送先から読み取りへ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段数: u32) {
    転送の書き込み.次の使われ方へ移すバリアを積む(&画素段での読み取り, 積み先, 画像, 0, 縮小段数);
}

impl 段の使われ方 {
    // 始めの段から段の数の範囲で、この使われ方の書き込みと読み取りが終わってから次の使われ方で使うようにするバリアを積む。
    fn 次の使われ方へ移すバリアを積む(&self, 次の使われ方: &Self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image, 始めの段: u32, 段の数: u32) {
        let 部分範囲 = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).base_mip_level(始めの段).level_count(段の数).base_array_layer(0).layer_count(1);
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
        // 安全性: command_bufferは積み込み中である。画像は登録中の編集する画像であり、範囲の段がこの使われ方の配置にあることを呼び出し元の手順(グラフが導いた転送先のバリアか、即時の転送の並び)が保証する。
        unsafe { 積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報) };
    }
}
