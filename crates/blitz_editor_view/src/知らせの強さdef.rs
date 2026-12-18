//! @explain @purpose @see 知らせの強さ: 画面に出す状態の強さの段(平常・注意・失敗)。お知らせの種類(失敗・案内・完了)と、パネルの中に出し続ける注意の行が、同じ段を使う。
//!
//! 段ごとに、デザインごとの文字の色と、色のほかの印を答える。印を持たせるのは、色だけで段を分けないためである(規約 `製品を作るとき` の「デザイン・UX の分解」の15)。平常は色も印も持たない。
//! 参照: `_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md` の判断6。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::色;

use crate::画面の装飾::{失敗の色, 注意の色};
use crate::{画面のデザイン, 画面の文};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 知らせの強さ {
    /// @explain 平常。色も印も付けない。
    平常,
    /// @explain 注意。黄みの色と「! 」の印を付ける。
    注意,
    /// @explain 失敗。失敗の色と「× 」の印を付ける。
    失敗,
}

impl M不変Data for 知らせの強さ {}
impl MValueObject for 知らせの強さ {}

impl 知らせの強さ {
    /// @explain 文字の色の上書き。平常は本文の色のままなので None である。
    pub const fn 文字の色(self, デザイン: 画面のデザイン) -> Option<色> {
        match self {
            Self::平常 => None,
            Self::注意 => Some(注意の色(デザイン)),
            Self::失敗 => Some(失敗の色(デザイン)),
        }
    }

    /// @purpose 文の前に付ける印。色が見えなくても段が分かるように付ける。平常は無い。
    pub fn 印(self) -> Option<画面の文> {
        match self {
            Self::平常 => None,
            Self::注意 => Some(画面の文::from定数("! ")),
            Self::失敗 => Some(画面の文::from定数("× ")),
        }
    }

    /// @explain 印を前に付けた文。平常は文のままである。
    pub fn 印を付けた文(self, 文: &画面の文) -> 画面の文 {
        match self.印() {
            Some(印) => 印.続けた文(文),
            None => 文.clone(),
        }
    }
}
