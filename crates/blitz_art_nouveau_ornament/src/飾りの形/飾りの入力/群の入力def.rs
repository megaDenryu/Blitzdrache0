//! 群の入力。

use blitz_design::{MValueObject, M不変Data};

use super::{群Kind, 群の項目};
use crate::幾何::{ずれ, 矩形};
use crate::飾りの形::輪郭の形::再生の連結ボタンの形::{calc再生の連結ボタンの二重線, calc核の幅を決めた再生の連結ボタンの二重線, 核の項目の番号};
use crate::飾りの形::輪郭の形::切り替えの群の形::calc切り替えの群の二重線;
use crate::飾りの形::輪郭の形::飾りの輪郭;

/// 群の入力とは、群(再生の連結ボタン・切り替えの群)の輪郭を作るための値(種類・群の矩形・項目ごとの矩形と状態)のことである。
/// 項目は左から右の順に並べる。仕切りは、等分でなく項目の矩形の境目に置く。
#[derive(Debug, Clone, PartialEq)]
pub struct 群の入力 {
    種類: 群Kind,
    矩形: 矩形,
    項目list: Vec<群の項目>,
}

impl M不変Data for 群の入力 {}
impl MValueObject for 群の入力 {}

impl 群の入力 {
    /// 種類・群の矩形・項目の列から作る。
    pub fn from種類と矩形と項目list(種類: 群Kind, 矩形: 矩形, 項目list: Vec<群の項目>) -> Self {
        Self { 種類, 矩形, 項目list }
    }

    /// 群Kind。
    pub const fn 種類(&self) -> 群Kind {
        self.種類
    }

    /// 群の矩形。
    pub const fn 矩形(&self) -> 矩形 {
        self.矩形
    }

    /// 項目の列。
    pub fn 項目list(&self) -> &[群の項目] {
        &self.項目list
    }

    /// 群の二重線と、二重線のほかに描く線。画面の座標である。
    /// 再生の連結ボタンは、核の項目(`核の項目の番号` が決める)があればその幅を核の幅にする。無ければ、項目を使わずに群の矩形だけから作る。
    pub fn to飾りの輪郭(&self) -> 飾りの輪郭 {
        let 大きさ = self.矩形.幅と高さ();
        let 局所の輪郭 = match self.種類 {
            群Kind::切り替えの群 => calc切り替えの群の二重線(大きさ, &self.calc局所の仕切りの横の位置list()),
            群Kind::再生の連結ボタン => match 核の項目の番号(self.項目list.len()).and_then(|番号| self.項目list.get(番号)) {
                Some(核) => calc核の幅を決めた再生の連結ボタンの二重線(大きさ, 核.矩形().幅()),
                None => calc再生の連結ボタンの二重線(大きさ),
            },
        };
        局所の輪郭.with平行移動(ずれ::from成分(self.矩形.左(), self.矩形.上()))
    }

    /// 隣り合う項目の、右の辺と左の辺の真ん中の x を、群の左端からの距離で並べたもの。
    fn calc局所の仕切りの横の位置list(&self) -> Vec<f64> {
        self.項目list.windows(2).map(|組| (組[0].矩形().右下().x() + 組[1].矩形().左()) / 2.0 - self.矩形.左()).collect()
    }
}
