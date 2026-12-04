//! 欄の記述の形: ゲームのコンポーネントの欄1つの記述(名前・旧名・値の種類・既定値・範囲・選択肢)。欄の型が実装する trait と、その trait が返す宣言は `目録に載せる型の宣言の形` にある。
//! 範囲は数の欄だけが、選べる名前は選択肢の欄だけが持つ。既定値が範囲に入ることと、既定値が選べる名前にあることを、記述を作るときに検査する。
//! 値1つが記述に合うかの判定(照らし合わせの部品。契約B6)も、範囲と選べる名前の意味を持つここに置く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

#[path = "欄の記述の形/数の欄の記述def.rs"]
mod 数の欄の記述def;
#[path = "欄の記述の形/欄の値の判定resultdef.rs"]
mod 欄の値の判定resultdef;
#[path = "欄の記述の形/欄の値の記述def.rs"]
mod 欄の値の記述def;
#[path = "欄の記述の形/欄の値の記述の置き換えerrordef.rs"]
mod 欄の値の記述の置き換えerrordef;
#[path = "欄の記述の形/欄の記述def.rs"]
mod 欄の記述def;
#[path = "欄の記述の形/範囲の端と比べる数def.rs"]
mod 範囲の端と比べる数def;
#[path = "欄の記述の形/範囲の端の数def.rs"]
mod 範囲の端の数def;
#[path = "欄の記述の形/選択肢の欄の記述def.rs"]
mod 選択肢の欄の記述def;
#[path = "欄の記述の形/選択肢の欄の記述の生成errordef.rs"]
mod 選択肢の欄の記述の生成errordef;

pub use 数の欄の記述def::数の欄の記述;
pub(crate) use 数の欄の記述def::数の欄の記述の素データ;
pub use 欄の値の判定resultdef::欄の値の判定Result;
pub use 欄の値の記述def::欄の値の記述;
pub use 欄の値の記述の置き換えerrordef::欄の値の記述の置き換えError;
pub use 欄の記述def::欄の記述;
pub(crate) use 欄の記述def::欄の記述の素データ;
pub use 範囲の端と比べる数def::範囲の端と比べる数;
pub use 範囲の端の数def::範囲の端の数;
pub use 選択肢の欄の記述def::選択肢の欄の記述;
pub(crate) use 選択肢の欄の記述def::選択肢の欄の記述の素データ;
pub use 選択肢の欄の記述の生成errordef::選択肢の欄の記述の生成Error;
