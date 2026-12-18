//! @explain @purpose ベイク済み画像1枚をホスト可視バッファへ写す転送パスの宣言。担当する工程は「画像ハンドルと寸法と受けバッファを受け取り、
//! 転送種別のパス宣言を返す」ことである。
//!
//! 生バリアでなくパス宣言にするのは、生成の完了とコピーの間の同期をグラフの導出に任せるためである。
//! 検査だけが本番と違う同期の下で通ることを避ける。

use ash::vk;

use crate::vulkan::graph;

pub(super) fn コピーパスを作る(名前: &'static str, 画像: graph::画像ハンドル, 範囲: vk::Extent3D, コピー先バッファ: vk::Buffer) -> graph::パス宣言<'static> {
    graph::パス宣言::new(名前, vec![(画像, graph::画像用途::転送元)], Vec::new(), Vec::new(), Vec::new(), graph::パス種別::転送, move |積み先と取り出し口| {
        let 画像ハンドル = 積み先と取り出し口.宣言済みの画像を参照する(画像);
        let 領域 = [vk::BufferImageCopy::default()
            .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).mip_level(0).base_array_layer(0).layer_count(1))
            .image_extent(範囲)];
        // @safety 安全性: command_bufferは命令を積んでいる途中、画像はTRANSFER_SRC_OPTIMALへ切り替え済み(用途宣言からグラフが導く)、
        // 受けバッファはテクセル数ぶんの容量で確保済みである。
        unsafe {
            積み先と取り出し口
                .積み先()
                .論理デバイス()
                .cmd_copy_image_to_buffer(積み先と取り出し口.積み先().コマンドバッファ(), 画像ハンドル, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, コピー先バッファ, &領域);
        }
    })
}
