//! 通信で運ぶ、素材の種類の表記。層3の `素材Kind` を、通信の形(JSON の文字列)へ変換した値である。層3は serde を持たないため、Web の契約が対応する型を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::素材Kind;
use serde::{Deserialize, Serialize};

/// 素材の種類の表記とは、ブラウザと Web の契約がやり取りする、生の素材の画像・動画・音・モデル・地形・フォントの6つの種類のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 素材の種類の表記 {
    /// 絵の素材。
    画像,
    /// 動く絵の素材。
    動画,
    /// 音の素材。
    音,
    /// 立体の形の素材。
    モデル,
    /// 地形の素材。
    地形,
    /// 文字の形の素材。
    フォント,
}

impl M不変Data for 素材の種類の表記 {}
impl MValueObject for 素材の種類の表記 {}

impl 素材の種類の表記 {
    /// 層3の素材Kindを、通信の表記へ写す。
    pub fn from素材kind(素材: 素材Kind) -> Self {
        match 素材 {
            素材Kind::画像 => Self::画像,
            素材Kind::動画 => Self::動画,
            素材Kind::音 => Self::音,
            素材Kind::モデル => Self::モデル,
            素材Kind::地形 => Self::地形,
            素材Kind::フォント => Self::フォント,
        }
    }
}
