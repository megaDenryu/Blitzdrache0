//! 読み戻し用のホスト可視バッファ。転送元の画像1枚ぶんの容量を確保し、写す画像の寸法を記録して持つ。
//!
//! 寸法をバッファが持つのは、コピーの寸法と開く寸法を同じ1つの値から読ませるためである。開く側が寸法を別に受け取ると、別のフレームや別の転送元の寸法で開く呼び出しが署名の上で成立してしまう。

use ash::vk;

use super::target::読み戻し対象;
use super::読み戻しの書き込み先;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::tracked_device::GPUデバイス;

pub(crate) struct 読み戻しバッファ {
    バッファ: 専用メモリ付きバッファ,
    寸法: vk::Extent2D, // 次のコピーが写す転送元の画像の寸法。確保と記録し直しのときだけ変わる
}

impl 読み戻しバッファ {
    /// 転送元の画像の寸法と読み戻し対象のぶんの容量を確保し、その寸法を記録する。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 寸法: vk::Extent2D, 対象: 読み戻し対象) -> Result<Self, レンダラーError> {
        let バッファ = 確保係.try_読み戻し先のホスト可視バッファを確保する(対象.寸法の画像を写すのに要るバイト数(寸法), vk::BufferUsageFlags::TRANSFER_DST)?;
        Ok(Self { バッファ, 寸法 })
    }

    /// 今の容量に寸法と対象のぶんが収まるなら、寸法を記録し直して真を返す。収まらないなら何も変えずに偽を返す。
    pub(crate) fn 収まるなら寸法を記録し直す(&mut self, 寸法: vk::Extent2D, 対象: 読み戻し対象) -> bool {
        if self.バッファ.確保バイト数() < 対象.寸法の画像を写すのに要るバイト数(寸法) {
            return false;
        }
        self.寸法 = 寸法;
        true
    }

    /// 次のコピーの書き込み先。バッファのハンドルと記録した寸法を対で渡す。
    pub(crate) fn 書き込み先(&self) -> 読み戻しの書き込み先 {
        読み戻しの書き込み先::new(self.バッファ.バッファのハンドル(), self.寸法)
    }

    /// 次のコピーが写す転送元の画像の寸法。
    pub(crate) fn 記録した寸法(&self) -> vk::Extent2D {
        self.寸法
    }

    /// 前提: 呼び出し元はこのバッファへのコピーがフェンス待機で完了済みであることを保証する。
    pub(crate) fn try_バイト列を写し取る(&self, device: &ash::Device, バイト数: usize) -> Result<Vec<u8>, レンダラーError> {
        self.バッファ.try_ホスト可視のバイト列を写し取る(device, バイト数)
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元(読み戻しは同期的にfence待機済み)が保証する。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.バッファ.破棄する(device);
    }
}
