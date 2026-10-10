//! 接触島の休止と再開(判断18)。
//! 物理の結果を変えない最適化として、静穏な細分が続いた島を休止させ、6つの条件で再開する。
//! 休止の判定と再開は接触島のメソッドであり、剛体1つの側の述語と操作は`body_rest`が持つ。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断18: 休止は島の単位で行い、物理の結果を変えない最適化として再開の条件を型で持つ」

#[path = "rest/island_rest.rs"]
mod island_rest;
#[cfg(test)]
#[path = "rest/休止tests.rs"]
mod 休止tests;
#[path = "rest/剛体の休止.rs"]
mod 剛体の休止;
#[path = "rest/新しい接触での起床.rs"]
mod 新しい接触での起床;
#[path = "rest/静穏の確認.rs"]
mod 静穏の確認;

pub(in crate::contact) use 剛体の休止::剛体を起こす;
