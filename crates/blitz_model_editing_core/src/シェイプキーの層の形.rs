//! シェイプキーの値と層の合成。

#[path = "シェイプキーの層の形/シェイプキーdef.rs"]
mod シェイプキーdef;
#[path = "シェイプキーの層の形/シェイプキーの合成.rs"]
mod シェイプキーの合成;
#[path = "シェイプキーの層の形/シェイプキーの名前def.rs"]
mod シェイプキーの名前def;
#[path = "シェイプキーの層の形/シェイプキーの名前の生成errordef.rs"]
mod シェイプキーの名前の生成errordef;
#[path = "シェイプキーの層の形/シェイプキーの層def.rs"]
mod シェイプキーの層def;
#[path = "シェイプキーの層の形/シェイプキーの強さdef.rs"]
mod シェイプキーの強さdef;
#[path = "シェイプキーの層の形/シェイプキーの識別子def.rs"]
mod シェイプキーの識別子def;

pub use シェイプキーdef::シェイプキー;
pub use シェイプキーの名前def::シェイプキーの名前;
pub use シェイプキーの名前の生成errordef::シェイプキーの名前の生成Error;
pub use シェイプキーの層def::{シェイプキーの層, シェイプキーの層の生成Error};
pub use シェイプキーの強さdef::シェイプキーの強さ;
pub use シェイプキーの強さdef::シェイプキーの強さの生成Error;
pub use シェイプキーの識別子def::シェイプキーの識別子;
#[path = "シェイプキーの層の形/編集時の控えdef.rs"]
mod 編集時の控えdef;
pub(crate) use 編集時の控えdef::編集時の控え;
pub use 編集時の控えdef::編集時の控えの生成Error;
