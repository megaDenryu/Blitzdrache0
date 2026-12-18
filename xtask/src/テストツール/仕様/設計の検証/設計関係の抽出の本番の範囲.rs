//! @contract @see 設計関係の抽出が、適用範囲の外のクレートとテストの項目を本番の母集団へ入れず、判断できない構文を欠落に数え、Graphite の生成物の取り込みを辿らず除外した行として数えることを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「6.6 設計関係グラフ」「6.5 定義の式」と `.claude/規約/コード/分割.md` の「ファイル・関数の分割」の Graphite の生成物の項

use crate::conform::設計オントロジーの規約検査::モジュールパスdef::ソースのファイルの末尾;
use crate::テストツール::設計関係の抽出test準備::{原文から設計関係グラフと抽出の欠けを組む, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧};
use crate::設計関係のモデル::設計関係の抽出::抽出の入口::ソース群から抽出する;
use crate::設計関係のモデル::設計関係の抽出::抽出対象のソース群def::抽出対象のソース群;
use std::path::PathBuf;

#[test]
fn 適用範囲の外のクレートの型とマーカーの実装とtraitの宣言をノードにも関係にも設計解釈マーカーの宣言にもしない() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_sim/src/entry.rs", "struct A { b: B }\nstruct B;\nimpl M不変Data for A {}\nimpl M不変Data for B {}\npub trait M局所: MModelState {}\n")]);
    assert!(関係の表記一覧(&結果).is_empty() && 設計解釈マーカーの宣言の表記一覧(&結果).is_empty());
    assert!(!結果.グラフ().概念一覧().iter().any(|概念| 概念.識別子().クレート名() == "blitz_sim"));
}

#[test]
fn 参照されないファイルとcfg_testの項目と子孫のモジュールは本番の母集団に入れない() {
    let 原文一覧 = vec![
        (
            PathBuf::from(format!("crates/blitz_esca/src/lib{ソースのファイルの末尾}")),
            "pub mod 本番;\n#[cfg(test)]\n#[path = \"別名/テスト.rs\"]\nmod テスト;\n#[cfg(test)]\nstruct テスト型;\n#[cfg(test)]\nimpl MEntity for テスト型 {}\n#[cfg(test)]\nmod 内部 { struct 内部型; impl MEntity for 内部型 {} }\n".to_string(),
        ),
        (PathBuf::from("crates/blitz_esca/src/本番.rs"), "struct 本番型;\nimpl M不変Data for 本番型 {}\n".to_string()),
        (PathBuf::from(format!("crates/blitz_esca/src/別名/mod{ソースのファイルの末尾}")), "mod 子;\nstruct テスト;\nimpl MEntity for テスト {}\n".to_string()),
        (PathBuf::from("crates/blitz_esca/src/別名/子.rs"), "struct 子;\nimpl MEntity for 子 {}\n".to_string()),
        (PathBuf::from("crates/blitz_esca/src/未使用.rs"), "struct 未使用;\nimpl MEntity for 未使用 {}\n".to_string()),
    ];
    let 結果 = ソース群から抽出する(&抽出対象のソース群::from原文一覧(原文一覧));
    assert!(関係の表記一覧(&結果).is_empty(), "{:?}", 関係の表記一覧(&結果));
    assert_eq!(設計解釈マーカーの宣言の表記一覧(&結果), vec!["blitz_esca::本番::本番型 は blitz_design::設計解釈マーカー::M不変Data を実装する"]);
    assert!(!結果.グラフ().概念一覧().iter().any(|概念| 概念.識別子().名前() == "テスト型"));
}

#[test]
fn 除外の境界を判断できない構文は関係も宣言も出さず設計関係の抽出漏れに数える() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/entry.rs", "#[cfg(any(test, feature = \"テスト\"))]\nstruct 条件型;\nimpl MModelState for 条件型 {}\n")]);
    assert!(関係の表記一覧(&結果).is_empty() && 設計解釈マーカーの宣言の表記一覧(&結果).is_empty());
    assert!(結果.設計関係の抽出漏れへ写す().在るか());
}

#[test]
fn 外部の一括取り込みを別のモジュールの唯一の同名型へ写さず抽出できなかった行として数える() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/holder.rs", "use dependency::*;\nstruct Holder {\n    value: Foo,\n}\n"), ("crates/blitz_esca/src/other.rs", "struct Foo;\n")]);
    assert!(!結果.グラフ().プリミティブな関係を貸す().全件().iter().any(|関係| 関係.目的語().識別子().モジュールパス() == "blitz_esca::other"));
    assert!(結果.抽出できなかった行一覧().iter().any(|行| 行.理由().説明().contains("Foo")));
}

// @explain @coupled Graphiteの生成物を取り込む宣言のファイルと、その生成物の対。生成物の見出しの2行目が名乗る生成元は宣言のファイルである。
fn graphiteの宣言と生成物(生成物の一行目: &str) -> Vec<(PathBuf, String)> {
    vec![
        (PathBuf::from(format!("crates/blitz_esca/src/lib{ソースのファイルの末尾}")), "#[path = \"抽出の宣言.rs\"]\npub mod 抽出の宣言;\n".to_string()),
        (
            PathBuf::from("crates/blitz_esca/src/抽出の宣言.rs"),
            "pub struct 仮の地点;\nimpl M不変Data for 仮の地点 {}\n#[allow(non_snake_case)]\npub mod 抽出の網 {\n    include!(\"generated/抽出の網.rs\");\n}\ngraphite::dynamic_graph_schema! {\n    generated = \"generated/抽出の網.rs\";\n    schema 抽出の網 { node 仮の地点; }\n}\n".to_string(),
        ),
        (
            PathBuf::from("crates/blitz_esca/src/generated/抽出の網.rs"),
            format!("{生成物の一行目}\n// 生成元: src/抽出の宣言.rs:7\n// 再生成: 案内\n\npub struct 生成物の型;\nimpl M不変Data for 生成物の型 {{}}\n"),
        ),
    ]
}

#[test]
fn graphiteの生成物を取り込む宣言は辿らず除外した行として数え欠落にも設計概念の抽出の対象にもしない() {
    let 結果 = ソース群から抽出する(&抽出対象のソース群::from原文一覧(graphiteの宣言と生成物("// このファイルは Graphite が生成したため手編集しないこと。")));
    assert!(!結果.設計関係の抽出漏れへ写す().在るか(), "生成物の取り込みを関係の欠落として数えない");
    assert!(結果.抽出できなかった行一覧().iter().any(|行| 行.行番号() == 4 && 行.理由().種別の呼び名() == "Graphiteの生成物の取り込みである"));
    assert!(!結果.グラフ().概念一覧().iter().any(|概念| 概念.識別子().名前() == "生成物の型"), "生成物の中身は設計概念の抽出の対象でない");
    assert!(結果.グラフ().概念一覧().iter().any(|概念| 概念.識別子().名前() == "仮の地点"), "宣言のファイルの手書きの型は抽出する");
}

#[test]
fn 手編集禁止の見出しを持たないファイルを取り込むモジュールは生成物として外さず辿れない欠落のまま残す() {
    let 結果 = ソース群から抽出する(&抽出対象のソース群::from原文一覧(graphiteの宣言と生成物("// 手書きのファイル")));
    assert!(結果.設計関係の抽出漏れへ写す().在るか());
    assert!(結果.抽出できなかった行一覧().iter().any(|行| 行.行番号() == 4 && 行.理由().説明().contains("モジュールの本体")));
}
