//! @contract 質量の単位型。0以上の有限値だけを持ち、負と非有限は型付きエラーで拒む。

use super::質量の生成error::{try_質量の量として検査する, 質量の生成Error};
use super::逆キログラム;

/// @contract キログラム単位の質量。生値の取り出しは境界(GPU・外部API)専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct キログラム(f32);

impl キログラム {
    /// @contract 負と非有限を型付きエラーで拒む。0は許す。
    pub fn try_new(値: f32) -> Result<Self, 質量の生成Error> {
        try_質量の量として検査する(値).map(Self)
    }

    /// @explain @contract この質量の逆数。質量0の逆数は無限大になるため、有限値でないとして拒む。
    pub fn try_逆質量(&self) -> Result<逆キログラム, 質量の生成Error> {
        逆キログラム::try_new(1.0 / self.0)
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}
