//! 図の欄の時間軸: 時間軸の視点と、その視点で映す図の欄の幅の組。
//! 視点だけでは、どの時刻まで欄に映るかが決まらない。目盛りの範囲と、クリップとシグナルが欄に掛かるかの判定は、視点と幅を同じ値で使うため、組にして持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_timeline::タイムラインの時刻;
use sengen_egui::論理画素;

use crate::時間軸の視点def::時間軸の視点;

/// 図の欄の時間軸とは、時間軸の視点と、その視点で映す図の欄の幅(論理画素)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 図の欄の時間軸 {
    視点: 時間軸の視点,
    幅: 論理画素,
}

impl M不変Data for 図の欄の時間軸 {}
impl MValueObject for 図の欄の時間軸 {}

impl 図の欄の時間軸 {
    /// 時間軸の視点と図の欄の幅から作る。
    pub(crate) fn from視点と幅(視点: 時間軸の視点, 幅: 論理画素) -> Self {
        Self { 視点, 幅 }
    }

    /// 時間軸の視点。
    pub(crate) fn 視点(&self) -> 時間軸の視点 {
        self.視点
    }

    /// 図の欄の幅。
    pub(crate) fn 幅(&self) -> 論理画素 {
        self.幅
    }

    /// 図の欄の右端に映る時刻。目盛りを並べる範囲の終わりに使う。
    pub(crate) fn 右端の時刻(&self) -> タイムラインの時刻 {
        self.視点.calc横の位置の時刻(self.幅)
    }

    /// 欄の左端から測った横の位置が、欄の幅の内にあるか。両端を含む。
    pub(crate) fn 横が欄の内か(&self, 横: 論理画素) -> bool {
        論理画素::ゼロ <= 横 && 横 <= self.幅
    }

    /// 左右の位置の幅が、欄の幅の内に少しでも掛かるか。右が欄の左端以後で、左が欄の右端以前なら掛かる。
    pub(crate) fn 左右が欄に掛かるか(&self, 左: 論理画素, 右: 論理画素) -> bool {
        論理画素::ゼロ <= 右 && 左 <= self.幅
    }
}
