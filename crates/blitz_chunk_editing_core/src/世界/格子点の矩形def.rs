//! @explain @contract @purpose 格子点の矩形: 世界の格子の、東の添字の範囲と南の添字の範囲で囲んだ格子点の集まり。
//! 造成の押し当てが走査する範囲・取り消しの材料が写す範囲・チャンクの格子点の範囲が見る範囲を、同じ1つの型で表す。走査は南の添字を外側、東の添字を内側にして昇順に行い、高さlistの順と同じにする。
//! 世界の格子点(格子点1つの添字の組)をこのファイルに置くのは、矩形の走査だけが作る値であり、矩形と一緒に読まないと意味を取れないためである。

use std::ops::RangeInclusive;

use blitz_design::{MValueObject, M不変Data};

use super::チャンクの格子点の範囲def::to実数;
use crate::実数の切り捨ての計算::calc切り捨てた整数;
use crate::{チャンクの格子点の範囲, ブラシの半径, 押し当てた場所, 造成の押し当て};

/// @explain 世界の格子点とは、世界の格子の格子点1つを、東の添字と南の添字で指す値のことである。矩形の走査だけが作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 世界の格子点 {
    東の添字: usize,
    南の添字: usize,
}

impl M不変Data for 世界の格子点 {}
impl MValueObject for 世界の格子点 {}

impl 世界の格子点 {
    pub(crate) fn 東の添字(&self) -> usize {
        self.東の添字
    }

    pub(crate) fn 南の添字(&self) -> usize {
        self.南の添字
    }
}

/// @explain 格子点の矩形とは、世界の格子の東の添字の範囲と南の添字の範囲の組であり、両端を含む格子点の集まりのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 格子点の矩形 {
    東の添字の範囲: RangeInclusive<usize>,
    南の添字の範囲: RangeInclusive<usize>,
}

impl M不変Data for 格子点の矩形 {}
impl MValueObject for 格子点の矩形 {}

impl 格子点の矩形 {
    // @explain 範囲が見る格子点の矩形。縁の格子点を含む。
    pub(crate) fn 範囲の矩形(範囲: &チャンクの格子点の範囲) -> Self {
        let 解像度 = usize::from(範囲.区画割り().チャンクあたりの格子解像度().升目の数());
        Self {
            東の添字の範囲: 範囲.北西の格子点の東の添字()..=範囲.北西の格子点の東の添字() + 解像度,
            南の添字の範囲: 範囲.北西の格子点の南の添字()..=範囲.北西の格子点の南の添字() + 解像度,
        }
    }

    // @explain @purpose 範囲の矩形を、焼きの重なりの1点ずつ外へ広げた矩形。世界の外へはみ出した分は、世界の格子点と重ならないため、そのまま持つ。
    pub(crate) fn 範囲を重なりまで広げた矩形(範囲: &チャンクの格子点の範囲) -> Self {
        let 範囲の矩形 = Self::範囲の矩形(範囲);
        Self {
            東の添字の範囲: 範囲の矩形.東の添字の範囲.start().saturating_sub(1)..=範囲の矩形.東の添字の範囲.end() + 1,
            南の添字の範囲: 範囲の矩形.南の添字の範囲.start().saturating_sub(1)..=範囲の矩形.南の添字の範囲.end() + 1,
        }
    }

    // @explain @contract 押し当ての半径が覆いうる格子点を、距離の判定より1つ広く取って世界の格子へ収めた矩形。判定は格子点ごとの距離で行う。
    // 前提: 押し当てた場所は世界の内側にある。中心が世界の内側なら、収めた範囲は空にならない。
    pub(crate) fn 押し当てが覆う矩形(範囲: &チャンクの格子点の範囲, 押し当て: &造成の押し当て) -> Self {
        Self::中心と半径が覆う矩形(範囲, 押し当て.押し当てた場所(), 押し当て.半径())
    }

    // @explain @coupled 範囲の中心から測った中心と半径の円が覆いうる格子点の矩形。造成の押し当てと材質の押し当てが同じ規則で走査範囲を決める。前提は `押し当てが覆う矩形` と同じである。
    pub(crate) fn 中心と半径が覆う矩形(範囲: &チャンクの格子点の範囲, 場所: 押し当てた場所, 半径: ブラシの半径) -> Self {
        let 最後 = to実数(範囲.区画割り().世界の一辺の格子点の数() - 1);
        let 半径の格子数 = f64::from(半径.長さ().値()) / 範囲.区画割り().倍精度の格子間隔();
        let 添字の範囲 = |中心の格子位置: f64| 格子位置の添字(((中心の格子位置 - 半径の格子数).floor() - 1.0).max(0.0))..=格子位置の添字(((中心の格子位置 + 半径の格子数).ceil() + 1.0).min(最後));
        Self {
            東の添字の範囲: 添字の範囲(範囲.東へ測った位置の世界の格子位置(f64::from(場所.チャンク中心から東へ測った位置().値()))),
            南の添字の範囲: 添字の範囲(範囲.南へ測った位置の世界の格子位置(f64::from(場所.チャンク中心から南へ測った位置().値()))),
        }
    }

    // @explain 2つの矩形を両方とも含む最小の矩形。
    pub(crate) fn 合わせた矩形(&self, 相手: &Self) -> Self {
        let 合わせる = |自分: &RangeInclusive<usize>, 相手: &RangeInclusive<usize>| *自分.start().min(相手.start())..=*自分.end().max(相手.end());
        Self {
            東の添字の範囲: 合わせる(&self.東の添字の範囲, &相手.東の添字の範囲),
            南の添字の範囲: 合わせる(&self.南の添字の範囲, &相手.南の添字の範囲),
        }
    }

    // @explain 2つの矩形が1つ以上の格子点を共有するか。
    pub(crate) fn 重なるか(&self, 相手: &Self) -> bool {
        let 重なる = |自分: &RangeInclusive<usize>, 相手: &RangeInclusive<usize>| 自分.start() <= 相手.end() && 相手.start() <= 自分.end();
        重なる(&self.東の添字の範囲, &相手.東の添字の範囲) && 重なる(&self.南の添字の範囲, &相手.南の添字の範囲)
    }

    pub fn 格子点の数(&self) -> usize {
        self.東の添字の範囲.clone().count() * self.南の添字の範囲.clone().count()
    }

    // @explain 矩形の格子点を、南の添字を外側、東の添字を内側にして昇順に並べる。
    pub(crate) fn iter格子点(&self) -> impl Iterator<Item = 世界の格子点> + '_ {
        self.南の添字の範囲.clone().flat_map(|南の添字| self.東の添字の範囲.clone().map(move |東の添字| 世界の格子点 { 東の添字, 南の添字 }))
    }
}

// @explain @contract 0以上で世界の最後の添字以下の整数の値の実数を、添字にする。
fn 格子位置の添字(格子位置: f64) -> usize {
    calc切り捨てた整数(格子位置)
        .and_then(|整数| usize::try_from(整数).ok())
        .unwrap_or_else(|| panic!("0以上で世界の最後の添字以下の整数の値は添字になるという不変条件が破られた"))
}
