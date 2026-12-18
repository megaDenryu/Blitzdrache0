//! 枠の入力。

use blitz_design::{MValueObject, M不変Data};

use super::タブの入力;
use crate::幾何::{ずれ, 矩形};
use crate::飾りの形::二重線の組み立て::二重線;
use crate::飾りの形::輪郭の形::タブの無い枠の形::calcタブの無い枠の二重線;
use crate::飾りの形::輪郭の形::パネルの枠の形::calcパネルの枠の二重線;
use crate::飾りの形::輪郭の形::奥のタブの形::calc奥のタブの二重線;

/// @explain @contract 枠の入力とは、区画の枠(奥のタブ・前に出ているタブ・枠の地と輪郭)を作るための値のことである。
/// 前に出ているタブが無い枠は、タブの首を持たない二重線の枠になる。地を塗らない枠(シーンビューなど絵を描く区画)は、輪郭の線と、前に出ているタブの塗りだけを描く。
/// 枠の描く順は「奥のタブ、枠の地と輪郭」である。
#[derive(Debug, Clone, PartialEq)]
pub struct 枠の入力 {
    枠の矩形: 矩形,
    前に出ているタブ: Option<タブの入力>,
    奥のタブlist: Vec<タブの入力>,
    地を塗るか: bool,
}

impl M不変Data for 枠の入力 {}
impl MValueObject for 枠の入力 {}

impl 枠の入力 {
    pub fn from枠の矩形とタブ(枠の矩形: 矩形, 前に出ているタブ: Option<タブの入力>, 奥のタブlist: Vec<タブの入力>, 地を塗るか: bool) -> Self {
        Self {
            枠の矩形,
            前に出ているタブ,
            奥のタブlist,
            地を塗るか,
        }
    }

    pub const fn 枠の矩形(&self) -> 矩形 {
        self.枠の矩形
    }

    pub const fn 前に出ているタブ(&self) -> Option<タブの入力> {
        self.前に出ているタブ
    }

    pub fn 奥のタブlist(&self) -> &[タブの入力] {
        &self.奥のタブlist
    }

    pub const fn 地を塗るか(&self) -> bool {
        self.地を塗るか
    }

    /// @explain 枠の外の線と内の線。画面の座標で、閉じている。
    pub fn to枠の二重線(&self) -> 二重線 {
        let 大きさ = self.枠の矩形.幅と高さ();
        let 局所の二重線 = match self.前に出ているタブ {
            Some(タブ) => calcパネルの枠の二重線(大きさ, タブ.矩形().with平行移動(self.枠の左上から原点へのずれ())),
            None => calcタブの無い枠の二重線(大きさ),
        };
        局所の二重線.with平行移動(self.原点から枠の左上へのずれ())
    }

    /// @explain @purpose 奥のタブの外の線と内の線を、奥のタブの列と同じ順に並べたもの。画面の座標で、開いている。
    /// タブの下の辺(枠の上辺)より下へ伸ばした部分は、切り落とす。モックは枠の塗りで隠すが、地を塗らない枠でも見えないようにするためである。
    pub fn to奥のタブの二重線list(&self) -> Vec<二重線> {
        self.奥のタブlist
            .iter()
            .map(|タブ| {
                let 局所の二重線 = calc奥のタブの二重線(タブ.矩形().with平行移動(self.枠の左上から原点へのずれ()));
                局所の二重線.with基準より下を切り落とす(タブ.矩形().右下().y() - self.枠の矩形.上()).with平行移動(self.原点から枠の左上へのずれ())
            })
            .collect()
    }

    fn 原点から枠の左上へのずれ(&self) -> ずれ {
        ずれ::from成分(self.枠の矩形.左(), self.枠の矩形.上())
    }

    fn 枠の左上から原点へのずれ(&self) -> ずれ {
        ずれ::from成分(-self.枠の矩形.左(), -self.枠の矩形.上())
    }
}
