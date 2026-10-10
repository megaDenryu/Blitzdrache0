//! UIテクスチャの補間の組(拡大と縮小のそれぞれが最近傍か線形かの4通り)ごとに1つずつ作ったサンプラー。
//! 生成のときに4つとも作り、登録のたびに指定の補間に合う1つをセットへ結ぶ。テクスチャごとに作らないのは、同じ補間のテクスチャが同じサンプラーを使い回せるためである。
//! どのサンプラーも縮小段を持たないUIテクスチャを読み、縁の外を縁の色で埋める(判断33)。
//!
//! 注意: `Drop`を持たない。破棄するのはUIテクスチャのディスクリプタ資源であり、このサンプラーを結んだセットを読む描画がGPUで完了してから捨てる。

use ash::vk;

use crate::error::レンダラーError;
use crate::uiテクスチャの補間def::{UIテクスチャの補間, 画素の補間};
use crate::vulkan::allocator::GPU資源の確保係;

/// 補間の並び。`補間ごとのサンプラー`の配列の添字はこの並びの位置であり、`並びの位置`と対応する。
const 補間の並び: [画素の補間; 2] = [画素の補間::最近傍, 画素の補間::線形];

pub(super) struct 補間ごとのサンプラー {
    一覧: [[vk::Sampler; 2]; 2], // 外側の添字が拡大、内側の添字が縮小の補間の、補間の並びの中の位置
}

impl 補間ごとのサンプラー {
    /// 4通りの補間のサンプラーを作る。途中で失敗したら、それまでに作ったものを捨ててからエラーを返す。
    pub(super) fn try_確保する(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let mut 一覧 = [[vk::Sampler::null(); 2]; 2];
        for (拡大の位置, 拡大) in 補間の並び.into_iter().enumerate() {
            for (縮小の位置, 縮小) in 補間の並び.into_iter().enumerate() {
                match try_サンプラーを作る(確保係, 拡大, 縮小) {
                    Ok(サンプラー) => 一覧[拡大の位置][縮小の位置] = サンプラー,
                    Err(誤り) => {
                        Self { 一覧 }.破棄する(確保係.論理デバイス());
                        return Err(誤り);
                    }
                }
            }
        }
        Ok(Self { 一覧 })
    }

    /// 指定の補間に合うサンプラー。
    pub(super) fn 補間に合うサンプラー(&self, 補間: UIテクスチャの補間) -> vk::Sampler {
        self.一覧[並びの位置(補間.拡大するときの補間())][並びの位置(補間.縮小するときの補間())]
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元が保証する。まだ作っていない(nullの)サンプラーは飛ばす。
    pub(super) fn 破棄する(&self, device: &ash::Device) {
        for サンプラー in self.一覧.iter().flatten().filter(|サンプラー| **サンプラー != vk::Sampler::null()) {
            // 安全性: サンプラーはSelfが唯一の所有者であり、使い終えていることを呼び出し元が保証する。
            unsafe { device.destroy_sampler(*サンプラー, None) };
        }
    }
}

// 補間の並びの中の位置。
fn 並びの位置(補間: 画素の補間) -> usize {
    match 補間 {
        画素の補間::最近傍 => 0,
        画素の補間::線形 => 1,
    }
}

impl 画素の補間 {
    fn tovulkanのフィルター(self) -> vk::Filter {
        match self {
            Self::最近傍 => vk::Filter::NEAREST,
            Self::線形 => vk::Filter::LINEAR,
        }
    }
}

fn try_サンプラーを作る(確保係: &GPU資源の確保係<'_>, 拡大: 画素の補間, 縮小: 画素の補間) -> Result<vk::Sampler, レンダラーError> {
    let create_info = vk::SamplerCreateInfo::default()
        .mag_filter(拡大.tovulkanのフィルター())
        .min_filter(縮小.tovulkanのフィルター())
        .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .min_lod(0.0)
        .max_lod(0.0)
        .border_color(vk::BorderColor::INT_OPAQUE_BLACK)
        .unnormalized_coordinates(false);
    確保係.try_標本の取り方からサンプラーを確保する(&create_info)
}

#[cfg(test)]
mod tests {
    use super::{並びの位置, 補間の並び};

    #[test]
    fn 補間の並びの位置と並びの位置を求める関数が一致する() {
        for (位置, 補間) in 補間の並び.into_iter().enumerate() {
            assert_eq!(並びの位置(補間), 位置);
        }
    }
}
