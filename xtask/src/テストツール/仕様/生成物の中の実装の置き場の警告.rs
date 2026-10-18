//! 生成物の中の実装の置き場の警告の仕様は、先頭の見出しと生成元の宣言が結び付いた Graphite の生成物の中の実装にだけ置き場の警告を出さず、手書きのファイルには出し続けることを守る。
//! 参照: CLAUDE.md「ファイル・関数の分割」(Graphite の生成物は、設計解釈マーカーの実装の置き場の警告を行数と同じ検査の対象から外す。見出しだけを書き写したファイルは外さない)

use std::path::PathBuf;

use crate::conform::graphiteのコード::対象外にした生成物;
use crate::conform::設計オントロジーの規約検査::走査の入口::原文一覧を検査する;

const 宣言のパス: &str = "crates/blitz_esca/src/置き場の宣言.rs";
const 生成物のパス: &str = "crates/blitz_esca/src/generated/置き場の網.rs";

const 宣言の原文: &str = "use blitz_design::M不変Data;\n\npub struct 仮の地点 {\n    標高: f32,\n}\n\nimpl M不変Data for 仮の地点 {}\n\n#[allow(non_snake_case)]\npub mod 置き場の網 {\n    include!(\"generated/置き場の網.rs\");\n}\n\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/置き場の網.rs\";\n    schema 置き場の網 {\n        node 仮の地点;\n    }\n}\n";

const 生成物の本文: &str = "#[allow(unused_imports)]\nuse super::*;\nimpl 置き場の網Insertable for super::仮の地点 {}\n";

fn 生成物の原文(一行目: &str) -> String {
    format!("{一行目}\n// 生成元: src/置き場の宣言.rs:15\n// 再生成: 案内\n\n{生成物の本文}")
}

fn 警告の出たパス一覧(原文一覧: Vec<(&str, String)>) -> Vec<PathBuf> {
    let 報告 = 原文一覧を検査する(原文一覧.into_iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文)).collect());
    報告.警告一覧().iter().map(|警告| 警告.パス.clone()).collect()
}

#[test]
fn 見出しと生成元の宣言が結び付いた生成物の中の実装には置き場の警告を出さず外した生成物を名前つきで報告する() {
    let 見出し = "// このファイルは Graphite が生成したため手編集しないこと。";
    let 原文一覧 = vec![(宣言のパス, 宣言の原文.to_string()), (生成物のパス, 生成物の原文(見出し))];
    assert!(警告の出たパス一覧(原文一覧.clone()).is_empty());
    let 報告 = 原文一覧を検査する(原文一覧.into_iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文)).collect());
    let 外した一覧: Vec<&PathBuf> = 報告.対象外にした生成物一覧().iter().flat_map(対象外にした生成物::パス一覧).collect();
    assert_eq!(外した一覧, vec![&PathBuf::from(生成物のパス)], "外した生成物を名前つきで報告する");
}

#[test]
fn 見出しの無い手書きのファイルは生成物と同じ置き場と中身でも置き場の警告を出す() {
    let 原文一覧 = vec![(宣言のパス, 宣言の原文.to_string()), (生成物のパス, 生成物の原文("// 手書きのファイル"))];
    assert_eq!(警告の出たパス一覧(原文一覧), vec![PathBuf::from(生成物のパス)]);
}

#[test]
fn 見出しだけを書き写した手書きのファイルは生成元が生成先に宣言していなければ生成物と認めず置き場の警告を出す() {
    let 見出し = "// このファイルは Graphite が生成したため手編集しないこと。";
    let 偽装のパス = "crates/blitz_esca/src/generated/偽装.rs";
    let 原文一覧 = vec![(宣言のパス, 宣言の原文.to_string()), (偽装のパス, 生成物の原文(見出し))];
    assert_eq!(警告の出たパス一覧(原文一覧), vec![PathBuf::from(偽装のパス)], "生成元が生成先に宣言していないファイルは生成物と認めない");
}
