//! @explain @contract @see 残しておく3Dの絵との行き来のパス。3Dを描き直した視点の明るさの圧縮の後の色と深度を残しておく3Dの絵へ写すパスと、残しておいた絵を提示画像の描き先の長方形へ複写するパスの宣言と命令を積む工程を持つ。
//! どのパスも転送だけを行い、3Dのパスでない。
//!
//! 残しておく3Dの絵は、どのフレームでも最後に終端の用途を宣言して休むレイアウトへ戻す(色は転送の読み取り元、深度は画素段の標本読み)。次のフレームの初期状態をその1つの値で表すためである(`vulkan::graph::残しておく3dの絵の色の前フレーム直後状態`)。
//! 中間画像の深度から写した後は、中間画像の深度も深度の書き込みへ戻す終端の用途を宣言する。中間画像の深度の次のフレームの初期状態は「深度書き込みの直後」と決めてあり、転送の読み取りのまま終わらせるとその不変条件が破れるためである。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「保証すること」の残しておいた3Dの絵を使う視点

use ash::vk;

use super::提示画像と視点の深度def::提示画像と視点の深度;
use crate::extent::シーンを描く矩形;
use crate::vulkan::graph::{self, パス宣言, パス種別, 画像ハンドル, 画像用途};
use crate::vulkan::残しておく3dの絵def::残しておく3Dの絵の画像組;

#[derive(Clone, Copy)]
pub(super) struct 残しておく3dの絵のハンドル {
    pub(super) 色: 画像ハンドル,
    pub(super) 深度: 画像ハンドル,
}

impl 残しておく3dの絵のハンドル {
    /// @explain 残しておく3Dの絵の色と深度を、そのフレームの初めの絵の有無に応じた初期状態でグラフへ登録する。寸法は描き先の長方形の寸法であり、確保した寸法と同じである。
    pub(super) fn 登録する(グラフ: &mut graph::グラフ<'_>, 絵: 残しておく3Dの絵の画像組, 矩形: シーンを描く矩形) -> Self {
        let 範囲 = 矩形.寸法().to_vulkanの範囲();
        let 色 = グラフ.転送だけに使う画像を登録する(絵.色(), graph::画像アスペクト::カラー, graph::残しておく3dの絵の色の前フレーム直後状態(絵.有無()), 範囲);
        let 深度 = グラフ.画像を登録する(絵.深度().画像(), 絵.深度().ビュー(), graph::画像アスペクト::深度, graph::残しておく3dの絵の深度の前フレーム直後状態(絵.有無()), 範囲);
        Self { 色, 深度 }
    }

    /// @explain 2枚を休むレイアウトへ戻す終端の用途を宣言する。
    pub(super) fn 終端の用途を宣言する(&self, グラフ: &mut graph::グラフ<'_>) {
        グラフ.最終用途を宣言する(self.色, 画像用途::転送元);
        グラフ.最終用途を宣言する(self.深度, 画像用途::深度シェーダー読み);
    }
}

/// @explain 明るさの圧縮を終えた提示画像の描き先の長方形と、中間画像の深度を、残しておく3Dの絵へ写すパス。`写す元`はウインドウの提示画像とその視点の深度である。
pub(super) fn 残しておく3dの絵へ写すパスを宣言する<'a>(写す元: 提示画像と視点の深度, 写す先: 残しておく3dの絵のハンドル, 矩形: シーンを描く矩形) -> パス宣言<'a> {
    let 描き先 = 矩形.to_vulkanの矩形();
    let 提示画像と視点の深度 { 提示画像, 深度 } = 写す元;
    パス宣言::new(
        "残しておく3Dの絵へ写す",
        vec![(提示画像, 画像用途::転送元), (深度, 画像用途::転送元)],
        vec![(写す先.色, 画像用途::転送先), (写す先.深度, 画像用途::転送先)],
        Vec::new(),
        Vec::new(),
        パス種別::転送,
        move |積み先と取り出し口| {
            let 原点 = vk::Offset3D::default();
            let 描き先の原点 = vk::Offset3D {
                x: 描き先.offset.x, y: 描き先.offset.y, z: 0
            };
            let 色の領域 = [複写の領域(vk::ImageAspectFlags::COLOR, 描き先の原点, 原点, 描き先.extent)];
            let 深度の領域 = [複写の領域(vk::ImageAspectFlags::DEPTH, 原点, 原点, 描き先.extent)];
            let 取り出す = |ハンドル| 積み先と取り出し口.宣言済みの画像を参照する(ハンドル);
            let 積み先 = 積み先と取り出し口.積み先();
            // @safety 安全性: command_bufferは命令を積んでいる途中であり、4枚の画像はグラフが導いたバリアで転送元と転送先のレイアウトへ切り替え済みである。
            // 写す先の2枚は描き先の長方形と同じ寸法で確保してあり、中間画像の深度もその寸法で確保してある(`中間画像を合わせた矩形`)。
            unsafe {
                let device = 積み先.論理デバイス();
                device.cmd_copy_image(
                    積み先.コマンドバッファ(),
                    取り出す(提示画像),
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    取り出す(写す先.色),
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &色の領域,
                );
                device.cmd_copy_image(
                    積み先.コマンドバッファ(),
                    取り出す(深度),
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    取り出す(写す先.深度),
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &深度の領域,
                );
            }
        },
    )
}

/// @explain 残しておいた3Dの絵の色を、提示画像の描き先の長方形へ複写するパス。`絵`は登録した残しておく3Dの絵であり、色だけを読む。
pub(super) fn 残しておいた3dの絵を複写するパスを宣言する<'a>(絵: 残しておく3dの絵のハンドル, 提示画像: 画像ハンドル, 矩形: シーンを描く矩形) -> パス宣言<'a> {
    let 描き先 = 矩形.to_vulkanの矩形();
    let 色 = 絵.色;
    パス宣言::new(
        "残しておいた3Dの絵の複写",
        vec![(色, 画像用途::転送元)],
        vec![(提示画像, 画像用途::転送先)],
        Vec::new(),
        Vec::new(),
        パス種別::転送,
        move |積み先と取り出し口| {
            let 描き先の原点 = vk::Offset3D {
                x: 描き先.offset.x, y: 描き先.offset.y, z: 0
            };
            let 領域 = [複写の領域(vk::ImageAspectFlags::COLOR, vk::Offset3D::default(), 描き先の原点, 描き先.extent)];
            let 積み先 = 積み先と取り出し口.積み先();
            // @safety 安全性: command_bufferは命令を積んでいる途中であり、2枚の画像はグラフが導いたバリアで転送元と転送先のレイアウトへ切り替え済みである。
            // 色の画像は描き先の長方形と同じ寸法で確保してあり、長方形は提示画像に収まることを確定のときに確認してある。
            unsafe {
                積み先.論理デバイス().cmd_copy_image(
                    積み先.コマンドバッファ(),
                    積み先と取り出し口.宣言済みの画像を参照する(色),
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    積み先と取り出し口.宣言済みの画像を参照する(提示画像),
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &領域,
                );
            }
        },
    )
}

fn 複写の領域(面: vk::ImageAspectFlags, 元の原点: vk::Offset3D, 先の原点: vk::Offset3D, 範囲: vk::Extent2D) -> vk::ImageCopy {
    let 部分 = vk::ImageSubresourceLayers::default().aspect_mask(面).mip_level(0).base_array_layer(0).layer_count(1);
    vk::ImageCopy::default().src_subresource(部分).src_offset(元の原点).dst_subresource(部分).dst_offset(先の原点).extent(vk::Extent3D {
        width: 範囲.width,
        height: 範囲.height,
        depth: 1,
    })
}
