//! 格子の線: 床の格子の1本の線分の、ワールドの始点と終点と、線の種類(升目の線・10升目ごとの線・軸の線)と、その種類の色。
//! 工程: 形。色の値は見た目の値(`見た目の値` と `軸の色`)から読む。層4は描画(`blitz_render`)を知らないため、色は sRGB で符号化した成分で返し、重ね描きの色へ変えるのは層6のシーンビューが行う。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::ワールド;

use super::super::見た目の値::{十升目ごとの線の色, 升目の線の色, 軸の線の不透明度};
use crate::{倍精度の位置, 軸の色};

/// 格子の線とは、床の格子の1本の線分の、ワールドの始点と終点と、線の種類の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 格子の線 {
    始点: 倍精度の位置<ワールド>,
    終点: 倍精度の位置<ワールド>,
    種類: 格子の線Kind,
}

impl M不変Data for 格子の線 {}
impl MValueObject for 格子の線 {}

/// 格子の線の種類とは、升目の線か、10升目ごとの少し濃い線か、格子の面に乗るワールドの軸の線かの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 格子の線Kind {
    升目の線,
    十升目ごとの線,
    軸の線(座標軸), // 線が沿うワールドの軸
}

impl M不変Data for 格子の線Kind {}
impl MValueObject for 格子の線Kind {}

impl 格子の線 {
    /// 始点と終点と種類から作る。
    pub(crate) fn new(始点: 倍精度の位置<ワールド>, 終点: 倍精度の位置<ワールド>, 種類: 格子の線Kind) -> Self {
        Self { 始点, 終点, 種類 }
    }

    /// 線分の始点。
    pub fn 始点(&self) -> 倍精度の位置<ワールド> {
        self.始点
    }

    /// 線分の終点。
    pub fn 終点(&self) -> 倍精度の位置<ワールド> {
        self.終点
    }

    /// 線の色。sRGB で符号化した赤・緑・青と不透明度の順の成分である。軸の線は軸の色(ギズモと同じ)で塗る。
    pub fn 色の成分(&self) -> [u8; 4] {
        match self.種類 {
            格子の線Kind::升目の線 => 升目の線の色,
            格子の線Kind::十升目ごとの線 => 十升目ごとの線の色,
            格子の線Kind::軸の線(軸) => {
                let [赤, 緑, 青] = 軸の色::from座標軸(軸).赤緑青の成分();
                [赤, 緑, 青, 軸の線の不透明度]
            }
        }
    }
}
