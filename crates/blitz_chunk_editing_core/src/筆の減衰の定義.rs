//! 格子点の距離を倍精度で求め、半径の境界を除いたコサイン減衰を返す。
use crate::{筆の半径, 筆の通過点, 高さ場の格子の寸法};
use blitz_design::{M不変データ, M値オブジェクト};
use blitz_math::大域メートル;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 格子点の番号(usize);
impl M不変データ for 格子点の番号 {}
impl M値オブジェクト for 格子点の番号 {}
impl 格子点の番号 {
    pub(crate) fn 生成する(番号: usize) -> Self {
        Self(番号)
    }
    pub(crate) fn 添字(&self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 筆の減衰(f64);
impl M不変データ for 筆の減衰 {}
impl M値オブジェクト for 筆の減衰 {}
impl 筆の減衰 {
    pub(crate) fn 格子点で求める(番号: 格子点の番号, 寸法: 高さ場の格子の寸法, 中心: 筆の通過点, 半径: 筆の半径) -> Option<Self> {
        let 点の数 = usize::from(寸法.一辺の格子点の数());
        let Ok(東の添字) = u16::try_from(番号.添字() % 点の数) else {
            panic!("格子点の東の添字が寸法に収まるという不変条件が破られた")
        };
        let Ok(南の添字) = u16::try_from(番号.添字() / 点の数) else {
            panic!("格子点の南の添字が寸法に収まるという不変条件が破られた")
        };
        let 東 = f64::from(東の添字) * 寸法.倍精度の格子間隔() - 寸法.倍精度の一辺の半分の長さ();
        let 南 = f64::from(南の添字) * 寸法.倍精度の格子間隔() - 寸法.倍精度の一辺の半分の長さ();
        let 距離 = (東 - f64::from(中心.チャンク中心から東へ測った位置().値())).hypot(南 - f64::from(中心.チャンク中心から南へ測った位置().値()));
        let 半径 = f64::from(半径.長さ().値());
        if 距離 < 半径 { Some(Self((距離 / 半径 * std::f64::consts::FRAC_PI_2).cos())) } else { None }
    }
    pub(crate) fn 高さへ掛ける(&self, 高さ: 大域メートル) -> 大域メートル {
        高さ * self.0
    }
}
