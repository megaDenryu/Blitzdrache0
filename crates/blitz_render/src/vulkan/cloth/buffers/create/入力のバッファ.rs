//! @explain 描画インデックスをGPUバッファへ転送する。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{専用メモリ付きバッファ, 確保を巻き戻せる台帳};
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::布素材def::布素材;

pub(super) fn try_布の描画インデックスのバッファを生成する(
    台帳: &mut 確保を巻き戻せる台帳<'_, '_>, 転送係: ステージング経由の転送係<'_>, 素材: &布素材
) -> Result<専用メモリ付きバッファ, レンダラーError> {
    let mut インデックスバイト列 = Vec::with_capacity(素材.インデックスlist.len() * 4);
    for 添字 in &素材.インデックスlist {
        インデックスバイト列.extend_from_slice(&添字.to_le_bytes());
    }
    台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&インデックスバイト列, vk::BufferUsageFlags::INDEX_BUFFER))
}
