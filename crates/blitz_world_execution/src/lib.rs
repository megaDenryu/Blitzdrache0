#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! ゲームの世界を組み立て、固定刻みで進め、描画と報告へ値を供給する。ウインドウとイベントループはホストが所有する。

#[path = "ゲームが使う名前.rs"]
pub mod ゲームが使う名前;
#[path = "ゲームのdllの入口def.rs"]
mod ゲームのdllの入口def;
#[path = "ゲームの操作入力の受け取りkinddef.rs"]
mod ゲームの操作入力の受け取りkinddef;
#[path = "ゲーム操作の適用.rs"]
mod ゲーム操作の適用;
#[path = "ゲーム画面の表示内容def.rs"]
mod ゲーム画面の表示内容def;
#[cfg(any(test, feature = "test準備"))]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "ホストが使う名前.rs"]
pub mod ホストが使う名前;
#[path = "世界実行def.rs"]
mod 世界実行def;
#[cfg(feature = "test準備")]
#[path = "共有のtest準備.rs"]
pub mod 共有のtest準備;
#[path = "再生の選択肢listdef.rs"]
mod 再生の選択肢listdef;
#[path = "再生の選択肢listの生成errordef.rs"]
mod 再生の選択肢listの生成errordef;
#[path = "再生の選択肢の名前def.rs"]
mod 再生の選択肢の名前def;
#[path = "再生の選択肢の名前の生成errordef.rs"]
mod 再生の選択肢の名前の生成errordef;
#[path = "再生の選択肢の検索errordef.rs"]
mod 再生の選択肢の検索errordef;
#[path = "再生の選択肢の項目def.rs"]
mod 再生の選択肢の項目def;
#[path = "刻み数ぶんの固定刻みを回す.rs"]
mod 刻み数ぶんの固定刻みを回す;
#[cfg(test)]
#[path = "刻み数ぶんの固定刻みを回すtests.rs"]
mod 刻み数ぶんの固定刻みを回すtests;
#[path = "動く個体の描画先def.rs"]
mod 動く個体の描画先def;
#[path = "操作入力の配り.rs"]
mod 操作入力の配り;
#[cfg(feature = "test準備")]
#[path = "操作入力の配りtest準備.rs"]
mod 操作入力の配りtest準備;
#[path = "時間def.rs"]
mod 時間def;
#[path = "見せる名前の生成errordef.rs"]
mod 見せる名前の生成errordef;
#[path = "見せる欄def.rs"]
mod 見せる欄def;
#[path = "見せる欄への書き込みcommanddef.rs"]
mod 見せる欄への書き込みcommanddef;
#[path = "見せる物def.rs"]
mod 見せる物def;
#[path = "遊べる世界kinddef.rs"]
mod 遊べる世界kinddef;
