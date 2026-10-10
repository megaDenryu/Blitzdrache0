//! 時刻の型: 永続世界の絶対時刻(世界時刻)と一日の中で循環する時刻(一日内時刻)を別の型で表し、
//! 進行・停止・倍率はゲーム時計が所有する。単なる0〜24の数にしないのは、同一時刻が同一入力へ写ることを
//! 型で保証し、日数・季節を後から入れる余地を閉じないためである。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「時刻の型」

#[path = "time/一日の長さdef.rs"]
mod 一日の長さdef;
#[path = "time/一日内時刻def.rs"]
mod 一日内時刻def;
#[path = "time/ゲーム時計def.rs"]
mod ゲーム時計def;
#[path = "time/時刻の計算errordef.rs"]
mod 時刻の計算errordef;
#[path = "time/time_scale.rs"]
mod time_scale;
#[path = "time/世界時刻def.rs"]
mod 世界時刻def;

#[cfg(test)]
#[path = "time/ゲーム時計tests.rs"]
mod ゲーム時計tests;
#[cfg(test)]
#[path = "time/世界時刻tests.rs"]
mod 世界時刻tests;

pub use 一日の長さdef::一日の長さ;
pub use 一日内時刻def::一日内時刻;
pub use ゲーム時計def::{ゲーム時計, 時計進行状態};
pub use 時刻の計算errordef::時刻の計算Error;
pub use time_scale::時間倍率;
pub use 世界時刻def::世界時刻;
