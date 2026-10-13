//! 剛体力学層のうち剛体の状態と作用(判断1の`剛体の状態と作用/`)。姿勢・配置・運動状態・質量特性・運動種別・実行状態の型と、一刻みの作用の蓄積器と、
//! 剛体の台帳(公開面)の最小形を持つ。姿勢自由度の数学は`剛体のxpbd`、接触はIssue #40の`contact`が持つ。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断1」〜「判断7」「判断23」、`_doc/計画/ユビキタス言語/物理/剛体/確定した語.md`「剛体の語彙」。

#[path = "剛体の状態と作用/body.rs"]
mod body;
#[path = "剛体の状態と作用/body_transition.rs"]
mod body_transition;
#[path = "剛体の状態と作用/ledger.rs"]
mod ledger;
#[path = "剛体の状態と作用/orientation.rs"]
mod orientation;
#[path = "剛体の状態と作用/placement.rs"]
mod placement;
#[path = "剛体の状態と作用/transition_error.rs"]
mod transition_error;
#[path = "剛体の状態と作用/transition_reservation.rs"]
mod transition_reservation;
#[cfg(test)]
#[path = "剛体の状態と作用/transition_tests.rs"]
mod transition_tests;
#[path = "剛体の状態と作用/主慣性def.rs"]
mod 主慣性def;
#[path = "剛体の状態と作用/休止から起きた理由def.rs"]
mod 休止から起きた理由def;
#[cfg(test)]
#[path = "剛体の状態と作用/作用tests.rs"]
mod 作用tests;
#[path = "剛体の状態と作用/作用の蓄積器.rs"]
mod 作用の蓄積器;
#[path = "剛体の状態と作用/作用点def.rs"]
mod 作用点def;
#[path = "剛体の状態と作用/刻みの入力.rs"]
mod 刻みの入力;
#[path = "剛体の状態と作用/剛体の操作errordef.rs"]
mod 剛体の操作errordef;
#[path = "剛体の状態と作用/剛体の識別子def.rs"]
mod 剛体の識別子def;
#[path = "剛体の状態と作用/剛体への作用.rs"]
mod 剛体への作用;
#[cfg(test)]
#[path = "剛体の状態と作用/台帳tests.rs"]
mod 台帳tests;
#[path = "剛体の状態と作用/台帳の作用.rs"]
mod 台帳の作用;
#[cfg(test)]
#[path = "剛体の状態と作用/姿勢tests.rs"]
mod 姿勢tests;
#[path = "剛体の状態と作用/実行状態def.rs"]
mod 実行状態def;
#[path = "剛体の状態と作用/形の質量特性.rs"]
mod 形の質量特性;
#[path = "剛体の状態と作用/質量特性def.rs"]
mod 質量特性def;
#[cfg(test)]
#[path = "剛体の状態と作用/質量特性tests.rs"]
mod 質量特性tests;
#[path = "剛体の状態と作用/質量特性の生成errordef.rs"]
mod 質量特性の生成errordef;
#[path = "剛体の状態と作用/運動kinddef.rs"]
mod 運動kinddef;
#[path = "剛体の状態と作用/運動学的な速度.rs"]
mod 運動学的な速度;
#[cfg(test)]
#[path = "剛体の状態と作用/運動学的な速度tests.rs"]
mod 運動学的な速度tests;
#[path = "剛体の状態と作用/運動状態def.rs"]
mod 運動状態def;
#[path = "剛体の状態と作用/静穏が続いた細分の本数def.rs"]
mod 静穏が続いた細分の本数def;

pub use body::剛体;
pub use body_transition::剛体の状態の変更;
pub use ledger::剛体の台帳;
pub(crate) use orientation::単位長の許容差;
pub use orientation::{姿勢, 姿勢の生成Error};
pub use placement::配置;
pub use transition_error::運動種別の状態遷移Error;
pub use transition_reservation::運動種別の状態遷移の予約;
pub use 主慣性def::{主慣性, 主慣性と主軸};
pub use 休止から起きた理由def::休止から起きた理由;
pub use 作用の蓄積器::一刻みの作用の蓄積器;
pub use 作用点def::作用点;
pub use 刻みの入力::{一刻みの入力, 一度だけ適用する衝撃};
pub use 剛体の操作errordef::剛体の操作Error;
pub use 剛体の識別子def::剛体の識別子;
pub use 実行状態def::実行状態;
pub use 質量特性def::質量特性;
pub use 質量特性の生成errordef::質量特性の生成Error;
pub use 運動kinddef::運動Kind;
pub use 運動学的な速度::運動学的回転量の上限;
pub use 運動状態def::運動状態;
pub use 静穏が続いた細分の本数def::静穏が続いた細分の本数;
