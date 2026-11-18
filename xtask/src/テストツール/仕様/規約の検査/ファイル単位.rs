//! Graphite の生成物から外す検査が、行数の計測・説明の注釈の行数・参照パスの実在に限られ、宣言の間のコメントだけの行は生成物にも当たることを確かめる。行数は違反にせず、計測として返す。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」(Graphiteの生成物を行数の計測・1つの宣言へ2行以上積んだ説明の注釈・参照パスの実在の検査から外すこと)

use std::path::{Path, PathBuf};

use crate::conform::graphiteのコード::Graphiteの生成物の振り分け;
use crate::conform::ファイル単位::一ファイルの違反を集める;
use crate::conform::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use crate::conform::行数の経過観察::行数の閾値;
use crate::conform::走査した原文の一覧::走査した原文List;
use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const 生成元のパス: &str = "crates/blitz_esca/src/仮の区域網の宣言.rs";
const 生成物のパス: &str = "crates/blitz_esca/src/generated/区域網.rs";
const 手書きのパス: &str = "crates/blitz_esca/src/手書きの区域.rs";

const 宣言の原文: &str = "pub mod 区域網 {\n    include!(\"generated/区域網.rs\");\n}\n\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/区域網.rs\";\n    schema 区域網 { node 仮の地点; }\n}\n";

/// 1つの宣言へ積んだ2行目の説明の注釈(本文の3行目)と宣言の間のコメントだけの行(本文の5行目)を持ち、コードの行が100行を超える本文。
fn 本文() -> String {
    let mut 本文 = String::from("pub struct 仮の地点 {\n    /// 一行目\n    /// 二行目\n    甲: u32,\n    // 生成器が書いた普通のコメント\n    乙: u32,\n}\n");
    for 番号 in 0..120 {
        本文.push_str(&format!("pub const 定数{番号}: u32 = {番号};\n"));
    }
    本文
}

/// 違反の(行番号, 説明)の並びと、行数の計測があればその数えた行数を返す。
fn 検査する(パス: &str, 原文: &str, 生成物: &Graphiteの生成物の振り分け) -> (Vec<(Option<usize>, String)>, Option<usize>) {
    let リポジトリ = リポジトリの中の木を組み立てる();
    let 読み手 = リポジトリの中のソースの読み手::new(&リポジトリ);
    let 結果 = 一ファイルの違反を集める(&読み手, Path::new(パス), 原文, 生成物);
    let 数えた行数 = 結果.行数の計測.map(|計測| 計測.数えた行数());
    (結果.違反list.into_iter().map(|違反| (違反.行番号, 違反.説明)).collect(), 数えた行数)
}

#[test]
fn graphiteの生成物には宣言の間のコメントだけの行の検査だけを当て行数の計測と説明の注釈の行数の検査は当てない() {
    let 生成物の原文 = format!("// このファイルは Graphite が生成したため手編集しないこと。\n// 生成元: src/仮の区域網の宣言.rs:5\n\n{}", 本文());
    let 一覧 = 走査した原文List::new(vec![(PathBuf::from(生成元のパス), 宣言の原文.to_string()), (PathBuf::from(生成物のパス), 生成物の原文.clone())]);
    let 生成物 = Graphiteの生成物の振り分け::from原文一覧(&一覧);
    assert!(生成物.生成物か(Path::new(生成物のパス)));
    let (違反一覧, 数えた行数) = 検査する(生成物のパス, &生成物の原文, &生成物);
    assert_eq!(違反一覧.len(), 1, "{違反一覧:?}");
    assert_eq!(違反一覧[0].0, Some(8));
    assert_eq!(数えた行数, None, "生成物には行数の計測を当てない");
}

#[test]
fn 生成物でない手書きのファイルには行数の計測と説明の注釈の行数と宣言の間のコメントだけの行の全部の検査を当て行数は違反にしない() {
    let 一覧 = 走査した原文List::new(vec![(PathBuf::from(手書きのパス), 本文())]);
    let 生成物 = Graphiteの生成物の振り分け::from原文一覧(&一覧);
    let (違反一覧, 数えた行数) = 検査する(手書きのパス, &本文(), &生成物);
    let 行番号一覧: Vec<Option<usize>> = 違反一覧.iter().map(|(行番号, _)| *行番号).collect();
    assert!(行番号一覧.contains(&Some(3)), "2行目の説明の注釈を違反とする: {違反一覧:?}");
    assert!(行番号一覧.contains(&Some(5)), "コメントだけの行を違反とする: {違反一覧:?}");
    assert!(!行番号一覧.contains(&None), "コードの行が100行を超えても違反にしない: {違反一覧:?}");
    assert!(数えた行数.is_some_and(|行数| 行数 > 行数の閾値.値()), "コードの行が100行を超える計測を返す: {数えた行数:?}");
}
