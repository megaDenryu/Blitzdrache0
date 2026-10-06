//! エディター基盤の画面の依存の検査の試験。許したクレートと部分木の中の名指しを通し、禁じるクレートと部分木の外の名指しを行ごとに落とすことと、
//! 禁じる名前をエディターの依存の白リストから導くことを確かめる。

use std::path::Path;

use super::super::ソースごとの判定::原文から違反を見つける判定;
use super::層4の部分木の名指しの判定の定義::{層4の部分木の名指しの判定, 禁じる名前一覧を導く};
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// 部分木の根の直下の子のファイル。行を囲むモジュールは `blitz_editor::エディター基盤の画面::画面の装飾` である。
const 子のファイル: &str = "crates/blitz_editor/src/エディター基盤の画面/画面の装飾.rs";
/// 部分木の根のファイル。行を囲むモジュールは `blitz_editor::エディター基盤の画面` である。
const 根のファイル: &str = "crates/blitz_editor/src/エディター基盤の画面.rs";

fn 違反の行番号を集める(パス: &str, 原文: &str) -> Vec<usize> {
    let 判定 = 層4の部分木の名指しの判定::禁じる名前一覧から作る(vec!["blitz_render", "winit"]);
    判定.原文から違反の一覧を見つける(Path::new(パス), 原文).iter().filter_map(|違反| 違反.行番号).collect()
}

#[test]
fn 許したクレートと部分木の中の名指しは通す() {
    let 原文 = "use blitz_display::表示の据え付けの定義::論理座標の矩形;\nuse sengen_egui::ノード;\nuse super::画面のテーマ;\nuse crate::エディター基盤の画面::画面のテーマ;\nuse self::内側::値;\nlet 値 = std::time::Duration::ZERO;\n";
    assert!(違反の行番号を集める(子のファイル, 原文).is_empty());
}

#[test]
fn 禁じるクレートと部分木の外の名指しを行ごとに落とす() {
    let 原文 = "use blitz_render::レンダラー;\nlet 出来事: winit::event::WindowEvent;\nuse crate::シーンビューのカメラの定義::シーンビューのカメラ;\nuse crate::{空の地形の定義, 画面};\n";
    assert_eq!(違反の行番号を集める(子のファイル, 原文), vec![1, 2, 3, 4]);
}

/// 反証: 先頭の `::` をパスの途中の区切りと読むと、`use ::blitz_render::…;` の名前をパスの途中の名前として読み飛ばす。
#[test]
fn 先頭にコロン2つを付けた絶対パスの禁じるクレートを落とし許したクレートは通す() {
    let 原文 = "use ::blitz_render::レンダラー;
let 出来事: <::winit::event::WindowEvent as 型>::値;
use ::egui::Ui;
let 値 = 型::<u8>::blitz_render::値;
";
    assert_eq!(違反の行番号を集める(子のファイル, 原文), vec![1, 2]);
}

#[test]
fn 部分木の名前で始まるだけの兄弟のモジュールを部分木の外として落とす() {
    assert_eq!(違反の行番号を集める(子のファイル, "use crate::エディター基盤の画面X::値;\nuse crate::エディター基盤の画面::値;\n"), vec![1]);
}

#[test]
fn superで部分木の外へ上る名指しを落とす() {
    let 子の原文 = "use super::super::シーンビューのカメラ;\nuse super::super::エディター基盤の画面::画面のテーマ;\nuse super::super::super::外;\n";
    assert_eq!(違反の行番号を集める(子のファイル, 子の原文), vec![1, 3]);
    assert_eq!(違反の行番号を集める(根のファイル, "use super::シーンビューのカメラ;\nuse super::{画面, 一描画};\nuse self::画面の装飾::値;\n"), vec![1, 2]);
}

#[test]
fn 波括弧のモジュールの中のsuperはそのモジュールから数える() {
    let 原文 = "#[cfg(test)]\nmod tests {\n    use super::super::画面のテーマ;\n    use super::super::super::外;\n}\nuse super::super::外;\n";
    assert_eq!(違反の行番号を集める(子のファイル, 原文), vec![4, 6]);
}

#[test]
fn コメントと文字列と長い名前の一部とパスの途中の名前は数えない() {
    let 原文 = "// blitz_render::レンダラー を名指さない\nlet 説明 = \"winit::event と crate::外\";\nlet 値 = my_blitz_render::値;\nlet 値 = 外::blitz_render::値;\n";
    assert!(違反の行番号を集める(子のファイル, 原文).is_empty());
}

#[test]
fn 禁じる名前はエディターの依存の白リストから名指してよいクレートを除いて導く() {
    let 禁じる名前一覧 = 禁じる名前一覧を導く(&エディターの実行ファイルのクレート::クレート名().to_string());
    for 禁じる名前 in ["blitz_render", "blitz_engine", "winit", "blitz_terrain_bake"] {
        assert!(禁じる名前一覧.contains(&禁じる名前), "{禁じる名前} を禁じていない: {禁じる名前一覧:?}");
    }
    for 許す名前 in ["blitz_design", "blitz_display", "egui", "sengen_egui"] {
        assert!(!禁じる名前一覧.contains(&許す名前), "名指してよい {許す名前} を禁じている");
    }
}
