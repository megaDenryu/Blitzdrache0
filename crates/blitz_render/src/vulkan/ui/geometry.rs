//! UIメッシュのフレームごとホスト可視頂点/インデックスバッファ。フレーム
//! 進行中フレーム数ぶん多重化し、容量不足時のみ作り直す(判断33)。
//! スロット単体の確保・再確保ロジックは`slot`に委ねる。

#[path = "geometry/bytes.rs"]
mod bytes;
#[path = "geometry/slot.rs"]
mod slot;

use ash::vk;

use crate::error::レンダラーError;
use crate::ui頂点::UI頂点;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::{描画完了を待ち終えたスロット, 進行中フレーム数};
use slot::バッファスロット;

pub(crate) struct UIジオメトリバッファ {
    頂点一覧: [Option<バッファスロット>; 進行中フレーム数],
    インデックス一覧: [Option<バッファスロット>; 進行中フレーム数],
}

impl UIジオメトリバッファ {
    pub(crate) fn new() -> Self {
        Self {
            頂点一覧: std::array::from_fn(|_| None),
            インデックス一覧: std::array::from_fn(|_| None),
        }
    }

    /// このフレームぶんの頂点・インデックスを書き込み、束縛用のバッファハンドルを返す。
    /// `頂点一覧`・`インデックス一覧`はいずれも空でないこと(呼び出し元が描画対象なしの
    /// フレームでは本メソッド自体を呼ばない契約)。
    pub(crate) fn try_書き込む(
        &mut self, 確保係: &GPU資源の確保係<'_>, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 頂点一覧: &[UI頂点], インデックス一覧: &[u32]
    ) -> Result<(vk::Buffer, vk::Buffer), レンダラーError> {
        let 頂点バイト列 = bytes::to頂点のバイト列(頂点一覧);
        let インデックスバイト列 = bytes::toインデックスのバイト列(インデックス一覧);
        let 頂点バッファ = slot::try_データをスロットへ確保して書き込む(&mut self.頂点一覧, 描画完了を待ち終えたスロット, 確保係, &頂点バイト列, vk::BufferUsageFlags::VERTEX_BUFFER)?;
        let インデックスバッファ = slot::try_データをスロットへ確保して書き込む(&mut self.インデックス一覧, 描画完了を待ち終えたスロット, 確保係, &インデックスバイト列, vk::BufferUsageFlags::INDEX_BUFFER)?;
        Ok((頂点バッファ, インデックスバッファ))
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        for スロット一覧 in [&self.頂点一覧, &self.インデックス一覧] {
            for スロット in スロット一覧.iter().flatten() {
                スロット.破棄する(device);
            }
        }
    }
}
