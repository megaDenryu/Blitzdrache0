//! 差し込み口の条件に使う、開閉できる物の trait の見本。

use blitz_game_derive::ゲームの物のtrait;

/// 扉など、開閉できる物。
#[ゲームの物のtrait(不変の識別子 = "見本/開閉できる", 名前 = "開閉できる")]
pub trait 開閉できる: Sized {}
