//! チャンク1つの高さ場。世界のファイルの世界の高さの格子から、チャンクの格子点の範囲で切り出した値であり、画面が焼く地面・カメラが沿う地面・見下ろし図と地表材質の計算が読む。
//! 造成の押し当ては世界の高さの格子の上で行い(`世界の高さの格子`)、この型は押し当てを持たない。
//! 格子点の添字は南の行が外側、東の列が内側であり、(0, 0) はチャンクの北西の角にある。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::升目の中の位置def::升目の中の位置;
use crate::{チャンク中心から測った水平の位置, 高さのビット列, 高さ場の格子の寸法};

/// 高さ場とは、チャンク1つの格子点ごとの高さlistと、その格子の寸法の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 高さ場 {
    寸法: 高さ場の格子の寸法,
    高さlist: Vec<メートル>,
}

impl M不変Data for 高さ場 {}
impl MValueObject for 高さ場 {}

impl 高さ場 {
    /// 高さlistが格子点の総数と同じ長さで、どの高さも有限であることを確かめて高さ場を作る。
    pub fn try_from高さlist(寸法: 高さ場の格子の寸法, 高さlist: Vec<メートル>) -> Result<Self, 高さ場の生成Error> {
        if 高さlist.len() != 寸法.格子点の総数() {
            return Err(高さ場の生成Error::高さの数が格子点の総数と合わない {
                高さの数: 高さlist.len(),
                格子点の総数: 寸法.格子点の総数(),
            });
        }
        if 高さlist.iter().any(|高さ| !高さ.値().is_finite()) {
            return Err(高さ場の生成Error::有限でない高さがある);
        }
        Ok(Self { 寸法, 高さlist })
    }

    /// 格子の寸法。
    pub fn 寸法(&self) -> 高さ場の格子の寸法 {
        self.寸法
    }

    /// 格子点ごとの高さlist。
    pub fn 高さlist(&self) -> &[メートル] {
        &self.高さlist
    }

    /// 格子点の並び順で、各高さの単精度のビット列を返す。
    pub fn 高さのビット列(&self) -> 高さのビット列 {
        高さのビット列::new(self.高さlist.iter().map(|高さ| 高さ.値().to_bits()).collect())
    }

    /// 水平の位置の高さを、その位置を囲む4つの格子点の高さから双線形に補間して求める。チャンクの外(辺の上は内側)の位置と有限でない位置には高さが無い。
    /// 式はブラウザ版の `高さ場.ts` の `標本高さを取得する` と同じである。ブラウザ版がチャンクの外で0を返すところを、ここでは高さが無いと答える。
    pub fn 水平の位置の高さを補間する(&self, 位置: チャンク中心から測った水平の位置) -> Option<メートル> {
        let 升目 = 升目の中の位置::try_from水平の位置(位置, self.寸法)?;
        let 一辺 = usize::from(self.寸法.一辺の格子点の数());
        let 高さ = 升目.格子点の高さを混ぜる(|南, 東| f64::from(self.高さlist[usize::from(南) * 一辺 + usize::from(東)].値()));
        blitz_math::try_to単精度の無次元量(高さ).ok().map(メートル::new)
    }
}

/// 高さ場の失敗とは、渡した高さlistが高さ場として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 高さ場の生成Error {
    /// 高さの数が格子点の総数と合わない。
    #[error("高さの数{高さの数}が格子点の総数{格子点の総数}と合わない")]
    高さの数が格子点の総数と合わない {
        /// 渡した高さの数。
        高さの数: usize,
        /// 寸法が求める格子点の総数。
        格子点の総数: usize,
    },
    /// 有限でない高さがある。
    #[error("有限でない高さがある")]
    有限でない高さがある,
}

impl M不変Data for 高さ場の生成Error {}
impl MValueObject for 高さ場の生成Error {}
