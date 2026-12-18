//! @explain @purpose @contract @coupled 自動露出の3本のパスの宣言。消去でヒストグラムを0へ戻し、集計でHDR中間画像を数え、導出と適応で露出状態を更新する。
//! 3本を1つのファイルへ置くのは、この順そのものが担当する関心事だからである。消去を落とせば前フレームの件数へ積み増した分布になり、導出を集計より前へ置けば1フレーム前の分布から補正段を作る。
//! 注意: 集計はHDR中間画像を`シェーダー読みコンピュート段`で読む。光のにじみの縮小チェーンが同じ画像を画素段で読むため、同じレイアウトの読みどうしになりバリアが省ける。

use ash::vk;

use crate::extent::シーンの描画寸法;
use crate::vulkan::graph::{GPU命令の積み先と宣言済み資源の取り出し口, バッファハンドル, バッファ用途, パス宣言, パス種別, 画像ハンドル, 画像用途};
use crate::vulkan::自動露出の資源::{ヒストグラムのバイト数, 自動露出描画入力};

/// @contract @coupled 集計の1班が覆う画素の一辺。`shaders/auto_exposure_histogram.slang`の`threadsPerSide`と一致させる。
const 集計の班の一辺: u32 = 16;

pub(super) fn ヒストグラム消去パスを宣言する<'a>(ヒストグラム: バッファハンドル) -> パス宣言<'a> {
    パス宣言::new(
        "自動露出のヒストグラム消去",
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![(ヒストグラム, バッファ用途::消去の書き込み)],
        パス種別::転送,
        move |積み先と取り出し口| {
            let バッファ = 積み先と取り出し口.宣言済みのバッファを参照する(ヒストグラム);
            // @safety 安全性: コマンドバッファは命令を積んでいる途中で、埋める長さは確保長ぴったりである。
            unsafe { 積み先と取り出し口.積み先().論理デバイス().cmd_fill_buffer(積み先と取り出し口.積み先().コマンドバッファ(), バッファ, 0, ヒストグラムのバイト数(), 0) };
        },
    )
}

pub(super) fn hdr集計パスを宣言する<'a>(hdr: 画像ハンドル, ヒストグラム: バッファハンドル, 入力: &'a 自動露出描画入力, 寸法: シーンの描画寸法) -> パス宣言<'a> {
    let 寸法 = 寸法.to_vulkanの範囲();
    パス宣言::new(
        "自動露出のヒストグラム集計",
        vec![(hdr, 画像用途::シェーダー読みコンピュート段)],
        Vec::new(),
        Vec::new(),
        vec![(ヒストグラム, バッファ用途::コンピュート読み書き)],
        パス種別::コンピュート,
        move |積み先と取り出し口| {
            let _ = 積み先と取り出し口.宣言済みのバッファを参照する(ヒストグラム);
            let mut 定数 = [0u8; 8];
            定数[..4].copy_from_slice(&寸法.width.to_le_bytes());
            定数[4..].copy_from_slice(&寸法.height.to_le_bytes());
            let 班数 = [寸法.width.div_ceil(集計の班の一辺), 寸法.height.div_ceil(集計の班の一辺), 1];
            コンピュートを積む(積み先と取り出し口, 入力.集計パイプライン, 入力.集計レイアウト, 入力.セット, &定数, 班数);
        },
    )
}

pub(super) fn 露出導出と適応パスを宣言する<'a>(ヒストグラム: バッファハンドル, 露出状態: バッファハンドル, 入力: &'a 自動露出描画入力) -> パス宣言<'a> {
    パス宣言::new(
        "自動露出の導出と適応",
        Vec::new(),
        Vec::new(),
        vec![(ヒストグラム, バッファ用途::コンピュート読み)],
        vec![(露出状態, バッファ用途::コンピュート読み書き)],
        パス種別::コンピュート,
        move |積み先と取り出し口| {
            let _ = 積み先と取り出し口.宣言済みのバッファを参照する(露出状態);
            let mut 定数 = [0u8; 24];
            for (バイト, 値) in 定数.chunks_exact_mut(4).zip(入力.導出の即時定数) {
                バイト.copy_from_slice(&値.to_le_bytes());
            }
            コンピュートを積む(積み先と取り出し口, 入力.導出パイプライン, 入力.導出レイアウト, 入力.セット, &定数, [1, 1, 1]);
        },
    )
}

fn コンピュートを積む(積み先と取り出し口: &GPU命令の積み先と宣言済み資源の取り出し口, pipeline: vk::Pipeline, layout: vk::PipelineLayout, セット: vk::DescriptorSet, 定数: &[u8], 班数: [u32; 3]) {
    let device = 積み先と取り出し口.積み先().論理デバイス();
    let command_buffer = 積み先と取り出し口.積み先().コマンドバッファ();
    let セット一覧 = [セット];
    // @safety 安全性: command_bufferは命令を積んでいる途中で、pipeline・layout・セットは生成済み。定数の長さはレイアウトが宣言した範囲と一致する。
    unsafe {
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::COMPUTE, pipeline);
        device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::COMPUTE, layout, 0, &セット一覧, &[]);
        device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::COMPUTE, 0, 定数);
        device.cmd_dispatch(command_buffer, 班数[0], 班数[1], 班数[2]);
    }
}
