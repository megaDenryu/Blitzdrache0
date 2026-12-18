//! @contract @see 設計関係の抽出が、設計解釈マーカーの実装から実装の宣言を出して設計関係は出さず、標準の Result への包括の実装を標準の型のノードの宣言にすることを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「6.4 プリミティブな宣言」「6.6 設計関係グラフ」

use crate::テストツール::設計関係の抽出test準備::{原文から設計関係グラフと抽出の欠けを組む, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧};

#[test]
fn 設計解釈マーカーの実装から実装の宣言を出し設計関係は出さない() {
    let 原文 = "pub struct 旅行者の現在地 {\n    東: f32,\n}\n\nimpl MModelState for 旅行者の現在地 {}\n";
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/旅行者.rs", 原文)]);
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&結果);
    assert!(表記一覧.contains(&"blitz_esca::旅行者::旅行者の現在地 は blitz_design::設計解釈マーカー::MModelState を実装する".to_string()), "{表記一覧:?}");
    assert!(!関係の表記一覧(&結果).iter().any(|表記| 表記.contains("MModelState")), "マーカーの実装から設計関係が出ている: {:?}", 関係の表記一覧(&結果));
}

#[test]
fn 標準のresultへの包括の実装を標準の型のノードへの設計解釈マーカーの宣言として出す() {
    let 原文 = "impl<T, E> MResult for std::result::Result<T, E> {}\n";
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_design/src/設計解釈マーカー.rs", 原文)]));
    assert_eq!(表記一覧, vec!["std::result::Result は blitz_design::設計解釈マーカー::MResult を実装する".to_string()]);
}
