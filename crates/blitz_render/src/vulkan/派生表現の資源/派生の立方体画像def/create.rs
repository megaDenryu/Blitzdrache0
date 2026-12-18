//! @contract @explain 派生の立方体画像の生成局面。呼ばれるのはレンダラー生成時と検査の組み立て時の1回だけである。
//! 途中で失敗したら、それまでに作ったハンドルをその場で逆順に片付ける。

use ash::vk;

use super::vulkanオブジェクト::{try_段の配列ビューを作る, try_画像を作る, try_立方体ビューを作る};
use super::派生の立方体画像;
use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;
use crate::vulkan::allocator::GPU資源の確保係;

impl 派生の立方体画像 {
    pub(in crate::vulkan) fn try_new(確保係: &GPU資源の確保係<'_>, 最詳細段の一辺: u32, 段数: u32) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像 = try_画像を作る(確保係, 最詳細段の一辺, 段数)?;
        let memory = match 確保係.try_画像へデバイスローカルメモリを結び付ける(画像, GPUメモリ用途::描画画像) {
            Ok(memory) => memory,
            Err(エラー) => {
                // @safety 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                return Err(エラー);
            }
        };
        match try_全ビューを作る(確保係, 画像, 段数) {
            Ok((段ごとの配列ビュー, 立方体ビュー)) => Ok(Self {
                画像,
                段ごとの配列ビュー,
                立方体ビュー,
                最詳細段の一辺,
                段数,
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

/// @explain 段ごとの配列ビューと全段の立方体ビューを順に作る。途中で失敗したら、それまでに作ったビューを片付ける。
fn try_全ビューを作る(確保係: &GPU資源の確保係<'_>, 画像: vk::Image, 段数: u32) -> Result<(Vec<vk::ImageView>, vk::ImageView), レンダラーError> {
    let 段数の容量 = usize::try_from(段数).unwrap_or_else(|_| panic!("縮小段の数{段数}がusizeに収まらない"));
    let mut 段ごと = Vec::with_capacity(段数の容量);
    for 段 in 0..段数 {
        match try_段の配列ビューを作る(確保係, 画像, 段) {
            Ok(ビュー) => 段ごと.push(ビュー),
            Err(エラー) => return Err(ビュー一覧を片付けて返す(確保係.論理デバイス(), &段ごと, エラー)),
        }
    }
    match try_立方体ビューを作る(確保係, 画像, 段数) {
        Ok(立方体ビュー) => Ok((段ごと, 立方体ビュー)),
        Err(エラー) => Err(ビュー一覧を片付けて返す(確保係.論理デバイス(), &段ごと, エラー)),
    }
}

fn ビュー一覧を片付けて返す(device: &ash::Device, 一覧: &[vk::ImageView], エラー: レンダラーError) -> レンダラーError {
    for ビュー in 一覧 {
        // @safety 安全性: ビューはこのスコープの唯一の所有者で、以降使用しない。
        unsafe { device.destroy_image_view(*ビュー, None) };
    }
    エラー
}
