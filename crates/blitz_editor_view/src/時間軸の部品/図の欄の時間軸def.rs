//! @explain @purpose 図の欄の時間軸: 時間軸の視点と、その視点で映す図の欄の幅の組。
//! 視点だけでは、どの時刻まで欄に映るかが決まらない。目盛りの範囲と、パネルが描く物が欄に掛かるかの判定は、視点と幅を同じ値で使うため、組にして持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_timeline::タイムラインの時刻;
use sengen_egui::論理画素;

use super::時間軸の視点def::時間軸の視点;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 図の欄の時間軸 {
    視点: 時間軸の視点,
    幅: 論理画素,
}

impl M不変Data for 図の欄の時間軸 {}
impl MValueObject for 図の欄の時間軸 {}

impl 図の欄の時間軸 {
    pub fn from視点と幅(視点: 時間軸の視点, 幅: 論理画素) -> Self {
        Self { 視点, 幅 }
    }

    pub fn 視点(&self) -> 時間軸の視点 {
        self.視点
    }

    pub fn 幅(&self) -> 論理画素 {
        self.幅
    }

    /// @explain 図の欄の右端に映る時刻。目盛りを並べる範囲の終わりに使う。
    pub fn 右端の時刻(&self) -> タイムラインの時刻 {
        self.視点.calc横の位置の時刻(self.幅)
    }

    /// @explain @contract 欄の左端から測った横の位置が、欄の幅の内側にあるか。両端を含む。
    pub fn 横の位置が欄の内側か(&self, 横の位置: 論理画素) -> bool {
        論理画素::ゼロ <= 横の位置 && 横の位置 <= self.幅
    }

    /// @explain @contract 左右の位置が示す範囲が、欄の幅の中に少しでも掛かるか。右の位置が欄の左端以上で、左の位置が欄の右端以下なら掛かる。
    pub fn 左右の範囲が欄と重なるか(&self, 左: 論理画素, 右: 論理画素) -> bool {
        論理画素::ゼロ <= 右 && 左 <= self.幅
    }
}
