//! @explain @contract 遠方環境の立方体画像の生成局面。呼ばれるのはレンダラー生成時と検査の組み立て時の1回だけである。途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::vulkanオブジェクト::{try_遠方環境の立方体画像のビューを作る, try_遠方環境の立方体画像を作る};
use super::遠方環境の立方体画像;
use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;
use crate::vulkan::allocator::GPU資源の確保係;

impl 遠方環境の立方体画像 {
    pub(in crate::vulkan) fn try_new(確保係: &GPU資源の確保係<'_>, 面の一辺: u32) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像 = try_遠方環境の立方体画像を作る(確保係, 面の一辺)?;
        let memory = match 確保係.try_画像へデバイスローカルメモリを結び付ける(画像, GPUメモリ用途::描画画像) {
            Ok(memory) => memory,
            Err(エラー) => {
                // @safety 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                return Err(エラー);
            }
        };
        match try_遠方環境の立方体画像の配列ビューと立方体ビューを作る(確保係, 画像) {
            Ok([配列ビュー, 立方体ビュー]) => Ok(Self {
                画像,
                配列ビュー,
                立方体ビュー,
                面の一辺,
                memory,
            }),
            Err(エラー) => {
                // @safety 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                device.メモリを解放する(memory);
                Err(エラー)
            }
        }
    }
}

/// @explain 書く側の2次元配列ビューと読む側の立方体ビューを順に作る。後者で失敗したら前者をその場で片付ける。
fn try_遠方環境の立方体画像の配列ビューと立方体ビューを作る(確保係: &GPU資源の確保係<'_>, 画像: vk::Image) -> Result<[vk::ImageView; 2], レンダラーError> {
    let 配列ビュー = try_遠方環境の立方体画像のビューを作る(確保係, 画像, vk::ImageViewType::TYPE_2D_ARRAY)?;
    match try_遠方環境の立方体画像のビューを作る(確保係, 画像, vk::ImageViewType::CUBE) {
        Ok(立方体ビュー) => Ok([配列ビュー, 立方体ビュー]),
        Err(エラー) => {
            // @safety 安全性: 配列ビューはこのスコープの唯一の所有者で、以降使用しない。
            unsafe { 確保係.論理デバイス().destroy_image_view(配列ビュー, None) };
            Err(エラー)
        }
    }
}
