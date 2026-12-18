//! @contract 編集する画像と、その区画の幅と高さ。どちらも1以上であることを型(`NonZeroU32`)で持つ。
//! 幅と高さは同じ型の値が並ぶため、位置の引数のコンストラクタにせず、既定の値(1かける1)から`with幅`と`with高さ`で置き換えて作る。

use std::num::NonZeroU32;

use blitz_design::{MValueObject, M不変Data};

use super::編集する画像の縮小段;
use crate::テクスチャ素材def::縮小段の寸法::calc縮小段数の上限;

/// @explain 画素で数えた幅と高さ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 編集する画像の寸法 {
    幅: NonZeroU32,
    高さ: NonZeroU32,
}

impl M不変Data for 編集する画像の寸法 {}
impl MValueObject for 編集する画像の寸法 {}

impl Default for 編集する画像の寸法 {
    /// @explain 1画素かける1画素。
    fn default() -> Self {
        Self { 幅: NonZeroU32::MIN, 高さ: NonZeroU32::MIN }
    }
}

impl 編集する画像の寸法 {
    #[must_use]
    pub fn with幅(self, 幅: NonZeroU32) -> Self {
        Self { 幅, ..self }
    }

    #[must_use]
    pub fn with高さ(self, 高さ: NonZeroU32) -> Self {
        Self { 高さ, ..self }
    }

    pub fn 幅(self) -> u32 {
        self.幅.get()
    }

    pub fn 高さ(self) -> u32 {
        self.高さ.get()
    }

    /// @purpose 原寸から1かける1までの縮小段の数。縮小段は寸法だけから決まるため、画像と転送は数を別に持たずにここで求める。
    pub(crate) fn 縮小段数(self) -> u32 {
        calc縮小段数の上限(self.幅(), self.高さ())
    }

    /// @explain 原寸から1かける1までの縮小段を、原寸から順に返す。
    pub fn iter縮小段(self) -> impl Iterator<Item = 編集する画像の縮小段> {
        (0..self.縮小段数()).map(編集する画像の縮小段::from番号)
    }

    pub(crate) fn 縮小段を持つか(self, 縮小段: 編集する画像の縮小段) -> bool {
        縮小段.番号() < self.縮小段数()
    }

    /// @explain 行順のRGBA8で並べたときのバイト数(幅かける高さかける4)。
    pub(crate) fn rgba8のバイト数(self) -> usize {
        let 中間値 = u64::from(self.幅()) * u64::from(self.高さ()) * 4;
        usize::try_from(中間値).unwrap_or_else(|_| panic!("編集する画像の画素のバイト数{中間値}がusizeに収まらない"))
    }
}
