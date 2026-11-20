//! 最近点の変位: 最近点までの距離と、その点で補間した変位をまとめて比較・採用するための値。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

use super::写し直しの距離def::写し直しの距離;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 最近点の変位 {
    距離: 写し直しの距離,
    変位: 変位<ローカル>,
}

impl M不変Data for 最近点の変位 {}
impl MValueObject for 最近点の変位 {}

impl 最近点の変位 {
    pub(super) fn from距離と変位(距離: 写し直しの距離, 変位: 変位<ローカル>) -> Self {
        Self { 距離, 変位 }
    }

    pub(super) fn 距離(&self) -> 写し直しの距離 {
        self.距離
    }

    pub(super) fn 変位(&self) -> 変位<ローカル> {
        self.変位
    }
}
