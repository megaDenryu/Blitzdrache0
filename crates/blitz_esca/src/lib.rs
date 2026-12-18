//! @explain @contract @see ゲーム『Esca』のロジック層。
//!
//! 逃亡と旅行をテーマとするゲーム『Esca』の固有状態・進行・操作の意味付けを所有する。
//! 描画エンジンやウインドウシステムを知らず、確定済みの入力と数学型からゲーム状態を進める。
//! 型が設計上何であるかは `blitz_design` の設計解釈マーカーで宣言する。共通の設計語彙はここから再公開せず、利用側は `blitz_design` から直接 `use` する。
//! 参照: `_doc/設計/Esca/設計正本.md`。

#![forbid(unsafe_code)]

#[path = "キーボードの入力.rs"]
pub mod キーボードの入力;
#[path = "地点と経路.rs"]
pub mod 地点と経路;
#[path = "居場所.rs"]
pub mod 居場所;
#[path = "平面の幾何.rs"]
pub mod 平面の幾何;
#[path = "旅行者.rs"]
pub mod 旅行者;
#[path = "旅行者の生成error.rs"]
pub mod 旅行者の生成error;
#[path = "時刻.rs"]
pub mod 時刻;
#[path = "歩行の状態遷移.rs"]
pub mod 歩行の状態遷移;
#[path = "歩行方向def.rs"]
pub mod 歩行方向def;
#[path = "状態遷移パラメータ.rs"]
pub mod 状態遷移パラメータ;
#[path = "経路の開閉と旅行者の歩行.rs"]
pub mod 経路の開閉と旅行者の歩行;
#[path = "経過時間def.rs"]
pub mod 経過時間def;

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

pub use キーボードの入力::キーボード歩行入力;
pub use 居場所::旅行者の居場所;
pub use 旅行者::{旅行者Event, 旅行者の意図Command, 旅行者の現在地, 歩行の規則, 移動の変位};
pub use 旅行者の生成error::{旅行者の現在地の生成Error, 歩行の規則の生成Error};
pub use 時刻::{世界の時刻, 世界の時刻の生成Error};
pub use 歩行の状態遷移::{旅行者の描画位置, 歩行の状態遷移の規則};
pub use 歩行方向def::歩行方向;
pub use 状態遷移パラメータ::状態遷移Parameter;
pub use 経路の開閉と旅行者の歩行::{経路の開閉と旅行者の歩行Event, 経路の開閉と旅行者の歩行の更新Commands, 経路の開閉と旅行者の歩行の状態, 経路の開閉と旅行者の歩行の規則};
pub use 経過時間def::{経過時間, 経過時間の生成Error};
