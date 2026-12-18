//! @contract @see 生成物の中の実装場所の警告の仕様は、先頭の見出しと生成元の宣言が結び付いた Graphite の生成物の中の実装にだけ実装場所の警告を出さず、手書きのファイルには出し続けることを守る。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」(Graphite の生成物は、設計解釈マーカーの実装場所の警告を行数と同じ検査の対象から外す。見出しだけを書き写したファイルは外さない)

use std::path::PathBuf;

use crate::conform::graphiteのコード::対象外にした生成物;
use crate::conform::工程の時間の計測::工程の所要時間の集計;
use crate::conform::設計オントロジーの規約検査::走査の入口::原文一覧を検査する;

const 宣言のパス: &str = "crates/blitz_esca/src/出力先の宣言.rs";
const 生成物のパス: &str = "crates/blitz_esca/src/generated/網.rs";
const 生成物の見出し: &str = "// このファイルは Graphite が生成したため手編集しないこと。";

const 宣言の原文: &str = "use blitz_design::M不変Data;\n\npub struct 仮の地点 {\n    標高: f32,\n}\n\nimpl M不変Data for 仮の地点 {}\n\n#[allow(non_snake_case)]\npub mod 網 {\n    include!(\"generated/網.rs\");\n}\n\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/網.rs\";\n    schema 網 {\n        node 仮の地点;\n    }\n}\n";

const 生成物の本文: &str = "#[allow(unused_imports)]\nuse super::*;\nimpl 網Insertable for super::仮の地点 {}\n";

struct 見本 {
    見本の名前: &'static str,
    ファイルのパス: &'static str,
    一行目: &'static str,
}

fn 生成物の原文(一行目: &str) -> String {
    format!("{一行目}\n// 生成元: src/出力先の宣言.rs:15\n// 再生成: 案内\n\n{生成物の本文}")
}

fn パスを作った原文一覧(原文一覧: Vec<(&str, String)>) -> Vec<(PathBuf, String)> {
    原文一覧.into_iter().map(|(パス, 原文)| (PathBuf::from(パス), 原文)).collect()
}

#[test]
fn 見出しと生成元の宣言が結び付いた生成物の中の実装には実装場所の警告を出さず外した生成物を名前つきで報告する() {
    let 報告 = 原文一覧を検査する(パスを作った原文一覧(vec![(宣言のパス, 宣言の原文.to_string()), (生成物のパス, 生成物の原文(生成物の見出し))]), &工程の所要時間の集計::new());
    assert!(報告.警告一覧().is_empty());
    let 外した一覧: Vec<&PathBuf> = 報告.対象外にした生成物一覧().iter().flat_map(対象外にした生成物::パスlist).collect();
    assert_eq!(外した一覧, vec![&PathBuf::from(生成物のパス)], "外した生成物を名前つきで報告する");
}

#[test]
fn 見出しの無い手書きのファイルと見出しだけを書き写した手書きのファイルには生成物と同じ配置場所と中身でも実装場所の警告を出す() {
    let 見本一覧 = [
        見本 {
            見本の名前: "見出しの無い手書きのファイル",
            ファイルのパス: 生成物のパス,
            一行目: "// 手書きのファイル",
        },
        見本 {
            見本の名前: "生成元が生成先に宣言していないファイルは見出しを書き写しても生成物と認めない",
            ファイルのパス: "crates/blitz_esca/src/generated/偽装.rs",
            一行目: 生成物の見出し,
        },
    ];
    for 見本 in 見本一覧 {
        let 報告 = 原文一覧を検査する(パスを作った原文一覧(vec![(宣言のパス, 宣言の原文.to_string()), (見本.ファイルのパス, 生成物の原文(見本.一行目))]), &工程の所要時間の集計::new());
        let 警告の出たパス一覧: Vec<PathBuf> = 報告.警告一覧().iter().map(|警告| 警告.パス.clone()).collect();
        assert_eq!(警告の出たパス一覧, vec![PathBuf::from(見本.ファイルのパス)], "{}", 見本.見本の名前);
    }
}
