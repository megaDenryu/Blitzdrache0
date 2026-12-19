//! @explain @contract 世界の格子点と押し当てた場所の距離を、どちらも範囲の中心から測って倍精度で計算し、半径の境界上を除いたコサイン減衰を返す。
//! 範囲の中の格子点の位置は1チャンクの格子で測ったのと同じビットの値になるため、範囲の中の減衰はブラウザ版の1チャンクの計算と一致する。
use crate::シーン::世界の格子点;
use crate::{チャンクの格子点の範囲, ブラシの半径, 押し当てた場所};
use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct ブラシの減衰(f64);
impl M不変Data for ブラシの減衰 {}
impl MValueObject for ブラシの減衰 {}
impl ブラシの減衰 {
    pub(crate) fn from範囲の格子点(格子点: 世界の格子点, 範囲: &チャンクの格子点の範囲, 中心: 押し当てた場所, 半径: ブラシの半径) -> Option<Self> {
        let 東 = 範囲.calc範囲の中心から東へ測った位置(格子点.東の添字());
        let 南 = 範囲.calc範囲の中心から南へ測った位置(格子点.南の添字());
        let 距離 = (東 - f64::from(中心.チャンク中心から東へ測った位置().値())).hypot(南 - f64::from(中心.チャンク中心から南へ測った位置().値()));
        let 半径 = f64::from(半径.長さ().値());
        if 距離 < 半径 { Some(Self((距離 / 半径 * std::f64::consts::FRAC_PI_2).cos())) } else { None }
    }
    pub(crate) fn 高さへ掛ける(&self, 高さ: 大域メートル) -> 大域メートル {
        高さ * self.0
    }
}
