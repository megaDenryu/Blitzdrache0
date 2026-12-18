//! @explain @contract @purpose @see 開発用UI描画パスの宣言(`_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md` の判断33・34)。宣言は2つある。シーンを描くフレームでは、シーン(+粒子)と同じカラーアタッチメントへ追記描画する(loadOpはLOAD側、深度なし)。3Dのパスを積まないフレームでは、提示画像の全面を黒で消去してからUIを描く。
//! 描くメッシュが1つも無いフレームも、提示画像を未定義の内容のまま提示しないよう黒の消去だけは行う。
//! 頂点/インデックスバッファは、このフレームのバッファ(呼び出し元が既にホスト可視バッファへ書き込み済み)か、使い回すUIメッシュを配置済みのバッファ(デバイスローカル)である。
//! 項目を描く順にたどり、読むバッファが前の項目と違うときだけ束縛し直す。メッシュごとの範囲は`cmd_draw_indexed`のfirst_index/vertex_offsetで指定する。
//! UIテクスチャの部分の書き換えを写すフレームと、使い回すUIメッシュをGPUメモリに配置するフレームでは、どちらの宣言もUIの描画パスより前に転送のパスを積み、書き換えた画像をUIの描画パスが読む画像として宣言する。

use ash::vk;

use super::全画面の描画;
use crate::extent::提示の寸法;
use crate::vulkan::frame::{UIメッシュのバッファの束縛, UI描画入力};
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::graph::{カラー添付列, クリア指定, グラフ, パス宣言, パス種別, 画像ハンドル, 画像用途};
use crate::vulkan::ui::{一部の書き換え, 使い回すuiメッシュのgpu転送を積む};

/// @explain シーンを描いたフレームで、提示画像の今の内容の上へUIを重ねるパスを積む。
pub(super) fn ui描画パスを積む<'a>(グラフ: &mut グラフ<'a>, カラー: 画像ハンドル, ui入力: &'a UI描画入力, 寸法: 提示の寸法) {
    パスを積む(グラフ, "UI描画", カラー, Some(ui入力), 寸法, クリア指定::ロードする);
}

/// @explain 3Dのパスを積まないフレームで、提示画像の全面を黒で消去してからUIを描くパスを積む。`ui入力`が`None`なら黒で消去するだけである。
pub(super) fn 黒で消去してuiを描くパスを積む<'a>(グラフ: &mut グラフ<'a>, カラー: 画像ハンドル, ui入力: Option<&'a UI描画入力>, 寸法: 提示の寸法) {
    パスを積む(グラフ, "UIだけの描画", カラー, ui入力, 寸法, 全画面の描画::黒クリア());
}

// @explain 使い回すUIメッシュのGPU転送とUIテクスチャの部分転送があれば先に積み、部分転送の画像を読む画像として宣言したUIの描画パスを積む。
fn パスを積む<'a>(グラフ: &mut グラフ<'a>, 名前: &'static str, カラー: 画像ハンドル, ui入力: Option<&'a UI描画入力>, 寸法: 提示の寸法, クリア: クリア指定) {
    if let Some(入力) = ui入力 {
        使い回すuiメッシュのgpu転送を積む(グラフ, &入力.使い回すメッシュのgpu転送);
    }
    let 読む画像list = ui入力.map_or_else(Vec::new, |入力| 一部の書き換え::uiテクスチャの部分転送を積む(グラフ, &入力.部分転送));
    let 寸法 = 寸法.to_vulkanの範囲();
    グラフ.パスを積む(パス宣言::new(
        名前,
        読む画像list,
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
                積む(積み先と取り出し口.積み先(), 入力, 寸法);
            }
        },
    ));
}

fn 積む(積み先: GPU命令の積み先<'_>, ui入力: &UI描画入力, 寸法: vk::Extent2D) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let viewport = vk::Viewport::default().x(0.0).y(0.0).width(to_f32の寸法値(寸法.width)).height(to_f32の寸法値(寸法.height)).min_depth(0.0).max_depth(1.0);
    let viewport一覧 = [viewport];
    let 画面寸法バイト列 = to画面寸法プッシュ定数バイト列(寸法);

    // @safety 安全性: command_bufferは命令を積んでいる途中で、pipeline・layoutは生成済み。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, ui入力.pipeline);
        device.cmd_set_viewport(command_buffer, 0, &viewport一覧);
        device.cmd_push_constants(command_buffer, ui入力.layout, vk::ShaderStageFlags::VERTEX, 0, &画面寸法バイト列);
    }

    let mut 束縛中のバッファ: Option<UIメッシュのバッファの束縛> = None;
    for 項目 in &ui入力.項目一覧 {
        let 束縛 = ui入力.項目のバッファの束縛(項目);
        if 束縛中のバッファ != Some(束縛) {
            バッファを束縛する(積み先, 束縛);
            束縛中のバッファ = Some(束縛);
        }
        let シザー一覧 = [項目.シザー];
        let ディスクリプタセット一覧 = [項目.ディスクリプタセット];
        // @safety 安全性: command_bufferは命令を積んでいる途中で、ディスクリプタセットは呼び出し元が
        // 今フレームぶん生成済み。
        unsafe {
            device.cmd_set_scissor(command_buffer, 0, &シザー一覧);
            device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, ui入力.layout, 0, &ディスクリプタセット一覧, &[]);
            device.cmd_draw_indexed(command_buffer, 項目.インデックス数, 1, 項目.先頭インデックスの番号, 項目.先頭頂点の番号, 0);
        }
    }
}

// @explain 頂点のバッファを先頭から、インデックスのバッファを束縛の開始位置から読むよう束縛する。
fn バッファを束縛する(積み先: GPU命令の積み先<'_>, 束縛: UIメッシュのバッファの束縛) {
    let 頂点バッファ一覧 = [束縛.頂点のバッファ];
    let 頂点バッファの開始バイト位置list = [0u64];
    // @safety @external 安全性: command_bufferは命令を積んでいる途中で、両バッファは生成済みであり、このフレームの描画が終わるまで破棄しない(このフレームのバッファはスロットごとに持ち、配置済みのバッファは破棄待ちが進行中フレーム数ぶん待つ)。
    // インデックスの開始バイト位置は頂点のバイト列の長さ(頂点1つ20バイトの倍数)であり、UINT32のインデックスが求める4の倍数である。
    unsafe {
        積み先.論理デバイス().cmd_bind_vertex_buffers(積み先.コマンドバッファ(), 0, &頂点バッファ一覧, &頂点バッファの開始バイト位置list);
        積み先
            .論理デバイス()
            .cmd_bind_index_buffer(積み先.コマンドバッファ(), 束縛.インデックスのバッファ, 束縛.インデックスの開始バイト位置, vk::IndexType::UINT32);
    }
}

fn to画面寸法プッシュ定数バイト列(寸法: vk::Extent2D) -> [u8; 8] {
    let 幅 = to_f32の寸法値(寸法.width);
    let 高さ = to_f32の寸法値(寸法.height);
    let mut バイト列 = [0u8; 8];
    バイト列[0..4].copy_from_slice(&幅.to_le_bytes());
    バイト列[4..8].copy_from_slice(&高さ.to_le_bytes());
    バイト列
}

/// @explain @purpose @coupled ウインドウ寸法(u32、実運用では65535を超えない)をf32へ変換する。
/// u32→f32はFrom/TryFromが無いため、u16を経由してasキャストを避ける
/// (`vulkan::frame::描画コマンド`と同じ変換の規則)。
fn to_f32の寸法値(値: u32) -> f32 {
    let 値u16 = u16::try_from(値).unwrap_or_else(|_| panic!("ウインドウ寸法がu16に収まらない: {値}"));
    f32::from(値u16)
}
