//! @contract @see 設計関係の抽出が、設計解釈マーカーを上位に持つ trait の宣言から上位トレイトの宣言を出し、`where Self: B` と折れた見出しと寿命の境界を正しく読み、設計関係は出さないことを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「6.4 プリミティブな宣言」

use crate::テストツール::設計関係の抽出test準備::{原文から設計関係グラフと抽出の欠けを組む, 抽出できなかった理由の説明一覧, 設計解釈マーカーの宣言の表記一覧, 関係の表記一覧};

const 正本のパス: &str = "crates/blitz_design/src/設計解釈マーカー.rs";
const 設計解釈マーカーの外のパス: &str = "crates/blitz_esca/src/ontology.rs";

struct 上位トレイトの見本 {
    見本の名前: &'static str,
    パス: &'static str,
    原文: &'static str,
    期待する上位トレイトの宣言: &'static [&'static str],
}

#[test]
fn 設計解釈マーカーを上位に持つ_trait_の宣言から書き方によらず上位トレイトの宣言を出し設計関係は出さない() {
    let 見本一覧 = [
        上位トレイトの見本 {
            見本の名前: "設計解釈マーカーの正本の trait の宣言",
            パス: 正本のパス,
            原文: "pub trait M不変Data: Clone {}
pub trait MModelState: M不変Data {}
pub trait MValueObject: M不変Data + PartialEq {}
",
            期待する上位トレイトの宣言: &[
                "blitz_design::設計解釈マーカー::M不変Data は Clone を上位トレイトに持つ",
                "blitz_design::設計解釈マーカー::MModelState は blitz_design::設計解釈マーカー::M不変Data を上位トレイトに持つ",
                "blitz_design::設計解釈マーカー::MValueObject は blitz_design::設計解釈マーカー::M不変Data を上位トレイトに持つ",
                "blitz_design::設計解釈マーカー::MValueObject は PartialEq を上位トレイトに持つ",
            ],
        },
        上位トレイトの見本 {
            見本の名前: "設計解釈マーカーの正本の外の trait の宣言",
            パス: 設計解釈マーカーの外のパス,
            原文: "pub trait M旅程: MModelState {}
",
            期待する上位トレイトの宣言: &["blitz_esca::ontology::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ"],
        },
        上位トレイトの見本 {
            見本の名前: "`where Self: B` で書いた上位トレイト。`where` 句を読まないと落とす",
            パス: 正本のパス,
            原文: "pub trait M旅程: MModelState where Self: Sized {}
",
            期待する上位トレイトの宣言: &[
                "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ",
                "blitz_design::設計解釈マーカー::M旅程 は Sized を上位トレイトに持つ",
            ],
        },
        上位トレイトの見本 {
            見本の名前: "rustfmt が次の行以降へ折った見出し。型引数への境界 `T: Clone` は上位トレイトに数えない。見出しの行だけを読むと落とす",
            パス: 正本のパス,
            原文: "pub trait M旅程<T>:
    MModelState
where
    Self: MValueObject,
    T: Clone,
{
}
",
            期待する上位トレイトの宣言: &[
                "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ",
                "blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MValueObject を上位トレイトに持つ",
            ],
        },
        上位トレイトの見本 {
            見本の名前: "入れ子の型引数を持つ見出し。寿命の境界はトレイトでないため上位トレイトに数えない。型引数の入れ子を読めないと落とす",
            パス: 正本のパス,
            原文: "pub trait M旅程<T: Into<Vec<u8>>>: MModelState + 'static {}
",
            期待する上位トレイトの宣言: &["blitz_design::設計解釈マーカー::M旅程 は blitz_design::設計解釈マーカー::MModelState を上位トレイトに持つ"],
        },
    ];
    for 見本 in 見本一覧 {
        let 結果 = 原文から設計関係グラフと抽出の欠けを組む(&[(見本.パス, 見本.原文)]);
        let mut 実際 = 設計解釈マーカーの宣言の表記一覧(&結果);
        実際.sort();
        let mut 期待: Vec<String> = 見本.期待する上位トレイトの宣言.iter().map(|宣言| 宣言.to_string()).collect();
        期待.sort();
        assert_eq!(実際, 期待, "{}", 見本.見本の名前);
        assert!(関係の表記一覧(&結果).is_empty(), "{}: 上位トレイトの宣言から設計関係が出ている: {:?}", 見本.見本の名前, 関係の表記一覧(&結果));
        assert_eq!(結果.設計関係の抽出漏れへ写す().合計の件数(), 0, "{}: {:?}", 見本.見本の名前, 抽出できなかった理由の説明一覧(&結果));
    }
}
