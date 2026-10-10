//! 1つの資源表世代が持つ材質レコード列をGPUへ載せる静的なストレージバッファ(材質のセットのbinding0)。
//! 世代の構築時に一度だけ書き、以後変えない。並びは梱包工程が決めた材質レコード添字の順である
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「分離の形」)。
//!
//! 書いた後は画素段が添字で1件を読むだけであるため、頂点・インデックスと同じくステージング経由でデバイスローカルへ載せる。

#[path = "material_record/bytes.rs"]
pub(crate) mod bytes;
#[cfg(test)]
#[path = "material_record/材質レコードのレイアウトtests.rs"]
mod 材質レコードのレイアウトtests;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::専用メモリ付きバッファ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::vulkan::材質資源表::世代内材質レコード;

pub(crate) struct 材質レコードバッファ {
    バッファ: 専用メモリ付きバッファ,
    pub(crate) 範囲: vk::DeviceSize, // バッファが保持する材質レコードのバイト数。ディスクリプタの範囲に使う。
}

impl 材質レコードバッファ {
    pub(crate) fn バッファのハンドル(&self) -> vk::Buffer {
        self.バッファ.バッファのハンドル()
    }

    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, レコード列: &[世代内材質レコード]) -> Result<Self, レンダラーError> {
        // Vulkanは長さ0のバッファを作れないため、材質を1件も持たない世代は1件ぶんの領域だけを確保する。
        // その領域を読む描画発行は存在しない(材質を持つ描画対象が1つも登録されていない世代だからである)。
        let 要素数 = レコード列.len().max(1);
        let mut バイト列 = vec![0u8; 要素数 * bytes::バイト長];
        for (添字, レコード) in レコード列.iter().enumerate() {
            let 開始 = 添字 * bytes::バイト長;
            バイト列[開始..開始 + bytes::バイト長].copy_from_slice(&bytes::toバイト列(レコード));
        }
        let バッファ = 転送係.try_データからデバイスローカルバッファを確保する(&バイト列, vk::BufferUsageFlags::STORAGE_BUFFER)?;
        let 範囲 = u64::try_from(バイト列.len()).unwrap_or_else(|_| panic!("材質レコードバッファの長さがu64に収まらない"));
        Ok(Self { バッファ, 範囲 })
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.バッファ.破棄する(device);
    }
}
