#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! ゲームの世界を組み立て、固定刻みで進め、描画と報告へ値を供給する。ウインドウとイベントループはホストが所有する。

#[path = "世界実行def.rs"]
mod 世界実行def;
#[path = "ゲーム操作の適用.rs"]
mod ゲーム操作の適用;
#[path = "ゲームの操作入力を確定する口def.rs"]
mod ゲームの操作入力を確定する口def;
#[path = "ゲーム画面の表示内容def.rs"]
mod ゲーム画面の表示内容def;
#[path = "刻み数ぶんの固定刻みを回す工程.rs"]
mod 刻み数ぶんの固定刻みを回す工程;
#[path = "動く個体の描画先def.rs"]
mod 動く個体の描画先def;
#[path = "操作入力の配り.rs"]
mod 操作入力の配り;
#[path = "時間def.rs"]
mod 時間def;
#[path = "ホストの面.rs"]
pub mod ホストの面;
#[path = "ゲームの面.rs"]
pub mod ゲームの面;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[cfg(any(test, feature = "テスト準備"))]
#[path = "テストツール/時間進行の構成値test準備.rs"]
mod 時間進行の構成値test準備;
