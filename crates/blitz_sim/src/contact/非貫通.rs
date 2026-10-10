//! 非貫通(判断12)。法線方向の片側のXPBD位置拘束であり、乗数が0の接触点では隔たりが負のとき(貫通しているとき)だけ効く。
//! 乗数が正の接触点は隔たりが0以上でも式を評価し、負の増分で乗数を解放する(片側拘束の有効集合)。
//! 1細分あたりの補正の長さを形の最小の厚みで切り詰め、深い初期重なりを数細分に分けて回復させる。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断12: 非貫通は法線方向の片側のXPBD位置拘束であり、貫通しているときだけ効く」

#[path = "非貫通/coefficients.rs"]
mod coefficients;
#[path = "非貫通/projection.rs"]
mod projection;
#[path = "非貫通/result.rs"]
mod result;
#[cfg(test)]
#[path = "非貫通/射影tests.rs"]
mod 射影tests;
#[cfg(test)]
#[path = "非貫通/接触点集合の求解tests.rs"]
mod 接触点集合の求解tests;
#[path = "非貫通/接触点集合の法線の同時解def.rs"]
mod 接触点集合の法線の同時解def;
#[path = "非貫通/接触点集合の法線の有効逆質量行列def.rs"]
mod 接触点集合の法線の有効逆質量行列def;
#[path = "非貫通/法線の有効集合def.rs"]
mod 法線の有効集合def;
#[cfg(test)]
#[path = "非貫通/補正tests.rs"]
mod 補正tests;
#[cfg(test)]
#[path = "非貫通/負の増分の予算tests.rs"]
mod 負の増分の予算tests;
#[cfg(test)]
#[path = "非貫通/適用した分離tests.rs"]
mod 適用した分離tests;
#[cfg(test)]
#[path = "非貫通/適用した分離test準備.rs"]
mod 適用した分離test準備;
#[cfg(test)]
#[path = "非貫通/非貫通test準備.rs"]
pub(in crate::contact) mod 非貫通test準備;
#[path = "非貫通/非貫通の一細分の解の状態def.rs"]
mod 非貫通の一細分の解の状態def;
#[path = "非貫通/非貫通の接触点集合の一行def.rs"]
mod 非貫通の接触点集合の一行def;

pub use coefficients::{非貫通の一刻みの係数, 非貫通の解き方};
pub use result::非貫通の一回の射影の結果;
pub use 接触点集合の法線の同時解def::接触点集合の法線の同時解;
pub use 非貫通の一細分の解の状態def::非貫通の一細分の解の状態;
pub use 非貫通の接触点集合の一行def::非貫通の接触点集合の一行;
