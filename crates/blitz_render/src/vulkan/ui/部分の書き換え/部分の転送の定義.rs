//! UIテクスチャの部分の書き換え1件を、書き込み元のバッファから画像の該当の領域へ写す転送と、その並びを順に積む工程。
//! 受け取るのは書き換えの並びと書き込み元のバッファと台帳の表、返すのは転送の並びである。転送はUIを描くフレームのグラフ(`UIテクスチャの部分の転送を積む`)と、容量を超えたときの即時の転送(`即時の転送`)の2か所が積む。
//!
//! 書き込み元の中の並びは、受けた順に詰めて置く。どの書き換えの長さも4の倍数(RGBA8の1画素が4バイト)であるため、各転送の開始位置はVulkanが求める画素の大きさの倍数になる。

use std::collections::HashMap;

use ash::vk;

use super::待っている部分の書き換えの定義::待っている部分の書き換え;
use super::部分の転送のバリア;
use crate::ui_texture_id::UIテクスチャID;
use crate::vulkan::command_sink::GPU命令の積み先;
use crate::vulkan::ui::registry::登録したUIテクスチャ;

/// 書き換え1件ぶんの、書き込み元の位置と書き込む先の画像と領域。
#[derive(Debug, Clone, Copy)]
pub(crate) struct UIテクスチャの部分の転送 {
    元のバッファ: vk::Buffer,
    元の開始位置: vk::DeviceSize,
    画像: vk::Image,
    ビュー: vk::ImageView,
    画像の寸法: vk::Extent2D,
    領域の位置: vk::Offset2D,
    領域の寸法: vk::Extent2D,
}

impl UIテクスチャの部分の転送 {
    /// 書き換えを受けた順に書き込み元へ詰めて置いたときの転送を並べる。
    /// 前提: どの書き換えも表に登録のあるテクスチャを名指し、その寸法の内側に収まる(受け取るときに確かめた)。
    pub(crate) fn 書き換えの並びから組む(一覧: &[待っている部分の書き換え], 元のバッファ: vk::Buffer, 表: &HashMap<UIテクスチャID, 登録したUIテクスチャ>) -> Vec<Self> {
        let mut 開始位置: vk::DeviceSize = 0;
        let mut 転送一覧 = Vec::with_capacity(一覧.len());
        for 書き換え in 一覧 {
            let Some(登録) = 表.get(&書き換え.テクスチャ()) else {
                panic!("待っている部分の書き換えが登録の無いUIテクスチャ({:?})を名指した(作り直しと削除で書き換えを捨てる規律が破れた)", 書き換え.テクスチャ());
            };
            let [幅, 高さ] = 登録.寸法();
            転送一覧.push(Self {
                元のバッファ,
                元の開始位置: 開始位置,
                画像: 登録.画像(),
                ビュー: 登録.ビュー(),
                画像の寸法: vk::Extent2D { width: 幅, height: 高さ },
                領域の位置: 書き換え.画像の中の位置(),
                領域の寸法: 書き換え.領域の寸法(),
            });
            開始位置 += vk::DeviceSize::try_from(書き換え.バイト数()).unwrap_or_else(|_| panic!("部分の書き換えの長さがu64に収まらない"));
        }
        転送一覧
    }

    pub(crate) fn 画像(&self) -> vk::Image {
        self.画像
    }

    pub(crate) fn ビュー(&self) -> vk::ImageView {
        self.ビュー
    }

    pub(crate) fn 画像の寸法(&self) -> vk::Extent2D {
        self.画像の寸法
    }

    // 書き込み元の開始位置から、領域の寸法ぶんの詰めて並べた画素を画像の領域へ写すコピーを積む。
    fn コピーを積む(&self, 積み先: GPU命令の積み先<'_>, 画像: vk::Image) {
        let 領域 = vk::BufferImageCopy::default()
            .buffer_offset(self.元の開始位置)
            .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
            .image_offset(vk::Offset3D {
                x: self.領域の位置.x,
                y: self.領域の位置.y,
                z: 0,
            })
            .image_extent(vk::Extent3D {
                width: self.領域の寸法.width,
                height: self.領域の寸法.height,
                depth: 1,
            });
        // 安全性: command_bufferは積み込み中で、画像はTRANSFER_DST_OPTIMALへ切り替え済みの縮小段を持たない原寸1段のUIテクスチャである。
        // 領域は画像の内側に収まり(受け取るときに確かめた)、元のバッファはこの開始位置から領域の画素を書き終えてこのコマンドが終わるまで書き換えない。
        unsafe {
            積み先.論理デバイス().cmd_copy_buffer_to_image(積み先.コマンドバッファ(), self.元のバッファ, 画像, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[領域]);
        }
    }
}

/// 転送の並びを受けた順に積む。同じ画像へ2度目に書く転送の前には、前の書き込みが終わるのを待つバリアを置く。
/// `画像一覧`は転送と同じ並びの、書き込む画像である(グラフの中では宣言済みの画像から取り出したものを渡す)。
pub(crate) fn 部分の転送を順に積む(積み先: GPU命令の積み先<'_>, 転送一覧: &[UIテクスチャの部分の転送], 画像一覧: &[vk::Image]) {
    for (添字, (転送, 画像)) in 転送一覧.iter().zip(画像一覧).enumerate() {
        if 画像一覧[..添字].contains(画像) {
            部分の転送のバリア::同じ画像への書き込みを順に並べる(積み先, *画像);
        }
        転送.コピーを積む(積み先, *画像);
    }
}
