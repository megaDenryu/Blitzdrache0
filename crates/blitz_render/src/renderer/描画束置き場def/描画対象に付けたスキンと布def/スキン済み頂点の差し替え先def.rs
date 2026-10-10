//! スキン済み頂点バッファで頂点を差し替える1つの描画対象と、そのバッファの組。作業領域の充填へ毎フレーム渡す値である。

use ash::vk;

use crate::draw_bundle_id::描画束の中の対象;

#[derive(Clone, Copy)]
pub(in crate::renderer) struct スキン済み頂点の差し替え先 {
    pub(in crate::renderer) 対象: 描画束の中の対象,
    pub(in crate::renderer) バッファ: vk::Buffer,
}
