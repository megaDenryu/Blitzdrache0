//! まだGPUへ写していない、UIテクスチャ1枚の一部の書き換え1件。名指したテクスチャと、書き込む領域の左上の位置と、領域の画素を持つ。
//! GPUの資源を持たないため、領域がテクスチャに収まるかの判定をGPUを使わずに確かめられる。

use ash::vk;

use crate::error::UIテクスチャの部分の書き換えError;
use crate::ui_texture_id::UIテクスチャID;
use crate::ui_texture_material::{UIテクスチャの書き込み位置, UIテクスチャ素材};

pub(crate) struct 待っている部分の書き換え {
    テクスチャ: UIテクスチャID,
    位置: UIテクスチャの書き込み位置,
    素材: UIテクスチャ素材, // 書き込む領域そのものの幅と高さと画素
}

impl 待っている部分の書き換え {
    pub(crate) fn 生成する(テクスチャ: UIテクスチャID, 位置: UIテクスチャの書き込み位置, 素材: UIテクスチャ素材) -> Self {
        Self { テクスチャ, 位置, 素材 }
    }

    pub(crate) fn テクスチャ(&self) -> UIテクスチャID {
        self.テクスチャ
    }

    /// 書き込み元へ並べる画素。行優先のRGBA8で、長さは領域の幅かける高さかける4である。
    pub(crate) fn 画素(&self) -> &[u8] {
        self.素材.rgba8()
    }

    pub(crate) fn バイト数(&self) -> usize {
        self.素材.rgba8().len()
    }

    /// 領域の右端と下端が、名指したテクスチャの寸法の内側に収まるかを確かめる。収まらない書き換えは転送が画像の外へ書くため拒む。
    pub(crate) fn テクスチャの内側か確かめる(&self, テクスチャの寸法: [u32; 2]) -> Result<(), UIテクスチャの部分の書き換えError> {
        let 右端 = self.位置.横().checked_add(self.素材.幅());
        let 下端 = self.位置.縦().checked_add(self.素材.高さ());
        match (右端, 下端) {
            (Some(右端), Some(下端)) if 右端 <= テクスチャの寸法[0] && 下端 <= テクスチャの寸法[1] => Ok(()),
            _ => Err(UIテクスチャの部分の書き換えError::領域がテクスチャの外へ出る {
                テクスチャ: self.テクスチャ,
                位置: [self.位置.横(), self.位置.縦()],
                領域の寸法: [self.素材.幅(), self.素材.高さ()],
                テクスチャの寸法,
            }),
        }
    }

    /// 転送が書き込む画像の中の位置。前提: `テクスチャの内側か確かめる`を通った書き換えであり、位置は画像の寸法以下である。
    pub(crate) fn 画像の中の位置(&self) -> vk::Offset2D {
        vk::Offset2D {
            x: 画像の中の座標へ変換する(self.位置.横()),
            y: 画像の中の座標へ変換する(self.位置.縦()),
        }
    }

    pub(crate) fn 領域の寸法(&self) -> vk::Extent2D {
        vk::Extent2D {
            width: self.素材.幅(),
            height: self.素材.高さ(),
        }
    }
}

// 画像の寸法はVulkanの2次元の画像の寸法の上限(実機で16384以下)に収まるため、その内側の位置は必ず`i32`に収まる。
fn 画像の中の座標へ変換する(値: u32) -> i32 {
    i32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの内側と確かめた書き込み位置{値}がi32に収まらない(画像の寸法の上限の前提が破れた)"))
}
