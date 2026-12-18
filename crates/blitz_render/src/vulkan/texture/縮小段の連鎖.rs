//! @explain @contract vkCmdBlitImageの連鎖による縮小段チェーン生成。各段でTRANSFER_DST→TRANSFER_SRCの
//! バリア(`縮小段のバリア`)を積んでからLINEARフィルタでblitし、blit元として使い終えた
//! レベルはSHADER_READ_ONLY_OPTIMALへ切り替わる(判断20)。
//!
//! 注意: blitの元/先の寸法は素材の段の寸法と同じ算術(`縮小段の寸法`)で求める。1x1到達後も
//! この算術が1を返し続けるため、途中でサイズが0になる事故を避けられる。

#[path = "縮小段の連鎖/縮小段のバリア.rs"]
mod 縮小段のバリア;

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::テクスチャ素材def::縮小段の寸法::calc縮小段の幅と高さ;

pub(super) fn 縮小段の連鎖を積む(積み先: GPU命令の積み先<'_>, image: vk::Image, 幅: u32, 高さ: u32, mip数: u32) {
    for mip in 1..mip数 {
        縮小段のバリア::レベルをsrcへ切り替える(積み先, image, mip - 1);
        blitを積む(積み先, image, 幅, 高さ, mip);
        縮小段のバリア::レベルをshader_readへ切り替える(積み先, image, mip - 1);
    }
    縮小段のバリア::最終レベルをshader_readへ切り替える(積み先, image, mip数 - 1);
}

fn blitを積む(積み先: GPU命令の積み先<'_>, image: vk::Image, 幅: u32, 高さ: u32, mip: u32) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let 元寸法 = calc寸法(幅, 高さ, mip - 1);
    let 先寸法 = calc寸法(幅, 高さ, mip);
    let blit = vk::ImageBlit::default()
        .src_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(mip - 1).base_array_layer(0).layer_count(1))
        .src_offsets([vk::Offset3D::default(), vk::Offset3D { x: 元寸法.0, y: 元寸法.1, z: 1 }])
        .dst_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(mip).base_array_layer(0).layer_count(1))
        .dst_offsets([vk::Offset3D::default(), vk::Offset3D { x: 先寸法.0, y: 先寸法.1, z: 1 }]);
    // @safety 安全性: command_bufferは命令を積んでいる途中で、imageはこの直前のバリアでsrc/dstとも
    // 適切なレイアウトへ切り替え済み。
    unsafe {
        device.cmd_blit_image(command_buffer, image, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[blit], vk::Filter::LINEAR);
    }
}

/// @explain 段の幅と高さをi32へ変換する(Offset3Dはi32のため)。
fn calc寸法(幅: u32, 高さ: u32, mip: u32) -> (i32, i32) {
    let (段の幅, 段の高さ) = calc縮小段の幅と高さ(幅, 高さ, mip);
    let 幅i32 = i32::try_from(段の幅).unwrap_or_else(|_| panic!("縮小段寸法がi32に収まらない: {段の幅}"));
    let 高さi32 = i32::try_from(段の高さ).unwrap_or_else(|_| panic!("縮小段寸法がi32に収まらない: {段の高さ}"));
    (幅i32, 高さi32)
}
