//! 設計関係の抽出が、設計解釈マーカーを上位に持つ trait の宣言から上位トレイトの宣言を出し、`where Self: B` と折れた見出しと寿命の境界を正しく読むことを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「6.4 プリミティブな宣言」

use crate::テストツール::設計関係の抽出の試験の道具::{
    原文から設計関係グラフと抽出の欠けを組む, 抽出できなかった理由の説明一覧, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧
};

const 正本のパス: &str = "crates/blitz_design/src/設計解釈マーカー.rs";

#[test]
fn 設計解釈マーカーの正本の_trait_の宣言から上位トレイトの宣言を出し設計関係は出さない() {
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
fn 設計解釈マーカーの正本の外でも設計解釈マーカーを上位に持つ_trait_の宣言から上位トレイトの宣言を出す() {
    let 原文 = "pub trait M旅程: MModelState {}\n";
    let 表記一覧 = 設計解釈マーカーの宣言の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/ontology.rs", 原文)]));
    assert_eq!(表記一覧, vec!["blitz_esca::ontology::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ".to_string()]);
}

// 反証: `where` 句を読まないと、`where Self: B` で書いた上位トレイト(`trait A: B` と同じ意味)を落とす。
#[test]
fn where_Self_B_で書いた境界を_trait_A_B_と同じ上位トレイトとして読む() {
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
fn rustfmt_が次の行以降へ折ったトレイトの見出しを本体を開く波括弧まで読み型引数への境界は上位トレイトに数えない() {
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
fn 寿命の境界はトレイトでないため上位トレイトに数えず入れ子の型引数を持つ見出しでも上位トレイトを読む() {
    let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(正本のパス, "pub trait M旅程<T: Into<Vec<u8>>>: MModelState + 'static {}\n")]);
    assert_eq!(
        設計解釈マーカーの宣言の表記一覧(&結果),
        vec!["blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ".to_string()]
    );
    assert_eq!(結果.設計関係の抽出漏れへ写す().合計の件数(), 0, "{:?}", 抽出できなかった理由の説明一覧(&結果));
}
