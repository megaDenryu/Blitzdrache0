//! @explain @purpose @contract @external @see 時間再構成が使う画面と同じ寸法の画像(今のフレームの色1枚・動きベクトル1枚・履歴の2組)。履歴の1組は、色と奥行きだけの組なら1枚、覆いの割合つきの組なら2枚である。
//! 触れるのはこれらの画像とその裏付けだけであり、方式もパスも知らない。履歴の組の種類は呼び出し元が決めて渡す。
//!
//! 今のフレームの色を別に持つのは、時間再構成のパスが今のフレームの色を読みながらHDR中間画像へ結果を書くためである。
//! シーン描画がHDR中間画像へ直に描くと、同じ1枚を同じパスが読みながら書くことになり、Vulkanが許さない。
//!
//! 履歴を2枚持つのは、あるフレームが前のフレームの結果を読みながら自分の結果を書くためである。枚数を進行中フレーム数へ合わせてはならない。スロットごとに履歴を分けると、あるフレームが読むのは1つ前でなく2つ前の結果になり、混合の系列が2本に割れる(`参照: _doc/設計/時間再構成.md`「判断c: 履歴画像の持ち方と無効化の規律」)。
//!
//! 動きベクトルを2成分にするのは、規約が正規化装置座標の横と縦の差分だけを運ぶためである。履歴を4成分にするのは、第4成分へ前のフレームのビュー空間の奥行きを載せて棄却の照合に使うためである。
//! 履歴の覆いの割合を履歴と別の1成分の画像に持つのは、履歴の4成分が色と奥行きで埋まっているためである。色と奥行きの画像と覆いの割合の画像は、いつも同じフレームで同じ側(読みか書き)に使うため、`覆いの割合つきの履歴の組`として1つの値で持ち、その組を2つ交互に使う。
//!
//! 前提: R16_SFLOATとR16G16_SFLOATとR16G16B16A16_SFLOATのカラー添付・標本・線形補間・転送はどちらもVulkan仕様の必須対応であり(仕様の「Mandatory Format Support: 16-bit Components」の表でカラー添付と標本の両方に必須の印が付く)、実行時の対応確認は行わない。記憶画像の書き込みだけはR16G16_SFLOATで必須でないため、その用途では使わない。

#[path = "images/create.rs"]
mod create;
#[path = "images/時間再構成の履歴def.rs"]
mod 時間再構成の履歴def;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;

use super::履歴の組def::時間再構成の履歴の組Kind;

pub(crate) use 時間再構成の履歴def::時間再構成の履歴;

/// @explain 動きベクトル画像の形式。横と縦の2成分に正規化装置座標の差分を持つ。
pub(crate) const 動きベクトルの形式: vk::Format = vk::Format::R16G16_SFLOAT;

/// @purpose 履歴画像と今のフレームの色の形式。混合は明るさの圧縮より前の線形の値に対して行うため、表示可能範囲を超える
/// 明るさを保持できるHDR中間画像と同じ形式にする。
pub(crate) const 履歴の形式: vk::Format = vk::Format::R16G16B16A16_SFLOAT;

/// @purpose 履歴の覆いの割合の画像の形式。0から1の値を混ぜ続けるため、8ビットの正規化より細かい半精度にする。
pub(crate) const 履歴の覆いの割合の形式: vk::Format = vk::Format::R16_SFLOAT;

/// @purpose 履歴画像の枚数。前のフレームを読みながら今のフレームを書くため2枚を交互に使う。
pub(crate) const 履歴の枚数: usize = 2;

pub(crate) struct 時間再構成の画像 {
    pub(crate) 画像: vk::Image,
    pub(crate) 画像ビュー: vk::ImageView,
    memory: vk::DeviceMemory,
}

impl 時間再構成の画像 {
    fn 破棄する(&self, device: &GPUデバイス) {
        // @safety 安全性: 画像・画像ビュー・memoryはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            device.destroy_image_view(self.画像ビュー, None);
            device.destroy_image(self.画像, None);
        }
        device.メモリを解放する(self.memory);
    }
}

pub(crate) struct 時間再構成の画像組 {
    pub(crate) 今のフレームの色: 時間再構成の画像,
    pub(crate) 動きベクトル: 時間再構成の画像,
    pub(crate) 履歴: 時間再構成の履歴,
}

impl 時間再構成の画像組 {
    /// @explain @contract 確保する順は今のフレームの色・動きベクトル・1組目の履歴・2組目の履歴である。途中で失敗したら、それまでに確保した画像をその場で片付ける。部分的に確保された組を呼び出し元へ渡さない。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 寸法: vk::Extent2D, 履歴の組: 時間再構成の履歴の組Kind) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 履歴の形式の並び = 履歴の組.履歴の1組の形式list();
        let 形式の並び = [履歴の形式, 動きベクトルの形式].into_iter().chain((0..履歴の枚数).flat_map(|_| 履歴の形式の並び.iter().copied()));
        let mut 確保済み = Vec::with_capacity(2 + 履歴の枚数 * 履歴の形式の並び.len());
        for 形式 in 形式の並び {
            match 時間再構成の画像::try_new(確保係, 形式, 寸法) {
                Ok(画像) => 確保済み.push(画像),
                Err(エラー) => {
                    for 画像 in &確保済み {
                        画像.破棄する(device);
                    }
                    return Err(エラー);
                }
            }
        }
        let mut 並び = 確保済み.into_iter();
        let (Some(今のフレームの色), Some(動きベクトル)) = (並び.next(), 並び.next()) else {
            panic!("時間再構成の画像の確保の列が今のフレームの色と動きベクトルで始まっていない(実装のバグ)")
        };
        Ok(Self {
            今のフレームの色,
            動きベクトル,
            履歴: 時間再構成の履歴::from確保した画像(履歴の組, 並び.collect()),
        })
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.履歴.破棄する(device);
        self.動きベクトル.破棄する(device);
        self.今のフレームの色.破棄する(device);
    }
}
