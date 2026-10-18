//! CPU参照計算(判断55): XPBD拘束解決の数式をテストとシェーダー仕様の両方に使う。
//! 正典はコンプライアンス・ラグランジュ乗数・刻み幅を持つ`距離の正典の射影`であり、`pbd_distance_distribution`は現在の布のGPU経路が実装している旧式の写しである。
//! 目標拘束(`目標の正典の射影`)は静止長0の距離拘束として距離の正典式を読み、固定・アタッチ・掴むを拘束の着脱で表す(判断6)。
//! 曲げ拘束(`曲げの正典の射影`)は角のスカラー拘束の共通部を持ち、線の折れ角と面の二面角の測り方だけが別のファイルにある(判断11)。

#[path = "xpbd/bending_compliance.rs"]
mod bending_compliance;
#[path = "xpbd/compliance.rs"]
mod compliance;
#[path = "xpbd/pbd_distance_distribution.rs"]
mod pbd_distance_distribution;
#[path = "xpbd/ラグランジュ乗数def.rs"]
mod ラグランジュ乗数def;
#[path = "xpbd/ラグランジュ乗数の比で伸ばすerrordef.rs"]
mod ラグランジュ乗数の比で伸ばすerrordef;
#[path = "xpbd/刻み幅def.rs"]
mod 刻み幅def;
#[path = "xpbd/曲げのラグランジュ乗数def.rs"]
mod 曲げのラグランジュ乗数def;
#[path = "xpbd/曲げの射影の結果.rs"]
mod 曲げの射影の結果;
#[path = "xpbd/曲げの正典の射影.rs"]
mod 曲げの正典の射影;
#[path = "xpbd/曲げの線の射影.rs"]
mod 曲げの線の射影;
#[path = "xpbd/曲げの面の射影.rs"]
mod 曲げの面の射影;
#[path = "xpbd/曲げ拘束の引数def.rs"]
mod 曲げ拘束の引数def;
#[path = "xpbd/目標の正典の射影.rs"]
mod 目標の正典の射影;
#[path = "xpbd/目標拘束の一回の射影の結果def.rs"]
mod 目標拘束の一回の射影の結果def;
#[path = "xpbd/目標拘束の引数def.rs"]
mod 目標拘束の引数def;
#[path = "xpbd/距離の正典の射影.rs"]
mod 距離の正典の射影;
#[path = "xpbd/距離拘束の一回の射影の結果def.rs"]
mod 距離拘束の一回の射影の結果def;
#[path = "xpbd/距離拘束の参加点def.rs"]
mod 距離拘束の参加点def;
#[path = "xpbd/距離拘束の引数def.rs"]
mod 距離拘束の引数def;
#[path = "xpbd/静止角def.rs"]
mod 静止角def;
#[path = "xpbd/静止長def.rs"]
mod 静止長def;

pub use bending_compliance::{曲げのコンプライアンス, 曲げのコンプライアンスの生成Error};
pub use compliance::{コンプライアンス, コンプライアンスの生成Error};
pub use pbd_distance_distribution::距離の誤差を逆質量の比で分配する;
pub use ラグランジュ乗数def::ラグランジュ乗数;
pub use ラグランジュ乗数の比で伸ばすerrordef::ラグランジュ乗数の比で伸ばすError;
pub use 刻み幅def::{刻み幅, 刻み幅の生成Error};
pub use 曲げのラグランジュ乗数def::曲げのラグランジュ乗数;
pub use 曲げの射影の結果::{線の曲げ拘束の一回の射影の結果, 面の曲げ拘束の一回の射影の結果};
pub use 曲げの正典の射影::曲げ拘束の一刻みの係数;
pub use 曲げの線の射影::線の折れ角の幾何;
pub use 曲げの面の射影::二面角の幾何;
pub use 曲げ拘束の引数def::曲げ拘束の引数;
pub use 目標の正典の射影::目標拘束の一刻みの係数;
pub use 目標拘束の一回の射影の結果def::目標拘束の一回の射影の結果;
pub use 目標拘束の引数def::目標拘束の引数;
pub(crate) use 距離の正典の射影::向きが定まる最小の距離;
pub use 距離の正典の射影::距離拘束の一刻みの係数;
pub use 距離拘束の一回の射影の結果def::距離拘束の一回の射影の結果;
pub use 距離拘束の参加点def::距離拘束の参加点;
pub use 距離拘束の引数def::距離拘束の引数;
pub use 静止角def::{静止角, 静止角の生成Error};
pub use 静止長def::{静止長, 静止長の生成Error};
