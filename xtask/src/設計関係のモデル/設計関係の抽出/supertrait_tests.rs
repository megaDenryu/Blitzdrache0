//! 抽出の規則1(上位トレイトの宣言)の回帰試験。「このRustの構文からこの上位トレイトの宣言が出て、設計関係は出ない」を固定する。

use super::トレイトの宣言の行::{トレイトの宣言, トレイトの宣言の読み取り, トレイトの宣言を読む};
use super::抽出の試験の段取り::{原文から設計関係グラフと抽出の欠けを組む, 抽出できなかった理由の説明一覧, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧};

const 正本のパス: &str = "crates/blitz_design/src/設計解釈マーカー.rs";

#[test]
fn 正本のトレイトの宣言の上位トレイトから上位トレイトの宣言が出る() {
    let 原文 = "pub trait M不変Data: Clone {}\npub trait MModelState: M不変Data {}\npub trait MValueObject: M不変Data + PartialEq {}\n";
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, 原文)]);
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&結果);
    for 期待 in [
        "blitz_design::設計解釈マーカー::M不変Data は Clone を上位トレイトに持つ",
        "blitz_design::設計解釈マーカー::MModelState は blitz_design::設計解釈マーカー::M不変Data を上位トレイトに持つ",
        "blitz_design::設計解釈マーカー::MValueObject は blitz_design::設計解釈マーカー::M不変Data を上位トレイトに持つ",
        "blitz_design::設計解釈マーカー::MValueObject は PartialEq を上位トレイトに持つ",
    ] {
        assert!(表記一覧.contains(&期待.to_string()), "{期待} が無い: {表記一覧:?}");
    }
    assert!(関係の表記一覧(&結果).is_empty(), "上位トレイトの宣言から設計関係が出ている: {:?}", 関係の表記一覧(&結果));
}

#[test]
fn 上位トレイトを持たないマーカーの宣言からは宣言が出ない() {
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, "pub trait MResult {}\n")]));
    assert!(表記一覧.is_empty(), "{表記一覧:?}");
}

#[test]
fn 正本の外でマーカーを継ぐトレイトの宣言からも宣言が出る() {
    let 原文 = "pub trait M旅程: MModelState {}\n";
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/ontology.rs", 原文)]));
    assert_eq!(表記一覧, vec!["blitz_esca::ontology::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ".to_string()]);
}

#[test]
fn 正本の外でマーカーを継がないトレイトの宣言からは宣言が出ない() {
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/ontology.rs", "pub trait 表示器: Clone {}\n")]));
    assert!(表記一覧.is_empty(), "{表記一覧:?}");
}

// 反証: `where` 句を読まないと、`where Self: B` で書いた上位トレイト(`trait A: B` と同じ意味)を落とす。
#[test]
fn where句で自分へ課した境界を上位トレイトとして読む() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, "pub trait M旅程: MModelState where Self: Sized {}\n")]);
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&結果);
    for 期待 in [
        "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ",
        "blitz_design::設計解釈マーカー::M旅程 は Sized を上位トレイトに持つ",
    ] {
        assert!(表記一覧.contains(&期待.to_string()), "{期待} が無い: {表記一覧:?}");
    }
    assert_eq!(結果.設計関係の抽出漏れへ写す().合計の件数(), 0, "{:?}", 抽出できなかった理由の説明一覧(&結果));
}

// 反証: 見出しの行だけを読むと、rustfmt が次の行以降へ折った上位トレイトと `where` 句を落とす。型引数への境界 `T: Clone` は上位トレイトではない。
#[test]
fn 次の行以降へ折った見出しの上位トレイトとwhere句で自分へ課した境界を読む() {
    let 原文 = "pub trait M旅程<T>:\n    MModelState\nwhere\n    Self: MValueObject,\n    T: Clone,\n{\n}\n";
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, 原文)]);
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&結果);
    for 期待 in [
        "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ",
        "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MValueObject を上位トレイトに持つ",
    ] {
        assert!(表記一覧.contains(&期待.to_string()), "{期待} が無い: {表記一覧:?}");
    }
    assert_eq!(表記一覧.len(), 2, "{表記一覧:?}");
    assert_eq!(結果.設計関係の抽出漏れへ写す().合計の件数(), 0, "{:?}", 抽出できなかった理由の説明一覧(&結果));
}

// 反証: 型引数の入れ子を読めないと、入れ子の型引数を持つトレイトの上位トレイトを落とす。寿命の境界はトレイトでないため上位トレイトに数えない。
#[test]
fn 入れ子の型引数を持つ見出しの上位トレイトを読み寿命の境界を数えない() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, "pub trait M旅程<T: Into<Vec<u8>>>: MModelState + 'static {}\n")]);
    assert_eq!(
        設計解釈マーカーの宣言の表記一覧(&結果),
        vec!["blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ".to_string()]
    );
    assert_eq!(結果.設計関係の抽出漏れへ写す().合計の件数(), 0, "{:?}", 抽出できなかった理由の説明一覧(&結果));
}

#[test]
fn 本体を開く波括弧に届かないトレイトの見出しは欠落として数える() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, "pub trait M旅程: MModelState\n")]);
    assert!(設計解釈マーカーの宣言の表記一覧(&結果).is_empty(), "{:?}", 設計解釈マーカーの宣言の表記一覧(&結果));
    let 欠落 = 結果.設計関係の抽出漏れへ写す();
    assert_eq!(欠落.合計の件数(), 1, "{}", 欠落.説明());
    assert!(抽出できなかった理由の説明一覧(&結果).iter().any(|説明| 説明.contains("本体を開く")), "{:?}", 抽出できなかった理由の説明一覧(&結果));
}

// 反証: 述語の頭の高階の寿命の束縛 `for<'a>` を外さずに左辺を読むと、`where for<'a> Self: B<'a>` の上位トレイトを落とす。
#[test]
fn 高階の寿命の束縛を持つwhere句の述語から上位トレイトを読む() {
    let 行一覧 = vec!["trait A where for<'a> Self: B<'a> {".to_string(), "}".to_string()];
    let 期待 = トレイトの宣言::生成する("A".to_string(), vec!["B<'a>".to_string()]);
    assert_eq!(トレイトの宣言を読む(&行一覧, 0), トレイトの宣言の読み取り::読めた(期待));
}
