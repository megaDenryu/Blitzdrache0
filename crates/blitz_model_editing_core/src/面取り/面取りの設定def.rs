//! 面取りの設定: 面取りの幅。範囲を確認して作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::面取りの設定の生成Error;

const 幅の上限: メートル = メートル::new(10000.0);

/// 面取りの設定とは、選んだ辺を面取りする幅のことである。現在、分割数は1であり、幅は0メートルより大きく10000メートル以下で、作るときに確認する。
/// 幅が辺の長さの半分(辺の中点)を越える大きさであっても、コマンドの確認ではエラーにせず、面取りの計算の中で越えない長さに抑える。下の層を変えると後から越えることがあり、コマンドの確認だけでは防げないためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 面取りの設定 {
    幅: メートル,
}

impl M不変Data for 面取りの設定 {}
impl MValueObject for 面取りの設定 {}

impl 面取りの設定 {
    /// 幅が範囲内か確認して、面取りの設定を作る。幅が0以下か、10000メートルを超えれば拒む。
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
