//! 開発用UI描画パスの宣言(判断33・34)。宣言は2つある。シーンを描くフレームでは、シーン(+粒子)と同じカラーアタッチメントへ追記描画する(loadOpはLOAD側、深度なし)。3Dのパスを積まないフレームでは、提示画像の全面を黒で消去してからUIを描く。
//! 描くメッシュが1つも無いフレームも、提示画像を未定義の内容のまま提示しないよう黒の消去だけは行う。
//! 頂点/インデックスバッファは呼び出し元が既にホスト可視バッファへ書き込み済みで、束縛は1回だけ行い、メッシュごとの範囲は`cmd_draw_indexed`のfirst_index/vertex_offsetで指定する。
//! UIテクスチャの部分の書き換えを写すフレームでは、どちらの宣言もUIの描画パスより前に転送のパスを1本積み、書き換えた画像をUIの描画パスの読みとして宣言する。

use ash::vk;

use super::fullscreen_draw;
use crate::extent::提示の寸法;
use crate::vulkan::command_sink::GPU命令の積み先;
use crate::vulkan::frame::UI描画入力;
use crate::vulkan::graph::{カラー添付列, クリア指定, グラフ, パス宣言, パス種別, 画像ハンドル, 画像用途};
use crate::vulkan::ui::部分の書き換え;

/// シーンを描いたフレームで、提示画像の今の内容の上へUIを重ねるパスを積む。
pub(super) fn ui描画パスを積む<'a>(グラフ: &mut グラフ<'a>, カラー: 画像ハンドル, ui入力: &'a UI描画入力, 寸法: 提示の寸法) {
    パスを積む(グラフ, "UI描画", カラー, Some(ui入力), 寸法, クリア指定::ロードする);
}

/// 3Dのパスを積まないフレームで、提示画像の全面を黒で消去してからUIを描くパスを積む。`ui入力`が`None`なら黒で消去するだけである。
pub(super) fn 黒で消去してuiを描くパスを積む<'a>(グラフ: &mut グラフ<'a>, カラー: 画像ハンドル, ui入力: Option<&'a UI描画入力>, 寸法: 提示の寸法) {
    パスを積む(グラフ, "UIだけの描画", カラー, ui入力, 寸法, fullscreen_draw::黒クリア());
}

// UIテクスチャの部分の転送があれば先に積み、その画像を読みとして宣言したUIの描画パスを積む。
fn パスを積む<'a>(グラフ: &mut グラフ<'a>, 名前: &'static str, カラー: 画像ハンドル, ui入力: Option<&'a UI描画入力>, 寸法: 提示の寸法, クリア: クリア指定) {
    let 読み画像 = ui入力.map_or_else(Vec::new, |入力| 部分の書き換え::uiテクスチャの部分の転送を積む(グラフ, &入力.部分の転送));
    let 寸法 = 寸法.vulkanの範囲へ写す();
    グラフ.パスを積む(パス宣言::生成する(
        名前,
        読み画像,
        vec![(カラー, 画像用途::カラー出力)],
        Vec::new(),
        Vec::new(),
        パス種別::グラフィックス {
            カラー: カラー添付列::色だけ(カラー),
            深度: None,
            クリア指定: クリア,
        },
        move |積み先と取り出し口| {
            if let Some(入力) = ui入力 {
                記録する(積み先と取り出し口.積み先(), 入力, 寸法);
            }
        },
    ));
}

fn 記録する(積み先: GPU命令の積み先<'_>, ui入力: &UI描画入力, 寸法: vk::Extent2D) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let viewport = vk::Viewport::default()
        .x(0.0)
        .y(0.0)
        .width(寸法幅をf32へ変換する(寸法.width))
        .height(寸法幅をf32へ変換する(寸法.height))
        .min_depth(0.0)
        .max_depth(1.0);
    let viewport一覧 = [viewport];
    let 画面寸法バイト列 = 画面寸法プッシュ定数バイト列を作る(寸法);
    let 頂点バッファ一覧 = [ui入力.頂点バッファ];
    let 頂点ずらし量一覧 = [0u64];

    // 安全性: command_bufferは記録中で、pipeline・layout・両バッファは生成済み。
    // 頂点/インデックスバッファの束縛はここで1回だけ行い、メッシュごとの範囲は
    // 後続ループのfirst_index/vertex_offsetで指定する。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, ui入力.pipeline);
        device.cmd_set_viewport(command_buffer, 0, &viewport一覧);
        device.cmd_push_constants(command_buffer, ui入力.layout, vk::ShaderStageFlags::VERTEX, 0, &画面寸法バイト列);
        device.cmd_bind_vertex_buffers(command_buffer, 0, &頂点バッファ一覧, &頂点ずらし量一覧);
        device.cmd_bind_index_buffer(command_buffer, ui入力.インデックスバッファ, 0, vk::IndexType::UINT32);
    }

    for 項目 in &ui入力.項目一覧 {
        let シザー一覧 = [項目.シザー];
        let ディスクリプタセット一覧 = [項目.ディスクリプタセット];
        // 安全性: command_bufferは記録中で、ディスクリプタセットは呼び出し元が
        // 今フレームぶん生成済み。
        unsafe {
            device.cmd_set_scissor(command_buffer, 0, &シザー一覧);
            device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, ui入力.layout, 0, &ディスクリプタセット一覧, &[]);
            device.cmd_draw_indexed(command_buffer, 項目.インデックス数, 1, 項目.インデックス要素ずらし量, 項目.頂点要素ずらし量, 0);
        }
    }
}

fn 画面寸法プッシュ定数バイト列を作る(寸法: vk::Extent2D) -> [u8; 8] {
    let 幅 = 寸法幅をf32へ変換する(寸法.width);
    let 高さ = 寸法幅をf32へ変換する(寸法.height);
    let mut バイト列 = [0u8; 8];
    バイト列[0..4].copy_from_slice(&幅.to_le_bytes());
    バイト列[4..8].copy_from_slice(&高さ.to_le_bytes());
    バイト列
}

/// ウィンドウ寸法(u32、実運用では65535を超えない)をf32へ変換する。
/// u32→f32はFrom/TryFromが無いため、u16を経由してasキャストを避ける
/// (`vulkan::frame::draw_commands`と同じ変換の規則)。
fn 寸法幅をf32へ変換する(値: u32) -> f32 {
    let 値u16 = u16::try_from(値).unwrap_or_else(|_| panic!("ウィンドウ寸法がu16に収まらない: {値}"));
    f32::from(値u16)
}
