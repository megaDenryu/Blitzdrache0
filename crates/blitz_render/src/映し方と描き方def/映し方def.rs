//! 映し方の型と、その実行時の値。描画視点と視点ごとの入力が、映し方を型引数として持つ。
//!
//! 映し方ごとに射影の量の型を置くのは、描画視点が持つ射影の量と型引数が食い違う値を作れなくするためである。
//! 射影の量の型と、その量からビュー射影の変換を作る式は`blitz_math`が持つ。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「映し方と描き方の組み合わせ」

use blitz_math::{平行投影の量, 透視投影の量};

/// 映し方の型が実装するtrait。その映し方の射影の量の型と、型引数を消した後に照合する実行時の値を持つ。
pub trait 映し方: Copy + Eq + std::fmt::Debug + 'static {
    /// 深度と画素から位置を戻すのに要る量。描画視点はビュー射影の変換をこの量から作る。
    type 射影の量: Copy + PartialEq + std::fmt::Debug;
    /// この映し方の実行時の値。
    const 種類: 映し方Kind;
}

/// 視点の映し方の実行時の値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 映し方Kind {
    透視投影, // 遠くの物ほど小さく映す
    平行投影, // 奥行きに関係なく物を同じ大きさで映す
}

/// 透視投影とは、遠くの物ほど小さく映す映し方のことである。値を持たない型である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 透視投影 {}

/// 平行投影とは、奥行きに関係なく物を同じ大きさで映す映し方のことである。値を持たない型である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 平行投影 {}

impl 映し方 for 透視投影 {
    type 射影の量 = 透視投影の量;
    const 種類: 映し方Kind = 映し方Kind::透視投影;
}

impl 映し方 for 平行投影 {
    type 射影の量 = 平行投影の量;
    const 種類: 映し方Kind = 映し方Kind::平行投影;
}
