//! 寄せる距離: 選んだものへ寄せる操作(F)が、寄せたあとに映す大きさを決める、有限の正の長さ(説明書「3.3 選んだものへ寄せる」の表の距離)。
//! 透視投影では注視点までの距離になり、平行投影では映す範囲の縦の長さになる(説明書「3.10」)。どちらに使うかは寄せる先の側が知らないため、映し方を知るカメラが読む。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

#[path = "寄せる距離def/寄せる距離の生成errordef.rs"]
mod 寄せる距離の生成errordef;

pub use 寄せる距離の生成errordef::寄せる距離の生成Error;

/// 寄せる距離とは、選んだものへ寄せたあとに映す大きさを決める、有限の正の長さのことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 寄せる距離(メートル);

impl M不変Data for 寄せる距離 {}
impl MValueObject for 寄せる距離 {}

impl 寄せる距離 {
    /// 長さから作る。有限の正の長さでなければ拒む。
    pub fn try_new(長さ: メートル) -> Result<Self, 寄せる距離の生成Error> {
        if 長さ.値().is_finite() && 長さ.値() > 0.0 {
            Ok(Self(長さ))
        } else {
            Err(寄せる距離の生成Error::有限の正の長さでない { 長さ })
        }
    }

    /// 長さ。
    pub fn 長さ(self) -> メートル {
        self.0
    }
}

#[cfg(test)]
#[path = "寄せる距離def/寄せる距離tests.rs"]
mod 寄せる距離tests;
