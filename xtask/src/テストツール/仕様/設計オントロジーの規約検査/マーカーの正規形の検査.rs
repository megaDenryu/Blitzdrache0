//! @contract @see マーカーの正規形の検査の仕様は、設計解釈マーカーの実装を `impl マーカー名 for 型` か `impl blitz_design::マーカー名 for 型` の形に固定し、別名を使わない迂回(再公開の経由・絶対パス・パスの中の空白)を違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

const 正規形でない実装の違反: &str = "設計解釈マーカーの実装は `impl マーカー名 for 型` または `impl blitz_design::マーカー名 for 型` の形だけで書く。再公開・絶対パス・パスの中の空白のどれも、構文検査が実装として認識できない";
const 再公開の違反: &str = "設計解釈マーカーを再公開すると、実装の行が正規形でなくなり構文検査が実装を認識できない。`blitz_design` から直接取り込む";

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static [&'static [&'static str]],
}

fn 見本を確かめる(見本一覧: Vec<見本>) {
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
}

fn 単独のファイル(内容: &str) -> Vec<(&'static str, String)> {
    vec![("crates/a/src/x.rs", 内容.to_string())]
}

#[test]
fn 設計解釈マーカーの実装を正規形に固定し再公開の経由と絶対パスとパスの中の空白を違反にする() {
    見本を確かめる(vec![
        見本 {
            見本の名前: "再公開したパスを経由した実装",
            ソース一覧: 単独のファイル("pub struct 借り;\nimpl design_alias::M不変Data for 借り {}\n"),
            期待する説明: &[&[正規形でない実装の違反]],
        },
        見本 {
            見本の名前: "絶対パスで書いた実装",
            ソース一覧: 単独のファイル("pub struct 借り;\nimpl ::blitz_design::M不変Data for 借り {}\n"),
            期待する説明: &[&[正規形でない実装の違反]],
        },
        見本 {
            見本の名前: "パスの中に空白を置いた実装",
            ソース一覧: 単独のファイル("pub struct 借り;\nimpl blitz_design :: M不変Data for 借り {}\nimpl blitz_design::MModelState for 借り {}\n"),
            期待する説明: &[&[正規形でない実装の違反]],
        },
        見本 {
            見本の名前: "存在の分類のマーカーを再公開したパスで実装する",
            ソース一覧: 単独のファイル("#[derive(Clone, PartialEq)]\npub struct 変位;\nimpl design_alias::MValueObject for 変位 {}\n"),
            期待する説明: &[&[正規形でない実装の違反]],
        },
        見本 {
            見本の名前: "結果のマーカーを再公開したパスで実装する",
            ソース一覧: 単独のファイル("pub enum 状態遷移の帰結 {\n    成功,\n    失敗,\n}\nimpl design_alias::MResult for 状態遷移の帰結 {}\n"),
            期待する説明: &[&[正規形でない実装の違反]],
        },
    ]);
}

#[test]
fn blitz_designの外での公開のuseによる再公開は違反にしblitz_design自身の再公開は違反にしない() {
    見本を確かめる(vec![見本 {
        見本の名前: "blitz_design の外と中の再公開",
        ソース一覧: vec![
            ("crates/a/src/x.rs", "mod design_alias {\n    pub use blitz_design::M不変Data;\n}\n".to_string()),
            ("crates/blitz_design/src/lib.rs", "mod marker;\npub use marker::M不変Data;\npub use blitz_design_types::設定;\n".to_string()),
        ],
        期待する説明: &[&[再公開の違反]],
    }]);
}
