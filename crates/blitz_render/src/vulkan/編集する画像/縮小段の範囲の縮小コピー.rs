//! 原寸の縮小段へ書いた矩形から、下の縮小段を変わった範囲だけ縮小コピー(vkCmdBlitImage)で作り直す工程。受け取るのは積み先と画像とその寸法と書いた矩形の並び、返すものは無い。
//! 作り直す範囲は`縮小段の作り直しの範囲def`が数え、ここはその範囲を1つ上の縮小段から線形の縮小コピーで縮めて書き、縮小段ごとのバリアを積む。
//! 前提: 始めるとき、画像の全部の縮小段は転送先の配置(TRANSFER_DST_OPTIMAL)にあり、原寸の縮小段へのコピーを積み終えている。終えたときも全部の縮小段が転送先の配置にあり、書き込みは後に続く転送先の使い方より前に終わる。

use ash::vk;

use super::区画の転送のバリア;
use super::縮小段の中の矩形def::縮小段の中の矩形;
use super::縮小段の作り直しの範囲def::{calc縮小段ごとの作り直し, 縮小段の作り直し};
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::編集する画像def::{編集する画像の寸法, 編集する画像の縮小段};

/// 縮小段1から順に、1つ上の縮小段を縮小コピーの元へ切り替えて作り直し、最後に全部の縮小段を転送先の配置へ揃える。
pub(super) fn 縮小段を範囲で作り直す(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 寸法: 編集する画像の寸法, 書いた矩形list: impl Iterator<Item = 縮小段の中の矩形>) {
    let 作り直しlist = calc縮小段ごとの作り直し(寸法, 書いた矩形list);
    for (縮小段, 作り直し方) in 寸法.iter縮小段().skip(1).zip(&作り直しlist) {
        区画の転送のバリア::縮小段を縮小コピーの元へ切り替える(積み先, 画像, 縮小段.to1つ上の縮小段());
        縮小段を作り直す縮小コピーを積む(積み先, 画像, 寸法, 縮小段, 作り直し方);
    }
    let 元にした縮小段の数 = u32::try_from(作り直しlist.len()).unwrap_or_else(|_| panic!("作り直した縮小段の数がu32に収まらない"));
    区画の転送のバリア::全部の縮小段を転送先へ揃える(積み先, 画像, 元にした縮小段の数, 寸法.縮小段数());
}

// 1つ上の縮小段から、作り直し方の範囲を縮小コピーで縮めて書く。一部の矩形は、上の縮小段の2倍の矩形から2対1で縮める。
fn 縮小段を作り直す縮小コピーを積む(積み先: GPU命令の積み先<'_>, 画像: vk::Image, 寸法: 編集する画像の寸法, 縮小段: 編集する画像の縮小段, 作り直し方: &縮小段の作り直し) {
    let 縮小コピーlist: Vec<vk::ImageBlit> = match 作り直し方 {
        縮小段の作り直し::全体 => vec![縮小コピーを組む(縮小段, 縮小段の中の矩形::from縮小段の全体(寸法, 縮小段.to1つ上の縮小段()), 縮小段の中の矩形::from縮小段の全体(寸法, 縮小段))],
        縮小段の作り直し::一部(矩形list) => 矩形list.iter().map(|矩形| 縮小コピーを組む(縮小段, 矩形.to1つ上の縮小段の元の矩形(), *矩形)).collect(),
    };
    // 安全性: command_bufferは積み込み中で、1つ上の縮小段はこの直前のバリアでTRANSFER_SRC_OPTIMALへ、この縮小段はTRANSFER_DST_OPTIMALにある。
    // 矩形はどれも縮小段の内側に収まり、同じ縮小段の矩形は重ならない(マスの集合で重複を除いた)。
    unsafe {
        積み先.論理デバイス().cmd_blit_image(
            積み先.コマンドバッファ(),
            画像,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            画像,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &縮小コピーlist,
            vk::Filter::LINEAR,
        );
    }
}

/// 1つ上の縮小段の`元`の矩形から、`縮小段`の`先`の矩形へ縮める縮小コピー1件。
fn 縮小コピーを組む(縮小段: 編集する画像の縮小段, 元: 縮小段の中の矩形, 先: 縮小段の中の矩形) -> vk::ImageBlit {
    vk::ImageBlit::default()
        .src_subresource(縮小段の層(縮小段.to1つ上の縮小段()))
        .src_offsets(元.to_vulkanの縮小コピー範囲())
        .dst_subresource(縮小段の層(縮小段))
        .dst_offsets(先.to_vulkanの縮小コピー範囲())
}

fn 縮小段の層(縮小段: 編集する画像の縮小段) -> vk::ImageSubresourceLayers {
    vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(縮小段.番号()).base_array_layer(0).layer_count(1)
}
