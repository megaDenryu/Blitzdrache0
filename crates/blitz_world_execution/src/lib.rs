#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! ゲームの世界を組み立て、固定刻みで進め、描画と報告へ値を供給する。ウインドウとイベントループはホストが所有する。

#[path = "ゲームが使う名前.rs"]
pub mod ゲームが使う名前;
#[path = "ゲームのdllの入口def.rs"]
mod ゲームのdllの入口def;
#[path = "ゲームの操作入力の受け取りkind.rs"]
mod ゲームの操作入力の受け取りkind;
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
#[path = "再生の選択肢list.rs"]
mod 再生の選択肢list;
#[path = "再生の選択肢listの生成error.rs"]
mod 再生の選択肢listの生成error;
#[path = "再生の選択肢の名前def.rs"]
mod 再生の選択肢の名前def;
#[path = "再生の選択肢の名前の生成error.rs"]
mod 再生の選択肢の名前の生成error;
#[path = "再生の選択肢の検索error.rs"]
mod 再生の選択肢の検索error;
#[path = "再生の選択肢の項目def.rs"]
mod 再生の選択肢の項目def;
#[path = "出したコピーの表def.rs"]
mod 出したコピーの表def;
#[path = "刻み数ぶんの固定刻みを回す.rs"]
mod 刻み数ぶんの固定刻みを回す;
#[cfg(test)]
#[path = "刻み数ぶんの固定刻みを回すtests.rs"]
mod 刻み数ぶんの固定刻みを回すtests;
#[path = "動く個体の描画先def.rs"]
mod 動く個体の描画先def;
#[path = "声の再生の指示def.rs"]
mod 声の再生の指示def;
#[path = "操作入力の分配.rs"]
mod 操作入力の分配;
#[cfg(feature = "test準備")]
#[path = "操作入力の分配test準備.rs"]
mod 操作入力の分配test準備;
#[path = "時間def.rs"]
mod 時間def;
#[path = "見せる名前の生成error.rs"]
mod 見せる名前の生成error;
#[path = "見せる欄def.rs"]
mod 見せる欄def;
#[path = "見せる欄への書き込みcommand.rs"]
mod 見せる欄への書き込みcommand;
#[path = "見せる物def.rs"]
mod 見せる物def;
#[path = "遊べる世界kind.rs"]
mod 遊べる世界kind;
