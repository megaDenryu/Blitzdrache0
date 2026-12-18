//! @contract @explain 点光源の影の立方体配列の画像・メモリ・画像ビュー群・比較サンプラーの確保。
//! 呼ばれるのはレンダラー生成時の1回だけであり、途中で失敗したらそれまでに作ったハンドルをその場で逆順に破棄する。

#[path = "create/image.rs"]
mod image;

use ash::vk;

use self::image::{try_層ビューを作る, try_点光源の影の画像を作る, try_立方体配列ビューを作る};
use super::sampler::try_比較サンプラーを作る;
use super::{点光源の影の層数, 点光源の影の立方体配列};
use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;
use crate::vulkan::allocator::GPU資源の確保係;

impl 点光源の影の立方体配列 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像 = try_点光源の影の画像を作る(確保係)?;
        let memory = match 確保係.try_画像へデバイスローカルメモリを結び付ける(画像, GPUメモリ用途::点光源の影の立方体配列) {
            Ok(memory) => memory,
            Err(エラー) => {
                // @safety 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_image(画像, None) };
                return Err(エラー);
            }
        };
        match try_ビュー群とサンプラーを生成する(確保係, 画像) {
            Ok((立方体配列ビュー, 層別のビュー一覧, sampler)) => Ok(Self {
                画像,
                立方体配列ビュー,
                層別のビュー一覧,
                sampler,
                memory,
            }),
            Err(エラー) => {
                // @safety 安全性: 画像はこのスコープの唯一の所有者で、以降使用しない。ビュー群は`try_ビュー群とサンプラーを生成する`が後始末済み。
                unsafe { device.destroy_image(画像, None) };
                device.メモリを解放する(memory);
                Err(エラー)
            }
        }
    }
}

/// @explain ビュー群とサンプラーを作る。1つでも失敗したら、この関数が作ったハンドルだけを逆順に破棄して失敗を返す。
fn try_ビュー群とサンプラーを生成する(確保係: &GPU資源の確保係<'_>, 画像: vk::Image) -> Result<(vk::ImageView, Vec<vk::ImageView>, vk::Sampler), レンダラーError> {
    let 層数 = 点光源の影の層数();
    let 個数 = usize::try_from(層数).unwrap_or_else(|_| panic!("点光源の影の層数がusizeに収まらない: {層数}"));
    let mut 作成済みビュー: Vec<vk::ImageView> = Vec::with_capacity(個数 + 1);
    let device = 確保係.論理デバイス();
    let 結果 = try_ビュー群とサンプラーを作る(確保係, 画像, &mut 作成済みビュー);
    if 結果.is_err() {
        for &ビュー in &作成済みビュー {
            // @safety 安全性: 作成済みビューはこの関数が作ったもので、失敗時は誰も参照していない。
            unsafe { device.destroy_image_view(ビュー, None) };
        }
    }
    結果
}

fn try_ビュー群とサンプラーを作る(確保係: &GPU資源の確保係<'_>, 画像: vk::Image, 作成済みビュー: &mut Vec<vk::ImageView>) -> Result<(vk::ImageView, Vec<vk::ImageView>, vk::Sampler), レンダラーError> {
    let 立方体配列ビュー = try_立方体配列ビューを作る(確保係, 画像)?;
    作成済みビュー.push(立方体配列ビュー);
    let mut 層別のビュー一覧 = Vec::with_capacity(作成済みビュー.capacity());
    for 層 in 0..点光源の影の層数() {
        let ビュー = try_層ビューを作る(確保係, 画像, 層)?;
        作成済みビュー.push(ビュー);
        層別のビュー一覧.push(ビュー);
    }
    let sampler = try_比較サンプラーを作る(確保係)?;
    Ok((立方体配列ビュー, 層別のビュー一覧, sampler))
}
