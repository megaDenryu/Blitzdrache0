//! 升の鍵: カタログの表の升(行と状態の交わり)を見分ける値。

use blitz_design::{MValueObject, M不変Data};

use super::並べる行def::並べる行;
use super::見本の状態def::見本の状態;

/// 升の鍵とは、カタログの表の升を、行と状態の組で見分ける値のことである。升に置く見本の識別子と、升ごとの描き手の記録を引く鍵に使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 升の鍵 {
    行: 並べる行,
    状態: 見本の状態,
}
impl M不変Data for 升の鍵 {}
impl MValueObject for 升の鍵 {}

impl 升の鍵 {
    /// 行と状態から作る。
    pub(crate) const fn new(行: 並べる行, 状態: 見本の状態) -> Self {
        Self { 行, 状態 }
    }

    /// 升の行。
    pub(crate) const fn 行(self) -> 並べる行 {
        self.行
    }

    /// 升の状態。
    pub(crate) const fn 状態(self) -> 見本の状態 {
        self.状態
    }

    /// 升に置く見本の部品の識別子。同じ画面の中で重ならないよう、升の行と状態と部品の種類から作る。
    pub(crate) fn 識別子(self, 部品の種類: &str) -> String {
        format!("見本-{}-{}-{}", self.行.名前(), self.状態.名前(), 部品の種類)
    }
}
