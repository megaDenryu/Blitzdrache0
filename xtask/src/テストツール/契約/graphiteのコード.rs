//! Graphite のコードの検査が、マクロでない括弧を数えから除かないことと、偽の見出しのファイルを生成物と認めないことを確かめる。
//! 参照: CLAUDE.md「ファイル・関数の分割」(ファイル全体を上限から外さないこと、生成物を置き場でなく見出しと生成元の宣言で見分けること)

use std::path::{Path, PathBuf};

use crate::conform::graphiteのコード::{Graphiteのマクロの本体の行, Graphiteの生成物の一覧};
use crate::conform::走査した原文の一覧::走査した原文List;

const 生成元のパス: &str = "crates/blitz_esca/src/仮の経路網.rs";
const 生成物のパス: &str = "crates/blitz_esca/src/generated/経路網.rs";

const 宣言の原文: &str = "#[allow(non_snake_case, dead_code, private_interfaces)]\npub mod 経路網 {\n    include!(\"generated/経路網.rs\");\n}\n\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/経路網.rs\";\n    schema 経路網 {\n        node 仮の地点;\n    }\n}\n";

fn 見出し付きの原文(生成元の行: &str) -> String {
    format!("// このファイルは Graphite が生成したため手編集しないこと。\n{生成元の行}\n// 再生成: 案内\n\n#[allow(unused_imports)]\nuse super::*;\n/// 1行目\n///\n/// 3行目\npub struct 仮の地点Id(pub String);\n")
}

fn 一覧を組む(原文一覧: &[(&str, String)]) -> Graphiteの生成物の一覧 {
    let 組んだ一覧: Vec<(PathBuf, String)> = 原文一覧.iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文.clone())).collect();
    Graphiteの生成物の一覧::from原文一覧(&走査した原文List::new(組んだ一覧))
}

#[test]
fn graphiteでないマクロの本体や文字列とコメントの中の括弧では行を数えから除かない() {
    let 原文 = "let 並び = vec![\n    1,\n];\nmy_graph! {\n    甲\n}\n// graph! {\nlet 文字列 = \"graph! {\";\nfn 何か() {\n}\n";
    let 本体 = Graphiteのマクロの本体の行::原文から読む(原文);
    assert!((1..=原文.lines().count()).all(|行番号| !本体.含むか(行番号)));
}

#[test]
fn 見出しの無いファイルは生成物の置き場に在っても生成物と認めない() {
    let 一覧 = 一覧を組む(&[(生成元のパス, 宣言の原文.to_string()), (生成物のパス, "pub struct 手書き;\n".to_string())]);
    assert!(!一覧.生成物か(Path::new(生成物のパス)));
    assert!(一覧.結び付かない見出しの違反一覧().is_empty());
}

#[test]
fn 見出しを書き写しただけで生成元が生成先に宣言していないファイルは生成物と認めず違反にする() {
    let 偽装 = 見出し付きの原文("// 生成元: src/仮の経路網.rs:55");
    let 一覧 = 一覧を組む(&[(生成元のパス, 宣言の原文.to_string()), ("crates/blitz_esca/src/手書き.rs", 偽装.clone()), ("crates/blitz_esca/src/generated/別名.rs", 偽装)]);
    assert!(一覧.生成物一覧().is_empty(), "生成元が生成先に宣言していないファイルは、見出しと置き場が揃っていても認めない");
    assert_eq!(一覧.結び付かない見出しの違反一覧().len(), 2);
}

#[test]
fn 生成元のファイルが見つからない見出しや生成元の行を読めない見出しも結び付かない見出しとして違反にする() {
    let 一覧 = 一覧を組む(&[
        (生成物のパス, 見出し付きの原文("// 生成元: src/仮の経路網.rs:55")),
        ("crates/blitz_esca/src/generated/読めない見出し.rs", 見出し付きの原文("// 生成元は無い")),
    ]);
    assert!(一覧.生成物一覧().is_empty());
    let 違反一覧 = 一覧.結び付かない見出しの違反一覧();
    assert_eq!(違反一覧.len(), 2);
    assert!(違反一覧.iter().all(|違反| 違反.説明.contains("結び付かない")));
}
