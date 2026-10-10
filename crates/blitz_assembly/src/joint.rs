//! 接合点の語彙。部品どうしを噛み合わせる位置・姿勢・接合面の寸法を、部品のローカル座標系で表す型を集める。
//!
//! この束が知ってよいのは`blitz_math`だけである。部品もカタログも知らない。逆向きの参照を許すと、
//! 接合面の姿勢を作るだけの計算がカタログを引きずる。
//! 参照: `_doc/設計/部品カタログと接合点.md`「接合点の契約」

mod error;
#[path = "joint/接合の様式def.rs"]
mod 接合の様式def;
#[path = "joint/接合点def.rs"]
mod 接合点def;
#[path = "joint/接合点名def.rs"]
mod 接合点名def;
#[path = "joint/接合種別def.rs"]
mod 接合種別def;
#[path = "joint/接合種別の対応表.rs"]
mod 接合種別の対応表;
#[path = "joint/接合種別の様式.rs"]
mod 接合種別の様式;
#[path = "joint/接合種別の表記.rs"]
mod 接合種別の表記;
#[path = "joint/接合面の姿勢def.rs"]
mod 接合面の姿勢def;
#[path = "joint/接合面の形と寸法def.rs"]
mod 接合面の形と寸法def;
#[path = "joint/接合面上の位置def.rs"]
mod 接合面上の位置def;
#[path = "joint/正で有限な長さdef.rs"]
mod 正で有限な長さdef;
#[path = "joint/法線方向のずらしdef.rs"]
mod 法線方向のずらしdef;

#[cfg(test)]
#[path = "joint/接合点tests.rs"]
mod 接合点tests;
#[cfg(test)]
#[path = "joint/接合種別の対応表tests.rs"]
mod 接合種別の対応表tests;
#[cfg(test)]
#[path = "joint/接合種別の様式tests.rs"]
mod 接合種別の様式tests;

pub use error::接合点の生成Error;
pub use 接合の様式def::{包含の役割, 接合の様式};
pub use 接合点def::接合点;
pub use 接合点名def::接合点名;
pub use 接合種別def::{全接合種別, 接合種別};
pub use 接合面の姿勢def::接合面の姿勢;
pub use 接合面の形と寸法def::接合面の形と寸法;
pub use 接合面上の位置def::接合面上の位置;
pub use 正で有限な長さdef::正で有限な長さ;
pub use 法線方向のずらしdef::法線方向のずらし;
