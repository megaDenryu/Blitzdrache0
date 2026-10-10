//! インスタンス群を構成する値の集まり。原型・個体配置・境界がひとつの不変条件を分担するため、同じモジュール木に置く。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「インスタンス群の表現」

#[path = "instance/archetype.rs"]
mod archetype;
#[path = "instance/軸平行包囲領域def.rs"]
mod 軸平行包囲領域def;
#[path = "instance/境界球def.rs"]
mod 境界球def;
#[path = "instance/bounds.rs"]
mod bounds;
#[path = "instance/coverage.rs"]
mod coverage;
#[path = "instance/error.rs"]
mod error;
#[path = "instance/group.rs"]
mod group;
#[path = "instance/placement.rs"]
mod placement;
#[cfg(test)]
#[path = "instance/個体配置tests.rs"]
mod 個体配置tests;

pub use archetype::原型;
pub use 軸平行包囲領域def::軸平行包囲領域;
pub use 境界球def::境界球;
pub use bounds::群境界;
pub use error::インスタンス群の生成Error;
pub use group::インスタンス群;
pub use placement::{チャンクの基準原点からの許容メートル, 個体配置};
