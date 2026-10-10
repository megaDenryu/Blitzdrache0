//! 剛体力学層のうち姿勢自由度の数学(判断1の`rigid_xpbd/`)。細分の予測(判断8)・一般化逆質量による補正と速度の再構成(判断9)・
//! 3つの検証拘束と剛体と点の距離拘束(判断10)・それらを回すCPUの参照計算(`reference`)を持つ。GPUの写しはIssue #43が同じ符号・同じ演算順で書く。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断8」「判断9」「判断10」。

#[path = "剛体のxpbd/correction.rs"]
mod correction;
#[path = "剛体のxpbd/error.rs"]
mod error;
#[path = "剛体のxpbd/participant.rs"]
mod participant;
#[path = "剛体のxpbd/predictor.rs"]
mod predictor;
#[path = "剛体のxpbd/reference.rs"]
mod reference;
#[path = "剛体のxpbd/rotational_compliance.rs"]
mod rotational_compliance;
#[path = "剛体のxpbd/ねじり拘束.rs"]
mod ねじり拘束;
#[cfg(test)]
#[path = "剛体のxpbd/ねじり拘束test準備.rs"]
mod ねじり拘束test準備;
#[path = "剛体のxpbd/ねじり拘束の一回の射影の結果def.rs"]
mod ねじり拘束の一回の射影の結果def;
#[cfg(test)]
#[path = "剛体のxpbd/ねじり拘束の不変性tests.rs"]
mod ねじり拘束の不変性tests;
#[cfg(test)]
#[path = "剛体のxpbd/ねじり拘束の収束tests.rs"]
mod ねじり拘束の収束tests;
#[path = "剛体のxpbd/ジャイロ項の扱いdef.rs"]
mod ジャイロ項の扱いdef;
#[cfg(test)]
#[path = "剛体のxpbd/予測tests.rs"]
mod 予測tests;
#[path = "剛体のxpbd/予測の状態def.rs"]
mod 予測の状態def;
#[cfg(test)]
#[path = "剛体のxpbd/予測の観測tests.rs"]
mod 予測の観測tests;
#[cfg(test)]
#[path = "剛体のxpbd/刻みtests.rs"]
mod 刻みtests;
#[path = "剛体のxpbd/前の状態def.rs"]
mod 前の状態def;
#[path = "剛体のxpbd/剛体の目標拘束.rs"]
mod 剛体の目標拘束;
#[cfg(test)]
#[path = "剛体のxpbd/剛体の目標拘束tests.rs"]
mod 剛体の目標拘束tests;
#[path = "剛体のxpbd/剛体の目標拘束の一回の射影の結果def.rs"]
mod 剛体の目標拘束の一回の射影の結果def;
#[cfg(test)]
#[path = "剛体のxpbd/参照計算test準備.rs"]
mod 参照計算test準備;
#[path = "剛体のxpbd/回転のラグランジュ乗数def.rs"]
mod 回転のラグランジュ乗数def;
#[path = "剛体のxpbd/接続拘束.rs"]
mod 接続拘束;
#[cfg(test)]
#[path = "剛体のxpbd/接続拘束tests.rs"]
mod 接続拘束tests;
#[path = "剛体のxpbd/接続拘束の一回の射影の結果def.rs"]
mod 接続拘束の一回の射影の結果def;
#[path = "剛体のxpbd/点と剛体の距離拘束.rs"]
mod 点と剛体の距離拘束;
#[path = "剛体のxpbd/点と剛体の距離拘束の一回の射影の結果def.rs"]
mod 点と剛体の距離拘束の一回の射影の結果def;
#[path = "剛体のxpbd/細分数def.rs"]
mod 細分数def;
#[cfg(test)]
#[path = "剛体のxpbd/補正tests.rs"]
mod 補正tests;

pub use correction::姿勢自由度の補正;
pub use error::剛体の参照計算Error;
pub use participant::姿勢自由度の参加者;
pub use predictor::細分の予測器;
pub use reference::{剛体の参照計算, 剛体の拘束の一覧, 添字付きねじり拘束, 添字付き剛体の目標拘束, 添字付き接続拘束, 添字付き点と剛体の距離拘束};
pub use rotational_compliance::{回転のコンプライアンス, 回転のコンプライアンスの生成Error};
pub use ねじり拘束::{ねじり拘束の一刻みの係数, ねじり拘束の引数};
pub use ねじり拘束の一回の射影の結果def::ねじり拘束の一回の射影の結果;
pub use ジャイロ項の扱いdef::ジャイロ項の扱い;
pub use 予測の状態def::予測の状態;
pub use 前の状態def::前の状態;
pub use 剛体の目標拘束::{剛体の目標拘束の一刻みの係数, 剛体の目標拘束の引数};
pub use 剛体の目標拘束の一回の射影の結果def::剛体の目標拘束の一回の射影の結果;
pub use 回転のラグランジュ乗数def::回転のラグランジュ乗数;
pub use 接続拘束::{接続拘束の一刻みの係数, 接続拘束の引数};
pub use 接続拘束の一回の射影の結果def::接続拘束の一回の射影の結果;
pub use 点と剛体の距離拘束::{点と剛体の距離拘束の一刻みの係数, 点と剛体の距離拘束の引数};
pub use 点と剛体の距離拘束の一回の射影の結果def::点と剛体の距離拘束の一回の射影の結果;
pub use 細分数def::細分数;
