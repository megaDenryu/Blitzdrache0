//! 線を引く操作。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{凸の切り抜き, 変換の行列, 経路, 線の形, 線の端, 線の継ぎ目};
use crate::色::塗りの色;

/// @proof @external @contract 線を引く操作とは、経路に沿って線の色で線を引く1回の操作のことである。Canvas の `stroke()` の1回に当たる。
/// 線の太さとグラデーションの座標は、この操作の変換の行列で解釈する。非一様な拡大の下では、線の太さも向きによって変わる。
#[derive(Debug, Clone, PartialEq)]
pub struct 線を引く操作 {
    経路: Arc<経路>,
    線の色: 塗りの色,
    線の形: 線の形,
    行列: 変換の行列,
    不透明度: f64,
    切り抜きlist: Vec<凸の切り抜き>,
}

impl M不変Data for 線を引く操作 {}
impl MValueObject for 線を引く操作 {}

impl 線を引く操作 {
    /// @explain @contract 経路と、線を引いた時点の描く状態の値から作る。作るのは描く状態だけである。
    pub(super) fn from経路(経路: Arc<経路>, 線の色: 塗りの色, 線の形: 線の形, 行列: 変換の行列, 不透明度: f64, 切り抜きlist: Vec<凸の切り抜き>) -> Self {
        Self {
            経路,
            線の色,
            線の形,
            行列,
            不透明度,
            切り抜きlist,
        }
    }

    /// @explain 線を引く経路(写した後の座標)。
    pub fn 経路(&self) -> &経路 {
        &self.経路
    }

    /// @explain 線を引く経路を共有する参照。同じ経路を塗ってから線を引いたとき、2つの操作は同じ経路を指す。
    pub fn 共有する経路(&self) -> &Arc<経路> {
        &self.経路
    }

    /// @contract 線の色。グラデーションの座標は `行列` で解釈する。
    pub fn 線の色(&self) -> &塗りの色 {
        &self.線の色
    }

    /// @explain @contract 局所の座標の線の太さ。描く先の太さは `行列` で写して決まる。
    pub fn 線の太さ(&self) -> f64 {
        self.線の形.太さ()
    }

    /// @explain 開いた部分経路の両端の形。
    pub fn 線の端(&self) -> 線の端 {
        self.線の形.端()
    }

    /// @explain 区間のつながる角の形。
    pub fn 線の継ぎ目(&self) -> 線の継ぎ目 {
        self.線の形.継ぎ目()
    }

    /// @explain 線を引いた時点の変換の行列。
    pub fn 行列(&self) -> 変換の行列 {
        self.行列
    }

    /// @explain @external 線を引いた時点の不透明度(Canvas の `globalAlpha`)。線の色の不透明度に掛ける。
    pub fn 不透明度(&self) -> f64 {
        self.不透明度
    }

    /// @explain @contract 線を引いた時点で効いている切り抜き。全部の内側の共通部分だけに線を引く。空なら切り抜かない。
    pub fn 切り抜きlist(&self) -> &[凸の切り抜き] {
        &self.切り抜きlist
    }
}
