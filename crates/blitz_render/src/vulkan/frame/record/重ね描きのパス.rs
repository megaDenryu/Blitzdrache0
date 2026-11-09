//! エディター用の重ね描きの線と三角形を、明るさの圧縮の後の提示画像へ描くパスの宣言と記録。
//! 提示画像の今の内容の上へ追記し(LOAD)、シーンの深度を画素段で読む。深度を添付として結ばないのは、シーンを提示画像の中の矩形へ描くとき
//! 深度画像が矩形の寸法であり、提示画像と同じ描画範囲へ添付できないためである。ビューポートとシザーはシーンを描く矩形である。
//! 線の頂点は頂点バッファの先頭から、三角形の頂点はその後ろから読む。0本の側は描画の命令を積まない。

use ash::vk;

use super::全画面の描画::to_f32丸めず符号付き;
use super::提示画像と視点の深度def::提示画像と視点の深度;
use crate::extent::シーンを描く矩形;
use crate::vulkan::frame::描画コマンド::to_f32丸めず;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::graph::{カラー添付列, クリア指定, グラフ, パス宣言, パス種別, 画像用途};
use crate::vulkan::重ね描き::{重ね描きのプッシュ定数, 重ね描き描画入力};

/// 視点が線か三角形を渡したなら重ね描きのパスを積み、積んだパスの数を返す。何も渡さない視点(ゲームのすべての視点)は積まず、グラフもバリアも増えない。
/// `描き先`はウインドウの提示画像と、その視点のシーンの深度である。
pub(super) fn 重ね描きを積む<'a>(グラフ: &mut グラフ<'a>, 入力: Option<&'a 重ね描き描画入力>, 描き先: 提示画像と視点の深度, 矩形: シーンを描く矩形) -> usize {
    入力.map_or(0, |入力| {
        グラフ.パスを積む(重ね描きのパスを宣言する(描き先, 入力, 矩形));
        1
    })
}

/// 提示画像へ描き、シーンの深度を読む。
pub(super) fn 重ね描きのパスを宣言する<'a>(描き先: 提示画像と視点の深度, 入力: &'a 重ね描き描画入力, 矩形: シーンを描く矩形) -> パス宣言<'a> {
    let 描く範囲 = 矩形.to_vulkanの矩形();
    let 提示画像と視点の深度 { 提示画像: カラー, 深度 } = 描き先;
    パス宣言::new(
        "重ね描き",
        vec![(深度, 画像用途::深度シェーダー読み)],
        vec![(カラー, 画像用途::カラー出力)],
        Vec::new(),
        Vec::new(),
        パス種別::グラフィックス {
            カラー: カラー添付列::色だけ(カラー),
            深度: None,
            クリア指定: クリア指定::ロードする,
        },
        move |積み先と取り出し口| 記録する(積み先と取り出し口.積み先(), 入力, 描く範囲),
    )
}

fn 記録する(積み先: GPU命令の積み先<'_>, 入力: &重ね描き描画入力, 描く範囲: vk::Rect2D) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let viewport一覧 = [vk::Viewport::default()
        .x(to_f32丸めず符号付き(描く範囲.offset.x))
        .y(to_f32丸めず符号付き(描く範囲.offset.y))
        .width(to_f32丸めず(描く範囲.extent.width))
        .height(to_f32丸めず(描く範囲.extent.height))
        .min_depth(0.0)
        .max_depth(1.0)];
    let シザー一覧 = [描く範囲];
    let プッシュ定数 = 重ね描きのプッシュ定数::new(入力.ずらし無しのビュー射影, [描く範囲.offset.x, 描く範囲.offset.y]).toバイト列();
    let ディスクリプタセット一覧 = [入力.ディスクリプタセット];
    let 頂点バッファ一覧 = [入力.頂点バッファ];
    // 安全性: command_bufferは記録中であり、pipeline・layout・ディスクリプタセット・頂点バッファは生成済みで互換の組である。
    // プッシュ定数のバイト長はlayoutの範囲宣言と同じ`プッシュ定数のバイト長`である。同期とレイアウトの切り替えはグラフ実行器が担う。
    unsafe {
        device.cmd_set_viewport(command_buffer, 0, &viewport一覧);
        device.cmd_set_scissor(command_buffer, 0, &シザー一覧);
        device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, 入力.layout, 0, &ディスクリプタセット一覧, &[]);
        device.cmd_push_constants(command_buffer, 入力.layout, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0, &プッシュ定数);
        device.cmd_bind_vertex_buffers(command_buffer, 0, &頂点バッファ一覧, &[0]);
        if 入力.線の頂点の数 > 0 {
            device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, 入力.線のpipeline);
            device.cmd_draw(command_buffer, 入力.線の頂点の数, 1, 0, 0);
        }
        if 入力.三角形の頂点の数 > 0 {
            device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, 入力.三角形のpipeline);
            device.cmd_draw(command_buffer, 入力.三角形の頂点の数, 1, 入力.線の頂点の数, 0);
        }
    }
}
