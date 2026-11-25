//! 材質の形: モデルが持つ材質の値。材質は不透明であり、名前・線形の基本色・基本色の画像(無いこともある)・粗さ・金属度を持つ。材質の一覧はモデル全体の値であり、`Arc` で共有して読む。
//! 面への割り当ては、層の積み重ねの中の材質の層が面の属性として持ち、その値が面の材質である。材質の値の編集と面への割り当てを分ける。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断7・判断16。

#[path = "材質の形/材質def.rs"]
mod 材質def;
#[path = "材質の形/材質の一覧def.rs"]
mod 材質の一覧def;
#[path = "材質の形/材質の係数def.rs"]
mod 材質の係数def;
#[path = "材質の形/材質の係数の生成errordef.rs"]
mod 材質の係数の生成errordef;
#[path = "材質の形/材質の名前def.rs"]
mod 材質の名前def;
#[path = "材質の形/材質の名前の生成errordef.rs"]
mod 材質の名前の生成errordef;
#[path = "材質の形/材質の識別子def.rs"]
mod 材質の識別子def;
#[path = "材質の形/面の材質def.rs"]
mod 面の材質def;

pub use 材質def::材質;
pub use 材質の一覧def::材質の一覧;
pub use 材質の係数def::材質の係数;
pub use 材質の係数の生成errordef::材質の係数の生成Error;
pub use 材質の名前def::材質の名前;
pub use 材質の名前の生成errordef::材質の名前の生成Error;
pub use 材質の識別子def::材質の識別子;
pub use 面の材質def::面の材質;
