//! 属性: メッシュの要素(頂点・辺・面)か面の角ごとに持つ値の列と、その鍵と、属性の領域と、選択対象の要素の集まりと、選択の属性(領域と値の列の組)。
//! 属性は(名前・領域)を鍵にしてメッシュが持ち、値の列は領域の要素数と同じ長さである。値の種類は真偽とスキンウェイトと UV と面の材質であり、選択と名前の付いたグループは要素の領域の真偽の属性、UV は面の角の領域の属性、材質は面の領域の属性である。
//! 選択は、手作業の箱が上の層へ渡す属性であり、利用者が付けた名前のグループとぶつからないように、名前を予約の文字列でなく専用の選択肢で持つ。
//! 参照: `_doc/設計/モデル編集の道具.md` の判断5、`_doc/設計/モデル編集の道具の第2段/任務1aの設計.md` の項目5。

#[path = "属性/グループの名前def.rs"]
mod グループの名前def;
#[path = "属性/グループの名前の生成errordef.rs"]
mod グループの名前の生成errordef;
#[path = "属性/属性の値listdef.rs"]
mod 属性の値listdef;
#[path = "属性/属性の名前def.rs"]
mod 属性の名前def;
#[path = "属性/属性の鍵def.rs"]
mod 属性の鍵def;
#[path = "属性/属性の領域def.rs"]
mod 属性の領域def;
#[path = "属性/要素の領域def.rs"]
mod 要素の領域def;
#[path = "属性/選んだ要素def.rs"]
mod 選んだ要素def;
#[path = "属性/選択の属性def.rs"]
mod 選択の属性def;
#[path = "属性/面の材質listdef.rs"]
mod 面の材質listdef;

pub use グループの名前def::グループの名前;
pub use グループの名前の生成errordef::グループの名前の生成Error;
pub use 属性の値listdef::属性の値List;
pub use 属性の名前def::属性の名前;
pub use 属性の鍵def::属性の鍵;
pub use 属性の領域def::属性の領域;
pub use 要素の領域def::要素の領域;
pub use 選んだ要素def::選んだ要素;
pub(crate) use 選択の属性def::選択の属性;
pub use 面の材質listdef::面の材質List;
