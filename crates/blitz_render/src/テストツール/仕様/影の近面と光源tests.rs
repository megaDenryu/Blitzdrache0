//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::クラスタ多光源::影響半径;
use crate::点光源の影::投影の契約;
use crate::{ライティング入力Error, 局所光源列, 点光源の可視性, 点光源入力};
use blitz_math::メートル;

struct 近面以下の光源の見本 {
    名前: &'static str,
    可視性: 点光源の可視性,
    受理するか: bool,
}

#[rustfmt::skip]
fn 近面以下の光源の見本一覧() -> [近面以下の光源の見本; 2] {
    [
        近面以下の光源の見本 { 名前: "影付き", 可視性: 点光源の可視性::立方体影, 受理するか: false },
        近面以下の光源の見本 { 名前: "影なし", 可視性: 点光源の可視性::影なし, 受理するか: true },
    ]
}

#[test]
fn 局所光源列は影付きの影響半径が近面以下なら拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 近面以下の光源の見本一覧() {
        let 半径 = 影響半径::try_new(メートル::new(0.01)).unwrap();
        let 光 = 点光源入力::from横の位置と半径と可視性(0.0, 半径, 見本.可視性);
        let 一致 = match 局所光源列::try_new(&[光]) {
            Ok(_) => 見本.受理するか,
            Err(ライティング入力Error::影を落とす点光源の宣言が不正(_)) => !見本.受理するか,
            Err(_) => false,
        };
        if !一致 {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
#[test]
fn 点光源の影の投影の契約は影響半径が近面以下なら拒む() {
    assert!(投影の契約::try_from影響半径(影響半径::try_new(メートル::new(0.01)).unwrap()).is_err());
}
