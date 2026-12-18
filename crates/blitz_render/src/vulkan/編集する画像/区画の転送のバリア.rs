//! @explain @purpose @contract @external 編集する画像の区画の転送が自分で積むバリア。グラフはパスの単位で画像の全部の縮小段を1つの状態として扱うため、パスの中での縮小段ごとの配置の切り替え
//! (同じマスに触れるコピーの間・縮小コピーの元にする縮小段・終わりに全部の縮小段を揃えること)と、グラフの外で積む検収の読み戻しの前後の切り替えは、このファイルのバリアで表す。
//!
//! 注意: 画像の配置をUNDEFINEDから切り替えない。区画の書き換えは画像の残りの画素を保たなければならず、UNDEFINEDからの切り替えは中身を捨てることを許すためである。
//! 注意: 縮小段の書き手はコピー(COPY段)か縮小コピー(BLIT段)のどちらかであり、書き手を判別しないため、書き込みの側の段階は`ALL_TRANSFER`にする(縮小段の連鎖のバリアと同じ)。

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::編集する画像def::編集する画像の縮小段;

struct 縮小段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2,
    読み書き: vk::AccessFlags2,
    配置: vk::ImageLayout,
}

/// @explain コピーか縮小コピーで書いた後か、書く前の縮小段。グラフが転送先として宣言した状態と同じ配置である。
const 転送の書き込み: 縮小段の使われ方 = 縮小段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::ALL_TRANSFER,
    読み書き: vk::AccessFlags2::TRANSFER_WRITE,
    配置: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
};

/// @explain 次の縮小段を作る縮小コピーの元として読む縮小段。
const 縮小の元としての読み取り: 縮小段の使われ方 = 縮小段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::BLIT,
    読み書き: vk::AccessFlags2::TRANSFER_READ,
    配置: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
};

/// @explain @contract シーン描画の画素段が材質のセットの索引で読む状態。登録した後と、フレームのグラフが書き換えを写し終えた後の画像はこの状態で待機する。
const 画素段での読み取り: 縮小段の使われ方 = 縮小段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::FRAGMENT_SHADER,
    読み書き: vk::AccessFlags2::SHADER_SAMPLED_READ,
    配置: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
};

/// @explain 検収の読み戻しで、ホストへの受け皿へ写す元として読む縮小段。
const 読み戻しの元としての読み取り: 縮小段の使われ方 = 縮小段の使われ方 {
    パイプラインの段階: vk::PipelineStageFlags2::ALL_TRANSFER,
    読み書き: vk::AccessFlags2::TRANSFER_READ,
    配置: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
};

/// @explain 検収の読み戻しの前に、待機中の縮小段を読み戻しの元へ切り替える。
pub(super) fn 縮小段を読み取りから読み戻しの元へ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段: 編集する画像の縮小段) {
    画素段での読み取り.次の使われ方へ移すバリアを積む(&読み戻しの元としての読み取り, 積み先, 画像, 縮小段, 1);
}

/// @explain 検収の読み戻しの後に、縮小段を読み取り用の配置へ戻す。
pub(super) fn 縮小段を読み戻しの元から読み取りへ戻す(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段: 編集する画像の縮小段) {
    読み戻しの元としての読み取り.次の使われ方へ移すバリアを積む(&画素段での読み取り, 積み先, 画像, 縮小段, 1);
}

/// @explain @contract 次のコピー命令が、同じ画像の原寸の縮小段への前のコピー命令の書き込みを終えてから書くようにする。同じマスに触れる2つの区画では、後に並べた区画が残る。
/// コピーが書くのは原寸の縮小段だけなので、下の縮小段は含めない。
pub(super) fn 原寸の縮小段への書き込みを順に並べる(積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
    転送の書き込み.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 編集する画像の縮小段::原寸, 1);
}

/// @explain 書き終えた縮小段を、次の縮小段を作る縮小コピーの元にする。
pub(super) fn 縮小段を縮小コピーの元へ切り替える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 縮小段: 編集する画像の縮小段) {
    転送の書き込み.次の使われ方へ移すバリアを積む(&縮小の元としての読み取り, 積み先, 画像, 縮小段, 1);
}

/// @explain @contract 縮小コピーの元にした縮小段(先頭から`元にした縮小段の数`)を転送先の配置へ戻し、残りの縮小段の書き込みを、後に続く転送先としての使い方より前に終えさせる。
/// これで画像の全部の縮小段が、グラフが転送先として宣言した状態(TRANSFER_DST_OPTIMAL)に揃い、グラフが立てる次のバリアが全部の書き込みを待つ。
pub(super) fn 全部の縮小段を転送先へ揃える(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 元にした縮小段の数: u32, 縮小段数: u32) {
    if 元にした縮小段の数 > 0 {
        縮小の元としての読み取り.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 編集する画像の縮小段::原寸, 元にした縮小段の数);
    }
    if 元にした縮小段の数 < 縮小段数 {
        let 元にしなかった最初の縮小段 = 編集する画像の縮小段::from番号(元にした縮小段の数);
        転送の書き込み.次の使われ方へ移すバリアを積む(&転送の書き込み, 積み先, 画像, 元にしなかった最初の縮小段, 縮小段数 - 元にした縮小段の数);
    }
}

impl 縮小段の使われ方 {
    // @explain 始めの縮小段から縮小段の数の範囲で、この使われ方の書き込みと読み取りが終わってから次の使われ方で使うようにするバリアを積む。
    fn 次の使われ方へ移すバリアを積む(&self, 次の使われ方: &Self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image, 始めの縮小段: 編集する画像の縮小段, 縮小段の数: u32) {
        let 部分範囲 = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .base_mip_level(始めの縮小段.番号())
            .level_count(縮小段の数)
            .base_array_layer(0)
            .layer_count(1);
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
        let バリアlist = [バリア];
        let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&バリアlist);
        // @safety 安全性: command_bufferは積み込み中である。画像は登録中の編集する画像であり、範囲の縮小段がこの使われ方の配置にあることを、呼び出し元の手順(グラフが導いた転送先のバリアの後のコピーと縮小コピーの並び)が保証する。
        unsafe { 積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報) };
    }
}
