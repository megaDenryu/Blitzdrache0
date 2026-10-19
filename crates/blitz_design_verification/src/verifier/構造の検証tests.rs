//! 構造の検証器のテストの並び。判定は子のモジュールが持ち、子が共有するグラフと命題の段取りは `テストのグラフと命題の段取り` が持つ。
//! 子は段取りを `super::` から名指せるように、ここで取り込む。

#![allow(clippy::unwrap_used)]

#[path = "構造の検証tests/グラフと命題test準備.rs"]
mod グラフと命題test準備;
#[path = "構造の検証tests/マーカー保有命題の定義域tests.rs"]
mod マーカー保有命題の定義域tests;
#[path = "構造の検証tests/偽で答えない未決定tests.rs"]
mod 偽で答えない未決定tests;
#[path = "構造の検証tests/同一性の衝突tests.rs"]
mod 同一性の衝突tests;
#[path = "構造の検証tests/直接のエッジと経路tests.rs"]
mod 直接のエッジと経路tests;
#[path = "構造の検証tests/肯定と否定と量化の反例tests.rs"]
mod 肯定と否定と量化の反例tests;
#[path = "構造の検証tests/設計関係の抽出漏れtests.rs"]
mod 設計関係の抽出漏れtests;
#[path = "構造の検証tests/量化の同一性tests.rs"]
mod 量化の同一性tests;
#[path = "構造の検証tests/量化の対象集合の列挙tests.rs"]
mod 量化の対象集合の列挙tests;
#[path = "構造の検証tests/量化の対象集合の列挙と欠落tests.rs"]
mod 量化の対象集合の列挙と欠落tests;
#[path = "構造の検証tests/関係の欠落と量化tests.rs"]
mod 関係の欠落と量化tests;
#[path = "構造の検証tests/関係の種類ごとの弱め方tests.rs"]
mod 関係の種類ごとの弱め方tests;

use グラフと命題test準備::{トレイトの参照, 保持が二段のグラフ, 保持の原子, 保持の経路の原子, 型の参照, 小さなグラフ, 関係, 関係の原子};
