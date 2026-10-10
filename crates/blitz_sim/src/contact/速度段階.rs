//! 接触の速度段階(判断14)。細分の速度の再構成の後に、接触点ごとの相対速度から反発と動摩擦を衝撃として1箇所ずつ適用する。
//! 位置と姿勢を書き換える口をどの型も持たず、書き換えられるのは速度と角速度だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断14: 反発と動摩擦は速度段階で衝撃として1箇所ずつ適用し、低速の反発は零に落とす」

#[path = "速度段階/condition.rs"]
mod condition;
#[path = "速度段階/participant.rs"]
mod participant;
#[path = "速度段階/result.rs"]
mod result;
#[path = "速度段階/stage.rs"]
mod stage;
#[path = "速度段階/動摩擦.rs"]
mod 動摩擦;
#[cfg(test)]
#[path = "速度段階/反発tests.rs"]
mod 反発tests;
#[cfg(test)]
#[path = "速度段階/衝撃tests.rs"]
mod 衝撃tests;
#[cfg(test)]
#[path = "速度段階/衝撃test準備.rs"]
mod 衝撃test準備;

pub use condition::速度段階の接触点の条件;
pub use participant::速度段階の参加点;
pub use result::接触の速度段階の結果;
pub use stage::{calc接触点の法線の相対速度, 接触の速度段階};
