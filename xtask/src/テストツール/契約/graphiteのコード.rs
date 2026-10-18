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

struct 生成物と認めない見本 {
    見本の名前: &'static str,
    原文一覧: Vec<(&'static str, String)>,
    生成物かを問うパス: Option<&'static str>,
    結び付かない見出しの違反の数: usize,
    違反の説明に結び付かないを含むか: bool,
}

#[test]
fn graphiteでないマクロの本体や文字列とコメントの中の括弧では行を数えから除かない() {
    let 原文 = "let 並び = vec![\n    1,\n];\nmy_graph! {\n    甲\n}\n// graph! {\nlet 文字列 = \"graph! {\";\nfn 何か() {\n}\n";
    let 本体 = Graphiteのマクロの本体の行::原文から読む(原文);
    assert!((1..=原文.lines().count()).all(|行番号| !本体.含むか(行番号)));
}

#[test]
fn 見出しと生成元の宣言が結び付かないファイルは置き場や見出しの書き写しがあっても生成物と認めない() {
    let 見本一覧 = [
        生成物と認めない見本 {
            見本の名前: "見出しの無いファイルが生成物の置き場に在る",
            原文一覧: vec![(生成元のパス, 宣言の原文.to_string()), (生成物のパス, "pub struct 手書き;\n".to_string())],
            生成物かを問うパス: Some(生成物のパス),
            結び付かない見出しの違反の数: 0,
            違反の説明に結び付かないを含むか: false,
        },
        生成物と認めない見本 {
            見本の名前: "見出しを書き写しただけで生成元が生成先に宣言していない",
            原文一覧: {
                let 偽装 = 見出し付きの原文("// 生成元: src/仮の経路網.rs:55");
                vec![(生成元のパス, 宣言の原文.to_string()), ("crates/blitz_esca/src/手書き.rs", 偽装.clone()), ("crates/blitz_esca/src/generated/別名.rs", 偽装)]
            },
            生成物かを問うパス: None,
            結び付かない見出しの違反の数: 2,
            違反の説明に結び付かないを含むか: false,
        },
        生成物と認めない見本 {
            見本の名前: "生成元のファイルが見つからない見出しと生成元の行を読めない見出し",
            原文一覧: vec![
                (生成物のパス, 見出し付きの原文("// 生成元: src/仮の経路網.rs:55")),
                ("crates/blitz_esca/src/generated/読めない見出し.rs", 見出し付きの原文("// 生成元は無い")),
            ],
            生成物かを問うパス: None,
            結び付かない見出しの違反の数: 2,
            違反の説明に結び付かないを含むか: true,
        },
    ];
    for 見本 in 見本一覧 {
        let 一覧 = 一覧を組む(&見本.原文一覧);
        if let Some(パス) = 見本.生成物かを問うパス {
            assert!(!一覧.生成物か(Path::new(パス)), "{}: 生成物と認めた", 見本.見本の名前);
        }
        assert!(一覧.生成物一覧().is_empty(), "{}: 生成物と認めた", 見本.見本の名前);
        let 違反一覧 = 一覧.結び付かない見出しの違反一覧();
        assert_eq!(違反一覧.len(), 見本.結び付かない見出しの違反の数, "{}: 違反の数が違う", 見本.見本の名前);
        if 見本.違反の説明に結び付かないを含むか {
            assert!(違反一覧.iter().all(|違反| 違反.説明.contains("結び付かない")), "{}: 説明が結び付かないを名乗らない", 見本.見本の名前);
        }
    }
}
