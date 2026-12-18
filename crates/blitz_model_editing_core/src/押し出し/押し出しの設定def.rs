//! @explain 押し出しの設定: 押し出しの距離。確認して作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::押し出しの設定の生成Error;

const 距離の上限: メートル = メートル::new(10000.0);
const 距離の下限: メートル = メートル::new(-10000.0);

/// @explain @contract 押し出しの設定とは、選んだ面を押し出す距離のことである。面の法線の向きを正とし、負なら内側へ押し込む。距離は0でなく、絶対値は10000メートル以下であり、作るときに確認する。
/// 押し出しは自分の当て先を持たず、その時点の選択に働く。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 押し出しの設定 {
    距離: メートル,
}

impl M不変Data for 押し出しの設定 {}
impl MValueObject for 押し出しの設定 {}

impl 押し出しの設定 {
    /// @explain @contract 距離を確認して、押し出しの設定を作る。距離が0か、絶対値が10000メートルを超えれば拒む。
    pub fn try_from距離(距離: メートル) -> Result<Self, 押し出しの設定の生成Error> {
        if 距離 == メートル::new(0.0) {
            return Err(押し出しの設定の生成Error::距離が0である);
        }
        if 距離 < 距離の下限 || 距離 > 距離の上限 {
            return Err(押し出しの設定の生成Error::距離が範囲の外 { 距離 });
        }
        Ok(Self { 距離 })
    }

    /// @explain @contract 押し出す距離。面の法線の向きが正である。
    pub fn 距離(&self) -> メートル {
        self.距離
    }
}
