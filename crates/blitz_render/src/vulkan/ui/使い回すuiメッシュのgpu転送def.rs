//! 使い回すUIメッシュのGPU転送: このフレームから使い回すUIメッシュをGPUメモリに配置するために、転送元(ホスト可視)から送り先のバッファ(デバイスローカル)へコピーする転送1件と、その一覧を積む転送のパス。
//! 受け取るのは転送の一覧、積むのは、コピーの全部と、コピーした頂点とインデックスを読む前にコピーを終えるバリアを持つ転送のパス1本である。テクスチャの部分転送と同じく、UIの描画パスより前に同じフレームの中で積み、送り終わりをCPUで待たない。
//!
//! 注意: 送り先のバッファはグラフへ登録しない。登録しないとグラフはバリアを導かないため、このパスがコピーの後に自分でバリアを積む。
//! バリアの後の範囲は、同じキューへ後に積んだ全部の命令に及ぶ。そのため、同じフレームで後に積むウインドウのUIの描画パスと、後のフレームのUIの描画パスも、コピーし終えた頂点とインデックスを読む。
//! 送り先は確保した直後のバッファであり、前に読んだ命令が無いので、コピーの前に置くバリアは要らない。転送元は確保した直後にホストが書き終えたバッファであり、送信がホストの書き込みを見せる。

use std::sync::Arc;

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;
use crate::vulkan::graph;
use crate::使い回すuiメッシュdef::使い回すUIメッシュ;

const パス名: &str = "使い回すUIメッシュのGPU転送";

/// GPUへ送るUIメッシュとは、そのフレームの組み立てがGPUメモリに新しく配置すると決めた使い回すUIメッシュと、その送り先のバッファの組のことである。
pub(super) struct GPUへ送るUIメッシュ {
    pub(super) メッシュ: Arc<使い回すUIメッシュ>,
    pub(super) 送り先: vk::Buffer, // 頂点を先頭から、インデックスをその直後から配置するデバイスローカルのバッファ
}

/// 使い回すUIメッシュのGPU転送とは、転送元のバッファの開始位置から、送り先のバッファの先頭へ、1つの使い回すUIメッシュの頂点とインデックスのバイト列をコピーする1件の転送のことである。
#[derive(Debug, Clone, Copy)]
pub(crate) struct 使い回すUIメッシュのGPU転送 {
    元のバッファ: vk::Buffer,
    元の開始位置: vk::DeviceSize,
    送り先: vk::Buffer,
    バイト数: vk::DeviceSize,
}

impl 使い回すUIメッシュのGPU転送 {
    pub(super) fn new(元のバッファ: vk::Buffer, 元の開始位置: vk::DeviceSize, 送り先: vk::Buffer, バイト数: vk::DeviceSize) -> Self {
        Self {
            元のバッファ,
            元の開始位置,
            送り先,
            バイト数,
        }
    }

    fn コピーを積む(&self, 積み先: GPU命令の積み先<'_>) {
        let 領域 = vk::BufferCopy::default().src_offset(self.元の開始位置).dst_offset(0).size(self.バイト数);
        // 安全性: command_bufferは積み込み中である。転送元はこの開始位置からバイト数ぶんを書き終えており、書き換えず、配置係がこのフレームの描画の完了を待つまで捨てない。送り先は同じバイト数で確保した直後のバッファである。
        unsafe { 積み先.論理デバイス().cmd_copy_buffer(積み先.コマンドバッファ(), self.元のバッファ, self.送り先, &[領域]) };
    }
}

/// 転送があれば、コピーの全部と、コピーした頂点とインデックスを読む前にコピーを終えるバリアを持つ転送のパスを1本積む。転送が無ければ何も積まない。
pub(crate) fn 使い回すuiメッシュのgpu転送を積む<'a>(グラフ: &mut graph::グラフ<'a>, 転送一覧: &'a [使い回すUIメッシュのGPU転送]) {
    if 転送一覧.is_empty() {
        return;
    }
    グラフ.パスを積む(graph::パス宣言::new(パス名, Vec::new(), Vec::new(), Vec::new(), Vec::new(), graph::パス種別::転送, move |積み先と取り出し口| {
        コピーとバリアを積む(積み先と取り出し口.積み先(), 転送一覧);
    }));
}

// 転送を一覧の順に積み、最後に、全部のコピーの書き込みを頂点とインデックスの読み取りより前に終えるバリアを1つ積む。
fn コピーとバリアを積む(積み先: GPU命令の積み先<'_>, 転送一覧: &[使い回すUIメッシュのGPU転送]) {
    for 転送 in 転送一覧 {
        転送.コピーを積む(積み先);
    }
    let バリア = vk::MemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::COPY)
        .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::VERTEX_INPUT)
        .dst_access_mask(vk::AccessFlags2::VERTEX_ATTRIBUTE_READ | vk::AccessFlags2::INDEX_READ);
    let バリア一覧 = [バリア];
    let 依存情報 = vk::DependencyInfo::default().memory_barriers(&バリア一覧);
    // 安全性: command_bufferは積み込み中であり、転送のパスは描画の範囲(begin rendering)の外で積まれる。
    unsafe { 積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報) };
}
