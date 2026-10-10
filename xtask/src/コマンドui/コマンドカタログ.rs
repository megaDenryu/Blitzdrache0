//! コマンド一覧の唯一の正本。`cargo xtask`の引数なし一覧表示とメニューの一覧表示は、
//! ともにこのモジュールが返す一覧だけを見る。分類ごとにファイルを分けているのは、各ファイルが
//! 担当する分類に名前が付き、コマンドを1件足すときに触るのがその分類のファイルだけで済むためである
//! (参照: CLAUDE.md「切り出しの根拠義務」の3号、触れるフィールドが限定された操作の分離)。

#[path = "コマンドカタログ/argument.rs"]
mod argument;
#[path = "コマンドカタログ/asset.rs"]
mod asset;
#[path = "コマンドカタログ/benchmark.rs"]
mod benchmark;
#[path = "コマンドカタログ/core.rs"]
mod core;
#[path = "コマンドカタログ/editor.rs"]
mod editor;
#[path = "コマンドカタログ/entry.rs"]
mod entry;
#[path = "コマンドカタログ/measurement.rs"]
mod measurement;
#[path = "コマンドカタログ/play.rs"]
mod play;
#[path = "コマンドカタログ/描画の確認.rs"]
mod 描画の確認;
#[path = "コマンドカタログ/材質の確認.rs"]
mod 材質の確認;
#[path = "コマンドカタログ/空と環境.rs"]
mod 空と環境;

pub(crate) use argument::{引数定義, 省略したときの扱い, 選択肢};
pub(crate) use entry::コマンド項目;

/// 全コマンドを分類の並び順で返す。分類の中の並び順は各分類ファイルの定義順のままである。
pub(crate) fn 全件() -> Vec<コマンド項目> {
    [core::一覧, asset::一覧, benchmark::一覧, measurement::一覧, play::一覧, 描画の確認::一覧, 材質の確認::一覧, 空と環境::一覧, editor::一覧]
        .into_iter()
        .flatten()
        .copied()
        .collect()
}

#[cfg(test)]
#[path = "コマンドカタログ/コマンドカタログtests.rs"]
mod コマンドカタログtests;
#[cfg(test)]
#[path = "コマンドカタログ/引数tests.rs"]
mod 引数tests;
