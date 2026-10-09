//! 抽出の規則2(設計解釈マーカーの実装)の回帰試験。「このRustの構文からこの設計解釈マーカーの宣言の一覧が出て、設計関係は出ない」を固定する。

use super::抽出の試験の段取り::{原文から設計関係グラフと抽出の欠けを組む, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧};

#[test]
fn マーカーの実装から実装の宣言が出て設計関係は出ない() {
    let 原文 = "pub struct 旅行者の現在地 {\n    東: f32,\n}\n\nimpl MModelState for 旅行者の現在地 {}\n";
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/旅行者.rs", 原文)]);
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&結果);
    assert!(表記一覧.contains(&"blitz_esca::旅行者::旅行者の現在地 は blitz_design::設計解釈マーカー::MModelState を実装する".to_string()), "{表記一覧:?}");
    assert!(!関係の表記一覧(&結果).iter().any(|表記| 表記.contains("MModelState")), "マーカーの実装から設計関係が出ている: {:?}", 関係の表記一覧(&結果));
}

#[test]
fn 修飾を書いたマーカーの実装からも同じノードへの宣言が出る() {
    let 原文 = "pub struct 移動の変位 {\n    東: f32,\n}\n\nimpl blitz_design::M不変Data for 移動の変位 {}\n";
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/旅行者.rs", 原文)]));
    assert!(表記一覧.contains(&"blitz_esca::旅行者::移動の変位 は blitz_design::設計解釈マーカー::M不変Data を実装する".to_string()), "{表記一覧:?}");
}

#[test]
fn 標準resultへの包括の実装は標準の型のノードとして宣言が出る() {
    let 原文 = "impl<T, E> MResult for std::result::Result<T, E> {}\n";
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_design/src/設計解釈マーカー.rs", 原文)]));
    assert_eq!(表記一覧, vec!["std::result::Result は blitz_design::設計解釈マーカー::MResult を実装する".to_string()]);
}
