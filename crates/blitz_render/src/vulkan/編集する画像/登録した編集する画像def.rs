//! 登録した編集する画像1枚の資源型と、資源表世代がそれを借りた値。登録した画像は、sRGBのRGBA8で縮小段を全部持つテクスチャと、その寸法と縮小段の数を持つ。
//! 作るときは全画素を一時のステージングから原寸の段へ写し、縮小段をGPUのblitの連鎖で作り、転送の完了を待つ(材質のテクスチャと同じ経路)。
//! 作った後の画像の全部の段は、画素段で読む配置(SHADER_READ_ONLY_OPTIMAL)で休む。区画の書き換えの転送も、終えたらこの配置へ戻す。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuの装置::物理デバイス問い合わせ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::texture::{テクスチャ, 縮小段の有無};
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::テクスチャ素材def::縮小段の寸法::calc縮小段数の上限;
use crate::テクスチャ素材def::{テクスチャ用途, テクスチャ素材};
use crate::編集する画像def::{編集する画像の寸法, 編集する画像の識別子};

pub(crate) struct 登録した編集する画像 {
    テクスチャ: テクスチャ,
    寸法: 編集する画像の寸法,
    縮小段数: u32, // 原寸から1かける1までの段の数
}

impl 登録した編集する画像 {
    /// 前提: `全画素`の長さは寸法の幅かける高さかける4である(呼び出し元が確かめた)。
    pub(super) fn try_new(転送係: ステージング経由の転送係<'_>, 問い合わせ: 物理デバイス問い合わせ<'_>, 寸法: 編集する画像の寸法, 全画素: &[u8]) -> Result<Self, レンダラーError> {
        let 素材 = テクスチャ素材::try_from_rgba8の原寸(寸法.幅(), 寸法.高さ(), 全画素.to_vec(), テクスチャ用途::色)
            .unwrap_or_else(|誤り| panic!("長さを確かめた編集する画像の全画素から素材を作れなかった(呼び出し元の確かめが破れた): {誤り}"));
        let テクスチャ = テクスチャ::try_new(転送係, 問い合わせ, &素材, 縮小段の有無::全段を揃える)?;
        Ok(Self {
            テクスチャ,
            寸法,
            縮小段数: calc縮小段数の上限(寸法.幅(), 寸法.高さ()),
        })
    }

    pub(super) fn 寸法(&self) -> 編集する画像の寸法 {
        self.寸法
    }

    pub(super) fn 縮小段数(&self) -> u32 {
        self.縮小段数
    }

    pub(super) fn 画像(&self) -> vk::Image {
        self.テクスチャ.画像のハンドル()
    }

    pub(super) fn ビュー(&self) -> vk::ImageView {
        self.テクスチャ.image_view
    }

    /// 前提: この画像を借りた資源表世代が全部退役し、この画像へ書いたフレームのフェンスを通過した後に呼ぶ。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.テクスチャ.破棄する(device);
    }
}

/// 資源表世代が材質のセットへ結ぶために借りた、編集する画像1枚の画像とビュー。持ち主は`編集する画像の表`であり、世代の退役はこれを捨てない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 借りた編集する画像 {
    識別子: 編集する画像の識別子,
    画像: vk::Image,
    ビュー: vk::ImageView,
}

impl 借りた編集する画像 {
    pub(super) fn from登録した画像(識別子: 編集する画像の識別子, 登録: &登録した編集する画像) -> Self {
        Self {
            識別子,
            画像: 登録.画像(),
            ビュー: 登録.ビュー(),
        }
    }

    pub(crate) fn 識別子(self) -> 編集する画像の識別子 {
        self.識別子
    }

    pub(crate) fn 画像(self) -> vk::Image {
        self.画像
    }

    pub(crate) fn ビュー(self) -> vk::ImageView {
        self.ビュー
    }
}
