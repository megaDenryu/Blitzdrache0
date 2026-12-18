//! @explain ステージングバッファ経由でUIテクスチャの唯一の縮小段レベルへ転送する
//! (マテリアルテクスチャと異なり縮小段チェーン生成は行わない)。レイアウト切り替え
//! バリアの組み立ては`barrier`に委ねる。

#[path = "upload/barrier.rs"]
mod barrier;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::transfer::{ステージング経由の転送係, 転送実行環境};

pub(super) fn try_ホストの画素列を画像へ転送する(転送係: ステージング経由の転送係<'_>, image: vk::Image, 幅: u32, 高さ: u32, rgba8: &[u8]) -> Result<(), レンダラーError> {
    let ステージング = 転送係.確保係().try_ホスト可視バッファを確保して書き込む(rgba8, vk::BufferUsageFlags::TRANSFER_SRC)?;

    let 実行結果 = try_ステージングバッファから唯一の縮小段レベルへ転送する(転送係.転送環境(), ステージング.バッファのハンドル(), image, 幅, 高さ);

    ステージング.破棄する(転送係.論理デバイス());
    実行結果
}

fn try_ステージングバッファから唯一の縮小段レベルへ転送する(転送環境: &転送実行環境, ステージングバッファ: vk::Buffer, image: vk::Image, 幅: u32, 高さ: u32) -> Result<(), レンダラーError> {
    let 一時 = 転送環境.try_転送コマンドを積み始める()?;
    let 積み先 = 一時.積み先();
    barrier::画像を転送先レイアウトへ切り替える(積み先, image);
    ステージングバッファから画像へコピーする(積み先, ステージングバッファ, image, 幅, 高さ);
    barrier::画像をシェーダー読み取り専用レイアウトへ切り替える(積み先, image);
    一時.try_送信して完了を待つ()
}

fn ステージングバッファから画像へコピーする(積み先: GPU命令の積み先<'_>, ステージングバッファ: vk::Buffer, image: vk::Image, 幅: u32, 高さ: u32) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let 領域 = vk::BufferImageCopy::default()
        .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
        .image_extent(vk::Extent3D { width: 幅, height: 高さ, depth: 1 });
    // @safety 安全性: command_bufferは命令を積んでいる途中。imageはTRANSFER_DST_OPTIMALへ切り替え済み。
    unsafe {
        device.cmd_copy_buffer_to_image(command_buffer, ステージングバッファ, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[領域]);
    }
}
