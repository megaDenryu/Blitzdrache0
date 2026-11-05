//! 行数の経過観察が、B判定以上のファイルと宣言的データリテラルの記録があるファイルを注意して見るものにし、記録の状態を数の比べだけで決め、行数を違反にしないことの仕様。
//! 注意して見るものは、表示の行で比べる。見出しの行は先頭、1件1行がその後に並ぶ。
//! 参照: `_doc/設計/行数と型の分量の経過観察の実装の設計.md` の 2.1〜2.4

use std::path::PathBuf;

use crate::conform::行数::行数の計測;
use crate::conform::行数の経過観察::{行数の閾値, 行数を経過観察する};

use super::経過観察の記録test準備::parse記録の行;

fn 計測(パス: &str, 行数: usize) -> 行数の計測 {
    行数の計測::fromパス(PathBuf::from(パス)).with数えた行数(行数)
}

fn 行list(計測list: &[行数の計測], 行数の記録の行list: &[&str]) -> Vec<String> {
    行数を経過観察する(計測list, &parse記録の行(行数の記録の行list, &[]).行数の記録list).表示の行list()
}

#[test]
fn 閾値を超えて記録の無いファイルは記録なしとして判定の悪い順に出し閾値以内のファイルは出さない() {
    let 閾値 = 行数の閾値.値();
    let 計測list = [計測("crates/x/src/b.rs", 閾値 + 1), 計測("crates/x/src/a.rs", 閾値), 計測("crates/x/src/d.rs", 閾値 * 2 + 1), 計測("crates/x/src/c.rs", 閾値 * 2)];
    let 行 = 行list(&計測list, &[]);
    assert!(行[0].contains("B判定以上か宣言的データリテラルのもの3件(記録が切れた0件・記録なし3件・経過観察中0件)"), "{}", 行[0]);
    assert_eq!(
        行[1..],
        [
            "注意 行数 D判定 201行 記録なし: crates/x/src/d.rs",
            "注意 行数 C判定 200行 記録なし: crates/x/src/c.rs",
            "注意 行数 B判定 101行 記録なし: crates/x/src/b.rs"
        ]
    );
}

#[test]
fn 判定の境目は閾値ちょうどの次の行と閾値の1倍半ちょうどの次の行と2倍ちょうどの次の行で変わる() {
    let 見本list = [(100, None), (101, Some("B")), (150, Some("B")), (151, Some("C")), (200, Some("C")), (201, Some("D"))];
    for (行数, 期待する判定の記号) in 見本list {
        let 行 = 行list(&[計測("crates/x/src/a.rs", 行数)], &[]);
        match 期待する判定の記号 {
            None => assert_eq!(行.len(), 1, "{行数}行: {行:?}"),
            Some(記号) => assert!(行[1].contains(&format!("{記号}判定 {行数}行 記録なし")), "{行数}行: {}", 行[1]),
        }
    }
}

#[test]
fn 行数が記録した数以下なら経過観察中で増えたら記録が切れ減っても何も言わない() {
    let 記録の行 = [
        "| crates/x/src/a.rs | 判定を当てる | 120 | 理由 |",
        "| crates/x/src/b.rs | 判定を当てる | 120 | 理由 |",
        "| crates/x/src/c.rs | 判定を当てる | 120 | 理由 |",
    ];
    let 計測list = [計測("crates/x/src/a.rs", 120), 計測("crates/x/src/b.rs", 121), 計測("crates/x/src/c.rs", 110)];
    let 行 = 行list(&計測list, &記録の行);
    assert!(行[0].contains("(記録が切れた1件・記録なし0件・経過観察中2件)"), "{}", 行[0]);
    assert_eq!(
        行[1..],
        [
            "注意 行数 B判定 121行 記録が切れた(記録は120行): crates/x/src/b.rs",
            "注意 行数 B判定 120行 経過観察中(記録は120行): crates/x/src/a.rs",
            "注意 行数 B判定 110行 経過観察中(記録は120行): crates/x/src/c.rs"
        ]
    );
}

#[test]
fn 見直しが要る塊を経過観察中より先に出し判定の悪い経過観察中の後ろに回さない() {
    let 記録の行 = ["| crates/x/src/d.rs | 判定を当てる | 300 | 理由 |"];
    let 計測list = [計測("crates/x/src/d.rs", 300), 計測("crates/x/src/b.rs", 101)];
    let 行 = 行list(&計測list, &記録の行);
    assert_eq!(行[1..], ["注意 行数 B判定 101行 記録なし: crates/x/src/b.rs", "注意 行数 D判定 300行 経過観察中(記録は300行): crates/x/src/d.rs"]);
}

#[test]
fn 同じ塊の中では記録が切れたものを記録なしより先に出し行数の判定を当てるものを宣言的データリテラルより先に出す() {
    let 記録の行 = ["| crates/x/src/切れ.rs | 判定を当てる | 101 | 理由 |", "| crates/x/src/表.rs | 宣言的データリテラル | 101 | 理由 |"];
    let 計測list = [計測("crates/x/src/表.rs", 102), 計測("crates/x/src/なし.rs", 101), 計測("crates/x/src/切れ.rs", 102)];
    let 行 = 行list(&計測list, &記録の行);
    assert_eq!(
        行[1..],
        [
            "注意 行数 B判定 102行 記録が切れた(記録は101行): crates/x/src/切れ.rs",
            "注意 行数 B判定 101行 記録なし: crates/x/src/なし.rs",
            "注意 行数 宣言的データリテラル 102行 記録が切れた(記録は101行): crates/x/src/表.rs"
        ]
    );
}

#[test]
fn 記録があるのに閾値以内へ戻ったファイルは出さず件数だけを見出しに書く() {
    let 行 = 行list(&[計測("crates/x/src/a.rs", 90)], &["| crates/x/src/a.rs | 判定を当てる | 120 | 理由 |"]);
    assert_eq!(行.len(), 1);
    assert!(行[0].contains("A判定に戻った記録1件"), "{}", 行[0]);
}

#[test]
fn 宣言的データリテラルの記録があるファイルは判定を当てず記録した数より増えたら記録が切れる() {
    let 記録の行 = ["| crates/x/src/p.rs | 宣言的データリテラル | 237 | 理由 |", "| crates/x/src/q.rs | 宣言的データリテラル | 50 | 理由 |"];
    let 行 = 行list(&[計測("crates/x/src/p.rs", 237), 計測("crates/x/src/q.rs", 51)], &記録の行);
    assert_eq!(
        行[1..],
        [
            "注意 行数 宣言的データリテラル 51行 記録が切れた(記録は50行): crates/x/src/q.rs",
            "注意 行数 宣言的データリテラル 237行 経過観察中(記録は237行): crates/x/src/p.rs"
        ]
    );
}

#[test]
fn 計測のパスが逆斜線で区切られていても斜線で書いた記録に当たる() {
    let 行 = 行list(&[計測("crates\\x\\src\\a.rs", 120)], &["| crates/x/src/a.rs | 判定を当てる | 120 | 理由 |"]);
    assert!(行[0].contains("記録が切れた0件・記録なし0件・経過観察中1件"), "{}", 行[0]);
    assert!(行[0].contains("記録の指す先が無いもの0件"), "{}", 行[0]);
    assert_eq!(行[1], "注意 行数 B判定 120行 経過観察中(記録は120行): crates/x/src/a.rs");
}

#[test]
fn 計測に現れないファイルを指す記録は注意して見るものの最後に出す() {
    let 行 = 行list(&[計測("crates/x/src/a.rs", 101)], &["| crates/x/src/消えた.rs | 判定を当てる | 150 | 理由 |"]);
    assert!(行[0].contains("A判定に戻った記録0件・記録の指す先が無いもの1件"), "{}", 行[0]);
    assert_eq!(行[1..], ["注意 行数 B判定 101行 記録なし: crates/x/src/a.rs", "注意 記録の指す先が無い 行数: crates/x/src/消えた.rs"]);
}

#[test]
fn 計測に添えた除いたマクロの本体の行数を注意の行に添える() {
    let 本体を除いた計測 = 計測("crates/x/src/g.rs", 120).withマクロの本体を除いた行数(300);
    let 行 = 行list(&[本体を除いた計測], &[]);
    assert_eq!(行[1], "注意 行数 B判定 120行(Graphiteのマクロの本体300行を除く) 記録なし: crates/x/src/g.rs");
}
