//! @contract 保存先の拡張子の法則は、拡張子を補った保存先がその拡張子で終わることと、もう一度補っても変わらないことを守る。
#![allow(clippy::unwrap_used)]

use blitz_file::絶対ファイルパス;

use crate::{ファイルの拡張子, 保存先};

fn 名前の保存先(名前: &str) -> 保存先 {
    保存先::new(絶対ファイルパス::try_from起動引数(名前).unwrap())
}

struct 拡張子を補う見本 {
    名前: &'static str,
    入力: &'static str,
    期待: &'static str,
}

#[rustfmt::skip]
fn 拡張子を補う見本list() -> [拡張子を補う見本; 3] {
    [
        拡張子を補う見本 { 名前: "拡張子の無い名前", 入力: "丘", 期待: "丘.blitzchunk" },
        拡張子を補う見本 { 名前: "同じ拡張子の名前", 入力: "丘.blitzchunk", 期待: "丘.blitzchunk" },
        拡張子を補う見本 { 名前: "別の拡張子の名前", 入力: "丘.txt", 期待: "丘.txt.blitzchunk" },
    ]
}

#[test]
fn 拡張子の無い名前には拡張子を足し同じ拡張子の名前はそのままにし別の拡張子の名前には後ろへ足す() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let mut 失敗list = Vec::new();
    for 見本 in 拡張子を補う見本list() {
        let 実際 = 名前の保存先(見本.入力).拡張子を補った保存先(&拡張子).ファイルの名前の表記();
        if 実際 != 見本.期待 {
            失敗list.push(format!("見本「{}」: 期待は{}だが実際は{}", 見本.名前, 見本.期待, 実際));
        }
    }
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}

struct 拡張子の見本 {
    名前: &'static str,
    入力: &'static str,
    終わるか: bool,
}

#[rustfmt::skip]
fn 拡張子の見本list() -> [拡張子の見本; 5] {
    [
        拡張子の見本 { 名前: "拡張子の無い名前", 入力: "丘", 終わるか: false },
        拡張子の見本 { 名前: "拡張子で終わる名前", 入力: "丘.blitzchunk", 終わるか: true },
        拡張子の見本 { 名前: "別の拡張子の後ろに拡張子が付いた名前", 入力: "丘.txt.blitzchunk", 終わるか: true },
        拡張子の見本 { 名前: "拡張子の後ろに別の拡張子が付いた名前", 入力: "丘.blitzchunk.txt", 終わるか: false },
        拡張子の見本 { 名前: "点が無く末尾の文字が拡張子と同じ名前", 入力: "丘blitzchunk", 終わるか: false },
    ]
}

// @explain 拡張子を補う前の名前。拡張子の無い名前・拡張子で終わる名前・別の拡張子の名前・拡張子の後ろに別の拡張子が付いた名前・点が無く末尾の文字が拡張子と同じ名前を並べる。
const 補う前の名前の一覧: [&str; 5] = ["丘", "丘.blitzchunk", "丘.txt", "丘.blitzchunk.txt", "丘blitzchunk"];

#[test]
fn 拡張子を補った保存先は拡張子で終わる() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let mut 失敗list = Vec::new();
    for 名前 in 補う前の名前の一覧 {
        if !名前の保存先(名前).拡張子を補った保存先(&拡張子).拡張子で終わるか(&拡張子) {
            失敗list.push(format!("見本「{名前}」: 補った保存先が拡張子で終わらない"));
        }
    }
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}

#[test]
fn 拡張子を補った保存先は補い直しても変わらない() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let mut 失敗list = Vec::new();
    for 名前 in 補う前の名前の一覧 {
        let 補った = 名前の保存先(名前).拡張子を補った保存先(&拡張子);
        let 補った名前 = 補った.ファイルの名前の表記();
        let 補い直した名前 = 補った.拡張子を補った保存先(&拡張子).ファイルの名前の表記();
        if 補い直した名前 != 補った名前 {
            失敗list.push(format!("見本「{名前}」: 補い直すと{補った名前}が{補い直した名前}に変わった"));
        }
    }
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}

#[test]
fn 拡張子で終わるかは最後の拡張子だけを比べる() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let mut 失敗list = Vec::new();
    for 見本 in 拡張子の見本list() {
        let 実際 = 名前の保存先(見本.入力).拡張子で終わるか(&拡張子);
        if 実際 != 見本.終わるか {
            失敗list.push(format!("見本「{}」: 終わるかの期待は{}だが実際は{}", 見本.名前, 見本.終わるか, 実際));
        }
    }
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}
