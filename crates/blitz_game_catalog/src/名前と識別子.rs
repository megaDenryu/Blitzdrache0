//! @explain @contract @see 名前と識別子: 目録とプレハブが文字列で持つ、名前と不変の識別子の型。いずれも1文字以上の文字列であり、中身として `空でない文字列` 型を持つ。
//! 不変の識別子は、derive の属性で人が書き、型の名前を変えても変わらない。照らし合わせは不変の識別子と欄の名前で行い、型の名前は見せるだけに使う。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B1。

#[path = "名前と識別子/ゲームのコンポーネントの不変の識別子def.rs"]
mod ゲームのコンポーネントの不変の識別子def;
#[path = "名前と識別子/ゲームの物のtraitの不変の識別子def.rs"]
mod ゲームの物のtraitの不変の識別子def;
#[path = "名前と識別子/ゲームの物のtraitの名前def.rs"]
mod ゲームの物のtraitの名前def;
#[path = "名前と識別子/ゲームの物の型の不変の識別子def.rs"]
mod ゲームの物の型の不変の識別子def;
#[path = "名前と識別子/型の名前def.rs"]
mod 型の名前def;
#[path = "名前と識別子/欄の名前def.rs"]
mod 欄の名前def;
#[path = "名前と識別子/欄の名前と旧名def.rs"]
mod 欄の名前と旧名def;
#[path = "名前と識別子/空でない文字列def.rs"]
mod 空でない文字列def;
#[path = "名前と識別子/空でない文字列の生成error.rs"]
mod 空でない文字列の生成error;
#[path = "名前と識別子/選択肢の名前def.rs"]
mod 選択肢の名前def;

pub use ゲームのコンポーネントの不変の識別子def::ゲームのコンポーネントの不変の識別子;
pub use ゲームの物のtraitの不変の識別子def::ゲームの物のtraitの不変の識別子;
pub use ゲームの物のtraitの名前def::ゲームの物のtraitの名前;
pub use ゲームの物の型の不変の識別子def::ゲームの物の型の不変の識別子;
pub use 型の名前def::型の名前;
pub use 欄の名前def::欄の名前;
pub use 欄の名前と旧名def::欄の名前と旧名;
pub use 空でない文字列の生成error::空でない文字列の生成Error;
pub use 選択肢の名前def::選択肢の名前;
