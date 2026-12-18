//! @explain @contract @external そのフレームに写す、UIテクスチャの一部の書き換えのうち今回写す部分1つを、書き込み元のバッファから画像の該当の矩形へ写す転送と、その列を順に積む工程。
//! 受け取るのは写す部分と書き込み元のバッファと台帳の表、返すのは転送である。転送はUIを描くフレームのグラフ(`UIテクスチャの部分転送を積む`)が積む。
//!
//! 書き込み元の中の一覧は、受けた順に詰めて置く。どの部分の長さも4の倍数(RGBA8の1画素が4バイト)であるため、各転送の開始位置はVulkanが求める画素の大きさの倍数になる。

use std::collections::HashMap;

use ash::vk;

use super::今回写す部分def::今回写す部分;
use super::部分転送のバリア;
use crate::uiテクスチャ識別子::UIテクスチャID;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::ui::registry::登録したUIテクスチャ;

#[derive(Debug, Clone, Copy)]
pub(crate) struct UIテクスチャの部分転送 {
    元のバッファ: vk::Buffer,
    元の開始位置: vk::DeviceSize,
    画像: vk::Image,
    ビュー: vk::ImageView,
    画像の寸法: vk::Extent2D,
    領域の位置: vk::Offset2D,
    領域の寸法: vk::Extent2D,
}

impl UIテクスチャの部分転送 {
    /// @explain @contract 書き込み元へ詰めて置いた部分を、画像の矩形へ写す転送。
    /// 前提: 書き換えは表に登録のあるテクスチャを名指し、その寸法の内側に収まる(受け取るときに確認し、作り直しと削除で捨てた)。
    pub(super) fn from今回写す部分(部分: 今回写す部分<'_>, 元のバッファ: vk::Buffer, 表: &HashMap<UIテクスチャID, 登録したUIテクスチャ>) -> Self {
        let テクスチャ = 部分.書き換え().テクスチャ();
        let Some(登録) = 表.get(&テクスチャ) else {
            panic!("転送待ちの一部の書き換えが登録の無いUIテクスチャ({テクスチャ:?})を名指した(作り直しと削除で書き換えを捨てる規律が破れた)");
        };
        let [幅, 高さ] = 登録.寸法();
        Self {
            元のバッファ,
            元の開始位置: vk::DeviceSize::try_from(部分.書き込み元の開始位置()).unwrap_or_else(|_| panic!("書き込み元の中の開始位置がu64に収まらない")),
            画像: 登録.画像(),
            ビュー: 登録.ビュー(),
            画像の寸法: vk::Extent2D { width: 幅, height: 高さ },
            領域の位置: 部分.画像の中の位置(),
            領域の寸法: 部分.領域の寸法(),
        }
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

    // @explain 書き込み元の開始位置から、領域の寸法ぶんの詰めて並べた画素を画像の領域へ写すコピーを積む。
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
        // @safety 安全性: command_bufferは積み込み中で、画像はTRANSFER_DST_OPTIMALへ切り替え済みの縮小段を持たない原寸1段のUIテクスチャである。
        // 領域は画像の内側に収まり(受け取るときに確かめた)、元のバッファはこの開始位置から領域の画素を書き終えてこのコマンドが終わるまで書き換えない。
        unsafe {
            積み先.論理デバイス().cmd_copy_buffer_to_image(積み先.コマンドバッファ(), self.元のバッファ, 画像, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[領域]);
        }
    }
}

/// @explain @contract 転送の一覧を受けた順に積む。同じ画像へ2度目に書く転送の前には、前の書き込みが終わるのを待つバリアを置く。
/// `画像一覧`は転送と同じ順の、書き込む画像である(グラフの中では宣言済みの画像から取り出したものを渡す)。
pub(crate) fn 部分転送を順に積む(積み先: GPU命令の積み先<'_>, 転送一覧: &[UIテクスチャの部分転送], 画像一覧: &[vk::Image]) {
    for (添字, (転送, 画像)) in 転送一覧.iter().zip(画像一覧).enumerate() {
        if 画像一覧[..添字].contains(画像) {
            部分転送のバリア::同じ画像への書き込みを順に並べる(積み先, *画像);
        }
        転送.コピーを積む(積み先, *画像);
    }
}
