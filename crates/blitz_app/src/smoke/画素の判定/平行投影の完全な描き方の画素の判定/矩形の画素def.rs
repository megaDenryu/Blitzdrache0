//! @explain @purpose @see 矩形の画素。シーンを描く矩形の中の画素の位置(矩形の左上の角から数える)と、その位置で読み戻した提示画像の画素である。
//! 判定が矩形の中の画素を数えるときの入口であり、提示画像の座標への換算(矩形の原点を足す)をここだけが持つ。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」

use blitz_render::{シーンを描く矩形, 提示画像の中の物理画素の位置};

use crate::error::起動Error;
use crate::smoke::画素の判定::シーンの矩形の画素の判定::画素を読める提示画像;

/// @explain 矩形の中の画素の位置とは、シーンを描く矩形の左上の角を原点にして数えた、画素の横と縦の位置のことである。縦は下へ数える。既定の値は左上の角であり、`with横`・`with縦`で位置を置き換える。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct 矩形の中の画素の位置 {
    横: u32,
    縦: u32,
}

impl 矩形の中の画素の位置 {
    pub(super) fn with横(self, 横: u32) -> Self {
        Self { 横, ..self }
    }

    pub(super) fn with縦(self, 縦: u32) -> Self {
        Self { 縦, ..self }
    }

    pub(super) fn 横(&self) -> u32 {
        self.横
    }

    pub(super) fn 縦(&self) -> u32 {
        self.縦
    }
}

/// @explain 矩形の画素とは、矩形の中の1つの位置と、その位置で読み戻した画素(赤・緑・青・不透明度の各8ビット)の組のことである。
#[derive(Debug, Clone, Copy)]
pub(super) struct 矩形の画素 {
    位置: 矩形の中の画素の位置,
    画素: [u8; 4],
}

impl 矩形の画素 {
    pub(super) fn 位置(&self) -> 矩形の中の画素の位置 {
        self.位置
    }

    pub(super) fn 画素(&self) -> [u8; 4] {
        self.画素
    }

    /// @explain @contract 矩形の中の全画素を、左上から行優先に読む。矩形が提示画像に収まらないときと、矩形の中の位置が提示画像から読めないときはエラーにする。
    pub(super) fn try_矩形の全画素を読む(画像: &impl 画素を読める提示画像, 矩形: シーンを描く矩形) -> Result<Vec<Self>, 起動Error> {
        if !矩形.提示画像に収まるか(画像.寸法()) {
            return Err(起動Error::from平行投影の完全な描き方の判定失敗(format!("矩形{矩形:?}が提示画像の{:?}からはみ出す", 画像.寸法())));
        }
        let 寸法 = 矩形.寸法();
        let mut 全画素 = Vec::new();
        for 縦 in 0..寸法.高さ() {
            for 横 in 0..寸法.幅() {
                let 提示画像の位置 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(矩形.原点().横() + 横).縦の位置を置き換える(矩形.原点().縦() + 縦);
                let Some(画素) = 画像.画素(提示画像の位置) else {
                    return Err(起動Error::from平行投影の完全な描き方の判定失敗(format!("矩形の中の位置({横}, {縦})が提示画像から読めない")));
                };
                全画素.push(Self {
                    位置: 矩形の中の画素の位置::default().with横(横).with縦(縦),
                    画素,
                });
            }
        }
        Ok(全画素)
    }
}
