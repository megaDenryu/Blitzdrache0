//! @proof @purpose @see @explain 検査が与える遠方環境の中身を載せたホスト可視バッファの所有者。担うのは、確保・中身の書き込み・転送元としての
//! 貸し出し・破棄である。バイト列は`遠方環境のバイト列`、転送パスの宣言は`複写パス`が持つ。
//!
//! 大気から焼くのでなくホストから与えるのは、畳み込みの正しさを解析解と突き合わせるためである。
//! 定数の環境なら拡散照度は円周率×放射輝度、鏡面畳込みはどの粗さ段も放射輝度そのものになる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::遠方環境::derived::遠方環境の内容;

pub(super) struct 遠方環境の書き込みバッファ {
    バッファ: 専用メモリ付きバッファ,
}

impl 遠方環境の書き込みバッファ {
    pub(super) fn try_new(確保係: &GPU資源の確保係<'_>, 内容: &遠方環境の内容) -> Result<Self, レンダラーError> {
        let バイト列 = super::遠方環境のバイト列::半精度のバイト列へ詰める(内容);
        let バッファ = 確保係.try_ホスト可視バッファを確保して書き込む(&バイト列, vk::BufferUsageFlags::TRANSFER_SRC)?;
        Ok(Self { バッファ })
    }

    pub(super) fn バッファのハンドル(&self) -> vk::Buffer {
        self.バッファ.バッファのハンドル()
    }

    /// @contract 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.バッファ.破棄する(device);
    }
}
