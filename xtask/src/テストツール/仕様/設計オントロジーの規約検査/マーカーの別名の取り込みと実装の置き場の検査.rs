//! マーカーの別名の取り込みと実装の置き場の仕様は、`blitz_design` とマーカーを `use … as` で別名にして取り込むことと、ファイルの中の `mod` の中にマーカーを実装することを違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 別名の違反: &str = "設計解釈マーカーは `impl M不変Data for 型` または `impl blitz_design::M不変Data for 型` の形だけで実装する。別名で取り込むと conform が実装を認識できない";
const 正規形でない実装の違反: &str = "設計解釈マーカーの実装は `impl マーカー名 for 型` または `impl blitz_design::マーカー名 for 型` の形だけで書く。再公開・絶対パス・パスの中の空白のどれも、構文検査が実装として認識できない";

#[test]
fn blitz_designをuseのasで別名にして取り込むと違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "use blitz_design as design;\npub struct 位置;\nimpl design::M不変Data for 位置 {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains(別名の違反));
    assert!(説明一覧[1].contains(正規形でない実装の違反));
}

#[test]
fn 波括弧の群の中で設計解釈マーカーをasで別名にして取り込むと違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "use blitz_design::{\n    M不変Data as M純粋,\n    MModelState,\n};\npub struct 位置;\nimpl M純粋 for 位置 {}\nimpl MModelState for 位置 {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(別名の違反));
}

#[test]
fn ファイルの中の波括弧付きのmodの中に設計解釈マーカーを実装すると違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 位置;\nmod 内側 {\n    impl super::M不変Data for super::位置 {}\n    impl M不変Data for 位置 {}\n}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 3, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M不変Data `位置` の同名の定義が複数あり一意に決まらない"));
    assert!(説明一覧[1].contains(正規形でない実装の違反));
    assert!(説明一覧[2].contains("設計解釈マーカーの実装をファイルの中の `mod` の中へ置かない"));
}
