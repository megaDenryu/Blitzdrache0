//! @explain @purpose @rejected @coupled @see 接触の粘着の候補を倍精度で解く参照計算(Issue #59。テストの専用)。
//! 単精度の本番の経路(`normal_tangential_system`・`symmetric_system`・`静止摩擦`)が解く連立方程式と同じ式を
//! 倍精度で持ち、同じ入力(細分の予測が進めた配置・錨・接触点集合・法線の乗数)から出発して同じ順で解く。
//! 本番の型を倍精度へ変えずコピーを置くのは、単精度の経路の結果を1ビットも変えないためである。参照計算の役目は
//! 「同じ入力に対して精度だけを上げたら解法が何を返すか」を答える正しさの物差しになることであり、本番の解法を置き換えることではない。
//! 行の許容差は単精度の行が持つ値をそのまま使い、演算だけを倍精度にする。そのため2つの経路の差には演算の丸めしか残らない。
//! 測るのは行の組み立て(世界位置の差・勾配・交差の有効逆質量・右辺)から先の演算の精度であり、入力として受け取る
//! 配置そのものの座標の量子化は測らない。
//!
//! 本番の型を精度で汎化して1つにする案は採らなかった。汎化すると`blitz_math`の単位と座標系の型(メートル・
//! 位置・方向・逆慣性テンソル)まで精度の型引数を持つことになり、この参照計算のために `blitz_sim` と
//! `blitz_math` の公開面が広く変わる。コピーを置く手間はこのモジュールに閉じ、コピーと本番の食い違いは単純な材料で単精度と
//! 倍精度が丸めの範囲で一致することを固定する法則の回帰テスト(`テストツール/法則/`の`単精度と倍精度の参照計算の一致`)が守る。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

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
#[path = "倍精度の参照計算/倍精度のワールドの逆慣性def.rs"]
mod 倍精度のワールドの逆慣性def;
#[path = "倍精度の参照計算/倍精度の円錐の判定def.rs"]
mod 倍精度の円錐の判定def;
#[path = "倍精度の参照計算/倍精度の参照の解def.rs"]
mod 倍精度の参照の解def;
#[path = "倍精度の参照計算/倍精度の参照計算test準備.rs"]
pub(crate) mod 倍精度の参照計算test準備;
#[path = "倍精度の参照計算/倍精度の抜き出した行list.rs"]
mod 倍精度の抜き出した行list;
#[path = "倍精度の参照計算/倍精度の接線の一行def.rs"]
mod 倍精度の接線の一行def;
#[path = "倍精度の参照計算/倍精度の接触の射影に参加する点def.rs"]
mod 倍精度の接触の射影に参加する点def;
#[path = "倍精度の参照計算/倍精度の法線の一行def.rs"]
mod 倍精度の法線の一行def;
#[path = "倍精度の参照計算/倍精度の連立方程式の有効集合def.rs"]
mod 倍精度の連立方程式の有効集合def;
#[path = "倍精度の参照計算/単精度からの橋渡し.rs"]
mod 単精度からの橋渡し;
#[path = "倍精度の参照計算/単精度の法線の行から広げた量def.rs"]
mod 単精度の法線の行から広げた量def;
#[path = "倍精度の参照計算/外した点の解放の効果.rs"]
mod 外した点の解放の効果;
#[path = "倍精度の参照計算/擬似逆行列.rs"]
mod 擬似逆行列;
#[path = "倍精度の参照計算/部分集合の探索.rs"]
mod 部分集合の探索;

pub(crate) use 倍精度の円錐の判定def::倍精度の円錐の判定;
