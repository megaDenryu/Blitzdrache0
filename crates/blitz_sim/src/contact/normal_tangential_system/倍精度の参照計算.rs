//! 接触の粘着の候補を倍精度で解く参照計算(Issue #59の数値契約の診断。試験と計器の専用)。
//! 単精度の本番の経路(`normal_tangential_system`・`symmetric_system`・`静止摩擦`)が解く連立方程式と同じ式を
//! 倍精度で持ち、同じ入力(細分の予測が進めた配置・錨・接触点集合・法線の乗数)から出発して同じ順で解く。
//! 本番の型を倍精度へ変えず写しを置くのは、単精度の経路の結果を1ビットも変えないためである。参照計算の役目は
//! 「同じ入力に対して精度だけを上げたら解法が何を返すか」を答えることであり、本番の解法を置き換えることではない。
//!
//! この参照計算が測る範囲と測らない範囲を分けて書く。測るのは、行の組み立て(世界位置の差・勾配・交差の有効
//! 逆質量・右辺)から先の演算の精度と、解けたと見なす許容差という取り決めの効き方である。測らないのは、
//! 入力として受け取る配置そのものの座標の量子化である。座標の量子化は、同じ相対配置を世界内で平行移動する
//! 診断が別に測る。この線引きにより、Issue #59が並べた連鎖のうち「擬似逆行列の階数落ちと許容差 → 残差」の環を
//! 単独で見られる。
//!
//! 本番の型を精度で汎化して1つにする案は採らなかった。汎化すると`blitz_math`の単位と座標系の型(メートル・
//! 位置・方向・逆慣性テンソル)まで精度の型引数を持つことになり、この診断1件のために `blitz_sim` と
//! `blitz_math` の公開面が広く変わる。写しを置く費用はこのモジュールに閉じ、写し違いは単純な材料で単精度と
//! 倍精度が丸めの範囲で一致することを固定する試験(`double_reference_tests`)が守る。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]
#![allow(clippy::unwrap_used)]

#[path = "倍精度の参照計算/complementarity.rs"]
mod complementarity;
#[path = "倍精度の参照計算/gradient.rs"]
mod gradient;
#[path = "倍精度の参照計算/jacobi.rs"]
mod jacobi;
#[path = "倍精度の参照計算/manifold_system.rs"]
mod manifold_system;
#[path = "倍精度の参照計算/orientation.rs"]
mod orientation;
#[path = "倍精度の参照計算/participant.rs"]
mod participant;
#[path = "倍精度の参照計算/placement.rs"]
mod placement;
#[path = "倍精度の参照計算/reduced_system.rs"]
mod reduced_system;
#[path = "倍精度の参照計算/residual.rs"]
mod residual;
#[path = "倍精度の参照計算/solution.rs"]
mod solution;
#[path = "倍精度の参照計算/vector.rs"]
mod vector;
#[path = "倍精度の参照計算/乗数tests.rs"]
mod 乗数tests;
#[path = "倍精度の参照計算/倍精度のワールドの逆慣性def.rs"]
mod 倍精度のワールドの逆慣性def;
#[path = "倍精度の参照計算/倍精度の円錐の判定def.rs"]
mod 倍精度の円錐の判定def;
#[path = "倍精度の参照計算/倍精度の参照の解def.rs"]
mod 倍精度の参照の解def;
#[path = "倍精度の参照計算/倍精度の参照計算test準備.rs"]
mod 倍精度の参照計算test準備;
#[path = "倍精度の参照計算/倍精度の抜き出した行の並びdef.rs"]
mod 倍精度の抜き出した行の並びdef;
#[path = "倍精度の参照計算/倍精度の接線の一行def.rs"]
mod 倍精度の接線の一行def;
#[path = "倍精度の参照計算/倍精度の接触の射影に参加する点def.rs"]
mod 倍精度の接触の射影に参加する点def;
#[path = "倍精度の参照計算/倍精度の法線の一行def.rs"]
mod 倍精度の法線の一行def;
#[path = "倍精度の参照計算/倍精度の解の内訳def.rs"]
mod 倍精度の解の内訳def;
#[path = "倍精度の参照計算/倍精度の連立方程式の有効集合def.rs"]
mod 倍精度の連立方程式の有効集合def;
#[path = "倍精度の参照計算/単精度からの橋渡し.rs"]
mod 単精度からの橋渡し;
#[path = "倍精度の参照計算/単精度の法線の行から広げた量def.rs"]
mod 単精度の法線の行から広げた量def;
#[path = "倍精度の参照計算/参照計算の許容差の由来def.rs"]
mod 参照計算の許容差の由来def;
#[path = "倍精度の参照計算/外した点の解放の効果.rs"]
mod 外した点の解放の効果;
#[path = "倍精度の参照計算/拘束違反tests.rs"]
mod 拘束違反tests;
#[path = "倍精度の参照計算/擬似逆行列.rs"]
mod 擬似逆行列;
#[path = "倍精度の参照計算/部分集合の探索.rs"]
mod 部分集合の探索;

pub(in crate::contact) use 倍精度の円錐の判定def::倍精度の円錐の判定;
pub(in crate::contact) use 倍精度の参照の解def::倍精度の参照の結末;
pub(in crate::contact) use 倍精度の解の内訳def::{倍精度のメートル, 倍精度の解の内訳, 倍精度の連立方程式の固有値};
pub(in crate::contact) use 参照計算の許容差の由来def::参照計算の許容差の由来;
