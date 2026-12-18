//! @explain 画像の寸法: 画像と、画像を切った区画の、画素で数えた幅と高さ。

use blitz_design::{MValueObject, M不変Data};

use super::画像の寸法の生成Error;

/// @explain @contract @purpose 画像の寸法とは、画像の画素で数えた幅と高さの組のことである。どちらも1以上4096以下である。画像を切った区画の大きさもこの型で表す。
/// 既定の値は1画素四方である。幅と高さは同じ種類の数なので、取り違えないように `try_with幅`・`try_with高さ` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 画像の寸法 {
    幅: u16,
    高さ: u16,
}

impl M不変Data for 画像の寸法 {}
impl MValueObject for 画像の寸法 {}

impl Default for 画像の寸法 {
    fn default() -> Self {
        Self { 幅: 1, 高さ: 1 }
    }
}

impl 画像の寸法 {
    /// @contract @purpose 幅と高さの上限の画素の数。4096四方の画像16枚で原寸の画素は 1 GiB であり、1つのモデルでこれを超える容量を持たせない。
    pub const 辺の上限: u16 = 4096;

    /// @contract 幅を置き換えた寸法。1以上4096以下でなければ断る。
    pub fn try_with幅(self, 幅: u32) -> Result<Self, 画像の寸法の生成Error> {
        let 幅 = Self::from辺の画素の数(幅).ok_or(画像の寸法の生成Error::幅が範囲の外 { 幅, 上限: Self::辺の上限 })?;
        Ok(Self { 幅, ..self })
    }

    /// @contract 高さを置き換えた寸法。1以上4096以下でなければ断る。
    pub fn try_with高さ(self, 高さ: u32) -> Result<Self, 画像の寸法の生成Error> {
        let 高さ = Self::from辺の画素の数(高さ).ok_or(画像の寸法の生成Error::高さが範囲の外 { 高さ, 上限: Self::辺の上限 })?;
        Ok(Self { 高さ, ..self })
    }

    /// @explain 幅の画素の数。
    pub fn 幅(&self) -> u16 {
        self.幅
    }

    /// @explain 高さの画素の数。
    pub fn 高さ(&self) -> u16 {
        self.高さ
    }

    /// @explain 全部の画素を RGBA8 で並べたときのバイト数。
    pub fn calc画素のバイト数(&self) -> usize {
        usize::from(self.幅) * usize::from(self.高さ) * 4
    }

    // @explain @contract 1以上で上限以下なら、u16 に収めた辺の画素の数を返す。
    fn from辺の画素の数(値: u32) -> Option<u16> {
        u16::try_from(値).ok().filter(|値| (1..=Self::辺の上限).contains(値))
    }
}
