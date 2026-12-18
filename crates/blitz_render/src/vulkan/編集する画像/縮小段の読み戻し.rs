//! @explain @contract 検収の口: 編集する画像の1つの縮小段をホストへ読み戻す工程。受け取るのは確保係と転送実行環境と画像とその寸法と縮小段、返すのはその縮小段の全体の行順のRGBA8である。
//! 呼ばれるのは検収用読み戻しレンダラーからだけであり、本番のフレームの経路は通らない。画像を読み取り用の配置(SHADER_READ_ONLY_OPTIMAL)から転送元へ切り替えて写し、写し終えたら元の配置へ戻す。
//! 前提: 呼び出し元がGPUの全作業の完了を待っている(区画の転送と縮小段の作り直しを積んだフレームが終わっている)。

use ash::vk;

use super::区画の転送のバリア;
use super::縮小段の中の矩形def::縮小段の中の矩形;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::transfer::転送実行環境;
use crate::編集する画像def::{編集する画像の寸法, 編集する画像の縮小段};

/// @explain 縮小段の全体を、受け皿のホスト可視バッファへ写して読む。受け皿は読み終えたら捨てる。
pub(super) fn try_縮小段を読み戻す(
    確保係: &GPU資源の確保係<'_>, 転送環境: &転送実行環境, 画像: vk::Image, 寸法: 編集する画像の寸法, 縮小段: 編集する画像の縮小段
) -> Result<Vec<u8>, レンダラーError> {
    assert!(
        寸法.縮小段を持つか(縮小段),
        "編集する画像の縮小段{}を読み戻そうとしたが、画像の縮小段は{}個である(検収の呼び出しの誤り)",
        縮小段.番号(),
        寸法.縮小段数()
    );
    let 縮小段の全体 = 縮小段の中の矩形::from縮小段の全体(寸法, 縮小段);
    let バイト数 = u64::from(縮小段の全体.幅) * u64::from(縮小段の全体.高さ) * 4;
    let 受け皿 = 確保係.try_読み戻し先のホスト可視バッファを確保する(バイト数, vk::BufferUsageFlags::TRANSFER_DST)?;
    let 結果 = try_受け皿へ写して読む(確保係, 転送環境, &受け皿, 画像, 縮小段, 縮小段の全体, バイト数);
    受け皿.破棄する(確保係.論理デバイス());
    結果
}

fn try_受け皿へ写して読む(
    確保係: &GPU資源の確保係<'_>,
    転送環境: &転送実行環境,
    受け皿: &専用メモリ付きバッファ,
    画像: vk::Image,
    縮小段: 編集する画像の縮小段,
    縮小段の全体: 縮小段の中の矩形,
    バイト数: u64,
) -> Result<Vec<u8>, レンダラーError> {
    let 一時 = 転送環境.try_転送コマンドを積み始める()?;
    let 積み先 = 一時.積み先();
    区画の転送のバリア::縮小段を読み取りから読み戻しの元へ切り替える(積み先, 画像, 縮小段);
    let 領域 = vk::BufferImageCopy::default()
        .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(縮小段.番号()).base_array_layer(0).layer_count(1))
        .image_offset(縮小段の全体.to_vulkanの左上の角())
        .image_extent(縮小段の全体.to_vulkanの寸法());
    // @safety 安全性: command_bufferは積み込み中で、縮小段は直前のバリアでTRANSFER_SRC_OPTIMALにある。受け皿は縮小段の全体の画素と同じ長さで確保した。
    unsafe {
        積み先
            .論理デバイス()
            .cmd_copy_image_to_buffer(積み先.コマンドバッファ(), 画像, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, 受け皿.バッファのハンドル(), &[領域]);
    }
    区画の転送のバリア::縮小段を読み戻しの元から読み取りへ戻す(積み先, 画像, 縮小段);
    一時.try_送信して完了を待つ()?;
    let 読むバイト数 = usize::try_from(バイト数).unwrap_or_else(|_| panic!("読み戻す縮小段のバイト数{バイト数}がusizeに収まらない"));
    受け皿.try_ホスト可視のバイト列をコピーする(確保係.論理デバイス(), 読むバイト数)
}
