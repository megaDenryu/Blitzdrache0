//! @explain @contract @coupled @see 欄の値の形: ゲームのコンポーネントの欄が持つ値と、その種類。数は有限であることを、値を作るときに型で守る。
//! 再生中の見せる欄の値(`crates/blitz_world_execution/src/見せる欄def/見せる欄の値def.rs`)と同じ選択肢を持ち、型は共有しない(判断11)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B1・契約B4。

#[path = "欄の値の形/コンポーネントの欄の値def.rs"]
mod コンポーネントの欄の値def;
#[path = "欄の値の形/コンポーネントの欄の値kind.rs"]
mod コンポーネントの欄の値kind;
#[path = "欄の値の形/コンポーネントの欄の番号def.rs"]
mod コンポーネントの欄の番号def;
#[path = "欄の値の形/コンポーネントの欄の角度def.rs"]
mod コンポーネントの欄の角度def;
#[path = "欄の値の形/コンポーネントの欄の長さdef.rs"]
mod コンポーネントの欄の長さdef;
#[path = "欄の値の形/有限の実数def.rs"]
mod 有限の実数def;
#[path = "欄の値の形/有限の実数の生成error.rs"]
mod 有限の実数の生成error;

pub use コンポーネントの欄の値def::コンポーネントの欄の値;
pub use コンポーネントの欄の値kind::コンポーネントの欄の値Kind;
pub use コンポーネントの欄の番号def::コンポーネントの欄の番号;
pub use コンポーネントの欄の角度def::コンポーネントの欄の角度;
pub use コンポーネントの欄の長さdef::コンポーネントの欄の長さ;
pub use 有限の実数の生成error::有限の実数の生成Error;
