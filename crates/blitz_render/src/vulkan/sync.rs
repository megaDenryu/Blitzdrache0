//! 2つの進行中フレームのための同期プリミティブ。
//! `フレーム同期`（描画完了フェンス、フレームごとに多重化）と、ウインドウの描画先が持つ`取得同期`（取得セマフォ、フレームごとに多重化）と
//! `提示同期`（提示セマフォ、スワップチェーン画像ごと）に分かれる。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断13」。

#[path = "sync/フレームスロット添字def.rs"]
mod フレームスロット添字def;
#[path = "sync/フレーム同期def.rs"]
mod フレーム同期def;
#[path = "sync/取得同期def.rs"]
mod 取得同期def;
#[path = "sync/描画完了を待ったスロットdef.rs"]
mod 描画完了を待ったスロットdef;
#[path = "sync/提示同期def.rs"]
mod 提示同期def;

pub(crate) use フレームスロット添字def::フレームスロット添字;
pub(crate) use フレーム同期def::フレーム同期;
pub(crate) use 取得同期def::取得同期;
pub(crate) use 描画完了を待ったスロットdef::描画完了を待ったスロット;
pub(crate) use 提示同期def::提示同期;

/// 同時に処理を進めるフレーム数。CPUが次フレームを準備する間にGPUが前フレームを描く。
pub(crate) const 進行中フレーム数: usize = 2;
