//! @explain @purpose @see glTFメッシュ用の頂点・インデックスバッファ。ステージング+デバイスローカル転送で
//! 確保する(判断20)。アセットホットリロード(`try_setシーン`)のたびに破棄・再生成する。
//! インデックスの総数を持たないのは、描画発行がプリミティブごとに自分のインデックス区間を持つためである
//! (参照: `_doc/設計/マルチマテリアルと材質境界.md`「可視ID列の契約」)。

#[path = "geometry/bytes.rs"]
pub(crate) mod bytes;

use ash::vk;

use crate::error::レンダラーError;
use crate::vertex::頂点;
use crate::vulkan::allocator::専用メモリ付きバッファ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;

pub(crate) struct ジオメトリバッファ {
    頂点: 専用メモリ付きバッファ,
    インデックス: 専用メモリ付きバッファ,
}

impl ジオメトリバッファ {
    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, 頂点一覧: &[頂点], インデックス一覧: &[u32]) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let 頂点バイト列 = bytes::to頂点のバイト列(頂点一覧);
        let 頂点バッファ = 転送係.try_データからデバイスローカルバッファを確保する(&頂点バイト列, vk::BufferUsageFlags::VERTEX_BUFFER)?;

        let インデックスバイト列 = bytes::toインデックスのバイト列(インデックス一覧);
        let インデックスバッファ = match 転送係.try_データからデバイスローカルバッファを確保する(&インデックスバイト列, vk::BufferUsageFlags::INDEX_BUFFER) {
            Ok(結果) => 結果,
            Err(エラー) => {
                頂点バッファ.破棄する(device);
                return Err(エラー);
            }
        };

        Ok(Self {
            頂点: 頂点バッファ,
            インデックス: インデックスバッファ,
        })
    }

    pub(crate) fn 頂点バッファ(&self) -> vk::Buffer {
        self.頂点.バッファのハンドル()
    }

    pub(crate) fn インデックスバッファ(&self) -> vk::Buffer {
        self.インデックス.バッファのハンドル()
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.インデックス.破棄する(device);
        self.頂点.破棄する(device);
    }
}
