//! UIメッシュのフレームごとホスト可視頂点/インデックスバッファ。フレーム
//! 進行中フレーム数ぶん多重化し、容量不足時のみ作り直す(判断33)。
//! スロットごとの確保・作り直し・書き込みは`容量を広げるフレームスロットごとのバッファ`に委ねる。

#[path = "geometry/bytes.rs"]
mod bytes;

use ash::vk;

use crate::error::レンダラーError;
use crate::ui頂点::UI頂点;
use crate::vulkan::allocator::{GPU資源の確保係, 容量を広げるフレームスロットごとのバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::描画完了を待ち終えたスロット;

pub(crate) struct UIジオメトリバッファ {
    頂点一覧: 容量を広げるフレームスロットごとのバッファ,
    インデックス一覧: 容量を広げるフレームスロットごとのバッファ,
}

impl UIジオメトリバッファ {
    pub(crate) fn new() -> Self {
        Self {
            頂点一覧: 容量を広げるフレームスロットごとのバッファ::new(vk::BufferUsageFlags::VERTEX_BUFFER),
            インデックス一覧: 容量を広げるフレームスロットごとのバッファ::new(vk::BufferUsageFlags::INDEX_BUFFER),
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
        let 頂点バッファ = self.頂点一覧.try_スロットへ書き込む(確保係, 描画完了を待ち終えたスロット, &頂点バイト列)?;
        let インデックスバッファ = self.インデックス一覧.try_スロットへ書き込む(確保係, 描画完了を待ち終えたスロット, &インデックスバイト列)?;
        Ok((頂点バッファ, インデックスバッファ))
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.頂点一覧.破棄する(device);
        self.インデックス一覧.破棄する(device);
    }
}
