//! 形ごとの問い合わせが共有する求解の部品。線分が形に当たる時刻と、掃引したカプセルが形に触れる時刻を、
//! 形の種類に依らない無次元の量と、2次方程式・2直線の最近接・最小の候補の選択という道具で解く。
//!
//! ここに置くのは、高さ場の三角形と任意姿勢の直方体のどちらの求解も同じ式で書けるものだけである。
//! 形ごとに違うのは、どの特徴がどこにあってどちらを向いているかであり、その特徴から式を組んだ後の手順は
//! 同じである。式を形ごとに書き写すと、片方だけを直した食い違いが答えの違いとして出るまで見つからない。
//!
//! 掃引したカプセルについては、特徴が点か線分か平面かが決まった後の式と範囲の確かめも、ここに置く
//! (`接触の隔たりを備えた掃引する軸`)。形の求解は、特徴の位置を組んでこの部品を呼び、答えを自分の型で組む。
//!
//! 変位を能力で受けるのは、高さ場の格子原点を基準にした変位と、形の局所座標を基準にした変位という2つの
//! 実装が同じ式を使うためである。2つを1つの型にまとめないのは、成分の意味も、成分の絶対値へ課す上限の
//! 根拠も別だからである。
//! 参照: `_doc/設計/世界の形と衝突基盤.md`「判断14: 決定性の維持」

mod approach;
mod displacement;
mod error;
mod quadratic;
mod ratio;
mod smallest;
#[path = "solver/二つの直線の最近接の媒介変数def.rs"]
mod 二つの直線の最近接の媒介変数def;
#[path = "solver/幾何からの2次方程式.rs"]
mod 幾何からの2次方程式;
#[path = "solver/接触の隔たりを備えた掃引する軸def.rs"]
mod 接触の隔たりを備えた掃引する軸def;
#[path = "solver/最初に触れる特徴の探索def.rs"]
mod 最初に触れる特徴の探索def;
#[path = "solver/掃引が触れうる平面def.rs"]
mod 掃引が触れうる平面def;
#[path = "solver/掃引が触れうる線分def.rs"]
mod 掃引が触れうる線分def;
#[path = "solver/求解が扱う位置def.rs"]
mod 求解が扱う位置def;
#[path = "solver/特徴の候補ごとの求解def.rs"]
mod 特徴の候補ごとの求解def;
#[path = "solver/触れ始める候補def.rs"]
mod 触れ始める候補def;
#[path = "solver/軸と特徴の最近接def.rs"]
mod 軸と特徴の最近接def;
#[path = "solver/線分の上の最近接def.rs"]
mod 線分の上の最近接def;
#[path = "solver/線分の媒介変数def.rs"]
mod 線分の媒介変数def;
#[path = "solver/軸の端def.rs"]
mod 軸の端def;

pub use error::無次元の媒介変数の生成Error;
pub use ratio::掃引で動けた割合;
pub use 線分の媒介変数def::線分の媒介変数;
pub use 軸の端def::軸の端;

pub(crate) use approach::掃引が面へ向かうかの判定;
pub(crate) use displacement::求解が扱う変位;
pub(crate) use quadratic::掃引の2次方程式;
pub(crate) use smallest::最も小さい量の候補だけを覚える器;
pub(crate) use 二つの直線の最近接の媒介変数def::二つの直線の最近接の媒介変数;
pub(crate) use 接触の隔たりを備えた掃引する軸def::接触の隔たりを備えた掃引する軸;
pub(crate) use 最初に触れる特徴の探索def::最初に触れる特徴の探索;
pub(crate) use 掃引が触れうる平面def::掃引が触れうる平面;
pub(crate) use 掃引が触れうる線分def::掃引が触れうる線分;
pub(crate) use 求解が扱う位置def::求解が扱う位置;
pub(crate) use 特徴の候補ごとの求解def::特徴の候補ごとの求解;
pub(crate) use 触れ始める候補def::触れ始める候補;
pub(crate) use 軸と特徴の最近接def::軸と特徴の最近接;
pub(crate) use 線分の上の最近接def::線分の上の最近接;
