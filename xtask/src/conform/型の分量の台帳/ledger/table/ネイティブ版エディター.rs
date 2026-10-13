//! ネイティブ版エディターのクレート(チャンク編集のコアと見え方・エディターの本体と画面)の型ごとの分量の一覧。1行が1つの型の現状を写す。
//!
//! 注意: この一覧への追加は、閾値を超える型を新しく作ってよいという意味ではない。
//! 値を増やす向きへ書き換えてよいのは、増加が設計上避けられないと判断したときだけである。
//! 並びは根からのパスと型名をこの順で比べた文字コード順である。

use super::super::{区画の一覧, 台帳の行};

const モジュールの根: &str = "crates";

const 行一覧: [台帳の行; 16] = [
    台帳の行::構造体("blitz_chunk_editing_core/src/世界/世界のファイルdef.rs", "世界のファイル", 2, 5, 18),
    台帳の行::構造体("blitz_chunk_editing_core/src/世界/世界の高さの格子def.rs", "世界の高さの格子", 1, 0, 16),
    台帳の行::列挙("blitz_chunk_editing_core/src/世界/操作の名前def.rs", "操作の名前", 1, 29, 1),
    台帳の行::列挙("blitz_chunk_editing_core/src/保存の形def/世界のファイルを読めない理由def.rs", "世界のファイルの読み込みError", 1, 27, 0),
    台帳の行::構造体("blitz_chunk_editing_view/src/チャンク編集のパネルdef.rs", "チャンク編集のパネル", 6, 8, 39),
    台帳の行::構造体("blitz_chunk_editing_view/src/見下ろし図の編集/見下ろし図のパネルdef.rs", "見下ろし図のパネル", 2, 5, 19),
    台帳の行::構造体("blitz_chunk_editing_view/src/見下ろし図の編集/見下ろし図の下書きの編集def.rs", "見下ろし図の下書きの編集", 2, 3, 16),
    台帳の行::構造体("blitz_chunk_editing_view/src/見下ろし図の編集/見下ろし図の視点def.rs", "見下ろし図の視点", 3, 4, 16),
    台帳の行::構造体("blitz_chunk_editing_view/src/道路の編集/編集中のチャンクの道路def.rs", "編集中のチャンクの道路", 1, 3, 11),
    台帳の行::構造体("blitz_editor/src/エディターdef.rs", "エディター", 10, 9, 35),
    台帳の行::構造体("blitz_editor/src/エディターdef/道具の層/登録した道具listdef.rs", "登録した道具List", 2, 2, 17),
    台帳の行::構造体("blitz_editor/src/シーンビューdef.rs", "シーンビュー", 6, 5, 31),
    台帳の行::構造体("blitz_editor/src/シーンビューdef/シーンビューのカメラdef.rs", "シーンビューのカメラ", 2, 3, 17),
    台帳の行::構造体("blitz_editor_core/src/開いている編集ファイルdef.rs", "開いている編集ファイル", 2, 3, 17),
    台帳の行::構造体("blitz_editor_view/src/エディターの画面def.rs", "エディターの画面", 3, 6, 26),
    台帳の行::構造体("blitz_editor_view/src/操作の入口def.rs", "操作の入口", 4, 4, 19),
];

pub fn 一覧() -> 区画の一覧 {
    区画の一覧::new(モジュールの根, &行一覧, file!())
}
