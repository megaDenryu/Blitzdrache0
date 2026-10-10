//! 全画面三角形パス(明るさの圧縮・光のにじみ・時間再構成)の共通描画コマンド:
//! ビューポート/シザー設定・バインド・任意のプッシュ定数・3頂点ドロー。
//! ビューポートとシザーは描く範囲の矩形であり、描き込む画像の全体を描くパスは原点を左上の角に置いた矩形(`画像の全体`)を渡す。

use ash::vk;

use crate::vulkan::command_sink::GPU命令の積み先;
use crate::vulkan::frame::draw_commands::u32を丸めずf32へ変換する;
use crate::vulkan::graph::クリア指定;

/// 前提: command_bufferは記録中で、pipeline・layout・ディスクリプタセットは互換の組として
/// 生成済み。プッシュ定数を渡す場合、そのバイト数はlayoutのFRAGMENT範囲宣言と一致すること。
pub(super) fn コマンドを積む(積み先: GPU命令の積み先<'_>, pipeline: vk::Pipeline, layout: vk::PipelineLayout, ディスクリプタセット: vk::DescriptorSet, 描く範囲: vk::Rect2D, プッシュ定数: Option<&[u8]>) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let viewport = vk::Viewport::default()
        .x(i32を丸めずf32へ変換する(描く範囲.offset.x))
        .y(i32を丸めずf32へ変換する(描く範囲.offset.y))
        .width(u32を丸めずf32へ変換する(描く範囲.extent.width))
        .height(u32を丸めずf32へ変換する(描く範囲.extent.height))
        .min_depth(0.0)
        .max_depth(1.0);
    let viewport一覧 = [viewport];
    let シザー一覧 = [描く範囲];
    let ディスクリプタセット一覧 = [ディスクリプタセット];

    // 安全性: 上記前提のとおり。バインドとドローだけで、同期・レイアウト切り替えはグラフ実行器が担う。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, pipeline);
        device.cmd_set_viewport(command_buffer, 0, &viewport一覧);
        device.cmd_set_scissor(command_buffer, 0, &シザー一覧);
        device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, layout, 0, &ディスクリプタセット一覧, &[]);
        if let Some(バイト列) = プッシュ定数 {
            device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::FRAGMENT, 0, バイト列);
        }
        device.cmd_draw(command_buffer, 3, 1, 0, 0);
    }
}

/// 描き込む画像の全体を覆う、原点を左上の角に置いた描く範囲。
pub(super) fn 画像の全体(寸法: vk::Extent2D) -> vk::Rect2D {
    vk::Rect2D {
        offset: vk::Offset2D { x: 0, y: 0 },
        extent: 寸法,
    }
}

/// 描く範囲の左上の角(画素の位置。提示画像の寸法の内側でありi32の範囲は実運用で16ビットに収まる)をビューポートの座標へ変換する。i32からf32へはFromが無いため、i16を経由してasキャストを避ける。
pub(super) fn i32を丸めずf32へ変換する(値: i32) -> f32 {
    f32::from(i16::try_from(値).unwrap_or_else(|_| panic!("描く範囲の原点がi16に収まらない: {値}")))
}

/// 全画面三角形のパス用のクリア指定。クリア指定enumがロード(内容未定義の画像では不可)とクリアの2択のため黒でクリアする。
///
/// 注意: 明るさの圧縮のパスはスワップチェーンの全面を描画の範囲としてこの黒で消去し、シーンを描く矩形だけを描く。矩形の外の画素はこのクリア値で定まり、表示に出る。
/// 黒以外へ変えると、エディターのシーンビューの外の色が変わる。中間画像の全体を描く他のパス(光のにじみ・時間再構成)では、全画素を上書きするためクリア値は表示に影響しない。
pub(super) fn 黒クリア() -> クリア指定 {
    let 黒 = crate::clear_color::クリアカラー::try_new(0.0, 0.0, 0.0, 1.0).unwrap_or_else(|誤り| panic!("全画面パスのクリア色生成が失敗した(実装のバグ): {誤り}"));
    クリア指定::クリアする { カラー: 黒 }
}
