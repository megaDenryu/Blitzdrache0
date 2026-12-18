//! @explain テストの準備: 遊ばない起動の世界実行のテストが使う、世界実行の組み立てと、テスト用のカメラの入力の作り方。
//! 世界実行はどれも`Box<dyn 世界実行の入口>`として組む。実画面もレンダラーも使わない。

use crate::キツネの場所巡りdef::キツネの場所巡り;
use crate::ゲーム操作の出どころ;
use blitz_world_execution::ホストが使う名前::ゲーム操作の適用の方式;
use blitz_world_execution::ホストが使う名前::世界実行;
use blitz_world_execution::ホストが使う名前::世界実行の入口;
use blitz_world_execution::ホストが使う名前::描画補間の割合;
use blitz_world_execution::ホストが使う名前::遊ばない起動の世界実行;
use blitz_world_execution::共有のtest準備::テスト用のプレイヤーの描画先;

pub(super) fn 遊ばない起動の世界実行を組む() -> Box<dyn 世界実行の入口> {
    Box::new(遊ばない起動の世界実行::new())
}

pub(super) fn キツネの場所巡りの世界実行を組む() -> Box<dyn 世界実行の入口> {
    Box::new(世界実行::fromゲーム(
        キツネの場所巡り::new(ゲーム操作の出どころ::実行時の入力),
        ゲーム操作の適用の方式::対話入力を適用する,
        テスト用のプレイヤーの描画先,
    ))
}

pub(super) fn 現在の確定値そのものの割合() -> 描画補間の割合 {
    描画補間の割合::from前の確定値から進んだ割合(1.0)
}
