//! マーカーの正規形の検査の仕様は、設計解釈マーカーの実装を `impl マーカー名 for 型` か `impl blitz_design::マーカー名 for 型` の形に固定し、別名を使わない迂回(再公開の経由・絶対パス・パスの中の空白)を違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 正規形でない実装の違反: &str = "設計解釈マーカーの実装は `impl マーカー名 for 型` または `impl blitz_design::マーカー名 for 型` の形だけで書く。再公開・絶対パス・パスの中の空白のどれも、構文検査が実装として認識できない";
const 再公開の違反: &str = "設計解釈マーカーを再公開すると、実装の行が正規形でなくなり構文検査が実装を認識できない。`blitz_design` から直接取り込む";

#[test]
fn 再公開したパスを経由した設計解釈マーカーの実装は違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 借り;\nimpl design_alias::M不変Data for 借り {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(正規形でない実装の違反));
}

#[test]
fn 絶対パスで書いた設計解釈マーカーの実装は違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 借り;\nimpl ::blitz_design::M不変Data for 借り {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(正規形でない実装の違反));
}

#[test]
fn パスの中に空白を置いた設計解釈マーカーの実装は違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 借り;\nimpl blitz_design :: M不変Data for 借り {}\nimpl blitz_design::MModelState for 借り {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(正規形でない実装の違反));
}

#[test]
fn blitz_designの外での公開のuseによる再公開は違反にしblitz_design自身の再公開は違反にしない() {
    let ソース一覧 = vec![
        ソース("crates/a/src/x.rs", "mod design_alias {\n    pub use blitz_design::M不変Data;\n}\n"),
        ソース("crates/blitz_design/src/lib.rs", "mod marker;\npub use marker::M不変Data;\npub use blitz_design_types::設定;\n"),
    ];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(再公開の違反));
}

#[test]
fn 存在の分類のマーカーでも再公開したパスを経由した実装は違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "#[derive(Clone, PartialEq)]\npub struct 変位;\nimpl design_alias::MValueObject for 変位 {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(正規形でない実装の違反));
}

#[test]
fn 結果のマーカーでも再公開したパスを経由した実装は違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub enum 状態遷移の帰結 {\n    成功,\n    失敗,\n}\nimpl design_alias::MResult for 状態遷移の帰結 {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(正規形でない実装の違反));
}
