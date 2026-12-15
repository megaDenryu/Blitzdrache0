//! 欄の色の成分: 色の欄の赤・緑・青のどれか1つの、0〜255 の整数。数の欄(倍精度)との行き来と、数の欄が受ける固定の範囲(0〜255)はこの型が持つ。
//! 数の欄が確定した倍精度の値から作るときは、最も近い整数へ丸め、範囲の外は端へ寄せる。ワークスペースが数値の `as` キャストを禁じているため、丸めと負の値・非数の扱いは `欄の番号` の変換に任せ、255を超える分だけをここで端へ寄せる。

use std::ops::RangeInclusive;

use blitz_design::{MValueObject, M不変Data};

use crate::欄の番号;

/// 欄の色の成分とは、色の欄の赤・緑・青のどれか1つの、0以上255以下の整数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 欄の色の成分(u8);

impl M不変Data for 欄の色の成分 {}
impl MValueObject for 欄の色の成分 {}

impl 欄の色の成分 {
    /// 0〜255 の整数から作る。
    pub fn from整数(整数: u8) -> Self {
        Self(整数)
    }

    /// 数の欄が確定した倍精度の値から作る。最も近い整数へ丸め、負の値と非数は0へ、255を超える値は255へ寄せる。
    pub fn from数の欄の値(値: f64) -> Self {
        Self(u8::try_from(欄の番号::from数の欄の値(値).添字()).unwrap_or(u8::MAX))
    }

    /// 0〜255 の整数。
    pub fn 整数(self) -> u8 {
        self.0
    }

    /// 数の欄に出す倍精度の値。
    pub fn to数の欄の値(self) -> f64 {
        f64::from(self.0)
    }

    /// 数の欄が受ける範囲。どの成分も、下限は0、上限は255である。
    pub fn 数の欄の範囲() -> RangeInclusive<f64> {
        f64::from(u8::MIN)..=f64::from(u8::MAX)
    }
}
