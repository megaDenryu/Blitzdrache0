//! @explain @purpose 画像と画像ビューの作成と、画像へのメモリの結び付け。3つは「画像を作る→メモリを結び付ける→ビューを作る」という1つの流れであり、
//! バッファの確保が「作る・結び付ける・失敗したら片付ける」を1つのファイルで持つのと同じく、画像の側もここ1つで持つ。
//!
//! 画像の作り方(形式・用途・段数)も、その画像をどう見るか(ビューの種別・見る段と層の範囲)も、
//! その資源を持つ階層の都合で決まるため、持つ側が組んでこのメソッドへ渡す。確保のメソッドをここに閉じるのは、
//! サンプラーと同じ理由であり、論理デバイスを資源の持ち主へ運ばせないためである。
//!
//! 破棄はこの型が持たない。画像とビューとメモリの破棄の順番は、それらを所有する資源型がそれぞれ決める。

use ash::vk;

use super::GPU資源の確保係;
use super::メモリ区分::メモリ区分;
use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;

impl GPU資源の確保係<'_> {
    /// @explain 持ち主が組んだ作り方で画像を確保する。メモリはまだ結び付いていない。
    pub(crate) fn try_画像の作り方から画像を確保する(&self, 作り方: &vk::ImageCreateInfo<'_>) -> Result<vk::Image, レンダラーError> {
        // @safety 安全性: deviceは生成済みで有効。作り方は呼び出し元がこの呼び出しの間だけ生存する値として組み立てる。
        Ok(unsafe { self.device.create_image(作り方, None)? })
    }

    /// @contract @explain 前提: 画像は生成済みで、まだどのメモリにも結び付いていない。
    /// 失敗したときは確保したメモリをこの中で解放するため、呼び出し側は画像だけを片付ければよい。
    pub(crate) fn try_画像へデバイスローカルメモリを結び付ける(&self, 画像: vk::Image, メモリ用途: GPUメモリ用途) -> Result<vk::DeviceMemory, レンダラーError> {
        // @safety 安全性: 画像は呼び出し元が直前に生成済み。
        let 要件 = unsafe { self.device.get_image_memory_requirements(画像) };
        let memory = self.try_要件に合う専用メモリを確保する(要件, メモリ区分::デバイスローカル, メモリ用途)?;
        // @safety 安全性: 画像とmemoryはともに生成済みで、offsetは0(専用確保のため衝突しない)。
        if let Err(エラー) = unsafe { self.device.bind_image_memory(画像, memory, 0) } {
            self.device.メモリを解放する(memory);
            return Err(エラー.into());
        }
        Ok(memory)
    }

    /// @explain @contract 持ち主が組んだ見え方で画像ビューを確保する。
    ///
    /// 前提: 見え方が指す画像はメモリを結び付け済みである。
    pub(crate) fn try_画像の見え方から画像ビューを確保する(&self, 見え方: &vk::ImageViewCreateInfo<'_>) -> Result<vk::ImageView, レンダラーError> {
        // @safety 安全性: deviceは生成済みで有効。見え方は呼び出し元がこの呼び出しの間だけ生存する値として組み立てる。
        Ok(unsafe { self.device.create_image_view(見え方, None)? })
    }
}
