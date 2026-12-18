//! @contract @see マーカーの別名の取り込みと実装場所の仕様は、`blitz_design` とマーカーを `use … as` で別名にして取り込むことと、ファイルの中の `mod` の中にマーカーを実装することを違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

const 別名の違反: &str = "設計解釈マーカーは `impl M不変Data for 型` または `impl blitz_design::M不変Data for 型` の形だけで実装する。別名で取り込むと conform が実装を認識できない";
const 正規形でない実装の違反: &str = "設計解釈マーカーの実装は `impl マーカー名 for 型` または `impl blitz_design::マーカー名 for 型` の形だけで書く。再公開・絶対パス・パスの中の空白のどれも、構文検査が実装として認識できない";

struct 見本 {
    見本の名前: &'static str,
    内容: &'static str,
    期待する説明: &'static [&'static [&'static str]],
}

fn 見本を確かめる(見本一覧: &[見本]) {
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, vec![("crates/a/src/x.rs", 見本.内容.to_string())], 見本.期待する説明);
    }
}

#[test]
fn blitz_designとマーカーをuseのasで別名にして取り込むと違反にする() {
    見本を確かめる(&[
        見本 {
            見本の名前: "blitz_design を別名にして取り込む",
            内容: "use blitz_design as design;\npub struct 位置;\nimpl design::M不変Data for 位置 {}\n",
            期待する説明: &[&[別名の違反], &[正規形でない実装の違反]],
        },
        見本 {
            見本の名前: "波括弧の群の中でマーカーを別名にして取り込む",
            内容: "use blitz_design::{\n    M不変Data as M純粋,\n    MModelState,\n};\npub struct 位置;\nimpl M純粋 for 位置 {}\nimpl MModelState for 位置 {}\n",
            期待する説明: &[&[別名の違反]],
        },
    ]);
}

#[test]
fn ファイルの中のmodの中にマーカーを実装すると違反にする() {
    見本を確かめる(&[見本 {
        見本の名前: "波括弧付きの mod の中に実装する",
        内容: "pub struct 位置;\nmod 内側 {\n    impl super::M不変Data for super::位置 {}\n    impl M不変Data for 位置 {}\n}\n",
        期待する説明: &[
            &["M不変Data `位置` の同名の定義が複数あり一意に決まらない"],
            &[正規形でない実装の違反],
            &["設計解釈マーカーの実装をファイルの中の `mod` の中へ置かない"],
        ],
    }]);
}
