//! 頂点の位置を、残す側が正になる距離と、許容の幅の半分以内を「面の上」とする三つの側へ変換する。
//! 距離の分類と辺上の交点の割合は同じ符号付き距離から決まるため、どちらもこの型で計算する。
use super::鏡の面に対する頂点の側def::鏡の面に対する頂点の側;
use crate::{残す側, 鏡像の設定};
use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

/// 鏡の面からの距離とは、残す側を正とする軸方向の距離と、その距離から決めた側の組である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 鏡の面からの距離 {
    値: f64,
    pub(super) 側: 鏡の面に対する頂点の側,
}

impl M不変Data for 鏡の面からの距離 {}
impl MValueObject for 鏡の面からの距離 {}

impl 鏡の面からの距離 {
    // 面をまたぐ辺の両端の重み。小さい方の重みも距離から直接求める。
    pub(super) fn calc両端の割合(self, 他: Self) -> (f64, f64) {
        let 和 = self.値.abs() + 他.値.abs();
        (他.値.abs() / 和, self.値.abs() / 和)
    }

    pub(super) fn from設定と位置(設定: &鏡像の設定, 点: 位置<ローカル>) -> Self {
        let 成分 = [点.x(), 点.y(), 点.z()][設定.軸().添字()];
        let 差 = f64::from(成分.値()) - f64::from(設定.面の位置().値());
        let 値 = match 設定.残す側() {
            残す側::正の側 => 差,
            残す側::負の側 => -差,
        };
        let 半幅 = f64::from(設定.許容の幅().値()) * 0.5;
        let 側 = if 値.abs() <= 半幅 {
            鏡の面に対する頂点の側::面の上
        } else if 値 > 0.0 {
            鏡の面に対する頂点の側::残す側
        } else {
            鏡の面に対する頂点の側::切り落とす側
        };
        鏡の面からの距離 { 値, 側 }
    }
}
