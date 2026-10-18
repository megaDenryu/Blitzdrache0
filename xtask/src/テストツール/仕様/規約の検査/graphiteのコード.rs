//! Graphite のコードの行数の数え方と、生成物と認める条件が、規約の文のとおりであることを確かめる。
//! 参照: CLAUDE.md「ファイル・関数の分割」(Graphiteのマクロの本体を数えから除くこと、生成物を見出しと生成元の宣言で見分けること)と「モジュール名・ファイル名・ディレクトリ名の日本語化」(生成物を取り込む波括弧付きのモジュール)

use std::path::{Path, PathBuf};

use crate::conform::graphiteのコード::{Graphiteのマクロの本体の行, Graphiteの生成物の一覧};
use crate::conform::走査した原文の一覧::走査した原文List;

const 生成元のパス: &str = "crates/blitz_esca/src/仮の経路網.rs";
const 生成物のパス: &str = "crates/blitz_esca/src/generated/経路網.rs";

const 宣言の原文: &str = "#[allow(non_snake_case, dead_code, private_interfaces)]\npub mod 経路網 {\n    include!(\"generated/経路網.rs\");\n}\n\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/経路網.rs\";\n    schema 経路網 {\n        node 仮の地点;\n    }\n}\n";

fn 本体の行番号一覧(原文: &str) -> Vec<usize> {
    let 本体 = Graphiteのマクロの本体の行::原文から読む(原文);
    (1..=原文.lines().count()).filter(|行番号| 本体.含むか(*行番号)).collect()
}

fn 見出し付きの原文(生成元の行: &str) -> String {
    format!("// このファイルは Graphite が生成したため手編集しないこと。\n{生成元の行}\n// 再生成: 案内\n\n#[allow(unused_imports)]\nuse super::*;\n/// 1行目\n///\n/// 3行目\npub struct 仮の地点Id(pub String);\n")
}

fn 一覧を組む(原文一覧: &[(&str, String)]) -> Graphiteの生成物の一覧 {
    let 組んだ一覧: Vec<(PathBuf, String)> = 原文一覧.iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文.clone())).collect();
    Graphiteの生成物の一覧::from原文一覧(&走査した原文List::new(組んだ一覧))
}

struct 本体の行の見本 {
    名前: &'static str,
    原文: &'static str,
    期待する本体の行番号: &'static [usize],
}

#[test]
fn graphiteのマクロの本体の行だけを行数の数えから除きマクロの外の手書きのrustは除かない() {
    let 見本一覧 = [
        本体の行の見本 {
            名前: "schemaの宣言の本体だけを除き外の手書きの関数は除かない",
            原文: "use graphite;\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    schema 網 {\n        node 地点;\n    }\n}\nfn 手書き() {}\n",
            期待する本体の行番号: &[4, 5, 6],
        },
        本体の行の見本 {
            名前: "graphの中身と静的グラフの宣言の本体を除く",
            原文: "let g = graphite::graph!(網 {\n    甲 -> 乙;\n});\nstatic_graph_schema! {\n    x\n}\n",
            期待する本体の行番号: &[2, 5],
        },
        本体の行の見本 {
            名前: "生成先の項を持つ最も内側のマクロの呼び出しをinstanceのマクロとして本体の行を除く",
            原文: "外側! {\n    fn 手書き() {}\n    組織! {\n        generated = \"generated/開発チーム.rs\";\n        graph 開発チーム;\n    }\n}\n",
            期待する本体の行番号: &[4, 5],
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(本体の行番号一覧(見本.原文), 見本.期待する本体の行番号, "{}", 見本.名前);
    }
}

#[test]
fn 見出しと生成元の宣言が結び付いたファイルだけを生成物と認める() {
    let 一覧 = 一覧を組む(&[(生成元のパス, 宣言の原文.to_string()), (生成物のパス, 見出し付きの原文("// 生成元: src/仮の経路網.rs:55"))]);
    assert!(一覧.生成物か(Path::new(生成物のパス)));
    assert!(一覧.生成物か(Path::new(r"crates\blitz_esca\src\generated\経路網.rs")), "区切りが逆斜線でも同じファイルと見る");
    assert!(!一覧.生成物か(Path::new(生成元のパス)));
    assert!(一覧.結び付かない見出しの違反一覧().is_empty());
}

#[test]
fn 生成物を取り込む波括弧付きのモジュールだけを取り込みと認め生成物でないファイルの取り込みは認めない() {
    let 一覧 = 一覧を組む(&[(生成元のパス, 宣言の原文.to_string()), (生成物のパス, 見出し付きの原文("// 生成元: src/仮の経路網.rs:55"))]);
    let 取り込む生成物 = 一覧.波括弧の中で取り込む生成物(Path::new(生成元のパス), 宣言の原文, 2);
    assert!(取り込む生成物.is_some_and(|パス| 一覧.生成物か(&パス)), "宣言のファイル置き場から数えた取り込み先が生成物である");
    assert_eq!(
        一覧.波括弧の中で取り込む生成物(Path::new(生成元のパス), "pub mod 経路網 {\n    include!(\"generated/手書き.rs\");\n}\n", 1),
        None,
        "生成物と認めていないファイルの取り込みは引かない"
    );
}
