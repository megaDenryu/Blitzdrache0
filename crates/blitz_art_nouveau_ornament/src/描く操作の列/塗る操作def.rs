//! 塗る操作。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{凸の切り抜き, 変換の行列, 経路};
use crate::色::塗りの色;

/// @proof @external @contract 塗る操作とは、経路の内側を塗りの色で塗る1回の操作のことである。Canvas の `fill()` の1回に当たる。
/// 内側は nonzero の規則で決め、開いた部分経路は閉じたものとして塗る。グラデーションの座標は、この操作の変換の行列で解釈する。
#[derive(Debug, Clone, PartialEq)]
pub struct 塗る操作 {
    経路: Arc<経路>,
    塗りの色: 塗りの色,
    行列: 変換の行列,
    不透明度: f64,
    切り抜きlist: Vec<凸の切り抜き>,
}

impl M不変Data for 塗る操作 {}
impl MValueObject for 塗る操作 {}

impl 塗る操作 {
    /// @explain @contract 経路と、塗った時点の描く状態の値から作る。作るのは描く状態だけである。
    pub(super) fn from経路(経路: Arc<経路>, 塗りの色: 塗りの色, 行列: 変換の行列, 不透明度: f64, 切り抜きlist: Vec<凸の切り抜き>) -> Self {
        Self {
            経路, 塗りの色, 行列, 不透明度, 切り抜きlist
        }
    }

    /// @explain 塗る経路(写した後の座標)。
    pub fn 経路(&self) -> &経路 {
        &self.経路
    }

    /// @explain 塗る経路を共有する参照。同じ経路を塗ってから線を引いたとき、2つの操作は同じ経路を指す。
    pub fn 共有する経路(&self) -> &Arc<経路> {
        &self.経路
    }

    /// @contract 塗りの色。グラデーションの座標は `行列` で解釈する。
    pub fn 塗りの色(&self) -> &塗りの色 {
        &self.塗りの色
    }

    /// @explain 塗った時点の変換の行列。
    pub fn 行列(&self) -> 変換の行列 {
        self.行列
    }

    /// @explain @external 塗った時点の不透明度(Canvas の `globalAlpha`)。塗りの色の不透明度に掛ける。
    pub fn 不透明度(&self) -> f64 {
        self.不透明度
    }

    /// @explain @contract 塗った時点で効いている切り抜き。全部の内側の共通部分だけを塗る。空なら切り抜かない。
    pub fn 切り抜きlist(&self) -> &[凸の切り抜き] {
        &self.切り抜きlist
    }
}
