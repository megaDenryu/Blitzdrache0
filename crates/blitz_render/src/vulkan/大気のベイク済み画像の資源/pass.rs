//! @explain @purpose 大気のベイク済み画像生成パスの宣言。コンピュートでベイク済み画像のストレージ画像を焼く。
//! 本番のフレームの命令を積む工程と読み戻し検査の両方がこの1つの宣言を使うため、検査は本番と同じバリア導出を通る。
//! begin/end renderingは無く、GPU命令をコマンドバッファへ積むクロージャはバインドと計算の発行だけを書く(粒子更新パスと同じ様式)。
//!
//! 書き込み先を「書き画像」として宣言することで、後続パスがこのベイク済み画像を読むときのバリアをグラフが導く。
//! パス名はGPU計器の区間名としてそのまま`--report-gpu-times`の表に現れる。

use ash::vk;

use super::大気のベイク済み画像の生成入力;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::graph::{パス宣言, パス種別, 画像ハンドル, 画像用途};

impl 大気のベイク済み画像の生成入力 {
    pub(crate) fn to生成のパス宣言<'a>(&'a self, パス名: &'static str, 書き込み先: 画像ハンドル, 読み画像: Vec<(画像ハンドル, 画像用途)>) -> パス宣言<'a> {
        パス宣言::new(
            パス名,
            読み画像,
            vec![(書き込み先, 画像用途::コンピュート書き)],
            Vec::new(),
            Vec::new(),
            パス種別::コンピュート,
            move |積み先と取り出し口| {
                // @contract @purpose 宣言(書き:コンピュート書き)が実際の使用と一致することを検査する(判断28: 宣言=真実)。
                // 戻り値のvk::Image自体はディスクリプタセット経由の束縛で既に解決済みのため使わない。
                let _ = 積み先と取り出し口.宣言済みの画像を参照する(書き込み先);

                let 積み先 = 積み先と取り出し口.積み先();
                let device = 積み先.論理デバイス();
                let command_buffer = 積み先.コマンドバッファ();
                let set一覧 = [self.ディスクリプタセット];
                let [横の計算の班数, 縦の計算の班数, 奥の計算の班数] = self.計算の班数;

                // @safety 安全性: command_bufferは命令を積んでいる途中で、pipeline・ディスクリプタセットは生成済み。
                unsafe {
                    device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::COMPUTE, self.pipeline);
                    device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::COMPUTE, self.layout, 0, &set一覧, &[]);
                }
                押し込む(積み先, self);
                // @safety 安全性: 直前にパイプラインとディスクリプタを束縛済みで、計算の班数は寸法から切り上げた正当な値。
                unsafe {
                    device.cmd_dispatch(command_buffer, 横の計算の班数, 縦の計算の班数, 奥の計算の班数);
                }
            },
        )
    }
}

/// @contract 即時定数を持つパスだけが計算の発行前に書く。持たないパスのレイアウトには範囲が無く、書けば
/// 検証層が範囲外として指摘するため、空のバイト列では発行しない。
fn 押し込む(積み先: GPU命令の積み先<'_>, 入力: &大気のベイク済み画像の生成入力) {
    let device = 積み先.論理デバイス();
    let command_buffer = 積み先.コマンドバッファ();
    let バイト列 = 入力.即時定数.バイト列();
    if バイト列.is_empty() {
        return;
    }
    // @safety 安全性: command_bufferは命令を積んでいる途中で、layoutはこの入力のパイプラインのものである。
    // バイト列の長さはパイプラインレイアウトが宣言した即時定数の範囲と、シェーダー側の宣言の両方に一致する。
    unsafe {
        device.cmd_push_constants(command_buffer, 入力.layout, vk::ShaderStageFlags::COMPUTE, 0, &バイト列);
    }
}
