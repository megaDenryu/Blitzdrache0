//! @explain @purpose @contract エディター用の重ね描きの線と三角形を、明るさの圧縮の後の提示画像へ描くパスの宣言と命令を積む工程。
//! 提示画像の今の内容の上へ追記し(LOAD)、シーンの深度を画素段で読む。深度を添付として結ばないのは、シーンを提示画像の中の矩形へ描くとき
//! 深度画像が矩形の寸法であり、提示画像と同じ描画範囲へ添付できないためである。ビューポートとシザーはシーンを描く矩形である。
//! 先に残る線の集まりを1つずつ、集まりごとのビュー射影をプッシュ定数に積んで描き、その後にそのフレームの線と三角形を描く。注視点の印がほかの重ねて描くものより後に塗られる規則を保つためである。
//! そのフレームの線の頂点は頂点バッファの先頭から、三角形の頂点はその後ろから読む。頂点数が0の側は描画命令を積まない。
//! このモジュールは feature `重ね描き` を有効にした構成にだけあり、ゲームの実行ファイルには入らない。

use ash::vk;

use super::全画面の描画::to_f32丸めず符号付き;
use super::提示画像と視点の深度def::提示画像と視点の深度;
use crate::extent::シーンを描く矩形;
use crate::vulkan::frame::描画コマンド::to_f32丸めず;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::graph::{カラー添付列, クリア指定, グラフ, パス宣言, パス種別, 画像用途};
use crate::vulkan::重ね描き::{残る線の集まりの描画入力, 重ね描きのプッシュ定数, 重ね描き描画入力};

/// @explain @contract 視点の入力に線か三角形があるか、描く残る線の集まりがあるなら重ね描きのパスを積み、積んだパスの数を返す。どちらも無い視点は積まず、グラフもバリアも増えない。
/// `描き先`はウインドウの提示画像と、その視点のシーンの深度である。
pub(super) fn 重ね描きを積む<'a>(グラフ: &mut グラフ<'a>, 入力: Option<&'a 重ね描き描画入力>, 描き先: 提示画像と視点の深度, 矩形: シーンを描く矩形) -> usize {
    入力.map_or(0, |入力| {
        グラフ.パスを積む(重ね描きのパスを宣言する(描き先, 入力, 矩形));
        1
    })
}

/// @explain 提示画像へ描き、シーンの深度を読む。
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
        move |積み先と取り出し口| 積む(積み先と取り出し口.積み先(), 入力, 描く範囲),
    )
}

fn 積む(積み先: GPU命令の積み先<'_>, 入力: &重ね描き描画入力, 描く範囲: vk::Rect2D) {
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
    let ディスクリプタセット一覧 = [入力.ディスクリプタセット];
    // @safety 安全性: command_bufferは命令を積んでいる途中であり、layoutとディスクリプタセットは生成済みで互換の組である。同期とレイアウトの切り替えはグラフ実行器が担う。
    unsafe {
        device.cmd_set_viewport(command_buffer, 0, &viewport一覧);
        device.cmd_set_scissor(command_buffer, 0, &シザー一覧);
        device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, 入力.layout, 0, &ディスクリプタセット一覧, &[]);
    }
    let 矩形の原点 = [描く範囲.offset.x, 描く範囲.offset.y];
    for 集まり in 入力.残る線の集まりlist.iter() {
        残る線の集まりを描く(積み先, 入力, 集まり, 矩形の原点);
    }
    そのフレームの線と三角形を描く(積み先, 入力, 矩形の原点);
}

/// @explain 残る線の集まりを1つ、線のパイプラインで描く。プッシュ定数のビュー射影は、集まりの基準位置との差分を織り込んだものである。
fn 残る線の集まりを描く(積み先: GPU命令の積み先<'_>, 入力: &重ね描き描画入力, 集まり: &残る線の集まりの描画入力, 矩形の原点: [i32; 2]) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let プッシュ定数 = 重ね描きのプッシュ定数::new(集まり.ずらし無しのビュー射影, 矩形の原点).toバイト列();
    let 頂点バッファlist = [集まり.頂点バッファ];
    // @safety 安全性: command_bufferは命令を積んでいる途中であり、線のpipeline・layout・集まりの頂点バッファは生成済みで互換の組である。頂点バッファは置いたときの転送の完了を待って書き終えており、
    // 外した集まりのバッファは破棄待ちの列でこのフレームの送信がGPUで終わるまで破棄されない。プッシュ定数のバイト長はlayoutの範囲宣言と同じ`プッシュ定数のバイト長`である。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, 入力.線のpipeline);
        device.cmd_push_constants(command_buffer, 入力.layout, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0, &プッシュ定数);
        device.cmd_bind_vertex_buffers(command_buffer, 0, &頂点バッファlist, &[0]);
        device.cmd_draw(command_buffer, 集まり.頂点の数, 1, 0, 0);
    }
}

/// @explain そのフレームの線と三角形を、そのフレームの頂点バッファから描く。線も三角形も無いフレーム(集まりだけを描くフレーム)は命令を積まない。
fn そのフレームの線と三角形を描く(積み先: GPU命令の積み先<'_>, 入力: &重ね描き描画入力, 矩形の原点: [i32; 2]) {
    if 入力.線の頂点の数 == 0 && 入力.三角形の頂点の数 == 0 {
        return;
    }
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let プッシュ定数 = 重ね描きのプッシュ定数::new(入力.ずらし無しのビュー射影, 矩形の原点).toバイト列();
    let 頂点バッファlist = [入力.頂点バッファ];
    // @safety 安全性: command_bufferは命令を積んでいる途中であり、pipeline・layout・頂点バッファは生成済みで互換の組である。
    // プッシュ定数のバイト長はlayoutの範囲宣言と同じ`プッシュ定数のバイト長`である。
    unsafe {
        device.cmd_push_constants(command_buffer, 入力.layout, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0, &プッシュ定数);
        device.cmd_bind_vertex_buffers(command_buffer, 0, &頂点バッファlist, &[0]);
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
