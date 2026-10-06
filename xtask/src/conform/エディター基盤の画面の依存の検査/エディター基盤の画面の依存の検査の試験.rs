//! エディター基盤の画面の依存の検査の試験。許したクレートと部分木の中の名指しを通し、禁じるクレートと部分木の外の名指しを行ごとに落とすことを確かめる。

use std::path::Path;

use super::原文から違反の一覧を見つける;

const 禁じる名前一覧: [&str; 2] = ["blitz_render", "winit"];

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    原文から違反の一覧を見つける(Path::new("試験.rs"), 原文, &禁じる名前一覧).iter().filter_map(|違反| 違反.行番号).collect()
}

#[test]
fn 許したクレートと部分木の中の名指しは通す() {
    let 原文 = "use blitz_display::表示の据え付けの定義::論理座標の矩形;\nuse sengen_egui::ノード;\nuse super::画面の装飾;\nuse crate::エディター基盤の画面::画面のテーマ;\nlet 値 = std::time::Duration::ZERO;\n";
    assert!(違反の行番号を集める(原文).is_empty());
}

#[test]
fn 禁じるクレートと部分木の外の名指しを行ごとに落とす() {
    let 原文 = "use blitz_render::レンダラー;\nlet 出来事: winit::event::WindowEvent;\nuse crate::シーンビューのカメラの定義::シーンビューのカメラ;\nuse crate::{空の地形の定義, 画面};\n";
    assert_eq!(違反の行番号を集める(原文), vec![1, 2, 3, 4]);
}

#[test]
fn コメントと文字列と長い名前の一部とパスの途中の名前は数えない() {
    let 原文 = "// blitz_render::レンダラー を名指さない\nlet 説明 = \"winit::event\";\nlet 値 = my_blitz_render::値;\nlet 値 = 外::blitz_render::値;\n";
    assert!(違反の行番号を集める(原文).is_empty());
}
