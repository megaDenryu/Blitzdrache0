//! @explain @contract 局所可視性補正の2本のパスの宣言。遮蔽の標本化が深度から生の可視度を書き、両側ぼかしが同じ面に載る画素の間だけで均す。
//! 2本を1つのファイルへ置くのは、この順そのものが担当する関心事だからである。ぼかしを先に置けば前フレームの生の可視度を
//! 均すことになり、標本の回転の違いが1フレーム遅れて現れる。
//! 注意: どちらのパスも深度を`深度コンピュート読み`で読む。深度プリパスが書いた後・シーン描画が読む前に置くことは
//! 積み込む側(`フレームのグラフの組み立て`)の担当であり、この2本は順序を1つも知らない。

use ash::vk;

use crate::extent::シーンの描画寸法;
use crate::vulkan::graph::{GPU命令の積み先と宣言済み資源の取り出し口, パス宣言, パス種別, 画像ハンドル, 画像用途};
use crate::vulkan::局所可視性の資源def::局所可視性描画入力;
use crate::積むパスの名前;

/// @coupled 1班が覆う画素の一辺。`shaders/local_visibility_occlusion.slang`と`local_visibility_blur.slang`の
/// `threadsPerSide`と一致させる。食い違うと画面の一部が書かれないまま残る。
const 班の一辺: u32 = 8;

pub(super) fn 遮蔽の標本化パスを宣言する<'a>(深度: 画像ハンドル, 生: 画像ハンドル, 入力: &'a 局所可視性描画入力, 寸法: シーンの描画寸法) -> パス宣言<'a> {
    パス宣言::new(
        積むパスの名前::局所可視性の遮蔽の標本化,
        vec![(深度, 画像用途::深度コンピュート読み)],
        vec![(生, 画像用途::コンピュート書き)],
        Vec::new(),
        Vec::new(),
        パス種別::コンピュート,
        move |積み先と取り出し口| コンピュートを積む(積み先と取り出し口, 入力, 入力.遮蔽の標本化パイプライン, 班数(寸法)),
    )
}

pub(super) fn 両側ぼかしパスを宣言する<'a>(深度: 画像ハンドル, 生: 画像ハンドル, ぼかし後: 画像ハンドル, 入力: &'a 局所可視性描画入力, 寸法: シーンの描画寸法) -> パス宣言<'a> {
    パス宣言::new(
        積むパスの名前::局所可視性の両側ぼかし,
        vec![(深度, 画像用途::深度コンピュート読み), (生, 画像用途::コンピュート記憶読み)],
        vec![(ぼかし後, 画像用途::コンピュート書き)],
        Vec::new(),
        Vec::new(),
        パス種別::コンピュート,
        move |積み先と取り出し口| コンピュートを積む(積み先と取り出し口, 入力, 入力.両側ぼかしパイプライン, 班数(寸法)),
    )
}

/// @explain 画面を覆うのに要る班の数。端の班がはみ出す画素は、シェーダーの側が寸法との比較で捨てる。
fn 班数(寸法: シーンの描画寸法) -> [u32; 3] {
    [寸法.幅().div_ceil(班の一辺), 寸法.高さ().div_ceil(班の一辺), 1]
}

fn コンピュートを積む(積み先と取り出し口: &GPU命令の積み先と宣言済み資源の取り出し口, 入力: &局所可視性描画入力, pipeline: vk::Pipeline, 班数: [u32; 3]) {
    let device = 積み先と取り出し口.積み先().論理デバイス();
    let command_buffer = 積み先と取り出し口.積み先().コマンドバッファ();
    let セット一覧 = [入力.セット];
    // @safety 安全性: command_bufferは命令を積んでいる途中で、pipeline・layout・セットは生成済み。定数の長さはレイアウトが宣言した範囲と一致する。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::COMPUTE, pipeline);
        device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::COMPUTE, 入力.レイアウト, 0, &セット一覧, &[]);
        device.cmd_push_constants(command_buffer, 入力.レイアウト, vk::ShaderStageFlags::COMPUTE, 0, &入力.即時定数);
        device.cmd_dispatch(command_buffer, 班数[0], 班数[1], 班数[2]);
    }
}
