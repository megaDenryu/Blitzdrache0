//! 楕円の弧。

use std::f64::consts::TAU;

use blitz_design::{MValueObject, M不変Data};

use super::変換の行列;
use crate::幾何::{ずれ, 楕円の半径, 点, 角};

/// @proof @external @purpose @contract 楕円の弧とは、経路に足した弧(Canvas の `arc`)と楕円の弧(Canvas の `ellipse`)を、足した時点の変換の行列と元の値のまま持ったもののことである。
/// 折れ線に分けないのは、分割の細かさが画素の倍率で決まり、それを決めるのが egui の図形の層だからである。
/// 角は Canvas と同じく時計回り(`anticlockwise` が偽)だけを持つ。モックは反時計回りを使わない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 楕円の弧 {
    行列: 変換の行列,
    中心: 点,
    半径: 楕円の半径,
    回転: 角,
    始めの角: 角,
    終わりの角: 角,
}

impl M不変Data for 楕円の弧 {}
impl MValueObject for 楕円の弧 {}

impl 楕円の弧 {
    /// @explain @external @contract 足した時点の変換の行列と、Canvas の `ellipse(中心, 半径, 回転, 始めの角, 終わりの角)` の値から作る。作るのは描く操作の列だけである。
    pub(super) const fn from中心と半径と角(行列: 変換の行列, 中心: 点, 半径: 楕円の半径, 回転: 角, 始めの角: 角, 終わりの角: 角) -> Self {
        Self {
            行列, 中心, 半径, 回転, 始めの角, 終わりの角
        }
    }

    /// @explain @contract 弧を足した時点の変換の行列。中心・半径・回転はこの行列の局所の座標の値である。
    pub const fn 行列(&self) -> 変換の行列 {
        self.行列
    }

    /// @explain 局所の座標の中心。
    pub const fn 中心(&self) -> 点 {
        self.中心
    }

    /// @explain @external 回す前の横と縦の半径。Canvas の `arc` から足した弧は、横と縦が等しい。
    pub const fn 半径(&self) -> 楕円の半径 {
        self.半径
    }

    pub const fn 回転(&self) -> 角 {
        self.回転
    }

    pub const fn 始めの角(&self) -> 角 {
        self.始めの角
    }

    /// @explain @external @contract 始めの角から時計回りに掃く角(0以上2π以下)。Canvas と同じく、終わりの角から始めの角を引いた差が2π以上なら全周(2π)にし、そうでなければ差を0以上2π未満へ折り返す。
    pub fn calc弧が回る角(&self) -> 角 {
        let 差 = self.終わりの角.ラジアン() - self.始めの角.ラジアン();
        if 差 >= TAU {
            return 角::fromラジアン(TAU);
        }
        角::fromラジアン(差.rem_euclid(TAU))
    }

    /// @explain @external 楕円の周の上の、媒介変数の角の点を、変換の行列で写した点。Canvas の楕円の点(中心 + 回転 ×(横の半径 × cos, 縦の半径 × sin))に当たる。
    pub fn calc写した周の点(&self, 媒介変数の角: 角) -> 点 {
        let (正弦, 余弦) = 媒介変数の角.ラジアン().sin_cos();
        let (回転の正弦, 回転の余弦) = self.回転.ラジアン().sin_cos();
        let (横, 縦) = (self.半径.横() * 余弦, self.半径.縦() * 正弦);
        let 回した = ずれ::from成分(回転の余弦 * 横 - 回転の正弦 * 縦, 回転の正弦 * 横 + 回転の余弦 * 縦);
        self.行列.calc写した点(self.中心 + 回した)
    }

    /// @explain 弧の始まりの点(写した後)。
    pub fn calc写した始点(&self) -> 点 {
        self.calc写した周の点(self.始めの角)
    }

    /// @explain 弧の終わりの点(写した後)。
    pub fn calc写した終点(&self) -> 点 {
        self.calc写した周の点(self.始めの角 + self.calc弧が回る角())
    }

    pub fn 全周か(&self) -> bool {
        self.calc弧が回る角().ラジアン() >= TAU
    }
}
