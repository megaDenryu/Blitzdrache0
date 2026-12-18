//! @explain 面取りの設定: 面取りの幅と分割数。範囲を確認して作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use super::面取りの分割数;
use crate::面取りの設定の生成Error;

const 幅の上限: メートル = メートル::new(10000.0);

/// @explain @contract @coupled 面取りの設定とは、選んだ辺を面取りする幅と、面取りの面を辺に沿って分ける数(面取りの分割数)のことである。幅は0メートルより大きく10000メートル以下で、分割数は1以上32以下であり、作るときに確認する。
/// 幅が辺の長さの半分(辺の中点)を越える大きさであっても、コマンドの確認ではエラーにせず、面取りの計算の中で越えない長さに抑える。下の層を変えると後から越えることがあり、コマンドの確認だけでは防げないためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 面取りの設定 {
    幅: メートル,
    分割数: 面取りの分割数,
}

impl M不変Data for 面取りの設定 {}
impl MValueObject for 面取りの設定 {}

impl 面取りの設定 {
    /// @explain @purpose 新しい面取りの層と箱の面取りの下書きが使う、分割数の初めの値。分けない(1)。今の見た目を変えない。
    pub const 初めの分割数: u32 = 1;

    /// @explain @contract 幅と分割数が範囲内か確認して、面取りの設定を作る。幅が0以下か10000メートルを超えるか、分割数が0か32を超えれば拒む。
    pub fn try_from幅と分割数(幅: メートル, 分割数: u32) -> Result<Self, 面取りの設定の生成Error> {
        if !(幅 > メートル::new(0.0) && 幅 <= 幅の上限) {
            return Err(面取りの設定の生成Error::幅が範囲の外 { 幅 });
        }
        let 範囲内の分割数 = 面取りの分割数::from範囲内の数(分割数).ok_or(面取りの設定の生成Error::分割数が範囲の外 { 分割数 })?;
        Ok(Self { 幅, 分割数: 範囲内の分割数 })
    }

    pub fn 幅(&self) -> メートル {
        self.幅
    }

    pub fn 分割数(&self) -> 面取りの分割数 {
        self.分割数
    }
}
