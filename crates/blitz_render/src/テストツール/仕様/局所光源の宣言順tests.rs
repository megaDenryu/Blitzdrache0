//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::{局所光源列, 点光源入力};

struct 宣言順の見本 {
    名前: &'static str,
    位置: Vec<f64>,
}

#[rustfmt::skip]
fn 宣言順の見本一覧() -> [宣言順の見本; 2] {
    [
        宣言順の見本 { 名前: "位置1と2", 位置: vec![1.0,2.0] },
        宣言順の見本 { 名前: "空の列", 位置: Vec::new() },
    ]
}

#[test]
fn 局所光源列は宣言の順に点光源を返す() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 宣言順の見本一覧() {
        let 入力: Vec<_> = 見本.位置.iter().map(|&横| 点光源入力::from横の位置で影なし(横)).collect();
        let 列 = 局所光源列::try_new(&入力).unwrap();
        let 位置: Vec<_> = 列.点光源を宣言の順に返す().map(|光| 光.位置().x().値()).collect();
        if 列.件数() != 見本.位置.len() || 位置 != 見本.位置 {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
