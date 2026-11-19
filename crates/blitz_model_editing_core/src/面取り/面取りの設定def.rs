//! 面取りの設定: 面取りの幅。検めて作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::面取りの設定の生成Error;

const 幅の上限: メートル = メートル::new(10000.0);

/// 面取りの設定とは、選んだ辺を面取りする幅のことである。この段は分割1であり、幅は0メートルより大きく10000メートル以下で、作るときに検める。
/// 幅が隣の頂点を越えるときは、確認で断らず、計算が幅を越えない長さに留める。下の層を変えると後から越えることがあり、確認では捕まえられないためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 面取りの設定 {
    幅: メートル,
}

impl M不変Data for 面取りの設定 {}
impl MValueObject for 面取りの設定 {}

impl 面取りの設定 {
    /// 幅を検めて、面取りの設定を作る。幅が0以下か、10000メートルを超えれば拒む。
    pub fn try_from幅(幅: メートル) -> Result<Self, 面取りの設定の生成Error> {
        if 幅 > メートル::new(0.0) && 幅 <= 幅の上限 {
            Ok(Self { 幅 })
        } else {
            Err(面取りの設定の生成Error::幅が範囲の外 { 幅 })
        }
    }

    /// 面取りの幅。
    pub fn 幅(&self) -> メートル {
        self.幅
    }
}
