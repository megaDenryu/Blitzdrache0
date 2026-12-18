//! @purpose @explain 1つのジオメトリの、どの範囲を何個描くかを表す描画発行。シーン・深度プリパス・影・簡単な陰影のどのパスでも同じ使われ方をするため、
//! どのパイプラインで描くかを持つ`ジオメトリ入力`と`シャドウ描画入力`から切り出し、束縛と描画の4つの命令をこの型の1か所で積む。

use ash::vk;

use super::共有セットの束縛;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

/// @explain @coupled `先頭インデックス`はこの発行が描き始めるインデックスの位置であり、プリミティブごとに発行を分けるためメッシュ全体の先頭とは限らない。
/// `頂点基準`はインデックスの値へ足す頂点番号であり、プリミティブが自分の頂点範囲を持つ形式のために運ぶ。
/// `インスタンス数`はこの発行で描く個体の数であり、通常メッシュと地形は1、インスタンス群はそのLOD段の可視数、影ではその距離区分のライト視錐台が通した数である。
/// `先頭インスタンス`は可視ID列のうちこの発行が読み始める位置であり、頂点シェーダーは`SV_StartInstanceLocation`でこの値を受け取り`SV_InstanceID`に足して可視ID列を参照する。
#[derive(Clone, Copy)]
pub(crate) struct ジオメトリの描画発行 {
    pub(crate) ジオメトリセット: vk::DescriptorSet,
    pub(crate) 頂点バッファ: vk::Buffer,
    pub(crate) インデックスバッファ: vk::Buffer,
    pub(crate) 先頭インデックス: u32,
    pub(crate) インデックス数: u32,
    pub(crate) 頂点基準: i32,
    pub(crate) インスタンス数: u32,
    pub(crate) 先頭インスタンス: u32,
}

impl ジオメトリの描画発行 {
    /// @explain @contract ジオメトリのセット(set1)を`layout`で結び、頂点とインデックスのバッファを結んで、インデックス描画を1回積む。
    /// 前提: 呼び出し側が、`layout`と互換なパイプラインを結び、プッシュ定数を積んでから呼ぶ。
    pub(crate) fn ジオメトリを束縛して描画命令を積む(&self, 積み先: GPU命令の積み先<'_>, layout: vk::PipelineLayout) {
        let device = 積み先.論理デバイス();
        let command_buffer = 積み先.コマンドバッファ();
        // @safety 安全性: command_bufferは命令を積んでいる途中で、この発行のバッファとディスクリプタセットは生成済みであり、layoutはジオメトリのセットの位置を宣言している。
        unsafe {
            device.cmd_bind_descriptor_sets(command_buffer, vk::PipelineBindPoint::GRAPHICS, layout, 共有セットの束縛::ジオメトリのセット番号, &[self.ジオメトリセット], &[]);
            device.cmd_bind_vertex_buffers(command_buffer, 0, &[self.頂点バッファ], &[0]);
            device.cmd_bind_index_buffer(command_buffer, self.インデックスバッファ, 0, vk::IndexType::UINT32);
            device.cmd_draw_indexed(command_buffer, self.インデックス数, self.インスタンス数, self.先頭インデックス, self.頂点基準, self.先頭インスタンス);
        }
    }
}
