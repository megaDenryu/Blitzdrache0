//! @explain @purpose @contract @see 映し方の型と、その実行時の値。描画視点と視点ごとの入力が、映し方を型引数として持つ。
//!
//! 映し方ごとに射影の量の型を置くのは、描画視点が持つ射影の量と型引数が食い違う値を作れなくするためである。
//! 射影の量の型と、その量からビュー射影の変換を作る式は`blitz_math`が持つ。
//! 多段の組み方(`try_calc視点の多段`)も映し方ごとに違うため、映し方の型の関数に置く。ずらし無しのビュー射影から視錐台を復元できるのは透視投影だけである。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「映し方と描き方の組み合わせ」

use blitz_math::{平行投影の量, 透視投影の量};

use crate::cascade::多段;
use crate::error::多段の計算Error;
use crate::ライティング入力def::ライティング入力;
use crate::描画視点def::描画視点;

/// @explain 映し方の型が実装するtrait。その映し方の射影の量の型と、型引数を消した後に照合する実行時の値を持つ。
pub trait 映し方: Copy + Eq + std::fmt::Debug + 'static {
    /// @explain 深度と画素から位置を戻すのに要る量。描画視点はビュー射影の変換をこの量から作る。
    type 射影の量: Copy + PartialEq + std::fmt::Debug;
    const 種類: 映し方Kind;

    /// @explain その視点のそのフレームの多段を、ライティング入力から組む。多段の組み方は映し方ごとに違うため、`映し方`を実装する型ごとに定義する。
    fn try_calc視点の多段(ライティング: &ライティング入力, 視点: &描画視点<Self>) -> Result<多段, 多段の計算Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 映し方Kind {
    透視投影, // 遠くの物ほど小さく映す
    平行投影, // 奥行きに関係なく物を同じ大きさで映す
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 透視投影 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 平行投影 {}

impl 映し方 for 透視投影 {
    type 射影の量 = 透視投影の量;
    const 種類: 映し方Kind = 映し方Kind::透視投影;

    fn try_calc視点の多段(ライティング: &ライティング入力, 視点: &描画視点<Self>) -> Result<多段, 多段の計算Error> {
        // @purpose @contract 多段の組み立てには、ずらし無しのビュー射影を使う。テクセルスナップの基準がずらしで動くと静止物の影が泳ぐ。
        ライティング.try_calc多段(視点.カメラ大域原点(), 視点.ビュー射影の組().ずらし無し())
    }
}

impl 映し方 for 平行投影 {
    type 射影の量 = 平行投影の量;
    const 種類: 映し方Kind = 映し方Kind::平行投影;

    fn try_calc視点の多段(ライティング: &ライティング入力, 視点: &描画視点<Self>) -> Result<多段, 多段の計算Error> {
        ライティング.try_calc平行投影の多段(視点)
    }
}
