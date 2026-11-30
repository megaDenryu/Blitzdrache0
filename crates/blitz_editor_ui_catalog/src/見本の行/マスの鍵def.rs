//! マスの鍵: カタログの表のマス(行と状態の交わり)を見分ける値。

use blitz_design::{MValueObject, M不変Data};

use super::並べる行def::並べる行;
use super::見本の状態def::見本の状態;

/// マスの鍵とは、カタログの表のマスを、行と状態の組で見分ける値のことである。マスに置く見本の識別子と、マスごとの描き手の記録を引く鍵に使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct マスの鍵 {
    行: 並べる行,
    状態: 見本の状態,
}
impl M不変Data for マスの鍵 {}
impl MValueObject for マスの鍵 {}

impl マスの鍵 {
    /// 行と状態から作る。
    pub(crate) const fn from行と状態(行: 並べる行, 状態: 見本の状態) -> Self {
        Self { 行, 状態 }
    }

    /// マスの行。
    pub(crate) const fn 行(self) -> 並べる行 {
        self.行
    }

    /// マスの状態。
    pub(crate) const fn 状態(self) -> 見本の状態 {
        self.状態
    }

    /// マスに置く見本の部品の識別子。同じ画面の中で重ならないよう、マスの行と状態と部品の種類から作る。
    pub(crate) fn 識別子(self, 部品の種類: &str) -> String {
        format!("見本-{}-{}-{}", self.行.名前(), self.状態.名前(), 部品の種類)
    }
}
