//! 有限全数の検証器自身の単体テスト。判定は子モジュールが持ち、題材は `test準備` が持つ。
//!
//! **ここに在る題材は検証器自身の単体テストのfixtureであり、実ゲームの仕様の代表ケースでも受理の根拠でもない**
//! (Issue #174 のオーナー裁定)。`cargo xtask design-verify` はこの題材を1度も呼ばない。実ゲームの振る舞いの命題は、
//! ドメインのクレートのテストが実物の状態遷移関数を呼んで検証する。
//!
//! 純粋な計算だけであり外部とのやり取りを持たないため、`tests/` へ実行ファイルを増やさず `src` の中に置く
//! (CLAUDE.md「ファイル・関数の分割」のクレートの `tests/` の直下についての条)。

#[path = "有限全数tests/test準備.rs"]
mod test準備;
#[path = "有限全数tests/代表ケースtests.rs"]
mod 代表ケースtests;
#[path = "有限全数tests/探索tests.rs"]
mod 探索tests;
#[path = "有限全数tests/状態遷移の同一性.rs"]
mod 状態遷移の同一性;
#[path = "有限全数tests/非対称tests.rs"]
mod 非対称tests;
