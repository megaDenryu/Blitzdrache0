//! @explain 読み戻しバッファの生成局面。呼ばれるのは読み戻し検査の組み立て時だけであり、以降は貸し出しと読み取りだけである。
//! 成分数ごとに違うのはテクセル1つのバイト数だけであるため、確保そのものは1つの工程が担う。

use ash::vk;

use super::ベイク済み画像の読み戻しバッファ;
use super::半精度::{二成分のテクセルのバイト数, 四成分のテクセルのバイト数};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;

impl ベイク済み画像の読み戻しバッファ {
    pub(in crate::vulkan) fn try_new(確保係: &GPU資源の確保係<'_>, テクセル数: usize) -> Result<Self, レンダラーError> {
        Self::try_fromテクセル数とテクセルのバイト数(確保係, テクセル数, 四成分のテクセルのバイト数)
    }

    /// @explain 2成分の半精度画像を受ける。反射率積分表だけがこちらを使う。
    pub(in crate::vulkan) fn try_二成分で生成する(確保係: &GPU資源の確保係<'_>, テクセル数: usize) -> Result<Self, レンダラーError> {
        Self::try_fromテクセル数とテクセルのバイト数(確保係, テクセル数, 二成分のテクセルのバイト数)
    }

    fn try_fromテクセル数とテクセルのバイト数(確保係: &GPU資源の確保係<'_>, テクセル数: usize, テクセルのバイト数: usize) -> Result<Self, レンダラーError> {
        let バイト数 = u64::try_from(テクセル数 * テクセルのバイト数).unwrap_or_else(|_| panic!("読み戻しバイト数がu64に収まらない"));
        let バッファ = 確保係.try_読み戻し先のホスト可視バッファを確保する(バイト数, vk::BufferUsageFlags::TRANSFER_DST)?;
        Ok(Self {
            バッファ, テクセル数, テクセルのバイト数
        })
    }
}
