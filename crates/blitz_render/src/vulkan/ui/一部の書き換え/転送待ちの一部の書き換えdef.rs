//! @explain @purpose まだGPUへ写していない、UIテクスチャ1枚の一部の書き換え1件。名指したテクスチャと、書き込む領域の左上の位置と、領域の画素を持つ。
//! GPUの資源を持たないため、領域がテクスチャに収まるかの判定をGPUを使わずに確認できる。
//! 1件が書き込み元の容量の残りに収まらないとき、待ち行列は行で区切って何フレームかに分けて写す。行の範囲の画素と矩形の求め方は、画素の並び(行優先のRGBA8)を知るこの型が持つ。

use std::ops::Range;

use ash::vk;

use super::今回写す部分def::書き換えの行の範囲;
use crate::error::UIテクスチャの一部の書き換えError;
use crate::uiテクスチャ素材::{UIテクスチャの書き込み位置, UIテクスチャ素材};
use crate::uiテクスチャ識別子::UIテクスチャID;

pub(crate) struct 転送待ちの一部の書き換え {
    テクスチャ: UIテクスチャID,
    位置: UIテクスチャの書き込み位置,
    素材: UIテクスチャ素材, // 書き込む領域そのものの幅と高さと画素
}

impl 転送待ちの一部の書き換え {
    pub(crate) fn new(テクスチャ: UIテクスチャID, 位置: UIテクスチャの書き込み位置, 素材: UIテクスチャ素材) -> Self {
        Self { テクスチャ, 位置, 素材 }
    }

    pub(crate) fn テクスチャ(&self) -> UIテクスチャID {
        self.テクスチャ
    }

    pub(crate) fn バイト数(&self) -> usize {
        self.素材.rgba8().len()
    }

    pub(super) fn 幅(&self) -> u32 {
        self.素材.幅()
    }

    /// @explain 書き込む領域の高さの画素の数。行の数と同じである。
    pub(super) fn 高さ(&self) -> u32 {
        self.素材.高さ()
    }

    /// @explain 領域の1行の画素の長さ。行優先のRGBA8なので幅かける4である。
    pub(super) fn 行のバイト数(&self) -> usize {
        to画素のバイト数(u64::from(self.素材.幅()) * 4)
    }

    pub(super) fn calc行の範囲のバイト数(&self, 行の範囲: 書き換えの行の範囲) -> usize {
        self.calc行の範囲のバイトの区間(行の範囲).len()
    }

    /// @explain @contract 行の範囲の画素。行優先のRGBA8で並んだ画素の中で続いた1つの区間である。前提: 行の範囲は領域の高さの内側にある。
    pub(super) fn 行の範囲の画素(&self, 行の範囲: 書き換えの行の範囲) -> &[u8] {
        &self.素材.rgba8()[self.calc行の範囲のバイトの区間(行の範囲)]
    }

    /// @explain @purpose 領域の右端と下端が、名指したテクスチャの寸法の内側に収まるかを確認する。収まらない書き換えは転送が画像の外へ書くため拒む。
    pub(crate) fn checkテクスチャの内側に収まること(&self, テクスチャの寸法: [u32; 2]) -> Result<(), UIテクスチャの一部の書き換えError> {
        let 右端 = self.位置.横().checked_add(self.素材.幅());
        let 下端 = self.位置.縦().checked_add(self.素材.高さ());
        match (右端, 下端) {
            (Some(右端), Some(下端)) if 右端 <= テクスチャの寸法[0] && 下端 <= テクスチャの寸法[1] => Ok(()),
            _ => Err(UIテクスチャの一部の書き換えError::領域がテクスチャの外へ出る {
                テクスチャ: self.テクスチャ,
                位置: [self.位置.横(), self.位置.縦()],
                領域の寸法: [self.素材.幅(), self.素材.高さ()],
                テクスチャの寸法,
            }),
        }
    }

    /// @explain @contract 行の範囲を写す矩形の、画像の中の左上の角。前提: `checkテクスチャの内側に収まること`を通った書き換えであり、行の範囲は領域の高さの内側にあるので、位置は画像の寸法以下である。
    pub(super) fn calc行の範囲の画像の中の位置(&self, 行の範囲: 書き換えの行の範囲) -> vk::Offset2D {
        vk::Offset2D {
            x: to画像の中の座標(self.位置.横()),
            y: to画像の中の座標(self.位置.縦() + 行の範囲.始まり()),
        }
    }

    // @explain 行の範囲の画素が、領域の画素の並びの中で占めるバイトの区間。
    fn calc行の範囲のバイトの区間(&self, 行の範囲: 書き換えの行の範囲) -> Range<usize> {
        let 行のバイト数 = u64::from(self.素材.幅()) * 4;
        to画素のバイト数(行のバイト数 * u64::from(行の範囲.始まり()))..to画素のバイト数(行のバイト数 * u64::from(行の範囲.終わり()))
    }
}

// @contract 領域の画素の並びの中のバイトの位置は、並びの長さ(usize)以下なので必ずusizeに収まる。
fn to画素のバイト数(値: u64) -> usize {
    usize::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの書き換えの画素のバイトの位置{値}がusizeに収まらない(画素の並びの長さの前提が破れた)"))
}

// @external @contract 画像の寸法はVulkanの2次元の画像の寸法の上限(実機で16384以下)に収まるため、その内側の位置は必ず`i32`に収まる。
fn to画像の中の座標(値: u32) -> i32 {
    i32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの内側と確かめた書き込み位置{値}がi32に収まらない(画像の寸法の上限の前提が破れた)"))
}
