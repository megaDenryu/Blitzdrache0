//! @explain @purpose @see 1つの縮小段の中の矩形と、その矩形から求める3つの値。原寸の縮小段で触れるマス、1つ上の縮小段の元の矩形、Vulkanのコピーと縮小コピーへ渡す角と寸法である。
//! 区画のコピーの書き込み先、作り直す範囲の数え方、縮小コピーの元と先は、どれもこの矩形から求まるため、求め方をこの型に1か所で持たせる。
//! マスは`作り直しのマスdef`にある。

use ash::vk;

use super::作り直しのマスdef::作り直しのマス;
use crate::テクスチャ素材def::縮小段の寸法::calc縮小段の幅と高さ;
use crate::編集する画像def::{編集する画像の中の位置, 編集する画像の寸法, 編集する画像の縮小段};

/// @explain 1つの縮小段の中の矩形。左上の位置と寸法を画素で持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 縮小段の中の矩形 {
    pub(super) 左: u32,
    pub(super) 上: u32,
    pub(super) 幅: u32,
    pub(super) 高さ: u32,
}

impl 縮小段の中の矩形 {
    pub(super) fn from区画の位置と寸法(位置: 編集する画像の中の位置, 寸法: 編集する画像の寸法) -> Self {
        Self {
            左: 位置.横(),
            上: 位置.縦(),
            幅: 寸法.幅(),
            高さ: 寸法.高さ(),
        }
    }

    pub(super) fn from縮小段の全体(画像の寸法: 編集する画像の寸法, 縮小段: 編集する画像の縮小段) -> Self {
        let (幅, 高さ) = calc縮小段の幅と高さ(画像の寸法.幅(), 画像の寸法.高さ(), 縮小段.番号());
        Self { 左: 0, 上: 0, 幅, 高さ }
    }

    /// @explain 原寸の縮小段の矩形が触れるマスを、行順に返す。
    pub(super) fn iter原寸で触れるマス(self) -> impl Iterator<Item = 作り直しのマス> {
        let 左上の画素 = 編集する画像の中の位置::default().with横(self.左).with縦(self.上);
        let 右下の画素 = 編集する画像の中の位置::default().with横(self.左 + self.幅 - 1).with縦(self.上 + self.高さ - 1);
        作り直しのマス::iter矩形に並ぶマス(作り直しのマス::from原寸の画素(左上の画素), 作り直しのマス::from原寸の画素(右下の画素))
    }

    /// @explain 1つ上の縮小段の中で、この矩形を2対1で縮めて作る元の矩形。
    pub(super) fn to1つ上の縮小段の元の矩形(self) -> Self {
        Self {
            左: self.左 * 2,
            上: self.上 * 2,
            幅: self.幅 * 2,
            高さ: self.高さ * 2,
        }
    }

    /// @explain 矩形の画素を行順のRGBA8で並べたときのバイト数。
    pub(super) fn calc画素のバイト数(self) -> usize {
        let 中間値 = u64::from(self.幅) * u64::from(self.高さ) * 4;
        usize::try_from(中間値).unwrap_or_else(|_| panic!("矩形の画素のバイト数{中間値}がusizeに収まらない"))
    }

    /// @explain コピーの書き込み先の左上の角。
    pub(super) fn to_vulkanの左上の角(self) -> vk::Offset3D {
        vk::Offset3D {
            x: to画像の中の座標(self.左),
            y: to画像の中の座標(self.上),
            z: 0,
        }
    }

    pub(super) fn to_vulkanの寸法(self) -> vk::Extent3D {
        vk::Extent3D {
            width: self.幅, height: self.高さ, depth: 1
        }
    }

    /// @explain @external 縮小コピー(vkCmdBlitImage)が受ける、左上の手前の角と右下の奥の角の組。右下の角は矩形に含まない端である。
    pub(super) fn to_vulkanの縮小コピー範囲(self) -> [vk::Offset3D; 2] {
        let 右下の奥の角 = vk::Offset3D {
            x: to画像の中の座標(self.左 + self.幅),
            y: to画像の中の座標(self.上 + self.高さ),
            z: 1,
        };
        [self.to_vulkanの左上の角(), 右下の奥の角]
    }
}

// @external @contract 画像の寸法はVulkanの2次元の画像の寸法の上限(実機で16384以下)に収まるため、その内側の位置は必ず`i32`に収まる。
fn to画像の中の座標(値: u32) -> i32 {
    i32::try_from(値).unwrap_or_else(|_| panic!("編集する画像の内側の位置{値}がi32に収まらない(画像の寸法の上限の前提が破れた)"))
}
